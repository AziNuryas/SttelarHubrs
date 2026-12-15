//! StellarHub 2.0 API server — fondasi Phase 2.
//! Route tersedia: `GET /health`, `GET /api/auth/me` (JWT terverifikasi
//! RS256/JWKS atau HS256 — lihat auth.rs). Fitur domain Phase 4+.

mod auth;
mod config;
mod db;
mod error;
mod handlers;
mod integrations;
mod repositories;

use axum::{
    routing::{delete, get, post, put},
    Json, Router,
};
use serde::Serialize;

use std::sync::Arc;
use std::time::Duration;

use config::Config;
use integrations::rate_limit::FixedWindowLimiter;

#[derive(Clone)]
pub struct AppState {
    pub verifier: auth::JwtVerifier,
    pub pool: Option<sqlx::PgPool>,
    pub http: reqwest::Client,
    pub nasa_api_key: Option<String>,
    pub supabase_url: Option<String>,
    pub supabase_service_role_key: Option<String>,
    pub cors_origins: Vec<String>,
    pub limiter: Arc<FixedWindowLimiter>,
}

impl AppState {
    pub fn new(config: &Config, pool: Option<sqlx::PgPool>) -> Self {
        Self {
            verifier: auth::JwtVerifier::from_config(config),
            pool,
            http: reqwest::Client::new(),
            nasa_api_key: config.nasa_api_key.clone(),
            supabase_url: config
                .supabase_url
                .clone()
                .map(|u| u.trim_end_matches('/').to_string()),
            supabase_service_role_key: config.supabase_service_role_key.clone(),
            cors_origins: config.cors_origins.clone(),
            limiter: Arc::new(FixedWindowLimiter::new(60, Duration::from_secs(60))),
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
    use tower_http::cors::{AllowOrigin, CorsLayer};
    let origins: Vec<axum::http::HeaderValue> = state
        .cors_origins
        .iter()
        .filter_map(|o| o.parse().ok())
        .collect();
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods(tower_http::cors::Any)
        .allow_headers(tower_http::cors::Any)
        .max_age(std::time::Duration::from_secs(3600));

    Router::new()
        .route("/health", get(health_handler))
        .route("/api/auth/me", get(auth::me))
        .route("/api/nasa/apod", get(integrations::nasa::apod))
        .route("/api/nasa/epic", get(integrations::nasa::epic))
        .route("/api/nasa/eonet", get(integrations::nasa::eonet))
        .route("/api/sky/events", get(integrations::nasa::sky_events))
        .route(
            "/api/nasa/favorites",
            get(integrations::nasa::list_favorites).post(integrations::nasa::toggle_favorite),
        )
        .route("/api/search", get(handlers::search::search))
        .route(
            "/api/feed",
            get(handlers::social::feed).post(handlers::social::create_post),
        )
        .route(
            "/api/posts/{id}",
            get(handlers::social::get_post).delete(handlers::social::delete_post),
        )
        .route("/api/posts/{id}/like", post(handlers::social::toggle_like))
        .route(
            "/api/posts/{id}/comments",
            get(handlers::social::list_comments).post(handlers::social::create_comment),
        )
        .route(
            "/api/comments/{id}",
            delete(handlers::social::delete_comment),
        )
        .route(
            "/api/users/{id}/follow",
            post(handlers::social::toggle_follow),
        )
        .route(
            "/api/profile/{username}",
            get(handlers::social::profile_by_username),
        )
        .route("/api/bookmarks", get(handlers::social::list_bookmarks))
        .route(
            "/api/bookmarks/{post_id}",
            post(handlers::social::toggle_bookmark),
        )
        .route(
            "/api/notifications",
            get(handlers::social::list_notifications),
        )
        .route(
            "/api/notifications/read-all",
            post(handlers::social::mark_all_notifications_read),
        )
        .route(
            "/api/notifications/{id}/read",
            post(handlers::social::mark_notification_read),
        )
        .route(
            "/api/notifications/{id}",
            delete(handlers::social::delete_notification),
        )
        .route(
            "/api/observations",
            get(handlers::observations::list_own_observations)
                .post(handlers::observations::create_observation),
        )
        .route(
            "/api/observations/shared/{id}",
            get(handlers::observations::get_shared_observation),
        )
        .route(
            "/api/observations/{id}",
            get(handlers::observations::get_own_observation)
                .put(handlers::observations::update_observation)
                .delete(handlers::observations::delete_observation),
        )
        .route(
            "/api/observations/{id}/share",
            post(handlers::observations::share_observation),
        )
        .route(
            "/api/observations/{id}/unshare",
            post(handlers::observations::unshare_observation),
        )
        .route(
            "/api/settings/preferences",
            get(handlers::account::get_preferences).put(handlers::account::put_preferences),
        )
        .route("/api/profile", put(handlers::account::update_profile))
        .route("/api/blocked", get(handlers::account::list_blocked))
        .route(
            "/api/blocked/{user_id}",
            post(handlers::account::block_user).delete(handlers::account::unblock_user),
        )
        .route(
            "/api/uploads/images",
            post(handlers::account::upload_image).layer(
                tower_http::limit::RequestBodyLimitLayer::new(6 * 1024 * 1024),
            ),
        )
        .layer(cors)
        .with_state(state)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    let config = Config::from_env();
    tracing::info!(config = ?config, "konfigurasi server");

    // Pool opsional: tanpa DATABASE_URL server tetap hidup (tanpa cache DB).
    let pool = db::connect_optional(&config).await;
    let state = AppState::new(&config, pool);

    // Dual-stack: browser umumnya mencoba ::1 lebih dulu untuk "localhost";
    // bind IPv4 saja membuat fetch dari WASM gagal total di mesin dual-stack.
    let addr = format!("[::]:{}", config.port);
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
        let config = Config {
            supabase_jwt_secret: Some("test-secret".into()),
            ..Config::default()
        };
        router(AppState::new(&config, None))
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

    #[tokio::test]
    async fn sky_events_returns_upcoming_without_network() {
        let res = get(test_router(), "/api/sky/events?days=120").await;
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let arr = body.as_array().expect("array event");
        assert!(!arr.is_empty());
        assert!(arr.iter().any(|e| e["kind"] == "meteor-shower"));
    }

    #[tokio::test]
    async fn apod_invalid_date_rejected_before_upstream() {
        let res = get(test_router(), "/api/nasa/apod?date=12-08-2026").await;
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    fn valid_token() -> String {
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
        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(b"test-secret"),
        )
        .unwrap()
    }

    async fn get_with_token(uri: &str, token: &str) -> axum::http::Response<Body> {
        test_router()
            .oneshot(
                Request::builder()
                    .uri(uri)
                    .header(axum::http::header::AUTHORIZATION, format!("Bearer {token}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn search_requires_auth_and_min_length() {
        let res = get(test_router(), "/api/search?q=saturnus").await;
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        let token = valid_token();
        let res = get_with_token("/api/search?q=a", &token).await;
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn favorites_require_auth() {
        let res = get(test_router(), "/api/nasa/favorites").await;
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn cors_preflight_allowed_for_configured_origin() {
        let res = test_router()
            .oneshot(
                Request::builder()
                    .method("OPTIONS")
                    .uri("/api/feed")
                    .header("Origin", "http://localhost:8081")
                    .header(axum::http::header::ACCESS_CONTROL_REQUEST_METHOD, "GET")
                    .header(
                        axum::http::header::ACCESS_CONTROL_REQUEST_HEADERS,
                        "authorization",
                    )
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let origin = res
            .headers()
            .get(axum::http::header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .and_then(|v| v.to_str().ok());
        assert_eq!(origin, Some("http://localhost:8081"));
    }

    #[test]
    fn health_payload_shape() {
        let h = health();
        assert_eq!(h.status, "ok");
        assert!(!h.version.is_empty());
    }
}
