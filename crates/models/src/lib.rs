//! Model domain bersama StellarHub 2.0.
//! Bentuk mengikuti audit database (migrations lama + tabel sosial yang
//! dibuat ulang di `migrations/20261215000000_create_social_core.sql`).
//! Tidak ada dependensi platform (Dioxus/Axum) — bisa dipakai keduanya.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Baris `public.profiles`. `verified` ditambahkan ADR-002.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub id: String,
    pub username: Option<String>,
    pub full_name: Option<String>,
    pub avatar_url: Option<String>,
    pub bio: Option<String>,
    pub location: Option<String>,
    pub website: Option<String>,
    pub role: String,
    pub verified: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Default for Profile {
    fn default() -> Self {
        let now = Utc::now();
        Self {
            id: String::new(),
            username: None,
            full_name: None,
            avatar_url: None,
            bio: None,
            location: None,
            website: None,
            role: "user".to_string(),
            verified: false,
            created_at: now,
            updated_at: now,
        }
    }
}

/// Baris `public.posts` (inti feed).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Post {
    pub id: String,
    pub user_id: Option<String>,
    pub title: Option<String>,
    pub content: Option<String>,
    pub image_url: Option<String>,
    pub category: Option<String>,
    /// Diisi hanya lewat RPC `share_observation` (guard trigger di DB).
    pub observation_log_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Comment {
    pub id: String,
    pub post_id: String,
    pub user_id: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

/// Baris `public.likes` — unik (post_id, user_id) di DB.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PostLike {
    pub id: String,
    pub post_id: String,
    pub user_id: String,
    pub created_at: DateTime<Utc>,
}

/// Baris `public.follows` — unik (follower_id, following_id).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Follow {
    pub follower_id: String,
    pub following_id: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PostImage {
    pub id: String,
    pub post_id: String,
    pub url: String,
    pub order_index: i32,
}

/// `bookmark_type`: 'post' | 'nasa' (dari kode lama).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Bookmark {
    pub id: String,
    pub user_id: String,
    pub post_id: Option<String>,
    pub bookmark_type: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BlockedUser {
    pub user_id: String,
    pub blocked_user_id: String,
    pub created_at: DateTime<Utc>,
}

/// Baris `public.user_preferences` — default mengikuti settings lama.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UserPreferences {
    pub id: String,
    pub user_id: String,
    pub theme: String,
    pub notif_nasa_updates: bool,
    pub updated_at: DateTime<Utc>,
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            id: String::new(),
            user_id: String::new(),
            theme: "dark".to_string(),
            notif_nasa_updates: true,
            updated_at: Utc::now(),
        }
    }
}

/// Jenis notifikasi yang dikenal (kolom `type` di DB tetap text).
pub mod notification_type {
    pub const LIKE: &str = "like";
    pub const COMMENT: &str = "comment";
    pub const FOLLOW: &str = "follow";
    pub const SKY_EVENT: &str = "sky_event";
    pub const REMINDER: &str = "reminder";
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Notification {
    pub id: String,
    pub user_id: String,
    /// null = sistem (lihat ADR & policy lama).
    pub actor_id: Option<String>,
    #[serde(rename = "type")]
    pub notification_type: String,
    pub post_id: Option<String>,
    pub comment_id: Option<String>,
    pub message: Option<String>,
    pub is_read: bool,
    pub created_at: DateTime<Utc>,
}

/// Baris `public.observation_logs` — privat dulu (visibility default).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ObservationLog {
    pub id: String,
    pub user_id: String,
    pub object_name: String,
    pub object_catalog_id: Option<String>,
    pub object_type: Option<String>,
    pub observed_at: DateTime<Utc>,
    pub location_name: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub share_exact_location: bool,
    pub bortle_scale: Option<i16>,
    pub seeing: Option<String>,
    pub transparency: Option<String>,
    /// Tidak pernah keluar lewat view publik.
    pub private_notes: Option<String>,
    pub shared_notes: Option<String>,
    pub equipment: Option<String>,
    pub image_url: Option<String>,
    pub visibility: String,
    pub post_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Bentuk `public.shared_observation_logs` (view tersanitasi):
/// tanpa `private_notes`/`exif`; koordinat null kecuali pemilik opt-in.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SharedObservationLog {
    pub id: String,
    pub user_id: String,
    pub object_name: String,
    pub object_catalog_id: Option<String>,
    pub object_type: Option<String>,
    pub observed_at: DateTime<Utc>,
    pub location_name: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub bortle_scale: Option<i16>,
    pub seeing: Option<String>,
    pub transparency: Option<String>,
    pub shared_notes: Option<String>,
    pub equipment: Option<String>,
    pub image_url: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_default_is_unverified_user() {
        let p = Profile::default();
        assert_eq!(p.role, "user");
        assert!(!p.verified);
    }

    #[test]
    fn preferences_default_dark_theme() {
        let prefs = UserPreferences::default();
        assert_eq!(prefs.theme, "dark");
        assert!(prefs.notif_nasa_updates);
    }

    #[test]
    fn notification_type_serializes_as_type() {
        let n = Notification {
            id: "1".into(),
            user_id: "u1".into(),
            actor_id: None,
            notification_type: notification_type::SKY_EVENT.to_string(),
            post_id: None,
            comment_id: None,
            message: None,
            is_read: false,
            created_at: Utc::now(),
        };
        let v = serde_json::to_value(&n).unwrap();
        assert_eq!(v["type"], "sky_event");
    }
}
