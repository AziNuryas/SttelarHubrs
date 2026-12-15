//! Integrasi NASA: APOD (dengan cache persisten + stale fallback, meniru
//! perilaku route lama), EPIC, EONET (baru), dan sky events dari crate
//! `stellarhub-astronomy`. Semua endpoint publik dibatasi rate limiter,
//! sama seperti proxy lama.

use std::collections::HashMap;
use std::time::Duration;

use axum::{
    extract::{Query, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use chrono::{NaiveDate, Utc};
use serde_json::{json, Value};
use sqlx::PgPool;

use serde::Deserialize;

use crate::auth::AuthUser;
use crate::error::AppError;
use crate::repositories as repo;
use crate::AppState;

const APOD_URL: &str = "https://api.nasa.gov/planetary/apod";
const EPIC_BASE: &str = "https://epic.gsfc.nasa.gov";
const EONET_URL: &str = "https://eonet.gsfc.nasa.gov/api/v3/events";
const APOD_DOWN_MSG: &str = "API NASA APOD sedang gangguan. Coba lagi beberapa saat lagi.";
const SUCCESS_CACHE: &str = "public, s-maxage=3600, stale-while-revalidate=86400";
const STALE_CACHE: &str = "public, s-maxage=60, stale-while-revalidate=3600";

fn nasa_key(state: &AppState) -> String {
    state
        .nasa_api_key
        .clone()
        .filter(|k| !k.trim().is_empty())
        .unwrap_or_else(|| "DEMO_KEY".to_string())
}

/// IP klien untuk rate limit: X-Forwarded-For pertama / X-Real-IP / "unknown".
pub fn client_ip(headers: &HeaderMap) -> String {
    let forwarded = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    forwarded
        .or_else(|| {
            headers
                .get("x-real-ip")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        })
        .unwrap_or_else(|| "unknown".to_string())
}

fn check_rate(state: &AppState, headers: &HeaderMap) -> Result<(), AppError> {
    state.limiter.check(&format!("ip:{}", client_ip(headers)))
}

fn parse_date_param(name: &str, value: &str) -> Result<NaiveDate, AppError> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| AppError::Validation(format!("Parameter {name} harus format YYYY-MM-DD.")))
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ApodQuery {
    pub count: Option<String>,
    pub date: Option<String>,
    pub end_date: Option<String>,
    pub start_date: Option<String>,
    pub thumbs: Option<String>,
}

impl ApodQuery {
    pub fn from_params(params: &HashMap<String, String>) -> Self {
        let get = |k: &str| params.get(k).cloned().filter(|v| !v.is_empty());
        Self {
            count: get("count"),
            date: get("date"),
            end_date: get("end_date"),
            start_date: get("start_date"),
            thumbs: get("thumbs"),
        }
    }

    pub fn pairs(&self) -> Vec<(&'static str, &str)> {
        let mut out = Vec::new();
        if let Some(v) = &self.count {
            out.push(("count", v.as_str()));
        }
        if let Some(v) = &self.date {
            out.push(("date", v.as_str()));
        }
        if let Some(v) = &self.end_date {
            out.push(("end_date", v.as_str()));
        }
        if let Some(v) = &self.start_date {
            out.push(("start_date", v.as_str()));
        }
        if let Some(v) = &self.thumbs {
            out.push(("thumbs", v.as_str()));
        }
        out
    }

    /// Kunci cache deterministik — urutan mengikuti `buildApodCacheKey` lama
    /// (count,date,end_date,start_date,thumbs). Kosong = "default" di handler.
    pub fn cache_key(&self) -> String {
        self.pairs()
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("&")
    }

    pub fn validate(&self) -> Result<(), AppError> {
        let mut start = None;
        let mut end = None;
        if let Some(d) = &self.date {
            parse_date_param("date", d)?;
        }
        if let Some(d) = &self.start_date {
            start = Some(parse_date_param("start_date", d)?);
        }
        if let Some(d) = &self.end_date {
            end = Some(parse_date_param("end_date", d)?);
        }
        if let (Some(s), Some(e)) = (start, end) {
            if s > e {
                return Err(AppError::Validation(
                    "start_date tidak boleh setelah end_date.".into(),
                ));
            }
        }
        if let Some(c) = &self.count {
            let n: u32 = c
                .parse()
                .map_err(|_| AppError::Validation("count harus angka 1-100.".into()))?;
            if !(1..=100).contains(&n) {
                return Err(AppError::Validation("count harus angka 1-100.".into()));
            }
        }
        if let Some(t) = &self.thumbs {
            if t != "true" && t != "false" {
                return Err(AppError::Validation("thumbs harus true atau false.".into()));
            }
        }
        Ok(())
    }
}

fn apod_url(api_key: &str, query: &ApodQuery) -> String {
    let mut url = reqwest::Url::parse(APOD_URL).expect("url apod statis valid");
    url.query_pairs_mut().append_pair("api_key", api_key);
    for (k, v) in query.pairs() {
        url.query_pairs_mut().append_pair(k, v);
    }
    url.to_string()
}

#[derive(Debug)]
enum FetchError {
    /// Gangguan sementara (timeout/5xx/429) — boleh stale cache.
    Transient,
    /// Upstream menjawab error non-sementara dengan pesan.
    Http { status: u16, message: String },
}

fn transient_status(status: u16) -> bool {
    matches!(status, 429 | 502 | 503 | 504)
}

async fn fetch_apod_once(
    state: &AppState,
    url: &str,
    timeout: Duration,
) -> Result<Value, FetchError> {
    let res = state
        .http
        .get(url)
        .timeout(timeout)
        .send()
        .await
        .map_err(|_| FetchError::Transient)?;
    let status = res.status().as_u16();
    if (200..300).contains(&status) {
        return res.json::<Value>().await.map_err(|_| FetchError::Transient);
    }
    if transient_status(status) {
        let _ = res.bytes().await;
        return Err(FetchError::Transient);
    }
    let text = res.text().await.unwrap_or_default();
    let message = extract_error_message(&text)
        .unwrap_or_else(|| format!("Terjadi kesalahan pada API NASA (HTTP {status})"));
    Err(FetchError::Http { status, message })
}

/// Retry sekali singkat — gateway NASA sering reset sesaat (perilaku lama).
async fn fetch_apod(state: &AppState, url: &str) -> Result<Value, FetchError> {
    match fetch_apod_once(state, url, Duration::from_secs(5)).await {
        Ok(v) => Ok(v),
        Err(FetchError::Http { status, message }) => Err(FetchError::Http { status, message }),
        Err(FetchError::Transient) => {
            fetch_apod_once(state, url, Duration::from_millis(2500)).await
        }
    }
}

fn extract_error_message(body: &str) -> Option<String> {
    let v: Value = serde_json::from_str(body).ok()?;
    v.get("msg")
        .and_then(|m| m.as_str())
        .or_else(|| v["error"]["message"].as_str())
        .map(|s| s.to_string())
}

async fn cache_read(pool: &Option<PgPool>, key: &str) -> Option<Value> {
    let pool = pool.as_ref()?;
    match sqlx::query_scalar::<_, Value>("select payload from apod_cache where cache_key = $1")
        .bind(key)
        .fetch_optional(pool)
        .await
    {
        Ok(v) => v,
        Err(e) => {
            tracing::warn!(error = %e, "baca apod_cache gagal");
            None
        }
    }
}

async fn cache_write(pool: &Option<PgPool>, key: &str, value: &Value) {
    let Some(pool) = pool.as_ref() else { return };
    let result = sqlx::query(
        "insert into apod_cache (cache_key, payload, fetched_at) values ($1, $2, now()) \
         on conflict (cache_key) do update set payload = excluded.payload, fetched_at = now()",
    )
    .bind(key)
    .bind(value)
    .execute(pool)
    .await;
    if let Err(e) = result {
        tracing::warn!(error = %e, "tulis apod_cache gagal");
    }
}

fn apod_response(value: Value, source: &str, cache: &str) -> Response {
    let mut headers = HeaderMap::new();
    headers.insert("X-NASA-APOD-Source", HeaderValue::from_str(source).unwrap());
    headers.insert(
        axum::http::header::CACHE_CONTROL,
        HeaderValue::from_str(cache).unwrap(),
    );
    (StatusCode::OK, headers, Json(value)).into_response()
}

/// `GET /api/nasa/apod?date=&start_date=&end_date=&count=&thumbs=`
pub async fn apod(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Response, AppError> {
    check_rate(&state, &headers)?;
    let query = ApodQuery::from_params(&params);
    query.validate()?;
    let cache_key = {
        let k = query.cache_key();
        if k.is_empty() {
            "default".to_string()
        } else {
            k
        }
    };
    let url = apod_url(&nasa_key(&state), &query);

    match fetch_apod(&state, &url).await {
        Ok(value) => {
            cache_write(&state.pool, &cache_key, &value).await;
            Ok(apod_response(value, "live", SUCCESS_CACHE))
        }
        Err(FetchError::Http { status, message }) => {
            Err(AppError::UpstreamHttp { status, message })
        }
        Err(FetchError::Transient) => {
            if let Some(cached) = cache_read(&state.pool, &cache_key).await {
                Ok(apod_response(cached, "stale-cache", STALE_CACHE))
            } else {
                Err(AppError::UpstreamUnavailable(APOD_DOWN_MSG.to_string()))
            }
        }
    }
}

/// URL arsip EPIC: `/archive/natural/{yyyy}/{mm}/{dd}/png/{image}.png`.
pub fn epic_image_url(date_iso: &str, image: &str) -> Option<String> {
    let (y, rest) = date_iso.split_once('-')?;
    let (m, rest) = rest.split_once('-')?;
    let d = &rest[..2.min(rest.len())];
    if y.len() != 4 || m.len() != 2 || d.len() != 2 {
        return None;
    }
    Some(format!(
        "{EPIC_BASE}/archive/natural/{y}/{m}/{d}/png/{image}.png"
    ))
}

async fn fetch_json(state: &AppState, url: &str, down_message: &str) -> Result<Value, AppError> {
    let res = state
        .http
        .get(url)
        .timeout(Duration::from_secs(8))
        .send()
        .await
        .map_err(|_| AppError::UpstreamUnavailable(down_message.to_string()))?;
    if !res.status().is_success() {
        return Err(AppError::UpstreamUnavailable(down_message.to_string()));
    }
    res.json::<Value>()
        .await
        .map_err(|_| AppError::UpstreamUnavailable(down_message.to_string()))
}

/// `GET /api/nasa/epic?date=YYYY-MM-DD` — explorer EPIC baru (belum ada di lama).
/// Tanpa date: hari terbaru yang tersedia dari EPIC.
pub async fn epic(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<Value>, AppError> {
    check_rate(&state, &headers)?;
    let date = params.get("date").cloned().filter(|s| !s.is_empty());
    if let Some(d) = &date {
        parse_date_param("date", d)?;
    }
    let url = match &date {
        Some(d) => format!("{EPIC_BASE}/api/natural/images?date={d}"),
        None => format!("{EPIC_BASE}/api/natural/images"),
    };
    let raw = fetch_json(
        &state,
        &url,
        "API NASA EPIC sedang gangguan. Coba lagi beberapa saat lagi.",
    )
    .await?;
    let items = raw.as_array().cloned().unwrap_or_default();
    let images: Vec<Value> = items
        .iter()
        .filter_map(|item| {
            let image = item.get("image")?.as_str()?;
            let item_date = item.get("date").and_then(|v| v.as_str()).unwrap_or("");
            Some(json!({
                "image": image,
                "date": item_date,
                "caption": item.get("caption").and_then(|v| v.as_str()).unwrap_or(""),
                "image_url": epic_image_url(item_date, image),
            }))
        })
        .collect();
    let first_date = date.or_else(|| {
        images
            .first()
            .and_then(|i| i["date"].as_str())
            .map(|s| s[..10.min(s.len())].to_string())
    });
    Ok(Json(json!({ "date": first_date, "images": images })))
}

/// `GET /api/nasa/eonet?status=open|closed|all&limit=50` — peristiwa bumi baru.
pub async fn eonet(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<Value>, AppError> {
    check_rate(&state, &headers)?;
    let status = params
        .get("status")
        .map(|s| s.to_lowercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "open".to_string());
    if !matches!(status.as_str(), "open" | "closed" | "all") {
        return Err(AppError::Validation(
            "status harus open, closed, atau all.".into(),
        ));
    }
    let limit: u32 = params
        .get("limit")
        .and_then(|v| v.parse().ok())
        .unwrap_or(50)
        .clamp(1, 500);
    let url = format!("{EONET_URL}?status={status}&limit={limit}");
    let value = fetch_json(
        &state,
        &url,
        "API NASA EONET sedang gangguan. Coba lagi beberapa saat lagi.",
    )
    .await?;
    Ok(Json(value))
}

/// `GET /api/sky/events?days=120` — dari crate astronomy (tanpa API eksternal).
pub async fn sky_events(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<Value>, AppError> {
    check_rate(&state, &headers)?;
    let days: u32 = match params.get("days") {
        None => 120,
        Some(v) => v
            .parse()
            .map_err(|_| AppError::Validation("days harus angka 1-366.".into()))?,
    };
    if !(1..=366).contains(&days) {
        return Err(AppError::Validation("days harus angka 1-366.".into()));
    }
    let events = stellarhub_astronomy::upcoming_events(Utc::now(), days);
    Ok(Json(json!(events)))
}

/// Body toggle favorit. `nasa_id` bernamespace dari klien:
/// `apod:{date}`, `epic:{image}`, `eonet:{event_id}`.
#[derive(Debug, Deserialize)]
pub struct FavoriteRequest {
    pub nasa_id: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub image: Option<String>,
}

pub fn validate_favorite(req: &FavoriteRequest) -> Result<(), AppError> {
    let id = req.nasa_id.trim();
    if id.is_empty() || id.chars().count() > 300 {
        return Err(AppError::Validation(
            "nasa_id wajib diisi (maks 300 karakter).".into(),
        ));
    }
    if req
        .title
        .as_deref()
        .is_some_and(|t| t.chars().count() > 300)
    {
        return Err(AppError::Validation("title maksimal 300 karakter.".into()));
    }
    if req
        .image
        .as_deref()
        .is_some_and(|i| i.chars().count() > 2000)
    {
        return Err(AppError::Validation("image maksimal 2000 karakter.".into()));
    }
    Ok(())
}

/// `GET /api/nasa/favorites` — daftar favorit NASA milik pemanggil.
pub async fn list_favorites(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Value>, AppError> {
    let pool = repo::require_pool(&state.pool)?;
    let items = repo::list_nasa_likes(pool, &user.0.sub).await?;
    Ok(Json(json!(items)))
}

/// `POST /api/nasa/favorites` — toggle favorit.
pub async fn toggle_favorite(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<FavoriteRequest>,
) -> Result<Json<Value>, AppError> {
    validate_favorite(&req)?;
    let pool = repo::require_pool(&state.pool)?;
    let favorited = repo::toggle_nasa_like(
        pool,
        &user.0.sub,
        req.nasa_id.trim(),
        req.title.as_deref(),
        req.image.as_deref(),
    )
    .await?;
    Ok(Json(
        json!({ "favorited": favorited, "nasa_id": req.nasa_id.trim() }),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn allowed_params_only_in_stable_order() {
        let q = ApodQuery::from_params(&params(&[
            ("thumbs", "true"),
            ("api_key", "SECRET"),
            ("date", "2026-01-02"),
            ("count", "3"),
        ]));
        assert_eq!(q.cache_key(), "count=3&date=2026-01-02&thumbs=true");
        assert!(q.validate().is_ok());
    }

    #[test]
    fn validation_rejects_bad_inputs() {
        assert!(ApodQuery::from_params(&params(&[("date", "02-01-2026")]))
            .validate()
            .is_err());
        assert!(ApodQuery::from_params(&params(&[
            ("start_date", "2026-02-01"),
            ("end_date", "2026-01-01")
        ]))
        .validate()
        .is_err());
        assert!(ApodQuery::from_params(&params(&[("count", "0")]))
            .validate()
            .is_err());
        assert!(ApodQuery::from_params(&params(&[("thumbs", "yes")]))
            .validate()
            .is_err());
    }

    #[test]
    fn apod_url_includes_key_and_params() {
        let q = ApodQuery::from_params(&params(&[("date", "2026-08-12")]));
        let url = apod_url("DEMO_KEY", &q);
        assert!(url.starts_with(APOD_URL));
        assert!(url.contains("api_key=DEMO_KEY"));
        assert!(url.contains("date=2026-08-12"));
    }

    #[test]
    fn epic_image_url_builds_archive_path() {
        assert_eq!(
            epic_image_url("2026-08-12 00:13:00", "epic_1b_20260812001300").as_deref(),
            Some("https://epic.gsfc.nasa.gov/archive/natural/2026/08/12/png/epic_1b_20260812001300.png")
        );
        assert_eq!(epic_image_url("bogus", "x"), None);
    }

    #[test]
    fn client_ip_prefers_forwarded_for() {
        let mut h = HeaderMap::new();
        h.insert(
            "x-forwarded-for",
            HeaderValue::from_static("1.2.3.4, 5.6.7.8"),
        );
        h.insert("x-real-ip", HeaderValue::from_static("9.9.9.9"));
        assert_eq!(client_ip(&h), "1.2.3.4");
        assert_eq!(client_ip(&HeaderMap::new()), "unknown");
    }
}
