//! Settings API (Phase 6): preferensi, update profil, blocked users,
//! dan upload gambar ke Supabase Storage (validasi sniffing di server).

use axum::{
    extract::{Multipart, Path, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};

use stellarhub_models::UserPreferences;

use crate::auth::AuthUser;
use crate::error::AppError;
use crate::repositories::{self as repo, ProfileUpdate};
use crate::AppState;

const MAX_IMAGE_BYTES: usize = 5 * 1024 * 1024;

fn pool(state: &AppState) -> Result<&sqlx::PgPool, AppError> {
    repo::require_pool(&state.pool)
}

// ── Preferences ────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct PreferencesRequest {
    pub theme: String,
    #[serde(default = "default_true")]
    pub notif_nasa_updates: bool,
}

fn default_true() -> bool {
    true
}

pub async fn get_preferences(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Value>, AppError> {
    let pool = pool(&state)?;
    match repo::get_preferences(pool, &user.0.sub).await? {
        Some(prefs) => Ok(Json(json!(prefs))),
        None => {
            let prefs = UserPreferences {
                user_id: user.0.sub.clone(),
                ..UserPreferences::default()
            };
            Ok(Json(json!(prefs)))
        }
    }
}

pub async fn put_preferences(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<PreferencesRequest>,
) -> Result<Json<Value>, AppError> {
    if req.theme != "dark" && req.theme != "light" {
        return Err(AppError::Validation("theme harus dark atau light.".into()));
    }
    let prefs = repo::upsert_preferences(
        pool(&state)?,
        &user.0.sub,
        &req.theme,
        req.notif_nasa_updates,
    )
    .await?;
    Ok(Json(json!(prefs)))
}

// ── Profile update ─────────────────────────────────────────────────────────

#[derive(Debug, Deserialize, Default)]
pub struct ProfileUpdateRequest {
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub full_name: Option<String>,
    #[serde(default)]
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub bio: Option<String>,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default)]
    pub website: Option<String>,
}

fn valid_username(u: &str) -> bool {
    !u.is_empty()
        && u.len() <= 50
        && u.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-')
}

pub async fn update_profile(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<ProfileUpdateRequest>,
) -> Result<Json<Value>, AppError> {
    let pool = pool(&state)?;
    let current = repo::get_profile_by_id(pool, &user.0.sub)
        .await?
        .ok_or(AppError::NotFound)?;

    // Semantik PUT-merge: field absen/kosong mempertahankan nilai kini,
    // kecuali username kosong = pertahankan (tidak pernah dikosongkan).
    let non_empty = |v: &Option<String>| {
        v.as_ref()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    };
    let username = match non_empty(&req.username) {
        Some(u) => {
            if !valid_username(&u) {
                return Err(AppError::Validation(
                    "Username hanya boleh huruf/angka/._- (maks 50).".into(),
                ));
            }
            Some(u)
        }
        None => current.username.clone(),
    };
    let update = ProfileUpdate {
        username,
        full_name: non_empty(&req.full_name).or(current.full_name),
        avatar_url: non_empty(&req.avatar_url).or(current.avatar_url),
        bio: req
            .bio
            .clone()
            .map(|s| s.trim().to_string())
            .or(current.bio),
        location: req
            .location
            .clone()
            .map(|s| s.trim().to_string())
            .or(current.location),
        website: req
            .website
            .clone()
            .map(|s| s.trim().to_string())
            .or(current.website),
    };
    let profile = repo::update_profile(pool, &user.0.sub, &update).await?;
    Ok(Json(json!(profile)))
}

// ── Blocked users ──────────────────────────────────────────────────────────

