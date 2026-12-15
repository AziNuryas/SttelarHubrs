//! StellarHub 2.0 API server — fondasi Phase 2.
//! Route tersedia: `GET /health`, `GET /api/auth/me` (JWT terverifikasi
//! RS256/JWKS atau HS256 — lihat auth.rs). Fitur domain Phase 4+.

mod auth;
mod config;
mod db;
mod error;

use axum::{routing::get, Json, Router};
use serde::Serialize;

use config::Config;

#[derive(Clone)]
pub struct AppState {
    pub verifier: auth::JwtVerifier,
}

impl AppState {
    pub fn from_config(config: &Config) -> Self {
        Self {
            verifier: auth::JwtVerifier::from_config(config),
        }
    }
}

#[derive(Serialize, Debug, PartialEq)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: &'static str,
    pub version: &'static str,
}

pub fn health() -> HealthResponse {
    HealthResponse {
        status: "ok",
        service: "stellarhub-server",
        version: env!("CARGO_PKG_VERSION"),
    }
}

async fn health_handler() -> Json<HealthResponse> {
    Json(health())
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health_handler))
        .route("/api/auth/me", get(auth::me))
        .with_state(state)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    let config = Config::from_env();
    tracing::info!(config = ?config, "konfigurasi server");
    let state = AppState::from_config(&config);

    // Pool opsional di Phase 2: dipakai handler fitur mulai Phase 4.
    let _pool = db::connect_optional(&config).await;

    let addr = format!("0.0.0.0:{}", config.port);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("bind gagal — cek PORT");
    tracing::info!("stellarhub-server listening on {addr}");
    axum::serve(listener, router(state))
        .await
        .expect("server berhenti dengan error");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    fn test_router() -> Router {
        router(AppState {
            verifier: auth::JwtVerifier::new(None, Some("test-secret".into())),
        })
    }

    async fn get(router: Router, uri: &str) -> axum::http::Response<Body> {
        router
            .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn health_endpoint_returns_ok() {
        let res = get(test_router(), "/health").await;
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["status"], "ok");
        assert_eq!(body["service"], "stellarhub-server");
    }

    #[tokio::test]
    async fn auth_me_without_token_is_unauthorized() {
        let res = get(test_router(), "/api/auth/me").await;
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn auth_me_with_valid_token_returns_claims() {
        use jsonwebtoken::{encode, EncodingKey, Header};
        let claims = auth::Claims {
            sub: "user-9".into(),
            email: Some("nine@test.id".into()),
            role: Some("authenticated".into()),
            aud: Some("authenticated".into()),
            exp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64
                + 3600,
        };
        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(b"test-secret"),
        )
        .unwrap();
        let res = test_router()
            .oneshot(
                Request::builder()
                    .uri("/api/auth/me")
                    .header(axum::http::header::AUTHORIZATION, format!("Bearer {token}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["sub"], "user-9");
        assert_eq!(body["authenticated"], true);
    }

    #[test]
    fn health_payload_shape() {
        let h = health();
        assert_eq!(h.status, "ok");
        assert!(!h.version.is_empty());
    }
}
