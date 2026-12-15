# Design System — StellarHub 2.0 (Phase 3)

Dibangun dengan skill **ui-ux-pro-max** yang terpasang di
`.opencode/skills/ui-ux-pro-max/` (tidak terdaftar di katalog sesi, dibaca
langsung dari file proyek). Alur skill: analisis kebutuhan → `--design-system`
(persist ke `design-system/stellarhub-2-0/MASTER.md`) → pencarian domain → implementasi.

## Keputusan yang diambil (dan ditolak)

| Sumber skill | Keputusan |
|---|---|
| Palet dataset: amber `#F59E0B` + biru booking, "Vibrant & Block-based" | **DITOLAK.** Bertentangan dengan identitas master plan (deep black, ungu/indigo) dan token lama yang sudah terbukti. Retry query sempit ("space astronomy dark glassmorphism") menghasilkan hal yang sama — dicatat sebagai tidak ada match terverifikasi untuk palet. |
| Gaya `dark-mode-oled` (domain style) | **DIPAKAI.** Deep black + midnight + glow minimal = selaras token lama `#07090f`. |
| Tipografi: Space Grotesk heading | **DIPAKAI** untuk heading; isi tetap DM Sans (token lama), mono ui-monospace. |
| Pola Hero-Centric + CTA tunggal | **Dipakai untuk landing** (Phase 4); tidak untuk app/feed. |
| GSAP scroll reveal (motion dial 3/subtle) | **Tidak diporting** — Dioxus memakai animasi CSS (lihat motion-guidelines.md). Prinsip reduced-motion-nya dipakai. |
| UX forms: error summary focusable, inline `aria-describedby`, `role=alert`, `autocomplete`, paste password boleh | **DIPAKAI** penuh di komponen Input/ErrorSummary. |
| Aturan umum: kontras teks >= 4.5:1, focus terlihat, touch >= 44px, tanpa emoji ikon, hover 150–300ms | **DIPAKAI** sebagai standar token & CSS. |

Catatan stack: skill tidak punya stack Dioxus/Rust (daftar stack: react,
nextjs, flutter, dll). Rekomendasi generik web diterjemahkan manual ke
Dioxus+CSS; tidak ada pencarian `--stack dioxus` karena tidak tersedia.

## Token (sumber kebenaran: `crates/ui/src/tokens.rs`)

- Warna gelap: bg `#07090f`, surface `#0c0e1a`, elevated `#111424`,
  teks `#e2e8f0`, muted solid `#94a3b8` (dinaikkan dari alpha 0.55 lama demi kontras),
  aksen indigo `#818cf8` + sky `#38bdf8`, danger `#f87171`.
- Warna terang: bg `#f8fafc`, teks `#0f172a`, muted `#475569`.
- Semua pasangan teks/background di atas diuji >= 4.5:1 oleh unit test
  `contrast_ratio` di crate ui (teks utama >= 7:1).
- Font: Space Grotesk (heading), DM Sans (isi). Spacing kelipatan 4
  (4/8/16/24/32/48). Radius 6/10/16/28. Motion 150/240/380ms.
- Tema diganti via `[data-theme="light"]` — sama seperti versi lama —
  dan `color-scheme` mengikuti tema.

## Verifikasi

`cargo test --workspace` (21 passed, termasuk 4 test token ui),
`clippy -D warnings` bersih, showcase komponen jalan di halaman `/`
(avatar, badge, tabs, input berversi error, skeleton, kartu post).

Yang belum: screenshot visual/responsif 375px (butuh `dx serve` + target WASM),
mode terang diuji kontrasnya via test angka, bukan visual.