pub async fn list_blocked(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Value>, AppError> {
    let entries = repo::list_blocked(pool(&state)?, &user.0.sub).await?;
    Ok(Json(json!(entries)))
}

pub async fn block_user(
    State(state): State<AppState>,
    user: AuthUser,
    Path(target_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    if target_id == user.0.sub {
        return Err(AppError::Validation(
            "Tidak bisa memblokir diri sendiri.".into(),
        ));
    }
    let pool = pool(&state)?;
    repo::get_profile_by_id(pool, &target_id)
        .await?
        .ok_or(AppError::NotFound)?;
    let blocked = repo::block_user(pool, &user.0.sub, &target_id).await?;
    Ok(Json(json!({ "blocked": blocked })))
}

pub async fn unblock_user(
    State(state): State<AppState>,
    user: AuthUser,
    Path(target_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    if repo::unblock_user(pool(&state)?, &user.0.sub, &target_id).await? {
        Ok(Json(json!({ "blocked": false })))
    } else {
        Err(AppError::NotFound)
    }
}

// ── Upload gambar ──────────────────────────────────────────────────────────

/// Deteksi tipe dari magic bytes (bukan ekstensi/klaim klien).
pub fn sniff_image_ext(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        Some("jpg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("gif")
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

fn image_content_type(ext: &str) -> &'static str {
    match ext {
        "jpg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        _ => "image/webp",
    }
}

pub async fn upload_image(
    State(state): State<AppState>,
    user: AuthUser,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let mut file_bytes: Option<Vec<u8>> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::Validation("Multipart tidak valid.".into()))?
    {
        if field.name() == Some("file") {
            let bytes = field
                .bytes()
                .await
                .map_err(|_| AppError::Validation("Gagal membaca file.".into()))?;
            file_bytes = Some(bytes.to_vec());
            break;
        }
    }
    let bytes = file_bytes.ok_or_else(|| AppError::Validation("Field file wajib diisi.".into()))?;
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(AppError::PayloadTooLarge(
            "Ukuran gambar maksimal 5 MB.".into(),
        ));
    }
    let ext = sniff_image_ext(&bytes).ok_or_else(|| {
        AppError::Validation("Tipe file harus gambar PNG, JPEG, GIF, atau WebP.".into())
    })?;

    let base = state
        .supabase_url
        .clone()
        .ok_or(AppError::ServiceUnavailable)?;
    let service_key = state
        .supabase_service_role_key
        .clone()
        .ok_or(AppError::ServiceUnavailable)?;

    let path = format!("{}/{}.{}", user.0.sub, uuid::Uuid::new_v4(), ext);
    let url = format!("{base}/storage/v1/object/images/{path}");
    let res = state
        .http
        .put(&url)
        .header("Authorization", format!("Bearer {service_key}"))
        .header("apikey", &service_key)
        .header("x-upsert", "false")
        .header("Content-Type", image_content_type(ext))
        .body(bytes)
        .send()
        .await
        .map_err(|_| AppError::UpstreamUnavailable("Penyimpanan gambar sedang gangguan.".into()))?;
    if !res.status().is_success() {
        tracing::warn!(status = %res.status(), "storage upload ditolak");
        return Err(AppError::UpstreamUnavailable(
            "Penyimpanan gambar sedang gangguan.".into(),
        ));
    }
    let public_url = format!("{base}/storage/v1/object/public/images/{path}");
    Ok((
        StatusCode::CREATED,
        Json(json!({ "url": public_url, "path": path })),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sniff_detects_supported_types() {
        assert_eq!(sniff_image_ext(b"\x89PNG\r\n\x1a\nrest"), Some("png"));
        assert_eq!(sniff_image_ext(b"\xff\xd8\xff\xe0rest"), Some("jpg"));
        assert_eq!(sniff_image_ext(b"GIF89arest"), Some("gif"));
        let webp = b"RIFF\x24\x00\x00\x00WEBPrest";
        assert_eq!(sniff_image_ext(webp), Some("webp"));
    }

    #[test]
    fn sniff_rejects_non_images() {
        assert_eq!(sniff_image_ext(b"<html>not image</html>"), None);
        assert_eq!(sniff_image_ext(b""), None);
        assert_eq!(sniff_image_ext(b"\x89PNG"), None);
    }

    #[test]
    fn username_rules() {
        assert!(valid_username("azi.nuryas_1"));
        assert!(!valid_username(""));
        assert!(!valid_username("ada spasi"));
        assert!(!valid_username(&"a".repeat(51)));
    }
}
