# Motion Guidelines — StellarHub 2.0

Prinsip dari master plan ("animasi halus tanpa membuat UI berat") +
skill ui-ux-pro-max (dial motion 3/subtle, reduced-motion wajib).

## Token (`crates/ui/src/tokens.rs::motion`)
- FAST 150ms — hover tombol, perubahan warna tab.
- BASE 240ms — transisi umum (token lama `--dur`).
- SLOW 380ms — skeleton shimmer 1 siklus (alternate infinite).
Exit selalu lebih cepat dari enter (± setengah fase masuk) untuk modal/transisi halaman nanti.

## Aturan
1. Animasi CSS saja di Dioxus (transform/opacity). Tanpa GSAP, tanpa animasi
   properti layout (width/height/top) yang memicu reflow.
2. Hover tombol: `translateY(-1px)` + brightness — tidak menggeser konten lain.
3. `prefers-reduced-motion: reduce` — CSS global mematikan transisi/animasi
   (durasi 0.01ms, iterasi 1x). Konten harus tetap terlihat tanpa animasi
   (tidak ada pola "invisible sampai ter-reveal" ala ScrollTrigger skill).
4. Scroll reveal bila dibutuhkan nanti: fade+geser kecil (8–16px maks),
   trigger dekat viewport bawah, dan konten final terlihat tanpa JS/WASM.
5. Skeleton shimmer adalah satu-satunya animasi infinite; berhenti saat data tiba.
6. Profil performa wajib dicek di PoC `dx serve` (375px + reduced-motion)
   sebelum animasi halaman baru dinyatakan selesai (Phase 8).
