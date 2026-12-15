//! Verifikasi JWT Supabase (ADR-001) dan guard rute.
//!
//! Dua mode sesuai jenis proyek.
//! RS256 memakai JWKS di `{SUPABASE_URL}/auth/v1/.well-known/jwks.json`
//! dan dicocokkan lewat `kid` (proyek baru).
//! HS256 memakai `SUPABASE_JWT_SECRET` (proyek lama).
//!
//! Audience wajib `authenticated`.
//! Issuer, bila URL diset, wajib `{SUPABASE_URL}/auth/v1`.
//! Kedaluwarsa divalidasi oleh `jsonwebtoken`.
//! Token yang bentuknya saja benar tidak pernah diterima.

use axum::{extract::FromRef, http::HeaderMap, Json};
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::config::Config;
use crate::error::AppError;

/// Klaim JWT Supabase (subset). Perhatikan: `role` di JWT adalah role
/// Postgres (`authenticated`/`anon`/`service_role`), BUKAN role aplikasi —
/// role aplikasi (`profiles.role`) diambil dari DB, tidak dari token.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Claims {
    pub sub: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub aud: Option<String>,
    pub exp: i64,
}

impl Claims {
    pub fn is_authenticated_role(&self) -> bool {
        self.role.as_deref() == Some("authenticated")
            || self.aud.as_deref() == Some("authenticated")
    }
}

/// Ambil token dari `Authorization: Bearer ...` (ekstraksi bentuk saja).
pub fn bearer_token(headers: &HeaderMap) -> Result<String, AppError> {
    let value = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or(AppError::Unauthorized)?;
    let token = value
        .strip_prefix("Bearer ")
        .ok_or(AppError::Unauthorized)?
        .trim();
    if token.is_empty() {
        return Err(AppError::Unauthorized);
    }
    Ok(token.to_string())
}

#[derive(Debug, Clone)]
pub struct JwtVerifier {
    supabase_url: Option<String>,
    hs_secret: Option<String>,
    http: reqwest::Client,
}

impl JwtVerifier {
    pub fn new(supabase_url: Option<String>, hs_secret: Option<String>) -> Self {
        Self {
            supabase_url: supabase_url.map(|u| u.trim_end_matches('/').to_string()),
            hs_secret,
            http: reqwest::Client::new(),
        }
    }

    pub fn from_config(config: &Config) -> Self {
        Self::new(
            config.supabase_url.clone(),
            config.supabase_jwt_secret.clone(),
        )
    }

    fn issuer(&self) -> Option<String> {
        self.supabase_url.as_ref().map(|u| format!("{u}/auth/v1"))
    }

    fn validation(&self, alg: Algorithm) -> Validation {
        let mut v = Validation::new(alg);
        v.set_audience(&["authenticated"]);
        if let Some(iss) = self.issuer() {
            v.set_issuer(&[iss.as_str()]);
        }
        v
    }

    async fn rsa_key(&self, kid: &str) -> Result<DecodingKey, AppError> {
        let base = self
            .supabase_url
            .as_ref()
            .ok_or(AppError::ServiceUnavailable)?;
        let url = format!("{base}/auth/v1/.well-known/jwks.json");
        let jwks: Value = self
            .http
            .get(&url)
            .send()
            .await
            .map_err(|_| AppError::ServiceUnavailable)?
            .json()
            .await
            .map_err(|_| AppError::ServiceUnavailable)?;
        let keys = jwks
            .get("keys")
            .and_then(|k| k.as_array())
            .ok_or(AppError::ServiceUnavailable)?;
        let jwk = keys
            .iter()
            .find(|k| k.get("kid").and_then(|v| v.as_str()) == Some(kid))
            .ok_or(AppError::Unauthorized)?;
        let n = jwk
            .get("n")
            .and_then(|v| v.as_str())
            .ok_or(AppError::Unauthorized)?;
        let e = jwk
            .get("e")
            .and_then(|v| v.as_str())
            .ok_or(AppError::Unauthorized)?;
        DecodingKey::from_rsa_components(n, e).map_err(|_| AppError::Unauthorized)
    }

