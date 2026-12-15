# Audit Fitur — StellarHUB (lama) -> StellarHub 2.0

Status: ADA = terbukti di kode. PARSIAL = ada tapi perlu inventaris ulang saat implementasi.
BARU = tidak ada di lama (program baru di Rust), meski disebut di master plan.

| Modul | Status lama | Bukti | Keputusan 2.0 |
|---|---|---|---|
| Authentication (email) | ADA | `login/`, `register/`, `forgot-password/`, callback | Rewrite di Axum+crypt; sesi JWT/cookie via API |
| OAuth Google/GitHub | ADA | `login/page.tsx` `signInWithOAuth(google/github)` | Porting sebagai flow OAuth Supabase/Auth |
| Session refresh | ADA | `middleware.ts` (refresh saja, tanpa guard) | Guard rute di Axum + Dioxus router |
| Profile init | ADA | trigger `handle_new_user` + callback | Tetap trigger/migration + service Axum |
| NASA APOD | ADA | `/api/nasa/apod`, `components/nasa/*`, `lib/nasa/client.ts` | Porting: proxy+cache+stale fallback |
| NASA EPIC | **BARU** | grep `epic` di app/components/lib: **0 hasil** (hanya hostname di next.config) | Fitur baru Phase 4 |
| NASA EONET | **BARU** | grep `eonet`: **0 hasil** | Fitur baru Phase 4 |
| Explore (berita/event) | ADA | `app/explore/page.tsx` (911 baris), `ExploreCard` | Rewrite; sumber data diverifikasi ulang |
| Astronomy Feed | ADA | `app/feed/page.tsx` (1289 baris) | Rewrite komponen kecil di Dioxus |
| Posts + gambar multi | ADA | `post_images`, upload `images` bucket | Tetap; validasi upload di Axum |
| Comments | ADA | insert `comments` di feed | Tetap; inventaris kolom dari DB prod |
| Likes (post) | ADA | tabel `likes` di feed | Tetap |
| Likes NASA (favorites) | ADA | `nasa_likes` + policies di core schema | Tetap |
| Follow/Unfollow | ADA | `follows` (follower_id/following_id) | Tetap; skema harus dibuat (belum di migrations) |
| Bookmarks | ADA | `bookmarks` (post_id, bookmark_type) | Tetap; skema harus dibuat |
| Block user | ADA | `blocked_users` (.from) | Tetap; skema harus dibuat |
| User preferences | ADA | `user_preferences` (.from) | Tetap; skema harus dibuat |
| Trending hashtags | ADA | RPC `get_trending_hashtags` (tidak ada di migrations!) | Buat ulang fungsi/migration |
| Notifications | ADA | tabel + realtime + halaman khusus | Tetap; realtime via SSE/WebSocket Axum |
| Sky Events | ADA | `lib/sky/events.ts` via `astronomy-engine`, `meteor-showers.ts` | Porting algoritme ke crate `astronomy` |
| Sky Reminders | ADA | `sky_event_reminders` + scheduler pg_cron `fire_*` | Tetap; scheduler di DB/server |
| Observation Logs | ADA | `observation_logs` + form + validasi + test (.mjs) | Porting logika validasi/privasi |
| Share Observation | ADA | RPC `share_observation`/`unshare_observation`, view `shared_observation_logs` | Tetap dengan guard trigger yang sama |
| Translate konten | ADA | `/api/translate` DeepL->MyMemory | Porting service |
| Dark/Light theme | ADA | `ThemeContext`, token `[data-theme="light"]` | Design system Dioxus |
| Settings | ADA (raksasa) | `settings/page.tsx` 2430 baris; ganti password verifikasi lama, delete account | Pecah per sub-halaman |
| Admin | PARSIAL | `is_admin()` + `role='admin'` + policy delete post; tidak ada halaman admin terpisah ditemukan | Putuskan di Phase 5 |
| Search global | PARSIAL | search lokal explore/feed; belum ada pencarian global terpadu | Fitur 2.0 (modul Search) |
| Landing `/` | ADA | `app/page.tsx` 809 baris + GSAP | Rewrite Dioxus sesuai design system |

## Implikasi urutan

1. Yang diporting persis perilakunya: APOD cache/stale, translate fallback,
   observation privacy (view tersanitasi), notification insert policy.
2. Yang harus dibuat skemanya dulu sebelum kode: semua tabel bertanda
   "skema harus dibuat" di audit database.
3. EPIC/EONET/search global = scope baru; jangan dianggap porting.
