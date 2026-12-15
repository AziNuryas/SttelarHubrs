# Phase 6 — Observation System + Settings API + Upload

Tanggal: 2026-12-15.

## Selesai & terverifikasi live

| Endpoint | Perilaku |
|---|---|
| `POST/GET /api/observations` (auth) | Buat/list milik sendiri; validasi: nama objek wajib, koordinat berpasangan & range, `share_exact_location` butuh koordinat, Bortle 1–9, tanggal ISO 8601 |
| `GET/PUT/DELETE /api/observations/{id}` (auth) | CRUD milik sendiri (orang lain = 404). **Edit saat ter-share ditolak 400** dengan pesan jelas — trigger DB memang melarang mutasi log ber-post_id di luar RPC share |
| `GET /api/observations/shared/{id}` (publik) | Lewat view tersanitasi: tanpa `private_notes`, koordinat null kecuali opt-in |
| `POST /api/observations/{id}/share` / `/unshare` (auth) | RPC lama `share_observation`/`unshare_observation` dipanggil dalam transaksi dengan GUC `request.jwt.claims` diset dari user terautentikasi (pola Supabase untuk koneksi langsung) |
| `GET/PUT /api/settings/preferences` (auth) | Tema dark/light + notif NASA; belum ada baris -> default dark |
| `PUT /api/profile` (auth) | Merge aman: username tervalidasi + konflik unik = 400; role/verified tidak bisa diubah lewat sini |
| `GET/POST/DELETE /api/blocked[/{user_id}]` (auth) | Daftar/blokir/unblokir; blokir diri = 400, target tak ada = 404 |
| `POST /api/uploads/images` (auth, multipart) | Field `file`: sniffing magic bytes (PNG/JPEG/GIF/WebP), maks 5 MB (413), lalu PUT ke Supabase Storage bucket `images` path `user_id/uuid.ext` pakai service-role (server saja) |

Model baru di `crates/models`: `ObservationLog`, `SharedObservationLog`.

## Verifikasi
- Unit: `cargo test --workspace` **49 passed** (server 30), clippy `-D warnings` + fmt bersih.
- Live E2E (Postgres 16 docker, stub `auth.uid()` membaca GUC seperti Supabase asli,
  server asli + JWT asli): **21 asersi PASS** — termasuk share RPC membuat post feed,
  view publik menyembunyikan koordinat & private_notes, unshare menghapus akses publik,
  upload PNG tanpa config storage = 503, upload non-gambar = 400.

## Sengaja belum
- Upload sukses ke Supabase Storage asli belum diuji live (tidak ada `SUPABASE_URL` +
  service-role key runtime di sesi ini) — jalur validasi & 503 teruji, jalur PUT belum.
- UI Dioxus: form observasi, feed/profil/settings, upload dari klien — berikutnya (api-client method sosial/observasi belum dibuat).
- Realtime SSE notifikasi masih polling (Phase 5).
- EXIF tidak diekspos/diolah (kolom ada di DB, tidak dipilih repository).
