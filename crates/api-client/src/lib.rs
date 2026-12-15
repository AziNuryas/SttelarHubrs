//! Klien HTTP API StellarHub 2.0 untuk aplikasi Dioxus.
//! Phase 2: hanya `health()` sebagai bukti jalur klien->Axum.
//! Endpoint domain (feed, APOD, auth) ditambah per fase di belakang
//! trait client ini, bukan dipanggil langsung dari komponen UI.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub version: String,
}

pub type ApiResult<T> = Result<T, ApiError>;

#[derive(Debug)]
pub enum ApiError {
    /// Transport/network (pesan aman, tanpa URL ber-secret).
    Transport(String),
    /// Server menjawab non-2xx; body error dibatasi Renderer pesan pendek.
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
}

impl Default for ApiClient {
    fn default() -> Self {
        Self::new("http://localhost:8080")
    }
}

impl ApiClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        let base_url = base_url.into().trim_end_matches('/').to_string();
        Self {
            base_url,
            http: reqwest::Client::new(),
        }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    fn url(&self, path: &str) -> String {
        format!("{}/{}", self.base_url, path.trim_start_matches('/'))
    }

    /// `GET /health` — dipakai PoC dan badge status di UI.
    pub async fn health(&self) -> ApiResult<HealthResponse> {
        let res = self
            .http
            .get(self.url("/health"))
            .send()
            .await
            .map_err(|e| ApiError::Transport(e.to_string()))?;
        let status = res.status().as_u16();
        if !(200..300).contains(&status) {
            let text = res.text().await.unwrap_or_default();
            let message = text.chars().take(200).collect();
            return Err(ApiError::Http { status, message });
        }
        res.json::<HealthResponse>()
            .await
            .map_err(|e| ApiError::Decode(e.to_string()))
    }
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
}
