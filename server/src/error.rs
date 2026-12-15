//! Error aplikasi -> JSON `{"error": "..."}`. Detail internal hanya ke log.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

#[derive(Debug, Error)]
#[allow(dead_code)] // Varian dipakai handler domain mulai Phase 4+.
pub enum AppError {
    #[error("Sesi tidak valid. Silakan masuk kembali.")]
    Unauthorized,
    #[error("{0}")]
    Validation(String),
    #[error("Tidak ditemukan.")]
    NotFound,
    #[error("Layanan belum dikonfigurasi di server.")]
    ServiceUnavailable,
    #[error("Terlalu banyak permintaan. Coba lagi sebentar.")]
    TooManyRequests,
    #[error("{0}")]
    PayloadTooLarge(String),
    /// Upstream tidak tersedia; pesan di dalam aman untuk klien (generik).
    #[error("{0}")]
    UpstreamUnavailable(String),
    /// Upstream menjawab error HTTP non-sementara (mis. 400 dari NASA).
    #[error("Terjadi kesalahan pada API (HTTP {status})")]
    UpstreamHttp { status: u16, message: String },
    #[error("Terjadi kesalahan pada server.")]
    Internal(String),
}

impl AppError {
    pub fn status(&self) -> StatusCode {
        match self {
            AppError::Unauthorized => StatusCode::UNAUTHORIZED,
            AppError::Validation(_) => StatusCode::BAD_REQUEST,
            AppError::NotFound => StatusCode::NOT_FOUND,
            AppError::ServiceUnavailable => StatusCode::SERVICE_UNAVAILABLE,
            AppError::TooManyRequests => StatusCode::TOO_MANY_REQUESTS,
            AppError::PayloadTooLarge(_) => StatusCode::PAYLOAD_TOO_LARGE,
            AppError::UpstreamUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            AppError::UpstreamHttp { status, .. } => {
                StatusCode::from_u16(*status).unwrap_or(StatusCode::BAD_GATEWAY)
            }
            AppError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// Pesan aman untuk klien (detail internal tidak ikut).
    pub fn client_message(&self) -> String {
        match self {
            AppError::Internal(_) => "Terjadi kesalahan pada server.".to_string(),
            AppError::UpstreamHttp { message, .. } if !message.is_empty() => message.clone(),
            other => other.to_string(),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = self.status();
        if matches!(self, AppError::Internal(_)) {
            tracing::error!(error = %self, "internal error");
        }
        (status, Json(json!({ "error": self.client_message() }))).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internal_error_hides_detail() {
        let err = AppError::Internal("db password=secret".into());
        assert_eq!(err.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert!(!err.client_message().contains("secret"));
    }

    #[test]
    fn validation_message_passes_through() {
        let err = AppError::Validation("judul wajib diisi".into());
        assert_eq!(err.status(), StatusCode::BAD_REQUEST);
        assert_eq!(err.client_message(), "judul wajib diisi");
    }
}
