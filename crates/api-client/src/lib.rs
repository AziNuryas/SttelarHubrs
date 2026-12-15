//! Klien HTTP API StellarHub 2.0 untuk aplikasi Dioxus.
//! Phase 4: health, APOD, EPIC, EONET, sky events. Endpoint domain lain
//! (feed/auth/observations) ditambah per fase di belakang client ini,
//! bukan dipanggil langsung dari komponen UI.

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};

use stellarhub_astronomy::SkyEvent;
use stellarhub_models::{
    Comment, Notification, ObservationLog, Post, Profile, SharedObservationLog, UserPreferences,
};

/// Bentuk feed dari server (post + penulis + hitungan).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FeedPost {
    #[serde(flatten)]
    pub post: Post,
    #[serde(default)]
    pub author_username: Option<String>,
    #[serde(default)]
    pub author_avatar_url: Option<String>,
    #[serde(default)]
    pub like_count: i64,
    #[serde(default)]
    pub comment_count: i64,
    #[serde(default)]
    pub liked_by_me: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProfileStats {
    pub followers: i64,
    pub following: i64,
    pub posts: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProfileResponse {
    pub profile: Profile,
    pub stats: ProfileStats,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToggleResult {
    #[serde(default)]
    pub liked: Option<bool>,
    #[serde(default)]
    pub following: Option<bool>,
    #[serde(default)]
    pub bookmarked: Option<bool>,
    #[serde(default)]
    pub like_count: Option<i64>,
}

/// Payload buat/edit observasi (kontrak `handlers::observations` server).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ObservationInput {
    pub object_name: String,
    pub observed_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object_catalog_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub share_exact_location: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bortle_scale: Option<i16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seeing: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transparency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private_notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shared_notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub equipment: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ShareResult {
    pub shared: bool,
    #[serde(default)]
    pub post_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UploadedImage {
    pub url: String,
    pub path: String,
}

/// Favorit NASA (server `nasa_likes`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NasaLike {
    pub id: String,
    pub nasa_id: String,
    #[serde(default)]
    pub nasa_title: Option<String>,
    #[serde(default)]
    pub nasa_image: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
}

/// Hasil `GET /api/search`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SearchResponse {
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub posts: Vec<Post>,
    #[serde(default)]
    pub profiles: Vec<Profile>,
    #[serde(default)]
    pub observations: Vec<SharedObservationLog>,
    #[serde(default)]
    pub sky_events: Vec<SkyEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub version: String,
}

/// Satu item APOD (bentuk `lib/nasa/client.ts` lama).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ApodItem {
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub explanation: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub hdurl: Option<String>,
    #[serde(default)]
    pub media_type: Option<String>,
    #[serde(default)]
    pub copyright: Option<String>,
}

/// APOD menjawab objek tunggal, atau array bila count/range diberikan.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum ApodResponse {
    Single(ApodItem),
    Multiple(Vec<ApodItem>),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EpicImage {
    pub image: String,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub caption: String,
    /// URL arsip siap pakai dari server (null bila tanggal tak valid).
    #[serde(default)]
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EpicResponse {
    #[serde(default)]
    pub date: Option<String>,
    #[serde(default)]
    pub images: Vec<EpicImage>,
}

pub type ApiResult<T> = Result<T, ApiError>;

#[derive(Debug)]
pub enum ApiError {
    /// Transport/network (pesan aman, tanpa URL ber-secret).
    Transport(String),
    /// Server menjawab non-2xx; pesan dipotong 200 karakter.
    Http { status: u16, message: String },
    /// Body 2xx gagal di-parse.
    Decode(String),
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApiError::Transport(m) => write!(f, "transport: {m}"),
            ApiError::Http { status, message } => write!(f, "http {status}: {message}"),
            ApiError::Decode(m) => write!(f, "decode: {m}"),
        }
    }
}

impl std::error::Error for ApiError {}

#[derive(Debug, Clone)]
pub struct ApiClient {
    base_url: String,
    http: reqwest::Client,
    token: Option<String>,
}

impl Default for ApiClient {
    fn default() -> Self {
        Self::new("http://localhost:8080")
    }
}

