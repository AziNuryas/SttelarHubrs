//! Handler observation logs (Phase 6): privat dulu, share eksplisit ke feed.
//! Validasi di sini meniru check constraint DB; privasi ditegakkan repo + view.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::auth::AuthUser;
use crate::error::AppError;
use crate::repositories::{self as repo, NewObservation};
use crate::AppState;

fn pool(state: &AppState) -> Result<&sqlx::PgPool, AppError> {
    repo::require_pool(&state.pool)
}

#[derive(Debug, Deserialize)]
pub struct ObservationRequest {
    pub object_name: String,
    /// ISO 8601 datetime (atau tanggal YYYY-MM-DD).
    pub observed_at: String,
    #[serde(default)]
    pub object_catalog_id: Option<String>,
    #[serde(default)]
    pub object_type: Option<String>,
    #[serde(default)]
    pub location_name: Option<String>,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub share_exact_location: bool,
    #[serde(default)]
    pub bortle_scale: Option<i16>,
    #[serde(default)]
    pub seeing: Option<String>,
    #[serde(default)]
    pub transparency: Option<String>,
    #[serde(default)]
    pub private_notes: Option<String>,
    #[serde(default)]
    pub shared_notes: Option<String>,
    #[serde(default)]
    pub equipment: Option<String>,
    #[serde(default)]
    pub image_url: Option<String>,
}

pub fn parse_observed_at(value: &str) -> Result<DateTime<Utc>, AppError> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(value.trim()) {
        return Ok(dt.with_timezone(&Utc));
    }
    if let Ok(date) = NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d") {
        return Ok(Utc.from_utc_datetime(&date.and_hms_opt(0, 0, 0).unwrap()));
    }
    Err(AppError::Validation(
        "observed_at harus ISO 8601 (mis. 2026-08-12T19:30:00Z).".into(),
    ))
}

fn opt_text(
    field: &str,
    value: Option<String>,
    max_chars: usize,
) -> Result<Option<String>, AppError> {
    match value {
        None => Ok(None),
        Some(v) => {
            let trimmed = v.trim().to_string();
            if trimmed.chars().count() > max_chars {
                return Err(AppError::Validation(format!(
                    "{field} maksimal {max_chars} karakter."
                )));
            }
            Ok(if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            })
        }
    }
}

pub fn validate_observation(req: &ObservationRequest) -> Result<NewObservation, AppError> {
    let object_name = req.object_name.trim().to_string();
    if object_name.is_empty() {
        return Err(AppError::Validation("object_name wajib diisi.".into()));
    }
    if object_name.chars().count() > 200 {
        return Err(AppError::Validation(
            "object_name maksimal 200 karakter.".into(),
        ));
    }
    let observed_at = parse_observed_at(&req.observed_at)?;

    let coords = match (req.latitude, req.longitude) {
        (None, None) => (None, None),
        (Some(lat), Some(lon)) => {
            if !(-90.0..=90.0).contains(&lat) {
                return Err(AppError::Validation("latitude harus -90 sampai 90.".into()));
            }
            if !(-180.0..=180.0).contains(&lon) {
                return Err(AppError::Validation(
                    "longitude harus -180 sampai 180.".into(),
                ));
            }
            (Some(lat), Some(lon))
        }
        _ => {
            return Err(AppError::Validation(
                "Latitude dan longitude harus diisi berpasangan.".into(),
            ))
        }
    };
    if req.share_exact_location && coords.0.is_none() {
        return Err(AppError::Validation(
            "share_exact_location butuh latitude & longitude.".into(),
        ));
    }
    if let Some(b) = req.bortle_scale {
        if !(1..=9).contains(&b) {
            return Err(AppError::Validation("bortle_scale harus 1-9.".into()));
        }
    }

    Ok(NewObservation {
        object_name,
        object_catalog_id: opt_text("object_catalog_id", req.object_catalog_id.clone(), 100)?,
        object_type: opt_text("object_type", req.object_type.clone(), 100)?,
        observed_at: Some(observed_at),
        location_name: opt_text("location_name", req.location_name.clone(), 200)?,
        latitude: coords.0,
        longitude: coords.1,
        share_exact_location: req.share_exact_location,
        bortle_scale: req.bortle_scale,
        seeing: opt_text("seeing", req.seeing.clone(), 100)?,
        transparency: opt_text("transparency", req.transparency.clone(), 100)?,
        private_notes: opt_text("private_notes", req.private_notes.clone(), 5000)?,
        shared_notes: opt_text("shared_notes", req.shared_notes.clone(), 5000)?,
        equipment: opt_text("equipment", req.equipment.clone(), 500)?,
        image_url: opt_text("image_url", req.image_url.clone(), 2000)?,
    })
}

