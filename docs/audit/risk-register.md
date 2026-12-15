# Risk Register & Gerbang Phase 1 — StellarHub 2.0

| # | Risiko | Bukti/penyebab | Mitigasi (keputusan) | Fase |
|---|---|---|---|---|
| R1 | DB baru tidak jalan: 7 tabel sosial + RPC absen di migrations | Audit database bagian 2 | Migration `create_social_core` dll ditulis & diuji di Postgres kosong | 2 |
| R2 | Kolom drift `profiles.verified` | Dipakai OAuth/register, absen di skema | Tambah kolom atau hapus dari kode baru — diputuskan di ADR | 1 |
| R3 | Dioxus mobile/desktop belum stabil | Master plan risiko; belum ada PoC | PoC wajib: web, desktop, mobile(opsional) + routing + animasi CSS | 1 |
| R4 | Ekosistem UI Dioxus < React | Tidak ada Radix/shadcn | Design system sendiri di crate `ui` dari token lama | 3 |
| R5 | Auth lintas platform (cookie vs token) | Lama cookie SSR + `getSession` rapuh | ADR auth: Bearer+refresh untuk mobile/desktop, cookie+CSRF untuk web | 1 |
| R6 | Realtime hilang bila lepas Supabase Realtime | Channel hanya untuk `notifications` | Axum SSE/WebSocket per user; DB tetap sumber kebenaran | 5 |
| R7 | Rate-limit NASA & quota key | APOD lama sudah ada mitigasi cache | Pertahankan cache `apod_cache` + stale fallback + limiter | 4 |
| R8 | Upload penyalahgunaan (bucket publik) | Upload langsung dari klien lama | Validasi Axum (magic bytes+ukuran), path per-user | 5–6 |
| R9 | Scope membengkak (EPIC/EONET/search/AI) | Bukan porting, fitur baru | Urutan P0–P3 master plan; EPIC/EONET setelah APOD stabil | 4 |
| R10 | Animasi berat di WASM/WebView | GSAP lama dipakai luas | Animasi CSS ringan + profiling di PoC | 1, 3 |

## Gerbang masuk Phase 1 (PoC) — semua harus terpenuhi

- [x] Audit repo, fitur, database, keamanan, UI/UX tertulis (folder ini).
- [ ] Keputusan ADR-001: auth (token vs cookie) & ADR-002: status kolom `verified`.
- [ ] Daftar migration baru (database-audit bagian 7) disetujui.

## Isi PoC Phase 1 (batas tegas, bukan fitur penuh)

Dioxus web tampil + routing 3 halaman contoh; Axum `GET /health`;
klien Dioxus memanggil Axum; satu komponen design-system (Button);
satu animasi CSS; uji build desktop bila toolchain tersedia.
Berhasil = lanjut Phase 2. Gagal mobile = mobile ditunda, web/desktop lanjut (P3).