impl ApiClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self::with_token(base_url, None)
    }

    pub fn with_token(base_url: impl Into<String>, token: Option<String>) -> Self {
        let base_url = base_url.into().trim_end_matches('/').to_string();
        Self {
            base_url,
            http: reqwest::Client::new(),
            token: token.filter(|t| !t.trim().is_empty()),
        }
    }

    pub fn with_bearer(self, token: impl Into<String>) -> Self {
        Self {
            token: Some(token.into()),
            ..self
        }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    fn url(&self, path: &str) -> String {
        format!("{}/{}", self.base_url, path.trim_start_matches('/'))
    }

    async fn get_json<T: DeserializeOwned>(
        &self,
        path: &str,
        query: Vec<(&str, String)>,
    ) -> ApiResult<T> {
        self.send_json("GET", path, query, None).await
    }

    async fn send_json<T: DeserializeOwned>(
        &self,
        method: &str,
        path: &str,
        query: Vec<(&str, String)>,
        body: Option<Value>,
    ) -> ApiResult<T> {
        let method = reqwest::Method::from_bytes(method.as_bytes())
            .map_err(|e| ApiError::Decode(e.to_string()))?;
        let mut req = self.http.request(method, self.url(path)).query(&query);
        if let Some(token) = &self.token {
            req = req.header("Authorization", format!("Bearer {token}"));
        }
        if let Some(body) = body {
            req = req.json(&body);
        }
        let res = req
            .send()
            .await
            .map_err(|e| ApiError::Transport(e.to_string()))?;
        let status = res.status().as_u16();
        if !(200..300).contains(&status) {
            let text = res.text().await.unwrap_or_default();
            let message = parse_error_message(&text)
                .unwrap_or_else(|| text.chars().take(200).collect::<String>());
            return Err(ApiError::Http { status, message });
        }
        res.json::<T>()
            .await
            .map_err(|e| ApiError::Decode(e.to_string()))
    }

    pub async fn health(&self) -> ApiResult<HealthResponse> {
        self.get_json("/health", vec![]).await
    }

    pub async fn apod(&self, date: Option<&str>) -> ApiResult<ApodResponse> {
        let query = match date {
            Some(d) => vec![("date", d.to_string())],
            None => vec![],
        };
        self.get_json("/api/nasa/apod", query).await
    }

    pub async fn epic(&self, date: Option<&str>) -> ApiResult<EpicResponse> {
        let query = match date {
            Some(d) => vec![("date", d.to_string())],
            None => vec![],
        };
        self.get_json("/api/nasa/epic", query).await
    }

    /// EONET bentuknya besar & berubah — diteruskan apa adanya sebagai JSON.
    pub async fn eonet(&self, status: &str, limit: u32) -> ApiResult<Value> {
        self.get_json(
            "/api/nasa/eonet",
            vec![("status", status.to_string()), ("limit", limit.to_string())],
        )
        .await
    }

    pub async fn sky_events(&self, days: u32) -> ApiResult<Vec<SkyEvent>> {
        self.get_json("/api/sky/events", vec![("days", days.to_string())])
            .await
    }

    // ── Sosial (Phase 5) ───────────────────────────────────────────────────

    pub async fn feed(&self, limit: u32, offset: u32) -> ApiResult<Vec<FeedPost>> {
        self.get_json(
            "/api/feed",
            vec![("limit", limit.to_string()), ("offset", offset.to_string())],
        )
        .await
    }

    pub async fn create_post(&self, content: &str) -> ApiResult<Post> {
        self.send_json(
            "POST",
            "/api/feed",
            vec![],
            Some(json!({ "content": content })),
        )
        .await
    }

    pub async fn toggle_like(&self, post_id: &str) -> ApiResult<ToggleResult> {
        self.send_json("POST", &format!("/api/posts/{post_id}/like"), vec![], None)
            .await
    }

    pub async fn list_comments(&self, post_id: &str) -> ApiResult<Vec<Comment>> {
        self.get_json(&format!("/api/posts/{post_id}/comments"), vec![])
            .await
    }

    pub async fn create_comment(&self, post_id: &str, content: &str) -> ApiResult<Comment> {
        self.send_json(
            "POST",
            &format!("/api/posts/{post_id}/comments"),
            vec![],
            Some(json!({ "content": content })),
        )
        .await
    }

    pub async fn toggle_follow(&self, user_id: &str) -> ApiResult<ToggleResult> {
        self.send_json(
            "POST",
            &format!("/api/users/{user_id}/follow"),
            vec![],
            None,
        )
        .await
    }

    pub async fn profile(&self, username: &str) -> ApiResult<ProfileResponse> {
        self.get_json(&format!("/api/profile/{username}"), vec![])
            .await
    }

    pub async fn update_profile(&self, body: Value) -> ApiResult<Profile> {
        self.send_json("PUT", "/api/profile", vec![], Some(body))
            .await
    }

    pub async fn bookmarks(&self) -> ApiResult<Value> {
        self.get_json("/api/bookmarks", vec![]).await
    }

    pub async fn toggle_bookmark(&self, post_id: &str) -> ApiResult<ToggleResult> {
        self.send_json("POST", &format!("/api/bookmarks/{post_id}"), vec![], None)
            .await
    }

    pub async fn notifications(&self, limit: u32) -> ApiResult<Vec<Notification>> {
        self.get_json("/api/notifications", vec![("limit", limit.to_string())])
            .await
    }

    pub async fn mark_all_notifications_read(&self) -> ApiResult<Value> {
        self.send_json("POST", "/api/notifications/read-all", vec![], None)
            .await
    }

    pub async fn mark_notification_read(&self, id: &str) -> ApiResult<Value> {
        self.send_json(
            "POST",
            &format!("/api/notifications/{id}/read"),
            vec![],
            None,
        )
        .await
    }

    // ── Observasi & settings (Phase 6) ─────────────────────────────────────

    pub async fn create_observation(&self, input: &ObservationInput) -> ApiResult<ObservationLog> {
        let body = serde_json::to_value(input).map_err(|e| ApiError::Decode(e.to_string()))?;
        self.send_json("POST", "/api/observations", vec![], Some(body))
            .await
    }

    pub async fn update_observation(
        &self,
        id: &str,
        input: &ObservationInput,
    ) -> ApiResult<ObservationLog> {
        let body = serde_json::to_value(input).map_err(|e| ApiError::Decode(e.to_string()))?;
        self.send_json(
            "PUT",
            &format!("/api/observations/{id}"),
            vec![],
            Some(body),
        )
        .await
    }

    pub async fn my_observations(&self) -> ApiResult<Vec<ObservationLog>> {
        self.get_json("/api/observations", vec![]).await
    }

    pub async fn shared_observation(&self, id: &str) -> ApiResult<SharedObservationLog> {
        self.get_json(&format!("/api/observations/shared/{id}"), vec![])
            .await
    }

    pub async fn delete_observation(&self, id: &str) -> ApiResult<Value> {
        self.send_json("DELETE", &format!("/api/observations/{id}"), vec![], None)
            .await
    }

    pub async fn share_observation(&self, id: &str) -> ApiResult<ShareResult> {
        self.send_json(
            "POST",
            &format!("/api/observations/{id}/share"),
            vec![],
            None,
        )
        .await
    }

    pub async fn unshare_observation(&self, id: &str) -> ApiResult<ShareResult> {
        self.send_json(
            "POST",
            &format!("/api/observations/{id}/unshare"),
            vec![],
            None,
        )
        .await
    }

    pub async fn preferences(&self) -> ApiResult<UserPreferences> {
        self.get_json("/api/settings/preferences", vec![]).await
    }

    pub async fn put_preferences(
        &self,
        theme: &str,
        notif_nasa_updates: bool,
    ) -> ApiResult<UserPreferences> {
        self.send_json(
            "PUT",
            "/api/settings/preferences",
            vec![],
            Some(json!({ "theme": theme, "notif_nasa_updates": notif_nasa_updates })),
        )
        .await
    }

    pub async fn blocked(&self) -> ApiResult<Value> {
        self.get_json("/api/blocked", vec![]).await
    }

    pub async fn block_user(&self, user_id: &str) -> ApiResult<Value> {
        self.send_json("POST", &format!("/api/blocked/{user_id}"), vec![], None)
            .await
    }

    pub async fn unblock_user(&self, user_id: &str) -> ApiResult<Value> {
        self.send_json("DELETE", &format!("/api/blocked/{user_id}"), vec![], None)
            .await
    }

    pub async fn upload_image(&self, bytes: Vec<u8>, filename: &str) -> ApiResult<UploadedImage> {
        let part = reqwest::multipart::Part::bytes(bytes).file_name(filename.to_string());
        let form = reqwest::multipart::Form::new().part("file", part);
        let mut req = self
            .http
            .post(self.url("/api/uploads/images"))
            .multipart(form);
        if let Some(token) = &self.token {
            req = req.header("Authorization", format!("Bearer {token}"));
        }
        let res = req
            .send()
            .await
            .map_err(|e| ApiError::Transport(e.to_string()))?;
        let status = res.status().as_u16();
        if !(200..300).contains(&status) {
            let text = res.text().await.unwrap_or_default();
            let message =
                parse_error_message(&text).unwrap_or_else(|| text.chars().take(200).collect());
            return Err(ApiError::Http { status, message });
        }
        res.json::<UploadedImage>()
            .await
            .map_err(|e| ApiError::Decode(e.to_string()))
    }

    // ── Explorer & search (Phase 7) ────────────────────────────────────────

    pub async fn favorites(&self) -> ApiResult<Vec<NasaLike>> {
        self.get_json("/api/nasa/favorites", vec![]).await
    }

    /// Toggle favorit; `nasa_id` bernamespace: `apod:..`, `epic:..`, `eonet:..`.
    pub async fn toggle_favorite(
        &self,
        nasa_id: &str,
        title: Option<&str>,
        image: Option<&str>,
    ) -> ApiResult<Value> {
        self.send_json(
            "POST",
            "/api/nasa/favorites",
            vec![],
            Some(json!({
                "nasa_id": nasa_id,
                "title": title,
                "image": image,
            })),
        )
        .await
    }

    pub async fn search(&self, q: &str) -> ApiResult<SearchResponse> {
        self.get_json("/api/search", vec![("q", q.to_string())])
            .await
    }

    pub async fn get_post(&self, id: &str) -> ApiResult<FeedPost> {
        self.get_json(&format!("/api/posts/{id}"), vec![]).await
    }
}

