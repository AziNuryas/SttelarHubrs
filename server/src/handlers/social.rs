//! Handler sosial Phase 5: feed, post, komentar, like, follow, bookmark,
//! profil publik, notifikasi. Handler tipis: validasi -> repository -> JSON.
//! Realtime SSE menyusul (lihat catatan phase5 di docs).

use std::collections::HashMap;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};

use stellarhub_models::notification_type;

use crate::auth::AuthUser;
use crate::error::AppError;
use crate::repositories as repo;
use crate::AppState;

const NIL_UUID: &str = "00000000-0000-0000-0000-000000000000";
const MAX_POST_CHARS: usize = 5000;
const MAX_COMMENT_CHARS: usize = 1000;

// ── Validasi murni (diuji unit) ────────────────────────────────────────────

pub fn validate_text(input: &str, field: &str, max_chars: usize) -> Result<String, AppError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(format!("{field} wajib diisi.")));
    }
    if trimmed.chars().count() > max_chars {
        return Err(AppError::Validation(format!(
            "{field} maksimal {max_chars} karakter."
        )));
    }
    Ok(trimmed.to_string())
}

/// Judul default seperti lama: 80 karakter pertama isi.
pub fn derive_title(content: &str) -> String {
    content.chars().take(80).collect()
}

fn pagination(params: &HashMap<String, String>) -> Result<(i64, i64), AppError> {
    let limit: i64 = params
        .get("limit")
        .and_then(|v| v.parse().ok())
        .unwrap_or(20)
        .clamp(1, 100);
    let offset: i64 = params
        .get("offset")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
        .max(0);
    Ok((limit, offset))
}

fn pool(state: &AppState) -> Result<&sqlx::PgPool, AppError> {
    repo::require_pool(&state.pool)
}

// ── Request DTO ────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct CreatePostRequest {
    pub content: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub image_url: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateCommentRequest {
    pub content: String,
}

// ── Feed & posts ───────────────────────────────────────────────────────────

pub async fn feed(
    State(state): State<AppState>,
    user: AuthUser,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<Value>, AppError> {
    let (limit, offset) = pagination(&params)?;
    let posts = repo::list_feed(pool(&state)?, &user.0.sub, limit, offset).await?;
    Ok(Json(json!(posts)))
}

pub async fn create_post(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreatePostRequest>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let content = validate_text(&req.content, "Konten", MAX_POST_CHARS)?;
    let title = req
        .title
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| derive_title(&content));
    if title.chars().count() > 200 {
        return Err(AppError::Validation("Judul maksimal 200 karakter.".into()));
    }
    let post = repo::create_post(
        pool(&state)?,
        &user.0.sub,
        &title,
        &content,
        req.image_url.as_deref().filter(|s| !s.is_empty()),
        req.category.as_deref().filter(|s| !s.is_empty()),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(json!(post))))
}

/// Post publik (tautan share) — liked_by_me selalu false.
pub async fn get_post(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let post = repo::get_feed_post(pool(&state)?, NIL_UUID, &id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(json!(post)))
}

pub async fn delete_post(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let pool = pool(&state)?;
    if repo::delete_post(pool, &id, &user.0.sub).await? {
        return Ok(Json(json!({ "deleted": true })));
    }
    // Admin (profiles.role) boleh moderasi — cek di server, bukan klaim JWT.
    let profile = repo::get_profile_by_id(pool, &user.0.sub).await?;
    if profile.is_some_and(|p| p.role == "admin") && repo::delete_post_any(pool, &id).await? {
        return Ok(Json(json!({ "deleted": true })));
    }
    Err(AppError::NotFound)
}

pub async fn toggle_like(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let pool = pool(&state)?;
    let post = repo::get_feed_post(pool, NIL_UUID, &id)
        .await?
        .ok_or(AppError::NotFound)?;
    let (liked_now, like_count) = repo::toggle_like(pool, &id, &user.0.sub).await?;
    if liked_now {
        if let Some(author) = &post.post.user_id {
            if let Err(e) = repo::create_notification(
                pool,
                author,
                &user.0.sub,
                notification_type::LIKE,
                "menyukai postingan Anda",
                Some(&id),
                None,
            )
            .await
            {
                tracing::warn!(error = %e, "notifikasi like gagal dibuat");
            }
        }
    }
    Ok(Json(
        json!({ "liked": liked_now, "like_count": like_count }),
    ))
}

// ── Comments ───────────────────────────────────────────────────────────────

