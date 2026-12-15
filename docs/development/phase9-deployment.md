# Phase 9 (bagian deployment) — Docker & release web

Tanggal: 2026-12-15. (Phase 8 QA penuh menyusul; artefak deployment dibuat & teruji di sini.)

## Web release
- `dx build --release --platform web` sukses: wasm **1,9 MB** (403 KB brotli)
  vs debug 67 MB.
- Bug release-only ditemukan & diperbaiki: atribut `key:` rsx memindahkan String
  sehingga closure berikutnya borrow-of-moved (5 titik: feed, notifikasi, blocked,
  EPIC, EONET) — sekarang `key` memakai salinan khusus. Debug tidak menangkap ini.

## Artefak
| File | Isi |
|---|---|
| `Dockerfile` | Server Axum multi-stage: `rust:1` builder -> debian-slim non-root, 142 MB |
| `Dockerfile.web` | dx 0.6.3 + target wasm di builder -> nginx:alpine, 107 MB |
| `docker/nginx.conf` | SPA fallback; aset ber-hash immutable 1y; index no-store |
| `docker-compose.yml` | db (postgres:16-alpine + init) -> server (8080) -> web (8081) |
| `docker/init/01-stubs.sql` | Stub auth/extensions/publication untuk Postgres polos |
| `docker/init/02-apply-migrations.sh` | Terapkan 16 migration (pg_cron hanya gagal di Postgres polos) |
| `docker/init/03-sqlx-seed.sql` | Baris `_sqlx_migrations` ter-generate (SHA384 cocok file) agar server tidak menerapkan ulang |
| `.dockerignore` | target/dist/.git/docs/.opencode tidak masuk konteks |

## Verifikasi (terbukti dieksekusi)
- `docker build` server: sukses 142 MB; `docker build -f Dockerfile.web`: sukses 107 MB.
- Plugin `docker compose` **tidak ada** di mesin ini — stack setara dijalankan manual
  via jaringan docker (`shdb`+`shsrv`): init db membuat 16 tabel + 16 baris seed,
  server container terhubung ("migration diterapkan" dari sqlx), `/health` 200,
  dan **rangkaian uji sosial lengkap 18 asersi PASS** melawan image container.
- Image web: `/` 200, wasm 200 (1.946.014 B), fallback SPA `/feed` 200.
- `cargo test --workspace` 56 passed; clippy `-D warnings` + fmt bersih (setelah fix key).

## Catatan produksi
- Di Supabase asli: jangan pakai service `db` compose — set `DATABASE_URL` ke
  pooler Supabase dan lewati `docker/init` (pg_cron tersedia di sana, migration
  berjalan normal lewat sqlx saat server pertama naik).
- Secret compose default (`dev-only-change-me`) wajib diganti; `SUPABASE_JWT_SECRET`
  hanya untuk proyek HS256 lama, proyek RS256 cukup `SUPABASE_URL`.
- `03-sqlx-seed.sql` harus di-generate ulang setiap ada migration baru
  (checksum SHA384 isi file) — skrip generator ada di riwayat sesi; otomatisasi CI = Phase 8.
- Backup/monitoring produksi belum dikonfigurasi (di luar artefak ini).
