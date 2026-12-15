# StellarHub 2.0 — Spec Ringkas

Sumber: Master Audit & Development Plan dari pemilik proyek (Dioxus + Axum + PostgreSQL/Supabase, target Web/Desktop/Android/iOS).

## Keputusan inti
- UI: Dioxus (web renderer web; desktop/mobile WebView adapter)
- Backend: Axum + Tokio + SQLx + Serde + Tower + Tracing + Validator
- DB: PostgreSQL Supabase dipertahankan (Auth, Storage, RLS, migrations)
- Bahasa utama: Rust, shared logic dipisah dari platform-specific code

## Koreksi dari audit proyek lama (`/home/einsteinn/Proyek/StellarHUB`)
Hasil cek kode nyata, bukan asumsi plan:
- Yang terbukti ada: Auth Supabase, NASA APOD proxy+cache (`apod_cache`), translate DeepL/MyMemory, feed/posts/likes/comments/follows/bookmarks, notifications realtime, sky events + reminders (`astronomy-engine`), observation_logs + share ke feed.
- NASA EPIC/EONET: di proyek lama hanya ada hostname di `next.config.ts`, **belum ada implementasi explorer** — masuk sebagai fitur baru Phase 4, bukan porting.
- Tabel dipakai kode tapi belum ada di migrations lama: `follows`, `likes`, `comments`, `post_images`, `bookmarks`, `blocked_users`, `user_preferences`, RPC `get_trending_hashtags`, kolom `profiles.verified` (dipakai kode, tidak ada di skema).
- Rate limiter lama in-memory per instance — di Rust targetkan Tower + Redis bila multi-instance.

## Phase (dari master plan)
0 Audit -> 1 PoC Dioxus/Axum -> 2 Foundation workspace -> 3 Design system -> 4 Core astronomy (APOD/EPIC/EONET+cache) -> 5 Social -> 6 Observations -> 7 Cross-platform -> 8 QA -> 9 Deployment

## Prioritas
P0: audit, PoC, backend foundation, auth, design system.
P1: dashboard, NASA, feed, profile, observations.
P2: notifications, reminders, search.
P3: desktop/mobile, AI.

## Kriteria selesai per modul
Unit+integration test, validasi input, error handling, logging, tanpa secret hardcoded, RLS untuk tabel sensitif, UI punya loading/error/empty state, perubahan DB via migration.
