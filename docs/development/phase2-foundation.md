# Phase 2 — Foundation (selesai)

Tanggal: 2026-12-15.

## Yang dikerjakan

| Komponen | Lokasi | Isi |
|---|---|---|
| Shared models | `crates/models` | Profile, Post, Comment, PostLike, Follow, PostImage, Bookmark, BlockedUser, UserPreferences, Notification (+ konstanta type). 3 unit test. |
| API client | `crates/api-client` | `ApiClient` (reqwest/rustls), `health()`, error Transport/Http/Decode terpisah. 2 unit test. |
| Konfigurasi | `server/src/config.rs` | `Config::from_env/from_getter`, Debug teredaksi (secret tidak pernah tercetak). `.env.example` baru. |
| Error handling | `server/src/error.rs` | `AppError` -> JSON `{"error":...}`, pesan internal tidak bocor ke klien. |
| Auth architecture | `server/src/auth.rs` + ADR-001 | Tipe `Claims`, ekstraksi Bearer, verifikasi JWT (RS256/JWKS + HS256), guard `GET /api/auth/me`. |
| Database access | `server/src/db.rs` | Pool SQLx opsional dari `DATABASE_URL` (timeout 5s), `sqlx::migrate!("../migrations")`, jalan tanpa DB bila URL kosong/gagal. |
| Migrations | `migrations/` | Baseline lama 12 file disalin dari repo lama + 4 baru: social core, `profiles.verified`, RPC trending hashtags, bucket images policies. |
| CI | `.github/workflows/ci.yml` | fmt --check, clippy -D warnings, cargo test workspace, check web/ui. |

## Verifikasi (terbukti dieksekusi)

- `cargo fmt --all -- --check` — bersih.
- `cargo clippy --workspace --all-targets -- -D warnings` — bersih.
- `cargo test --workspace` — **14 passed** (server 9, models 3, api-client 2).
- SQL diuji di Postgres 16 docker + stub Supabase (role anon/authenticated/service_role, schema auth, publication realtime):
  - 12 migration lama: 0 error, kecuali jadwal pg_cron (tidak ada di Postgres polos; di Supabase tersedia).
  - 4 migration baru: **0 error**.
  - Smoke test: trigger profil, insert post/follow/like/comment/preferences OK;
    `get_trending_hashtags(5)` benar; duplikat like ditolak unique constraint;
    `profiles.verified` default false. Container uji sudah dihapus.

## Sengaja belum (bukan dianggap selesai)

- ~~Verifikasi JWT/JWKS Supabase~~ SELESAI setelah Phase 2: `auth.rs` kini
  memverifikasi RS256 via JWKS (`{SUPABASE_URL}/auth/v1/.well-known/jwks.json`,
  cocok `kid`) dan HS256 via `SUPABASE_JWT_SECRET`; audience `authenticated`
  wajib, issuer divalidasi bila URL diset. `/api/auth/me` balas 200 hanya
  untuk token valid. Test: token valid diterima, secret salah & expired ditolak,
  tanpa token 401. Total test workspace naik 14 -> 17, clippy `-D warnings` bersih.
- Query domain lewat SQLx (repository per fitur) — Phase 4+.
- Realtime pengganti Supabase (SSE/WebSocket) — Phase 5.
- Build WASM via `dx` — menunggu toolchain (lihat poc-phase1.md).
