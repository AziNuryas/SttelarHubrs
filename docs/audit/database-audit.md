# Audit Database — StellarHub 2.0

Basis: 12 file `supabase/migrations/` lama + 114 panggilan `.from()` di kode.
Status: **TERCATAT** = ada di migrations. **HILANG** = dipakai kode, tidak ada DDL di repo
(berasal dari DB produksi lama) -> wajib dibuat migration baru sebelum kode Rust jalan.

## 1. Tabel TERCATAT di migrations

| Tabel | PK / unik | FK penting | Isi kunci |
|---|---|---|---|
| `profiles` | id=auth.users.id, username unik | -> auth.users cascade | username, full_name, avatar_url, bio, location, website, role('user'/'admin') |
| `posts` | id uuid | user_id->profiles cascade; observation_log_id unik->observation_logs cascade (mig. terpisah) | title, content, image_url, category |
| `nasa_likes` | unik(user_id,nasa_id) | user_id->profiles cascade | nasa_id, nasa_title, nasa_image |
| `notifications` | id | user_id->auth.users cascade (penerima), actor_id->auth.users set null | type(like/comment/follow/sky_event/reminder), post_id, comment_id, message, is_read |
| `sky_event_reminders` | unik(user_id,event_key) | user_id->auth.users cascade | kind, title, event_at, remind_at, sent_at |
| `observation_logs` | id, post_id unik | user_id->auth.users cascade | object_name, observed_at, lat/long berpasangan, share_exact_location, bortle 1-9, visibility private/shared, exif jsonb |
| `apod_cache` | cache_key PK | — (service_role saja) | payload jsonb, fetched_at |

View: `shared_observation_logs` (security_invoker=false) — koordinat null kecuali
`share_exact_location`; tidak pernah mengekspos `private_notes`/`exif`.

## 2. Tabel HILANG dari migrations (bukti kode, kolom inferensi)

| Tabel | Kolom terbukti dari kode | Relasi inferensi |
|---|---|---|
| `follows` | follower_id, following_id (+join `follows_follower_id_fkey`) | keduanya -> profiles.id |
| `likes` | id, post_id, user_id | post_id->posts, user_id->profiles; unik(post_id,user_id) disarankan |
| `comments` | id, post_id, user_id, content, created_at | -> posts, -> profiles |
| `post_images` | id, post_id, url, order_index | post_id->posts cascade |
| `bookmarks` | post_id, user_id, bookmark_type('post') | -> posts, -> profiles |
| `blocked_users` | user_id, blocked_user_id | keduanya -> profiles |
| `user_preferences` | id, user_id, theme, notif_nasa_updates, updated_at (+ field lain via spread `...preferences`) | user_id unik -> profiles |
| RPC `get_trending_hashtags(limit_count)` | dipakai feed sidebar | fungsi SQL belum ada di repo |

Drift kolom: kode insert `profiles.verified` (callback OAuth & register) tetapi kolom
tidak ada di skema migrations -> di DB bersih insert gagal. Putuskan: tambah kolom
`verified boolean default false` atau hapus dari kode baru. Rekomendasi: tambah.

## 3. ERD (ringkas)

```mermaid
erDiagram
  profiles ||--o{ posts : owns
  profiles ||--o{ nasa_likes : saves
  profiles ||--o{ likes : gives
  profiles ||--o{ comments : writes
  profiles ||--o{ follows : "follower_id / following_id"
  profiles ||--o{ bookmarks : saves
  profiles ||--o{ blocked_users : "user_id / blocked_user_id"
  profiles ||--o{ user_preferences : has
  posts ||--o{ comments : has
  posts ||--o{ likes : has
  posts ||--o{ post_images : has
  posts ||--o| observation_logs : "shared_from (observation_log_id)"
  profiles ||--o{ notifications : "user_id penerima, actor_id pelaku"
  profiles ||--o{ sky_event_reminders : has
  profiles ||--o{ observation_logs : owns
```

## 4. Index, trigger, fungsi

- Index tercatat: `posts(created_at desc)`, `posts(user_id)`, GIN fulltext `posts.content`,
  `notifications(user_id,created_at desc)` + partial unread,
  `sky_event_reminders(remind_at) where sent_at is null`,
  `observation_logs(user_id,observed_at)` + partial shared.
- Trigger: `updated_at` (posts/profiles), `on_auth_user_created -> handle_new_user()`,
  guard `observation_logs` & `posts.observation_log_id` (hanya RPC share boleh set),
  guard visibilitas observasi.
- Fungsi/RPC: `is_admin()`, `handle_new_user()`, `share_observation(log_id)`,
  `unshare_observation(log_id)`, scheduler `fire_sky_event_reminders()` (pg_cron).
- Realtime: `notifications` masuk publication `supabase_realtime` (replica identity full).

## 5. RLS (7 tabel enable, 23 policy di migrations)

- `profiles`: publik baca; update/insert/delete hanya pemilik; update kolom dibatasi grant.
- `posts`: publik baca; insert/update/delete pemilik; admin boleh delete (`is_admin()`).
- `nasa_likes`,`notifications`,`sky_event_reminders`,`observation_logs`: hanya pemilik
  (notifikasi insert: actor != penerima; sistem actor null hanya ke diri sendiri).
- `apod_cache`: revoke semua dari anon/authenticated; hanya service_role.
- Tabel HILANG (bagian 2): kebijakan aslinya **tidak terdokumentasi di repo** —
  harus ditulis baru mengikuti pola di atas, bukan diasumsikan "semua bisa".

## 6. Storage

- Bucket `images`: upload post & avatar, dibaca via URL publik `getPublicUrl`.
- Avatar fallback eksternal: `api.dicebear.com`, `ui-avatars.com`.
- Migration bucket/policy tidak ada di repo -> buat ulang: publik baca,
  insert hanya pemilik dengan prefix path `user_id/...`, validasi tipe & ukuran di Axum.

## 7. Daftar migration yang harus dibuat (Phase 2)

1. `create_social_core`: `follows`, `likes`, `comments`, `post_images`, `bookmarks`,
   `blocked_users`, `user_preferences` + index + RLS + grant minimal.
2. `add_profiles_verified` (atau konfirmasi drop dari kode).
3. `create_trending_hashtags_rpc`.
4. `create_images_bucket` policies (bila bucket dikelola via SQL/migration).
5. Baseline ulang dari 12 migrations lama — verifikasi urutan & guard `if not exists`.
