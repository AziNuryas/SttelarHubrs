# ADR-001: Authentication lintas platform

Status: DITERIMA untuk PoC (bisa direvisi sebelum rilis)
Tanggal: 2026-12-15

## Konteks
Lama: cookie sesi Supabase SSR + `getSession()` di klien + cache profil
`localStorage` (`stellarhub_user`). Rapuh di mobile/desktop dan membuka
ketergantungan pada urutan callback klien.

## Keputusan
Model token ganda, satu sumber kebenaran di Axum:
- **Web (Dioxus web):** refresh token sebagai cookie `HttpOnly; Secure; SameSite=Lax`
  + access token pendek di memori. Mutasi dilindungi CSRF token.
  Alasan: cookie HttpOnly tidak bisa dicuri JS (XSS); SameSite=Lax memblokir
  CSRF lintas situs untuk mutasi; refresh cookie + CSRF token melengkapi sisanya.
- **Desktop/mobile (Dioxus WebView/native):** Bearer access token pendek + refresh
  token di penyimpanan aman OS/keychain bila tersedia. CSRF tidak relevan
  (bukan cookie ambient), sebagai gantinya rotasi refresh token.
- **Sesi pengguna selalu dari `GET /api/auth/me`** di Axum. Dilarang cache
  identitas/user object di localStorage sebagai sumber kebenaran.
- Verifikasi token dan klaim role (`user`/`admin`) dilakukan Axum;
  database tetap memakai RLS sebagai lapis kedua lewat role koneksi terbatas.
- Hashing password, email verification, recovery, OAuth Google/GitHub tetap
  ditangani Supabase Auth (infrastruktur dipertahankan); Axum memverifikasi JWT-nya.

## Konsekuensi
- Butuh issuer/JWKS Supabase terkonfigurasi di Axum (env, bukan hardcode).
- Web butuh penanganan CSRF token di api-client.
- Logout = cabut refresh token di server, bukan hanya hapus sisi klien.
