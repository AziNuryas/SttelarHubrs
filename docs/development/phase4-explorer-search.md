# Explorer EPIC/EONET + Search + Favorit (lanjutan Phase 4)

Tanggal: 2026-12-15. Penomoran mengikuti master plan: ini sisa Phase 4
(Core Astronomy), bukan Phase 7 Cross-Platform.

## Server
- `GET /api/nasa/favorites` + `POST /api/nasa/favorites` (auth): toggle
  `nasa_likes` lama. `nasa_id` bernamespace: `apod:{date}`, `epic:{image}`,
  `eonet:{event_id}`. Validasi panjang id/judul/gambar.
- `GET /api/search?q=&limit=` (auth): posts (ILIKE judul/isi), profil
  (username/nama), observasi ter-share (view), dan sky events 366 hari yang
  judul/catatan-nya mengandung kata kunci. q minimal 2 karakter (400 sebelum DB).

## Klien
- api-client: `favorites`, `toggle_favorite`, `search`, `get_post` + tipe
  `NasaLike`, `SearchResponse`.
- Halaman `/epic`: pilih tanggal -> galeri kartu + tombol favorit per gambar.
- Halaman `/eonet`: tab open/closed/all -> daftar peristiwa + favorit.
- Halaman `/search`: hasil berkelompok (post/profil/observasi/sky).
- Halaman `/post/{id}`: detail post + like + komentar (list/compose).
- Halaman APOD: tombol favorit.

## Verifikasi
- Unit: `cargo test --workspace` **56 passed** (server 33), clippy/fmt bersih.
- Live (Postgres docker + server asli + JWT asli): **10 asersi PASS** —
  favorit tanpa token 401, toggle on/list/off, search menemukan post &
  observasi "Saturnus", q pendek 400, get post publik 200.

## Sengaja belum
- Visual WASM belum terverifikasi (`dx` belum ada) — halaman terkompilasi native.
- EPIC/EONET live ke NASA belum diuji dari sesi ini (tidak ada jaringan/kunci runtime).
- Detail peristiwa EONET (tab geometry peta dsb.) dan pemutar tanggal APOD arsip: menyusul.