    /// Verifikasi penuh: signature + exp + aud + iss (bila dikonfigurasi).
    pub async fn verify(&self, token: &str) -> Result<Claims, AppError> {
        let header = jsonwebtoken::decode_header(token).map_err(|_| AppError::Unauthorized)?;
        let (key, validation) = match header.alg {
            Algorithm::HS256 => {
                let secret = self
                    .hs_secret
                    .as_ref()
                    .ok_or(AppError::ServiceUnavailable)?;
                (
                    DecodingKey::from_secret(secret.as_bytes()),
                    self.validation(Algorithm::HS256),
                )
            }
            Algorithm::RS256 => {
                let kid = header.kid.ok_or(AppError::Unauthorized)?;
                (self.rsa_key(&kid).await?, self.validation(Algorithm::RS256))
            }
            _ => return Err(AppError::Unauthorized),
        };
        let data = jsonwebtoken::decode::<Claims>(token, &key, &validation).map_err(|e| {
            tracing::debug!(kind = ?e.kind(), "JWT ditolak");
            AppError::Unauthorized
        })?;
        Ok(data.claims)
    }
}

/// Pengguna terautentikasi sebagai extractor Axum (401 bila token
/// tidak ada/invalid — penolakan berjalan sebelum handler dipanggil).
#[derive(Debug, Clone)]
pub struct AuthUser(pub Claims);

impl<S> axum::extract::FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
    crate::AppState: FromRef<S>,
{
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let app_state = crate::AppState::from_ref(state);
        let token = bearer_token(&parts.headers)?;
        Ok(AuthUser(app_state.verifier.verify(&token).await?))
    }
}

/// `GET /api/auth/me` — 401 tanpa/invalid token; 200 + klaim publik bila valid.
pub async fn me(user: AuthUser) -> Json<Value> {
    let claims = user.0;
    Json(serde_json::json!({
        "sub": claims.sub,
        "email": claims.email,
        "authenticated": claims.is_authenticated_role(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::{header::AUTHORIZATION, HeaderValue};
    use jsonwebtoken::{encode, EncodingKey, Header};

    fn headers_with(value: &str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert(AUTHORIZATION, HeaderValue::from_str(value).unwrap());
        h
    }

    fn now() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64
    }

    fn mint(secret: &str, exp: i64) -> String {
        let claims = Claims {
            sub: "user-1".into(),
            email: Some("a@test.id".into()),
            role: Some("authenticated".into()),
            aud: Some("authenticated".into()),
            exp,
        };
        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .unwrap()
    }

    #[test]
    fn bearer_extraction_requires_prefix() {
        assert!(bearer_token(&HeaderMap::new()).is_err());
        assert!(bearer_token(&headers_with("Token abc")).is_err());
        assert!(bearer_token(&headers_with("Bearer ")).is_err());
        assert_eq!(
            bearer_token(&headers_with("Bearer abc.def")).unwrap(),
            "abc.def"
        );
    }

    #[test]
    fn authenticated_role_detection() {
        let mut c = Claims {
            sub: "u".into(),
            email: None,
            role: Some("authenticated".into()),
            aud: None,
            exp: 0,
        };
        assert!(c.is_authenticated_role());
        c.role = Some("anon".into());
        c.aud = None;
        assert!(!c.is_authenticated_role());
    }

    #[tokio::test]
    async fn hs256_valid_token_accepted() {
        let verifier = JwtVerifier::new(None, Some("test-secret".into()));
        let token = mint("test-secret", now() + 3600);
        let claims = verifier.verify(&token).await.unwrap();
        assert_eq!(claims.sub, "user-1");
        assert!(claims.is_authenticated_role());
    }

    #[tokio::test]
    async fn hs256_wrong_secret_and_expired_rejected() {
        let verifier = JwtVerifier::new(None, Some("test-secret".into()));
        let wrong = mint("other-secret", now() + 3600);
        assert!(verifier.verify(&wrong).await.is_err());
        let expired = mint("test-secret", now() - 3600);
        assert!(verifier.verify(&expired).await.is_err());
        let garbage = JwtVerifier::new(None, None);
        let token = mint("test-secret", now() + 3600);
        assert!(matches!(
            garbage.verify(&token).await,
            Err(AppError::ServiceUnavailable)
        ));
    }
}
