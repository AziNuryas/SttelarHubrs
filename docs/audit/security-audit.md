# Audit Keamanan — StellarHUB (lama) -> target Rust

## OK (pertahankan perilakunya di Rust)

| Area | Bukti lama | Target |
|---|---|---|
| Service role tidak ke klien | `SUPABASE_SERVICE_ROLE_KEY` hanya di route server + APOD cache; ada test yang melarang `NEXT_PUBLIC_...SERVICE_ROLE` | Axum server saja; Dioxus tidak pernah memegang key |
| Validasi redirect | `lib/auth/safe-redirect.mjs` + test; callback menolak open redirect `//host` | Porting: allowlist path relatif saja |
| Ganti password | verifikasi password lama dulu (`password-change.mjs`+test) | Service Axum dengan verifikasi sama |
| Hapus akun | sesi wajib + teks konfirmasi + admin API server | Endpoint terproteksi, konfirmasi, audit log |
| APOD resilience | timeout+retry, stale cache, 429 tidak diteruskan mentah | Sama di Axum; header cache eksplisit |
| Translate policy | body maks 32KB, validasi payload, rate-limit beda user/IP | `validator` + Tower rate-limit |
| Notifikasi insert | policy: actor != penerima; sistem hanya ke diri sendiri | Tetap di DB + cek ulang di service |
| Observasi privat | view tersanitasi; guard trigger RPC-only | Tetap persis; koordinat opt-in |
| XSS dari konten | tidak ditemukan `dangerouslySetInnerHTML` | Dioxus escape default; tetap dilarang raw HTML user |
| SQL injection | akses lama via PostgREST builder (terparameterisasi) | SQLx query terparameterisasi, larang format string SQL |

## RISIKO / HARUS DIPERBAIKI di Rust

1. **Cache user di localStorage** (`stellarhub_user` di `AuthContext`):
   profil tersimpan bisa tampil basi/logic mengandalkan cache.
   -> Di Dioxus: sesi dari server saja, tidak ada cache identitas di storage.
2. **Rate limiter in-memory per instance** (`lib/api/rate-limit.mjs`):
   hilang saat cold start, tidak shared antar replika.
   -> Tower governor + Redis (atau DB) untuk multi-instance.
3. **Bucket `images` URL publik tanpa bukti validasi tipe/ukuran di server**:
   upload langsung dari klien. -> Axum memvalidasi MIME magic bytes, ukuran maks,
   path per-user; klien hanya terima URL hasil.
4. **Header keamanan tidak terlihat** di Next config lama (hanya image hosts).
   -> Axum/Tower set CSP, X-Content-Type-Options, Referrer-Policy, HSTS bila HTTPS.
5. **`grant all` luas** di core schema (posts/nasa_likes ke anon) — aman hanya karena RLS;
   di SQLx nanti connection memakai role khusus, bukan anon client.
6. **Middleware tanpa guard rute**: proteksi halaman sepenuhnya di klien.
   -> Axum menolak tanpa token; Dioxus router menyembunyikan rute terproteksi.
7. **`getSession()` di klien** pernah dipoles dengan fallback (5s) — pola rapuh.
   -> Satu sumber kebenaran: endpoint `GET /api/auth/me` di Axum.
8. **Avatar eksternal** (dicebear/ui-avatars) membocorkan seed email/id ke pihak ketiga.
   -> Generasikan inisial lokal di crate `ui` (palet lama sudah ada), opsional saja eksternal.

## CSRF

Mekanisme lama cookie SSR Supabase. Target: bila cookie dipakai -> `SameSite=Lax/Strict` +
token CSRF untuk mutasi; bila Bearer token (mobile/desktop) -> tidak kena CSRF,
tetapi wajib rotasi refresh token. Keputusan final di ADR Phase 1 (PoC auth).

## Role & hak akses

- `user`: CRUD milik sendiri, baca publik sesuai policy.
- `admin` (`profiles.role='admin'` via `is_admin()`): moderasi (delete post).
  Di Rust: klaim role dari sesi server, cek di setiap handler mutasi.
- Sistem/scheduler: insert notifikasi `actor_id=null`; di target hanya service Axum/cron DB.
