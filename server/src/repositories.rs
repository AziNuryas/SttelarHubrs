//! Repository layer (SQLx). Semua query memakai pemeriksaan kepemilikan
//! di SQL (`user_id = actor`) sebagai pertahanan kedua selain RLS.
//! Kolom UUID selalu di-cast `::text` (baca) / `::uuid` (parameter String).

use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{FromRow, PgPool};

use stellarhub_models::{
    Comment, Notification, ObservationLog, Post, Profile, SharedObservationLog, UserPreferences,
};

use crate::error::AppError;

pub type DbResult<T> = Result<T, AppError>;

fn db_err<T>(result: Result<T, sqlx::Error>) -> DbResult<T> {
    match result {
        Ok(v) => Ok(v),
        Err(e) => {
            tracing::debug!(error = %e, "query database gagal");
            Err(AppError::Internal("db".into()))
        }
    }
}

pub fn require_pool(pool: &Option<PgPool>) -> DbResult<&PgPool> {
    pool.as_ref().ok_or(AppError::ServiceUnavailable)
}

// ── Profiles ───────────────────────────────────────────────────────────────

#[derive(Debug, FromRow)]
struct ProfileRow {
    id: String,
    username: Option<String>,
    full_name: Option<String>,
    avatar_url: Option<String>,
    bio: Option<String>,
    location: Option<String>,
    website: Option<String>,
    role: String,
    verified: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

const PROFILE_SELECT: &str = "
    select id::text as id, username, full_name, avatar_url, bio, location,
           website, role, verified, created_at, updated_at
    from profiles";

impl From<ProfileRow> for Profile {
    fn from(r: ProfileRow) -> Self {
        Self {
            id: r.id,
            username: r.username,
            full_name: r.full_name,
            avatar_url: r.avatar_url,
            bio: r.bio,
            location: r.location,
            website: r.website,
            role: r.role,
            verified: r.verified,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

pub async fn get_profile_by_id(pool: &PgPool, id: &str) -> DbResult<Option<Profile>> {
    let row = db_err(
        sqlx::query_as::<_, ProfileRow>(&format!("{PROFILE_SELECT} where id = $1::uuid"))
            .bind(id)
            .fetch_optional(pool)
            .await,
    )?;
    Ok(row.map(Profile::from))
}

pub async fn get_profile_by_username(pool: &PgPool, username: &str) -> DbResult<Option<Profile>> {
    let row = db_err(
        sqlx::query_as::<_, ProfileRow>(&format!("{PROFILE_SELECT} where username = $1"))
            .bind(username)
            .fetch_optional(pool)
            .await,
    )?;
    Ok(row.map(Profile::from))
}

#[derive(Debug, Serialize)]
pub struct ProfileStats {
    pub followers: i64,
    pub following: i64,
    pub posts: i64,
}

pub async fn profile_stats(pool: &PgPool, user_id: &str) -> DbResult<ProfileStats> {
    let followers: i64 = db_err(
        sqlx::query_scalar("select count(*) from follows where following_id = $1::uuid")
            .bind(user_id)
            .fetch_one(pool)
            .await,
    )?;
    let following: i64 = db_err(
        sqlx::query_scalar("select count(*) from follows where follower_id = $1::uuid")
            .bind(user_id)
            .fetch_one(pool)
            .await,
    )?;
    let posts: i64 = db_err(
        sqlx::query_scalar("select count(*) from posts where user_id = $1::uuid")
            .bind(user_id)
            .fetch_one(pool)
            .await,
    )?;
    Ok(ProfileStats {
        followers,
        following,
        posts,
    })
}

// ── Posts / feed ───────────────────────────────────────────────────────────

#[derive(Debug, FromRow)]
struct PostRow {
    id: String,
    user_id: Option<String>,
    title: Option<String>,
    content: Option<String>,
    image_url: Option<String>,
    category: Option<String>,
    observation_log_id: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<PostRow> for Post {
    fn from(r: PostRow) -> Self {
        Self {
            id: r.id,
            user_id: r.user_id,
            title: r.title,
            content: r.content,
            image_url: r.image_url,
            category: r.category,
            observation_log_id: r.observation_log_id,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct FeedPost {
    #[serde(flatten)]
    pub post: Post,
    pub author_username: Option<String>,
    pub author_avatar_url: Option<String>,
    pub like_count: i64,
    pub comment_count: i64,
    pub liked_by_me: bool,
}

#[derive(Debug, FromRow)]
struct FeedPostRow {
    id: String,
    user_id: Option<String>,
    title: Option<String>,
    content: Option<String>,
    image_url: Option<String>,
    category: Option<String>,
    observation_log_id: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    author_username: Option<String>,
    author_avatar_url: Option<String>,
    like_count: i64,
    comment_count: i64,
    liked_by_me: bool,
}

impl From<FeedPostRow> for FeedPost {
    fn from(r: FeedPostRow) -> Self {
        Self {
            post: Post {
                id: r.id,
                user_id: r.user_id,
                title: r.title,
                content: r.content,
                image_url: r.image_url,
                category: r.category,
                observation_log_id: r.observation_log_id,
                created_at: r.created_at,
                updated_at: r.updated_at,
            },
            author_username: r.author_username,
            author_avatar_url: r.author_avatar_url,
            like_count: r.like_count,
            comment_count: r.comment_count,
            liked_by_me: r.liked_by_me,
        }
    }
}

const FEED_SELECT: &str = "
    select p.id::text as id, p.user_id::text as user_id, p.title, p.content,
           p.image_url, p.category, p.observation_log_id::text as observation_log_id,
           p.created_at, p.updated_at,
           pr.username as author_username, pr.avatar_url as author_avatar_url,
           (select count(*) from likes l where l.post_id = p.id) as like_count,
           (select count(*) from comments c where c.post_id = p.id) as comment_count,
           exists(select 1 from likes l2 where l2.post_id = p.id and l2.user_id = $2::uuid) as liked_by_me
    from posts p
    left join profiles pr on pr.id = p.user_id";

pub async fn list_feed(
    pool: &PgPool,
    viewer_id: &str,
    limit: i64,
    offset: i64,
) -> DbResult<Vec<FeedPost>> {
    let sql = format!("{FEED_SELECT} order by p.created_at desc limit $1 offset $3");
    let rows = db_err(
        sqlx::query_as::<_, FeedPostRow>(&sql)
            .bind(limit)
            .bind(viewer_id)
            .bind(offset)
            .fetch_all(pool)
            .await,
    )?;
    Ok(rows.into_iter().map(FeedPost::from).collect())
}

pub async fn get_feed_post(
    pool: &PgPool,
    viewer_id: &str,
    post_id: &str,
) -> DbResult<Option<FeedPost>> {
    let sql = format!("{FEED_SELECT} where p.id = $1::uuid");
    let row = db_err(
        sqlx::query_as::<_, FeedPostRow>(&sql)
            .bind(post_id)
            .bind(viewer_id)
            .fetch_optional(pool)
            .await,
    )?;
    Ok(row.map(FeedPost::from))
}

const POST_RETURNING: &str = "
    returning id::text as id, user_id::text as user_id, title, content,
              image_url, category, observation_log_id::text as observation_log_id,
              created_at, updated_at";

pub async fn create_post(
    pool: &PgPool,
    user_id: &str,
    title: &str,
    content: &str,
    image_url: Option<&str>,
    category: Option<&str>,
) -> DbResult<Post> {
    let sql = format!(
        "insert into posts (user_id, title, content, image_url, category) \
         values ($1::uuid, $2, $3, $4, $5) {POST_RETURNING}"
    );
    let row = db_err(
        sqlx::query_as::<_, PostRow>(&sql)
            .bind(user_id)
            .bind(title)
            .bind(content)
            .bind(image_url)
            .bind(category)
            .fetch_one(pool)
            .await,
    )?;
    Ok(Post::from(row))
}

/// Hapus post oleh admin (moderasi) — handler wajib cek role dulu.
pub async fn delete_post_any(pool: &PgPool, post_id: &str) -> DbResult<bool> {
    let result = db_err(
        sqlx::query("delete from posts where id = $1::uuid")
            .bind(post_id)
            .execute(pool)
            .await,
    )?;
    Ok(result.rows_affected() > 0)
}

pub async fn delete_post(pool: &PgPool, post_id: &str, user_id: &str) -> DbResult<bool> {
    let result = db_err(
        sqlx::query("delete from posts where id = $1::uuid and user_id = $2::uuid")
            .bind(post_id)
            .bind(user_id)
            .execute(pool)
            .await,
    )?;
    Ok(result.rows_affected() > 0)
}

// ── Comments ───────────────────────────────────────────────────────────────

#[derive(Debug, FromRow)]
struct CommentRow {
    id: String,
    post_id: String,
    user_id: String,
    content: String,
    created_at: DateTime<Utc>,
}

impl From<CommentRow> for Comment {
    fn from(r: CommentRow) -> Self {
        Self {
            id: r.id,
            post_id: r.post_id,
            user_id: r.user_id,
            content: r.content,
            created_at: r.created_at,
        }
    }
}

const COMMENT_SELECT: &str = "
    select id::text as id, post_id::text as post_id, user_id::text as user_id,
           content, created_at from comments";

pub async fn list_comments(pool: &PgPool, post_id: &str) -> DbResult<Vec<Comment>> {
    let rows = db_err(
        sqlx::query_as::<_, CommentRow>(&format!(
            "{COMMENT_SELECT} where post_id = $1::uuid order by created_at asc"
        ))
        .bind(post_id)
        .fetch_all(pool)
        .await,
    )?;
    Ok(rows.into_iter().map(Comment::from).collect())
}

pub async fn create_comment(
    pool: &PgPool,
    post_id: &str,
    user_id: &str,
    content: &str,
) -> DbResult<Comment> {
    let row = db_err(
        sqlx::query_as::<_, CommentRow>(
            "insert into comments (post_id, user_id, content) values ($1::uuid, $2::uuid, $3) \
             returning id::text as id, post_id::text as post_id, user_id::text as user_id, content, created_at",
        )
        .bind(post_id)
        .bind(user_id)
        .bind(content)
        .fetch_one(pool)
        .await,
    )?;
    Ok(Comment::from(row))
}

pub async fn delete_comment(pool: &PgPool, comment_id: &str, user_id: &str) -> DbResult<bool> {
    let result = db_err(
        sqlx::query("delete from comments where id = $1::uuid and user_id = $2::uuid")
            .bind(comment_id)
            .bind(user_id)
            .execute(pool)
            .await,
    )?;
    Ok(result.rows_affected() > 0)
}

// ── Likes / follows / bookmarks (toggle) ───────────────────────────────────

async fn count_likes(pool: &PgPool, post_id: &str) -> DbResult<i64> {
    db_err(
        sqlx::query_scalar("select count(*) from likes where post_id = $1::uuid")
            .bind(post_id)
            .fetch_one(pool)
            .await,
    )
}

/// Toggle like; mengembalikan (liked_now, like_count).
pub async fn toggle_like(pool: &PgPool, post_id: &str, user_id: &str) -> DbResult<(bool, i64)> {
    let existing: Option<String> = db_err(
        sqlx::query_scalar(
            "select id::text from likes where post_id = $1::uuid and user_id = $2::uuid",
        )
        .bind(post_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await,
    )?;
    let liked_now = if let Some(id) = existing {
        db_err(
            sqlx::query("delete from likes where id = $1::uuid")
                .bind(id)
                .execute(pool)
                .await,
        )?;
        false
    } else {
        db_err(
            sqlx::query("insert into likes (post_id, user_id) values ($1::uuid, $2::uuid)")
                .bind(post_id)
                .bind(user_id)
                .execute(pool)
                .await,
        )?;
        true
    };
    Ok((liked_now, count_likes(pool, post_id).await?))
}

async fn exists_one(pool: &PgPool, sql: &str, a: &str, b: &str) -> DbResult<bool> {
    let row: Option<(bool,)> = db_err(
        sqlx::query_as(sql)
            .bind(a)
            .bind(b)
            .fetch_optional(pool)
            .await,
    )?;
    Ok(row.is_some())
}

/// Toggle follow; mengembalikan following_now.
pub async fn toggle_follow(pool: &PgPool, follower_id: &str, following_id: &str) -> DbResult<bool> {
    if exists_one(
        pool,
        "select true from follows where follower_id = $1::uuid and following_id = $2::uuid",
        follower_id,
        following_id,
    )
    .await?
    {
        db_err(
            sqlx::query(
                "delete from follows where follower_id = $1::uuid and following_id = $2::uuid",
            )
            .bind(follower_id)
            .bind(following_id)
            .execute(pool)
            .await,
        )?;
        Ok(false)
    } else {
        db_err(
            sqlx::query(
                "insert into follows (follower_id, following_id) values ($1::uuid, $2::uuid)",
            )
            .bind(follower_id)
            .bind(following_id)
            .execute(pool)
            .await,
        )?;
        Ok(true)
    }
}

/// Toggle bookmark post; mengembalikan bookmarked_now.
pub async fn toggle_bookmark(pool: &PgPool, user_id: &str, post_id: &str) -> DbResult<bool> {
    if exists_one(
        pool,
        "select true from bookmarks where user_id = $1::uuid and post_id = $2::uuid and bookmark_type = 'post'",
        user_id,
        post_id,
    )
    .await?
    {
        db_err(
            sqlx::query(
                "delete from bookmarks where user_id = $1::uuid and post_id = $2::uuid and bookmark_type = 'post'",
            )
            .bind(user_id)
            .bind(post_id)
            .execute(pool)
            .await,
        )?;
        Ok(false)
    } else {
        db_err(
            sqlx::query(
                "insert into bookmarks (user_id, post_id, bookmark_type) values ($1::uuid, $2::uuid, 'post')",
            )
            .bind(user_id)
            .bind(post_id)
            .execute(pool)
            .await,
        )?;
        Ok(true)
    }
}

#[derive(Debug, Serialize)]
pub struct BookmarkEntry {
    pub bookmark_id: String,
    pub bookmark_type: String,
    pub created_at: DateTime<Utc>,
    #[serde(flatten)]
    pub post: Option<FeedPost>,
}

#[derive(Debug, FromRow)]
struct BookmarkRow {
    bookmark_id: String,
    bookmark_type: String,
    created_at: DateTime<Utc>,
    post_id: Option<String>,
    user_id: Option<String>,
    title: Option<String>,
    content: Option<String>,
    image_url: Option<String>,
    category: Option<String>,
    observation_log_id: Option<String>,
    post_created_at: Option<DateTime<Utc>>,
    post_updated_at: Option<DateTime<Utc>>,
    author_username: Option<String>,
    author_avatar_url: Option<String>,
}

pub async fn list_bookmarks(pool: &PgPool, user_id: &str) -> DbResult<Vec<BookmarkEntry>> {
    let rows = db_err(
        sqlx::query_as::<_, BookmarkRow>(
            "select b.id::text as bookmark_id, b.bookmark_type, b.created_at, \
                    p.id::text as post_id, p.user_id::text as user_id, p.title, p.content, \
                    p.image_url, p.category, p.observation_log_id::text as observation_log_id, \
                    p.created_at as post_created_at, p.updated_at as post_updated_at, \
                    pr.username as author_username, pr.avatar_url as author_avatar_url \
             from bookmarks b \
             left join posts p on p.id = b.post_id \
             left join profiles pr on pr.id = p.user_id \
             where b.user_id = $1::uuid order by b.created_at desc",
        )
        .bind(user_id)
        .fetch_all(pool)
        .await,
    )?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let post = r.post_id.as_ref().map(|pid| FeedPost {
                post: Post {
                    id: pid.clone(),
                    user_id: r.user_id.clone(),
                    title: r.title.clone(),
                    content: r.content.clone(),
                    image_url: r.image_url.clone(),
                    category: r.category.clone(),
                    observation_log_id: r.observation_log_id.clone(),
                    created_at: r.post_created_at.unwrap_or(r.created_at),
                    updated_at: r.post_updated_at.unwrap_or(r.created_at),
                },
                author_username: r.author_username.clone(),
                author_avatar_url: r.author_avatar_url.clone(),
                // Hitungan like/komentar tidak dihitung ulang di daftar bookmark.
                like_count: 0,
                comment_count: 0,
                liked_by_me: false,
            });
            BookmarkEntry {
                bookmark_id: r.bookmark_id,
                bookmark_type: r.bookmark_type,
                created_at: r.created_at,
                post,
            }
        })
        .collect())
}

// ── Notifications ──────────────────────────────────────────────────────────

#[derive(Debug, FromRow)]
struct NotificationRow {
    id: String,
    user_id: String,
    actor_id: Option<String>,
    #[sqlx(rename = "type")]
    notification_type: String,
    post_id: Option<String>,
    comment_id: Option<String>,
    message: Option<String>,
    is_read: bool,
    created_at: DateTime<Utc>,
}

impl From<NotificationRow> for Notification {
    fn from(r: NotificationRow) -> Self {
        Self {
            id: r.id,
            user_id: r.user_id,
            actor_id: r.actor_id,
            notification_type: r.notification_type,
            post_id: r.post_id,
            comment_id: r.comment_id,
            message: r.message,
            is_read: r.is_read,
            created_at: r.created_at,
        }
    }
}

const NOTIFICATION_SELECT: &str = "
    select id::text as id, user_id::text as user_id, actor_id::text as actor_id,
           type, post_id::text as post_id, comment_id::text as comment_id,
           message, is_read, created_at from notifications";

/// Buat notifikasi; aktor == penerima dilewati (selaras policy insert lama).
pub async fn create_notification(
    pool: &PgPool,
    recipient_id: &str,
    actor_id: &str,
    notification_type: &str,
    message: &str,
    post_id: Option<&str>,
    comment_id: Option<&str>,
) -> DbResult<()> {
    if recipient_id == actor_id {
        return Ok(());
    }
    db_err(
        sqlx::query(
            "insert into notifications (user_id, actor_id, type, post_id, comment_id, message) \
             values ($1::uuid, $2::uuid, $3, $4::uuid, $5::uuid, $6)",
        )
        .bind(recipient_id)
        .bind(actor_id)
        .bind(notification_type)
        .bind(post_id)
        .bind(comment_id)
        .bind(message)
        .execute(pool)
        .await,
    )?;
    Ok(())
}

pub async fn list_notifications(
    pool: &PgPool,
    user_id: &str,
    limit: i64,
) -> DbResult<Vec<Notification>> {
    let rows = db_err(
        sqlx::query_as::<_, NotificationRow>(&format!(
            "{NOTIFICATION_SELECT} where user_id = $1::uuid order by created_at desc limit $2"
        ))
        .bind(user_id)
        .bind(limit)
        .fetch_all(pool)
        .await,
    )?;
    Ok(rows.into_iter().map(Notification::from).collect())
}

pub async fn mark_notification_read(
    pool: &PgPool,
    notification_id: &str,
    user_id: &str,
) -> DbResult<bool> {
    let result = db_err(
        sqlx::query(
            "update notifications set is_read = true where id = $1::uuid and user_id = $2::uuid",
        )
        .bind(notification_id)
        .bind(user_id)
        .execute(pool)
        .await,
    )?;
    Ok(result.rows_affected() > 0)
}

pub async fn mark_all_notifications_read(pool: &PgPool, user_id: &str) -> DbResult<u64> {
    let result = db_err(
        sqlx::query(
            "update notifications set is_read = true where user_id = $1::uuid and not is_read",
        )
        .bind(user_id)
        .execute(pool)
        .await,
    )?;
    Ok(result.rows_affected())
}

pub async fn delete_notification(
    pool: &PgPool,
    notification_id: &str,
    user_id: &str,
) -> DbResult<bool> {
    let result = db_err(
        sqlx::query("delete from notifications where id = $1::uuid and user_id = $2::uuid")
            .bind(notification_id)
            .bind(user_id)
            .execute(pool)
            .await,
    )?;
    Ok(result.rows_affected() > 0)
}

// ── Preferences (dipakai settings Phase 6) ─────────────────────────────────

#[allow(dead_code)] // Dipakai settings Phase 6.
#[derive(Debug, FromRow)]
struct PrefRow {
    id: String,
    user_id: String,
    theme: String,
    notif_nasa_updates: bool,
    updated_at: DateTime<Utc>,
}

#[allow(dead_code)] // Dipakai handlers::account.
pub async fn get_preferences(pool: &PgPool, user_id: &str) -> DbResult<Option<UserPreferences>> {
    let row = db_err(
        sqlx::query_as::<_, PrefRow>(
            "select id::text as id, user_id::text as user_id, theme, notif_nasa_updates, updated_at \
             from user_preferences where user_id = $1::uuid",
        )
        .bind(user_id)
        .fetch_optional(pool)
        .await,
    )?;
    Ok(row.map(|r| UserPreferences {
        id: r.id,
        user_id: r.user_id,
        theme: r.theme,
        notif_nasa_updates: r.notif_nasa_updates,
        updated_at: r.updated_at,
    }))
}

pub async fn upsert_preferences(
    pool: &PgPool,
    user_id: &str,
    theme: &str,
    notif_nasa_updates: bool,
) -> DbResult<UserPreferences> {
    let row = db_err(
        sqlx::query_as::<_, PrefRow>(
            "insert into user_preferences (user_id, theme, notif_nasa_updates) values ($1::uuid, $2, $3) \
             on conflict (user_id) do update set theme = excluded.theme, \
                notif_nasa_updates = excluded.notif_nasa_updates \
             returning id::text as id, user_id::text as user_id, theme, notif_nasa_updates, updated_at",
        )
        .bind(user_id)
        .bind(theme)
        .bind(notif_nasa_updates)
        .fetch_one(pool)
        .await,
    )?;
    Ok(UserPreferences {
        id: row.id,
        user_id: row.user_id,
        theme: row.theme,
        notif_nasa_updates: row.notif_nasa_updates,
        updated_at: row.updated_at,
    })
}

// ── Observations ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct NewObservation {
    pub object_name: String,
    pub object_catalog_id: Option<String>,
    pub object_type: Option<String>,
    pub observed_at: Option<DateTime<Utc>>,
    pub location_name: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub share_exact_location: bool,
    pub bortle_scale: Option<i16>,
    pub seeing: Option<String>,
    pub transparency: Option<String>,
    pub private_notes: Option<String>,
    pub shared_notes: Option<String>,
    pub equipment: Option<String>,
    pub image_url: Option<String>,
}

#[derive(Debug, FromRow)]
struct ObservationRow {
    id: String,
    user_id: String,
    object_name: String,
    object_catalog_id: Option<String>,
    object_type: Option<String>,
    observed_at: DateTime<Utc>,
    location_name: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    share_exact_location: bool,
    bortle_scale: Option<i16>,
    seeing: Option<String>,
    transparency: Option<String>,
    private_notes: Option<String>,
    shared_notes: Option<String>,
    equipment: Option<String>,
    image_url: Option<String>,
    visibility: String,
    post_id: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<ObservationRow> for ObservationLog {
    fn from(r: ObservationRow) -> Self {
        Self {
            id: r.id,
            user_id: r.user_id,
            object_name: r.object_name,
            object_catalog_id: r.object_catalog_id,
            object_type: r.object_type,
            observed_at: r.observed_at,
            location_name: r.location_name,
            latitude: r.latitude,
            longitude: r.longitude,
            share_exact_location: r.share_exact_location,
            bortle_scale: r.bortle_scale,
            seeing: r.seeing,
            transparency: r.transparency,
            private_notes: r.private_notes,
            shared_notes: r.shared_notes,
            equipment: r.equipment,
            image_url: r.image_url,
            visibility: r.visibility,
            post_id: r.post_id,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

const OBS_SELECT: &str = "
    select id::text as id, user_id::text as user_id, object_name, object_catalog_id,
           object_type, observed_at, location_name, latitude, longitude,
           share_exact_location, bortle_scale, seeing, transparency,
           private_notes, shared_notes, equipment, image_url, visibility,
           post_id::text as post_id, created_at, updated_at
    from observation_logs";

const OBS_RETURNING: &str = "
    returning id::text as id, user_id::text as user_id, object_name, object_catalog_id,
              object_type, observed_at, location_name, latitude, longitude,
              share_exact_location, bortle_scale, seeing, transparency,
              private_notes, shared_notes, equipment, image_url, visibility,
              post_id::text as post_id, created_at, updated_at";

pub async fn create_observation(
    pool: &PgPool,
    user_id: &str,
    input: &NewObservation,
) -> DbResult<ObservationLog> {
    let sql = format!(
        "insert into observation_logs (user_id, object_name, object_catalog_id, object_type, \
            observed_at, location_name, latitude, longitude, share_exact_location, \
            bortle_scale, seeing, transparency, private_notes, shared_notes, equipment, image_url) \
         values ($1::uuid, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16) {OBS_RETURNING}"
    );
    let row = db_err(
        sqlx::query_as::<_, ObservationRow>(&sql)
            .bind(user_id)
            .bind(&input.object_name)
            .bind(&input.object_catalog_id)
            .bind(&input.object_type)
            .bind(input.observed_at)
            .bind(&input.location_name)
            .bind(input.latitude)
            .bind(input.longitude)
            .bind(input.share_exact_location)
            .bind(input.bortle_scale)
            .bind(&input.seeing)
            .bind(&input.transparency)
            .bind(&input.private_notes)
            .bind(&input.shared_notes)
            .bind(&input.equipment)
            .bind(&input.image_url)
            .fetch_one(pool)
            .await,
    )?;
    Ok(ObservationLog::from(row))
}

pub async fn list_own_observations(pool: &PgPool, user_id: &str) -> DbResult<Vec<ObservationLog>> {
    let rows = db_err(
        sqlx::query_as::<_, ObservationRow>(&format!(
            "{OBS_SELECT} where user_id = $1::uuid order by observed_at desc"
        ))
        .bind(user_id)
        .fetch_all(pool)
        .await,
    )?;
    Ok(rows.into_iter().map(ObservationLog::from).collect())
}

pub async fn get_own_observation(
    pool: &PgPool,
    id: &str,
    user_id: &str,
) -> DbResult<Option<ObservationLog>> {
    let row = db_err(
        sqlx::query_as::<_, ObservationRow>(&format!(
            "{OBS_SELECT} where id = $1::uuid and user_id = $2::uuid"
        ))
        .bind(id)
        .bind(user_id)
        .fetch_optional(pool)
        .await,
    )?;
    Ok(row.map(ObservationLog::from))
}

pub async fn update_observation(
    pool: &PgPool,
    id: &str,
    user_id: &str,
    input: &NewObservation,
) -> DbResult<Option<ObservationLog>> {
    let sql = format!(
        "update observation_logs set object_name = $3, object_catalog_id = $4, \
            object_type = $5, observed_at = $6, location_name = $7, latitude = $8, \
            longitude = $9, share_exact_location = $10, bortle_scale = $11, \
            seeing = $12, transparency = $13, private_notes = $14, shared_notes = $15, \
            equipment = $16, image_url = $17 \
         where id = $1::uuid and user_id = $2::uuid {OBS_RETURNING}"
    );
    let row = db_err(
        sqlx::query_as::<_, ObservationRow>(&sql)
            .bind(id)
            .bind(user_id)
            .bind(&input.object_name)
            .bind(&input.object_catalog_id)
            .bind(&input.object_type)
            .bind(input.observed_at)
            .bind(&input.location_name)
            .bind(input.latitude)
            .bind(input.longitude)
            .bind(input.share_exact_location)
            .bind(input.bortle_scale)
            .bind(&input.seeing)
            .bind(&input.transparency)
            .bind(&input.private_notes)
            .bind(&input.shared_notes)
            .bind(&input.equipment)
            .bind(&input.image_url)
            .fetch_optional(pool)
            .await,
    )?;
    Ok(row.map(ObservationLog::from))
}

pub async fn delete_observation(pool: &PgPool, id: &str, user_id: &str) -> DbResult<bool> {
    let result = db_err(
        sqlx::query("delete from observation_logs where id = $1::uuid and user_id = $2::uuid")
            .bind(id)
            .bind(user_id)
            .execute(pool)
            .await,
    )?;
    Ok(result.rows_affected() > 0)
}

#[derive(Debug, FromRow)]
struct SharedRow {
    id: String,
    user_id: String,
    object_name: String,
    object_catalog_id: Option<String>,
    object_type: Option<String>,
    observed_at: DateTime<Utc>,
    location_name: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    bortle_scale: Option<i16>,
    seeing: Option<String>,
    transparency: Option<String>,
    shared_notes: Option<String>,
    equipment: Option<String>,
    image_url: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<SharedRow> for SharedObservationLog {
    fn from(r: SharedRow) -> Self {
        Self {
            id: r.id,
            user_id: r.user_id,
            object_name: r.object_name,
            object_catalog_id: r.object_catalog_id,
            object_type: r.object_type,
            observed_at: r.observed_at,
            location_name: r.location_name,
            latitude: r.latitude,
            longitude: r.longitude,
            bortle_scale: r.bortle_scale,
            seeing: r.seeing,
            transparency: r.transparency,
            shared_notes: r.shared_notes,
            equipment: r.equipment,
            image_url: r.image_url,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

/// Detail publik lewat view tersanitasi `shared_observation_logs`.
pub async fn get_shared_observation(
    pool: &PgPool,
    id: &str,
) -> DbResult<Option<SharedObservationLog>> {
    let row = db_err(
        sqlx::query_as::<_, SharedRow>(
            "select id::text as id, user_id::text as user_id, object_name, object_catalog_id, \
                    object_type, observed_at, location_name, latitude, longitude, \
                    bortle_scale, seeing, transparency, shared_notes, equipment, \
                    image_url, created_at, updated_at \
             from shared_observation_logs where id = $1::uuid",
        )
        .bind(id)
        .fetch_optional(pool)
        .await,
    )?;
    Ok(row.map(SharedObservationLog::from))
}

/// JWT-claims GUC agar `auth.uid()` di RPC SECURITY DEFINER mengenali pemanggil
/// pada koneksi langsung non-PostgREST (pola resmi Supabase untuk pooler).
async fn set_jwt_claims(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user_id: &str,
) -> DbResult<()> {
    let claims = serde_json::json!({ "sub": user_id, "role": "authenticated" }).to_string();
    db_err(
        sqlx::query("select set_config('request.jwt.claims', $1, true)")
            .bind(claims)
            .execute(&mut **tx)
            .await,
    )?;
    Ok(())
}

/// Bagikan observasi ke feed lewat RPC lama; mengembalikan post_id.
pub async fn share_observation(pool: &PgPool, user_id: &str, id: &str) -> DbResult<String> {
    let mut tx = db_err(pool.begin().await)?;
    set_jwt_claims(&mut tx, user_id).await?;
    let post_id: String = db_err(
        sqlx::query_scalar("select public.share_observation($1::uuid)::text")
            .bind(id)
            .fetch_one(&mut *tx)
            .await,
    )?;
    db_err(tx.commit().await)?;
    Ok(post_id)
}

/// Batalkan share (post feed ikut terhapus oleh RPC lama).
pub async fn unshare_observation(pool: &PgPool, user_id: &str, id: &str) -> DbResult<()> {
    let mut tx = db_err(pool.begin().await)?;
    set_jwt_claims(&mut tx, user_id).await?;
    db_err(
        sqlx::query("select public.unshare_observation($1::uuid)")
            .bind(id)
            .execute(&mut *tx)
            .await,
    )?;
    db_err(tx.commit().await)?;
    Ok(())
}

// ── Profile update & blocked ───────────────────────────────────────────────

pub struct ProfileUpdate {
    pub username: Option<String>,
    pub full_name: Option<String>,
    pub avatar_url: Option<String>,
    pub bio: Option<String>,
    pub location: Option<String>,
    pub website: Option<String>,
}

pub async fn update_profile(
    pool: &PgPool,
    user_id: &str,
    update: &ProfileUpdate,
) -> DbResult<Profile> {
    let result = sqlx::query_as::<_, ProfileRow>(
        "update profiles set username = $2, full_name = $3, avatar_url = $4, \
            bio = $5, location = $6, website = $7 \
         where id = $1::uuid \
         returning id::text as id, username, full_name, avatar_url, bio, location, \
                   website, role, verified, updated_at, created_at",
    )
    .bind(user_id)
    .bind(&update.username)
    .bind(&update.full_name)
    .bind(&update.avatar_url)
    .bind(&update.bio)
    .bind(&update.location)
    .bind(&update.website)
    .fetch_optional(pool)
    .await;
    match result {
        Ok(Some(row)) => Ok(Profile::from(row)),
        Ok(None) => Err(AppError::NotFound),
        Err(sqlx::Error::Database(db_err)) if db_err.code().as_deref() == Some("23505") => {
            Err(AppError::Validation("Username sudah dipakai.".into()))
        }
        Err(e) => {
            tracing::debug!(error = %e, "update profiles gagal");
            Err(AppError::Internal("db".into()))
        }
    }
}

#[derive(Debug, Serialize)]
pub struct BlockedEntry {
    pub blocked_user_id: String,
    pub username: Option<String>,
    pub avatar_url: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct BlockedRow {
    blocked_user_id: String,
    username: Option<String>,
    avatar_url: Option<String>,
    created_at: DateTime<Utc>,
}

pub async fn list_blocked(pool: &PgPool, user_id: &str) -> DbResult<Vec<BlockedEntry>> {
    let rows = db_err(
        sqlx::query_as::<_, BlockedRow>(
            "select b.blocked_user_id::text as blocked_user_id, p.username, p.avatar_url, b.created_at \
             from blocked_users b left join profiles p on p.id = b.blocked_user_id \
             where b.user_id = $1::uuid order by b.created_at desc",
        )
        .bind(user_id)
        .fetch_all(pool)
        .await,
    )?;
    Ok(rows
        .into_iter()
        .map(|r| BlockedEntry {
            blocked_user_id: r.blocked_user_id,
            username: r.username,
            avatar_url: r.avatar_url,
            created_at: r.created_at,
        })
        .collect())
}

pub async fn block_user(pool: &PgPool, user_id: &str, target_id: &str) -> DbResult<bool> {
    let result = db_err(
        sqlx::query(
            "insert into blocked_users (user_id, blocked_user_id) values ($1::uuid, $2::uuid) \
             on conflict do nothing",
        )
        .bind(user_id)
        .bind(target_id)
        .execute(pool)
        .await,
    )?;
    Ok(result.rows_affected() > 0)
}

pub async fn unblock_user(pool: &PgPool, user_id: &str, target_id: &str) -> DbResult<bool> {
    let result = db_err(
        sqlx::query(
            "delete from blocked_users where user_id = $1::uuid and blocked_user_id = $2::uuid",
        )
        .bind(user_id)
        .bind(target_id)
        .execute(pool)
        .await,
    )?;
    Ok(result.rows_affected() > 0)
}

// ── NASA favorites (`nasa_likes`, skema baseline lama) ────────────────────

#[derive(Debug, serde::Serialize)]
pub struct NasaLike {
    pub id: String,
    pub nasa_id: String,
    pub nasa_title: Option<String>,
    pub nasa_image: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct NasaLikeRow {
    id: String,
    nasa_id: String,
    nasa_title: Option<String>,
    nasa_image: Option<String>,
    created_at: DateTime<Utc>,
}

/// Toggle favorit; mengembalikan favorited_now. Unik(user_id, nasa_id) di DB.
pub async fn toggle_nasa_like(
    pool: &PgPool,
    user_id: &str,
    nasa_id: &str,
    title: Option<&str>,
    image: Option<&str>,
) -> DbResult<bool> {
    let existing: Option<(bool,)> = db_err(
        sqlx::query_as("select true from nasa_likes where user_id = $1::uuid and nasa_id = $2")
            .bind(user_id)
            .bind(nasa_id)
            .fetch_optional(pool)
            .await,
    )?;
    if existing.is_some() {
        db_err(
            sqlx::query("delete from nasa_likes where user_id = $1::uuid and nasa_id = $2")
                .bind(user_id)
                .bind(nasa_id)
                .execute(pool)
                .await,
        )?;
        Ok(false)
    } else {
        db_err(
            sqlx::query(
                "insert into nasa_likes (user_id, nasa_id, nasa_title, nasa_image) values ($1::uuid, $2, $3, $4)",
            )
            .bind(user_id)
            .bind(nasa_id)
            .bind(title)
            .bind(image)
            .execute(pool)
            .await,
        )?;
        Ok(true)
    }
}

pub async fn list_nasa_likes(pool: &PgPool, user_id: &str) -> DbResult<Vec<NasaLike>> {
    let rows = db_err(
        sqlx::query_as::<_, NasaLikeRow>(
            "select id::text as id, nasa_id, nasa_title, nasa_image, created_at \
             from nasa_likes where user_id = $1::uuid order by created_at desc",
        )
        .bind(user_id)
        .fetch_all(pool)
        .await,
    )?;
    Ok(rows
        .into_iter()
        .map(|r| NasaLike {
            id: r.id,
            nasa_id: r.nasa_id,
            nasa_title: r.nasa_title,
            nasa_image: r.nasa_image,
            created_at: r.created_at,
        })
        .collect())
}

// ── Search (Phase 7) ───────────────────────────────────────────────────────

/// Escape wildcard LIKE (`\`, `%`, `_`) agar kata pencarian diperlakukan literal;
/// query memakai `escape '\'`.
pub fn escape_like(needle: &str) -> String {
    let mut out = String::with_capacity(needle.len());
    for ch in needle.chars() {
        if matches!(ch, '\\' | '%' | '_') {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

fn like_pattern(needle: &str) -> String {
    format!("%{}%", escape_like(needle))
}

pub async fn search_posts(pool: &PgPool, needle: &str, limit: i64) -> DbResult<Vec<Post>> {
    let pattern = like_pattern(needle);
    let rows = db_err(
        sqlx::query_as::<_, PostRow>(
            "select id::text as id, user_id::text as user_id, title, content, image_url, \
                    category, observation_log_id::text as observation_log_id, created_at, updated_at \
             from posts \
             where title ilike $1 escape '\\' or content ilike $1 escape '\\' \
             order by created_at desc limit $2",
        )
        .bind(&pattern)
        .bind(limit)
        .fetch_all(pool)
        .await,
    )?;
    Ok(rows.into_iter().map(Post::from).collect())
}

pub async fn search_profiles(pool: &PgPool, needle: &str, limit: i64) -> DbResult<Vec<Profile>> {
    let pattern = like_pattern(needle);
    let rows = db_err(
        sqlx::query_as::<_, ProfileRow>(
            "select id::text as id, username, full_name, avatar_url, bio, location, \
                    website, role, verified, created_at, updated_at \
             from profiles \
             where username ilike $1 escape '\\' or full_name ilike $1 escape '\\' \
             order by username nulls last limit $2",
        )
        .bind(&pattern)
        .bind(limit)
        .fetch_all(pool)
        .await,
    )?;
    Ok(rows.into_iter().map(Profile::from).collect())
}

pub async fn search_shared_observations(
    pool: &PgPool,
    needle: &str,
    limit: i64,
) -> DbResult<Vec<SharedObservationLog>> {
    let pattern = like_pattern(needle);
    let rows = db_err(
        sqlx::query_as::<_, SharedRow>(
            "select id::text as id, user_id::text as user_id, object_name, object_catalog_id, \
                    object_type, observed_at, location_name, latitude, longitude, \
                    bortle_scale, seeing, transparency, shared_notes, equipment, \
                    image_url, created_at, updated_at \
             from shared_observation_logs \
             where object_name ilike $1 escape '\\' or shared_notes ilike $1 escape '\\' \
             order by observed_at desc limit $2",
        )
        .bind(&pattern)
        .bind(limit)
        .fetch_all(pool)
        .await,
    )?;
    Ok(rows.into_iter().map(SharedObservationLog::from).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn like_wildcards_are_escaped() {
        assert_eq!(escape_like("saturnus"), "saturnus");
        assert_eq!(escape_like("100%_x\\y"), r"100\%\_x\\y");
        assert_eq!(like_pattern("a%b"), r"%a\%b%");
    }
}
