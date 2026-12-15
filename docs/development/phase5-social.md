# Phase 5 — Social Platform (API selesai, client menyusul)

Tanggal: 2026-12-15.

## Selesai & terverifikasi live

Arsitektur: `server/src/repositories.rs` (SQLx, cast UUID eksplisit,
cek kepemilikan di SQL) + `server/src/handlers/social.rs` (tipis:
validasi -> repo -> JSON) + extractor `AuthUser` (JWT terverifikasi).

| Endpoint | Perilaku |
|---|---|
| `GET /api/feed` (auth) | Post terbaru + penulis, like/comment count, `liked_by_me`; pagination limit/offset ter-clamp |
| `POST /api/feed` (auth) | 201; konten wajib <=5000 char; judul default 80 char pertama (sama seperti lama) |
| `GET /api/posts/{id}` (publik) | Detail post untuk tautan share |
| `DELETE /api/posts/{id}` (auth) | Pemilik boleh; admin (`profiles.role`) boleh moderasi; lain = 404 |
| `POST /api/posts/{id}/like` (auth) | Toggle; like baru membuat notifikasi ke penulis |
| `GET/POST /api/posts/{id}/comments` (auth) | Komentar + notifikasi ke penulis post |
| `DELETE /api/comments/{id}` (auth) | Hanya pemilik komentar |
| `POST /api/users/{id}/follow` (auth) | Toggle; follow-diri = 400; notifikasi follow |
| `GET /api/profile/{username}` (publik) | Profil + stats followers/following/posts |
| `GET /api/bookmarks`, `POST /api/bookmarks/{post_id}` (auth) | Daftar & toggle bookmark post |
| `GET /api/notifications` (auth) | Milik sendiri, terbaru dulu |
| `POST /api/notifications/read-all`, `/:id/read`, `DELETE /:id` (auth) | Tandai baca/hapus milik sendiri; milik orang = 404 |

## Verifikasi
- Unit: `cargo test --workspace` **43 passed** (server 24), clippy `-D warnings` bersih, fmt bersih.
- Live E2E (Postgres 16 docker + stub Supabase + server asli + JWT HS256 asli):
  **18 asersi PASS** — feed tanpa token 401, create/list post, toggle like 3x,
  komentar, follow (+self 400), notifikasi like+comment+follow, read-all,
  bookmark, profil publik followers=1, hapus post orang lain 404 vs sendiri 200.
- Catatan perilaku: unlike lalu like lagi mengirim notifikasi like kedua
  (teramati saat uji; konsisten dengan toggle lama).

## Sengaja belum
- klien Dioxus (halaman feed/profil/notifikasi) — api-client method sosial menyusul bersama UI Phase 6.
- Realtime SSE/WebSocket pengganti Supabase Realtime — polling daftar notifikasi dulu; SSE = tugas lanjutan.
- Upload gambar post (validasi magic-byte di Axum) — bersama settings/observasi Phase 6.
- like_count/comment_count di daftar bookmark = 0/0 (belum dihitung ulang).
- RLS tetap lapis kedua di DB; di produksi koneksi server memakai role khususnya sendiri.
