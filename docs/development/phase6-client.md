# Phase 6 (bagian klien) — Halaman Dioxus

Tanggal: 2026-12-15. Melanjutkan phase6-observations.md (API).

## api-client ditambah
Bearer token opsional di `ApiClient` (`with_token`), helper `send_json`
(GET/POST/PUT/DELETE, pesan error server `{"error":...}` diekstrak jadi teks),
dan method: feed, create_post, toggle_like, comments, follow, profile,
update_profile, bookmarks, notifications (+read/read-all), observations
CRUD + share/unshare + shared publik, preferences, blocked/unblocked,
upload_image (multipart). Tipe bersama dari `stellarhub-models`.

## Halaman web baru (`apps/web/src/pages/`)
- `feed.rs` — compose post + daftar feed (FeedPostCard) + like toggle + restart resource.
- `observations.rs` — form buat observasi, daftar milik sendiri, share/unshare,
  hapus, pratinjau publik (menampilkan apakah koordinat disembunyikan).
- `account.rs` — Masuk (token), Notifikasi (tandai dibaca/semua),
  Profil (lookup publik + edit nama sendiri), Pengaturan (tema dark/light,
  toggle notifikasi NASA, daftar & buka blokir).
- `main.rs` — Nav lengkap, halaman Sky kini dari `GET /api/sky/events`
  (bukan placeholder), Session context (token hanya di memori).

## Verifikasi
- `cargo test --workspace`: **52 passed** (api-client 7, astronomy 8, models 3, server 30, ui 4).
- `cargo clippy -D warnings`, `fmt --check`, `cargo check --workspace`: bersih.

## Sengaja belum (jujur)
- UI **tidak terverifikasi visual**: `dx serve` + target WASM belum ada di mesin ini
  (compile native lolos; runtime WASM belum pernah dijalankan).
- Login email/password (Supabase Auth REST dari klien) belum ada — halaman Masuk
  menerima JWT tempel yang diverifikasi server.
- Base URL API hardcode `http://localhost:8080` di `api_client()` — konfigurasi deploy Phase 9.
- Token tidak persisten (hilang saat refresh) — penyimpanan aman adalah keputusan ADR lanjutan.
- Halaman EPIC/EONET explorer, search global, komentar inline di feed: berikutnya.
