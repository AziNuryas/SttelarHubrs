//! Pencarian global (Phase 7): post, profil, observasi ter-share, sky events.
//! Sky events dicari dari hasil komputasi lokal (tanpa DB).

use std::collections::HashMap;

use axum::{
    extract::{Query, State},
    Json,
};
use chrono::Utc;
use serde_json::{json, Value};

use crate::auth::AuthUser;
use crate::error::AppError;
use crate::repositories as repo;
use crate::AppState;

pub fn validate_query(q: &str) -> Result<String, AppError> {
    let trimmed = q.trim();
    if trimmed.chars().count() < 2 {
        return Err(AppError::Validation(
            "Kata pencarian minimal 2 karakter.".into(),
        ));
    }
    if trimmed.chars().count() > 100 {
        return Err(AppError::Validation(
            "Kata pencarian maksimal 100 karakter.".into(),
        ));
    }
    Ok(trimmed.to_string())
}

/// `GET /api/search?q=...&limit=20` (auth).
pub async fn search(
    State(state): State<AppState>,
    _user: AuthUser,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<Value>, AppError> {
    let q = validate_query(params.get("q").map(|s| s.as_str()).unwrap_or(""))?;
    let limit: i64 = params
        .get("limit")
        .and_then(|v| v.parse().ok())
        .unwrap_or(20)
        .clamp(1, 50);
    let pool = repo::require_pool(&state.pool)?;

    let posts = repo::search_posts(pool, &q, limit).await?;
    let profiles = repo::search_profiles(pool, &q, limit).await?;
    let observations = repo::search_shared_observations(pool, &q, limit).await?;

    let needle = q.to_lowercase();
    let sky_events: Vec<Value> = stellarhub_astronomy::upcoming_events(Utc::now(), 366)
        .into_iter()
        .filter(|e| {
            e.title.to_lowercase().contains(&needle) || e.note.to_lowercase().contains(&needle)
        })
        .map(|e| json!(e))
        .collect();

    Ok(Json(json!({
        "query": q,
        "posts": posts,
        "profiles": profiles,
        "observations": observations,
        "sky_events": sky_events,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_validation() {
        assert!(validate_query("a").is_err());
        assert!(validate_query("  ").is_err());
        assert_eq!(validate_query("  saturnus ").unwrap(), "saturnus");
        assert!(validate_query(&"x".repeat(101)).is_err());
    }
}
