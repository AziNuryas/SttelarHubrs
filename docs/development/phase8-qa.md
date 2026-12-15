# Phase 8 — QA: E2E konsolidasi, audit keamanan & dependensi, performa

Tanggal: 2026-12-15.

## Gerbang otomatis (`scripts/ci-local.sh` — PASS penuh)
`cargo fmt --check` · `clippy -D warnings` · `cargo test --workspace` (**58 passed**:
server 35, astronomy 8, api-client 8, models 3, ui 4) · cek native web ·
cek **release wasm32** (menangkap bug rsx `key:` yang hanya muncul di release) ·
`cargo audit` dengan dua ignore beralasan (di bawah).

## E2E di repo (`tests/e2e_all.py`)
Satu skrip menjalankan seluruh alur terhadap server+DB nyata:
sosial, observasi+share, favorit+search, settings/blocked, upload, CORS.
Hasil di stack docker (image server hasil `docker build`): **42 asersi PASS**.
Cara menjalankan: `tests/README.md`.

## Temuan keamanan selama QA (sudah diperbaiki)
1. **CORS belum ada** — UI web (origin lain) pasti terblokir browser untuk
   request ber-Authorization. Ditambah `CorsLayer` allowlist dari `CORS_ORIGIN`
   (default origin dev) + test preflight. Tanpa layer ini Phase 6 client tidak
   benar-benar bisa dipakai di browser.
2. **Body upload tanpa batas** — `field.bytes()` bisa memakan memori tak terbatas.
   Ditambah `RequestBodyLimitLayer` 6 MB pada route upload (413), diuji E2E
   (klien mengalami putus koneksi di tengah upload — perilaku benar).
3. **Wildcard LIKE pada search** — `%`/`_` dari pengguna berperilaku wildcard.
   Ditambah `escape_like` + klausa `escape '\'` di ketiga query search + unit test.

## Audit dependensi (`cargo audit`, 361 crate)
- `libsqlite3-sys` RUSTSEC-2026-0459 & `rsa` RUSTSEC-2023-0071: **keduanya hanya
  ada di lockfile** via backend opsional SQLx (`sqlx-sqlite`/`sqlx-mysql`) yang
  tidak pernah ter-link ke biner kita (fitur `postgres` saja; diverifikasi
  `cargo tree` tidak mengandung keduanya). Diabaikan secara eksplisit di
  `scripts/ci-local.sh` dengan alasan ini.
- `chrono` unmaintained (warning RUSTSEC-2026-0543): diterima; tidak ada jalur
  upgrade — kandidat migrasi `jiff` dicatat untuk masa depan.

## Performa dasar
- Server container, `GET /health` lokal: n=100, **median 0,38 ms**, p95 1,26 ms.
- Web release wasm 1,9 MB (brotli 403 KB) — lihat phase9-deployment.md.

## Sisa risiko yang diketahui (bukan temuan baru)
- Uji visual browser/responsif belum dilakukan (butuh `dx serve` + mata manusia).
- Live-call NASA & Supabase Storage asli belum teruji runtime (kredensial).
- Rate limiter NASA masih in-memory per instance; Redis untuk multi-instance = ops lanjutan.
- Realtime masih polling sampai SSE dikerjakan.
