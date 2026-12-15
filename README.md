# StellarHub 2.0

Platform komunitas astronomi lintas platform — **rewrite berbasis Rust**
dari StellarHub lama (Next.js + Supabase) berdasarkan audit menyeluruh
di `docs/audit/`.

- **UI:** Dioxus (web WASM, desktop, mobile) + design system sendiri
- **Backend:** Axum + Tokio + SQLx
- **Data:** PostgreSQL Supabase dipertahankan (Auth, Storage, RLS, migrations)
- **Target:** Web · Desktop · Android · iOS

Repo lama: https://github.com/AziNuryas/StellarHub (Next.js) — repo ini
menulis ulang arsitekturnya, bukan menyalin kodenya.

## Status pengembangan

| Fase master plan | Status |
|---|---|
| 0 Audit repo/fitur/DB/keamanan/UI | ✅ `docs/audit/` |
| 1 PoC Dioxus + Axum | ✅ server `/health`, web build |
| 2 Foundation (workspace, models, config, auth JWT, migrations sosial, CI) | ✅ |
| 3 Design system (token + 10 komponen, skill ui-ux-pro-max) | ✅ |
| 4 Core astronomy (APOD+cache, EPIC/EONET baru, sky events, search, favorit) | ✅ (ephemeris presisi belum) |
| 5 Social platform API (feed/post/komentar/like/follow/bookmark/notifikasi) | ✅ |
| 6 Observation system (privat-first, share ke feed, upload gambar) + klien web | ✅ |
| 7 Cross-platform (web release, desktop jalan, mobile host-check) | ✅ sebagian (Android/iOS butuh SDK) |
| 8 QA (E2E di repo, audit dependensi, perbaikan CORS/body-limit/LIKE) | ✅ |
| 9 Deployment (Dockerfile server+web, compose, nginx) | ✅ artefak teruji |

Detail tiap fase: `docs/development/phase*.md`. Keputusan arsitektur:
`docs/decisions/adr/`.

## Arsitektur singkat

```
Dioxus apps (web/desktop/mobile)
   │  crates/ui (design system) · crates/api-client (HTTP + JWT)
   ▼
Axum server ── SQLx ── PostgreSQL Supabase (RLS tetap aktif sebagai lapis kedua)
   │
   ├── NASA APOD/EPIC/EONET (proxy + cache apod_cache + stale fallback)
   └── crates/astronomy (meteor showers, fase bulan, sky events)
```

Keputusan kunci hasil audit lama: semua akses database lewat Axum
(bukan client langsung ke PostgREST), JWT diverifikasi server
(RS256/JWKS atau HS256), observasi privat-first dengan view publik
tersanitasi, dan 7 tabel sosial yang dulu hanya ada di DB produksi
kini punya migration resmi.

## Struktur folder

```
apps/web          aplikasi Dioxus web (dx build)
apps/desktop      aplikasi desktop (crate terpisah dari workspace)
apps/mobile       aplikasi mobile (crate terpisah; build butuh SDK platform)
crates/ui         design system (token + komponen)
crates/models     model domain bersama (serde)
crates/api-client klien HTTP API untuk semua aplikasi Dioxus
crates/astronomy  perhitungan astronomi (port lib/sky lama)
server/           API Axum (handlers, repositories, integrations NASA)
migrations/       baseline lama + migration sosial baru (16 file)
docker/           init Postgres lokal untuk compose
tests/            E2E Python (tests/e2e_all.py) + panduan
scripts/          ci-local.sh (gerbang fmt/clippy/test/wasm/audit)
docs/             audit, arsitektur, desain, development, ADR
```

## Menjalankan lokal

Prasyarat: Rust stable, PostgreSQL (atau Supabase), Python 3 untuk E2E.

```bash
cp .env.example .env   # isi DATABASE_URL, SUPABASE_JWT_SECRET/URL, NASA_API_KEY
cargo run -p stellarhub-server          # API di :8080, /health untuk cek
```

Web (butuh `dioxus-cli` 0.6 + target wasm32 via rustup):

```bash
cd apps/web && dx serve                 # http://localhost:8080 (portal dx)
# atau build statis:
dx build --release --platform web       # output: target/dx/stellarhub-web/release/web/public
```

Desktop Linux (butuh webkit2gtk-4.1 + libxdo):

```bash
cd apps/desktop && cargo run
```

Docker (server + web + Postgres lokal): `docker compose up --build`
(web di :8081, API di :8080). Di produksi, arahkan `DATABASE_URL`
ke Supabase dan jangan pakai service `db` lokal — lihat
`docs/development/phase9-deployment.md`.

## Environment variables (server)

Lihat `.env.example` untuk daftar lengkap. Ringkas: `PORT`,
`DATABASE_URL`, `SUPABASE_URL`, `SUPABASE_JWT_SECRET` (HS256 lama saja),
`SUPABASE_SERVICE_ROLE_KEY`, `NASA_API_KEY`, `DEEPL_API_KEY`,
`CORS_ORIGIN`. Tidak ada secret yang boleh masuk repo.

## Pengujian

```bash
sh scripts/ci-local.sh     # fmt + clippy (-D warnings) + test + cek wasm + cargo audit
python3 tests/e2e_all.py   # E2E melawan server+DB hidup (tests/README.md)
```

## Lisensi

MIT — lihat `LICENSE`.