pub async fn list_comments(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(post_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let comments = repo::list_comments(pool(&state)?, &post_id).await?;
    Ok(Json(json!(comments)))
}

pub async fn create_comment(
    State(state): State<AppState>,
    user: AuthUser,
    Path(post_id): Path<String>,
    Json(req): Json<CreateCommentRequest>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let content = validate_text(&req.content, "Komentar", MAX_COMMENT_CHARS)?;
    let pool = pool(&state)?;
    let post = repo::get_feed_post(pool, NIL_UUID, &post_id)
        .await?
        .ok_or(AppError::NotFound)?;
    let comment = repo::create_comment(pool, &post_id, &user.0.sub, &content).await?;
    if let Some(author) = &post.post.user_id {
        if let Err(e) = repo::create_notification(
            pool,
            author,
            &user.0.sub,
            notification_type::COMMENT,
            "berkomentar pada postingan Anda",
            Some(&post_id),
            Some(&comment.id),
        )
        .await
        {
            tracing::warn!(error = %e, "notifikasi komentar gagal dibuat");
        }
    }
    Ok((StatusCode::CREATED, Json(json!(comment))))
}

pub async fn delete_comment(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    if repo::delete_comment(pool(&state)?, &id, &user.0.sub).await? {
        Ok(Json(json!({ "deleted": true })))
    } else {
        Err(AppError::NotFound)
    }
}

// ── Follow / profile ───────────────────────────────────────────────────────

pub async fn toggle_follow(
    State(state): State<AppState>,
    user: AuthUser,
    Path(target_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    if target_id == user.0.sub {
        return Err(AppError::Validation(
            "Tidak bisa mengikuti diri sendiri.".into(),
        ));
    }
    let pool = pool(&state)?;
    repo::get_profile_by_id(pool, &target_id)
        .await?
        .ok_or(AppError::NotFound)?;
    let following_now = repo::toggle_follow(pool, &user.0.sub, &target_id).await?;
    if following_now {
        if let Err(e) = repo::create_notification(
            pool,
            &target_id,
            &user.0.sub,
            notification_type::FOLLOW,
            "mulai mengikuti Anda",
            None,
            None,
        )
        .await
        {
            tracing::warn!(error = %e, "notifikasi follow gagal dibuat");
        }
    }
    Ok(Json(json!({ "following": following_now })))
}

/// Profil publik berdasarkan username (tanpa auth).
pub async fn profile_by_username(
    State(state): State<AppState>,
    Path(username): Path<String>,
) -> Result<Json<Value>, AppError> {
    let pool = pool(&state)?;
    let profile = repo::get_profile_by_username(pool, &username)
        .await?
        .ok_or(AppError::NotFound)?;
    let stats = repo::profile_stats(pool, &profile.id).await?;
    Ok(Json(json!({ "profile": profile, "stats": stats })))
}

// ── Bookmarks ──────────────────────────────────────────────────────────────

pub async fn list_bookmarks(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Value>, AppError> {
    let entries = repo::list_bookmarks(pool(&state)?, &user.0.sub).await?;
    Ok(Json(json!(entries)))
}

pub async fn toggle_bookmark(
    State(state): State<AppState>,
    user: AuthUser,
    Path(post_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let pool = pool(&state)?;
    repo::get_feed_post(pool, NIL_UUID, &post_id)
        .await?
        .ok_or(AppError::NotFound)?;
    let bookmarked = repo::toggle_bookmark(pool, &user.0.sub, &post_id).await?;
    Ok(Json(json!({ "bookmarked": bookmarked })))
}

// ── Notifications ──────────────────────────────────────────────────────────

pub async fn list_notifications(
    State(state): State<AppState>,
    user: AuthUser,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<Value>, AppError> {
    let (limit, _) = pagination(&params)?;
    let items = repo::list_notifications(pool(&state)?, &user.0.sub, limit).await?;
    Ok(Json(json!(items)))
}

pub async fn mark_notification_read(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    if repo::mark_notification_read(pool(&state)?, &id, &user.0.sub).await? {
        Ok(Json(json!({ "read": true })))
    } else {
        Err(AppError::NotFound)
    }
}

pub async fn mark_all_notifications_read(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Value>, AppError> {
    let updated = repo::mark_all_notifications_read(pool(&state)?, &user.0.sub).await?;
    Ok(Json(json!({ "updated": updated })))
}

pub async fn delete_notification(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    if repo::delete_notification(pool(&state)?, &id, &user.0.sub).await? {
        Ok(Json(json!({ "deleted": true })))
    } else {
        Err(AppError::NotFound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_text_trims_and_limits() {
        assert_eq!(validate_text("  halo  ", "Konten", 10).unwrap(), "halo");
        assert!(validate_text("   ", "Konten", 10).is_err());
        assert!(validate_text("12345678901", "Konten", 10).is_err());
        assert!(validate_text("1234567890", "Konten", 10).is_ok());
    }

    #[test]
    fn derive_title_takes_80_chars() {
        let long = "a".repeat(100);
        assert_eq!(derive_title(&long).chars().count(), 80);
        assert_eq!(derive_title("pendek"), "pendek");
    }

    #[test]
    fn pagination_clamps() {
        let mut p = HashMap::new();
        p.insert("limit".to_string(), "999".to_string());
        p.insert("offset".to_string(), "-5".to_string());
        let (limit, offset) = pagination(&p).unwrap();
        assert_eq!(limit, 100);
        assert_eq!(offset, 0);
        let (limit, offset) = pagination(&HashMap::new()).unwrap();
        assert_eq!((limit, offset), (20, 0));
    }
}