/// Pesan error server berbentuk `{"error": "..."}` -> teks ramah pengguna.
fn parse_error_message(body: &str) -> Option<String> {
    let v: Value = serde_json::from_str(body).ok()?;
    v.get("error")
        .and_then(|e| e.as_str())
        .map(|s| s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_url_trimmed() {
        let c = ApiClient::new("http://localhost:8080/");
        assert_eq!(c.base_url(), "http://localhost:8080");
        assert_eq!(c.url("/health"), "http://localhost:8080/health");
    }

    #[test]
    fn health_response_shape() {
        let v = serde_json::json!({
            "status": "ok", "service": "stellarhub-server", "version": "0.1.0"
        });
        let h: HealthResponse = serde_json::from_value(v).unwrap();
        assert_eq!(h.status, "ok");
    }

    #[test]
    fn apod_untagged_single_and_multiple() {
        let single: ApodResponse = serde_json::from_value(serde_json::json!({
            "date": "2026-08-12", "title": "Perseid", "explanation": "...",
            "url": "https://example.com/a.jpg", "media_type": "image"
        }))
        .unwrap();
        match single {
            ApodResponse::Single(item) => assert_eq!(item.title, "Perseid"),
            other => panic!("harap Single, dapat {other:?}"),
        }

        let multi: ApodResponse =
            serde_json::from_value(serde_json::json!([{ "title": "A" }, { "title": "B" }]))
                .unwrap();
        match multi {
            ApodResponse::Multiple(items) => assert_eq!(items.len(), 2),
            other => panic!("harap Multiple, dapat {other:?}"),
        }
    }

    #[test]
    fn epic_response_shape() {
        let v = serde_json::json!({
            "date": "2026-08-12",
            "images": [{ "image": "epic_x", "date": "2026-08-12 00:13:00",
                         "caption": "Bumi", "image_url": "https://example.com/x.png" }]
        });
        let epic: EpicResponse = serde_json::from_value(v).unwrap();
        assert_eq!(epic.images.len(), 1);
        assert_eq!(epic.images[0].caption, "Bumi");
    }

    #[test]
    fn search_response_shape() {
        let v = serde_json::json!({
            "query": "saturnus", "posts": [], "profiles": [],
            "observations": [], "sky_events": []
        });
        let r: SearchResponse = serde_json::from_value(v).unwrap();
        assert_eq!(r.query, "saturnus");
        assert!(r.posts.is_empty());
    }

    #[test]
    fn feed_post_flatten_shape() {
        let v = serde_json::json!({
            "id": "p1", "user_id": "u1", "title": "Halo", "content": "isi",
            "image_url": null, "category": null, "observation_log_id": null,
            "created_at": "2026-08-12T00:00:00Z", "updated_at": "2026-08-12T00:00:00Z",
            "author_username": "azi", "author_avatar_url": null,
            "like_count": 3, "comment_count": 1, "liked_by_me": true
        });
        let post: FeedPost = serde_json::from_value(v).unwrap();
        assert_eq!(post.post.title.as_deref(), Some("Halo"));
        assert_eq!(post.author_username.as_deref(), Some("azi"));
        assert!(post.liked_by_me);
    }

    #[test]
    fn error_message_extracted() {
        assert_eq!(
            parse_error_message(r#"{"error":"Sesi tidak valid."}"#).as_deref(),
            Some("Sesi tidak valid.")
        );
        assert_eq!(parse_error_message("bukan json"), None);
    }

    #[test]
    fn observation_input_skips_none_fields() {
        let input = ObservationInput {
            object_name: "Saturnus".into(),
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
        };
        let v = serde_json::to_value(&input).unwrap();
        assert_eq!(v["object_name"], "Saturnus");
        assert!(v.get("latitude").is_none());
        assert_eq!(v["share_exact_location"], false);
    }
}