pub async fn create_observation(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<ObservationRequest>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let input = validate_observation(&req)?;
    let log = repo::create_observation(pool(&state)?, &user.0.sub, &input).await?;
    Ok((StatusCode::CREATED, Json(json!(log))))
}

pub async fn list_own_observations(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Value>, AppError> {
    let logs = repo::list_own_observations(pool(&state)?, &user.0.sub).await?;
    Ok(Json(json!(logs)))
}

pub async fn get_own_observation(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let log = repo::get_own_observation(pool(&state)?, &id, &user.0.sub)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(json!(log)))
}

/// Detail publik untuk observasi yang sudah dibagikan (view tersanitasi).
pub async fn get_shared_observation(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let log = repo::get_shared_observation(pool(&state)?, &id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(json!(log)))
}

pub async fn update_observation(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(req): Json<ObservationRequest>,
) -> Result<Json<Value>, AppError> {
    let input = validate_observation(&req)?;
    let pool = pool(&state)?;
    let current = repo::get_own_observation(pool, &id, &user.0.sub)
        .await?
        .ok_or(AppError::NotFound)?;
    // Guard trigger DB hanya mengizinkan mutasi log ter-share lewat RPC share
    // (post_id terisi). Daripada 500 dari trigger, tolak dengan pesan jelas.
    if current.post_id.is_some() {
        return Err(AppError::Validation(
            "Batalkan share (unshare) dulu sebelum mengedit observasi ini.".into(),
        ));
    }
    let log = repo::update_observation(pool, &id, &user.0.sub, &input)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(json!(log)))
}

pub async fn delete_observation(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    if repo::delete_observation(pool(&state)?, &id, &user.0.sub).await? {
        Ok(Json(json!({ "deleted": true })))
    } else {
        Err(AppError::NotFound)
    }
}

pub async fn share_observation(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let pool = pool(&state)?;
    // Kepemilikan dicek dulu agar error RPC tidak membocorkan keberadaan log orang.
    repo::get_own_observation(pool, &id, &user.0.sub)
        .await?
        .ok_or(AppError::NotFound)?;
    let post_id = repo::share_observation(pool, &user.0.sub, &id).await?;
    Ok(Json(json!({ "shared": true, "post_id": post_id })))
}

pub async fn unshare_observation(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let pool = pool(&state)?;
    repo::get_own_observation(pool, &id, &user.0.sub)
        .await?
        .ok_or(AppError::NotFound)?;
    repo::unshare_observation(pool, &user.0.sub, &id).await?;
    Ok(Json(json!({ "shared": false })))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req() -> ObservationRequest {
        ObservationRequest {
            object_name: " Saturnus ".into(),
            observed_at: "2026-08-12T19:30:00Z".into(),
            object_catalog_id: None,
            object_type: None,
            location_name: None,
            latitude: None,
            longitude: None,
            share_exact_location: false,
            bortle_scale: None,
            seeing: None,
            transparency: None,
            private_notes: None,
            shared_notes: None,
            equipment: None,
            image_url: None,
        }
    }

    #[test]
    fn valid_minimal() {
        let v = validate_observation(&req()).unwrap();
        assert_eq!(v.object_name, "Saturnus");
        assert!(v.observed_at.is_some());
    }

    #[test]
    fn rejects_bad_inputs() {
        let mut r = req();
        r.object_name = "   ".into();
        assert!(validate_observation(&r).is_err());

        let mut r = req();
        r.observed_at = "12/08/2026".into();
        assert!(validate_observation(&r).is_err());

        let mut r = req();
        r.latitude = Some(-1.5); // tanpa longitude
        assert!(validate_observation(&r).is_err());

        let mut r = req();
        r.share_exact_location = true; // tanpa koordinat
        assert!(validate_observation(&r).is_err());

        let mut r = req();
        r.bortle_scale = Some(10);
        assert!(validate_observation(&r).is_err());

        let mut r = req();
        r.latitude = Some(91.0);
        r.longitude = Some(100.0);
        assert!(validate_observation(&r).is_err());
    }

    #[test]
    fn date_only_observed_at_is_midnight_utc() {
        let dt = parse_observed_at("2026-08-12").unwrap();
        assert_eq!(dt.format("%Y-%m-%d %H:%M").to_string(), "2026-08-12 00:00");
    }
}
