# Audit UI/UX — StellarHUB (lama) -> design system Dioxus

## 1. Halaman (20 route `page.tsx` terbukti)

Publik: `/` (landing 809 baris), `/nasa`, `/explore`, `/community`, `/privacy`, `/terms`
Akun: `/login`, `/register`, `/forgot-password`
Terproteksi (secara UI): `/feed`, `/profile`, `/profile/[username]`, `/post/[id]`,
`/notifications`, `/settings`, `/sky`, `/observations` (+ `/new`, `/[id]`, `/[id]/edit`)

Komponen: `components/feed` (PostCard, ComposeBox, dsb. — tapi feed utama menyatu
di `app/feed/page.tsx`), `components/nasa`, `components/explore`, `components/sky`,
`components/observations`, `components/shared` (+2 varian navbar), `components/ui`
(shadcn/Radix: button, dialog, tabs, dropdown, dsb.).

## 2. Design token lama (`app/globals.css`, 290 baris) — layak diporting

- Tema gelap default: bg `#07090f`, surface `#0c0e1a`, elevated `#111424`.
- Aksen indigo `#818cf8` + sky `#38bdf8`; gradien ungu->biru.
- `[data-theme="light"]`: bg `#f8fafc`, permukaan putih.
- Font: DM Sans (teks), Archivo Black (display), Inter (UI). Radius 6–28px.
- Border tipis transparan; glassmorphism secukupnya — sesuai konsep
  "Premium Dark Space" di master plan. **Diambil:** token warna/radius/font.
  **Tidak diambil:** file CSS global campur aduk; di Dioxus token jadi konstanta
  Rust di crate `ui` + satu stylesheet.

## 3. Pola yang terbukti baik — pertahankan sebagai standar komponen

- Loading: skeleton (`loadingSkeleton.tsx`, `skeleton.tsx`) — targetnya PoC.
- Avatar: fallback gradien inisial + palet deterministik dari nama (feed page).
- Lightbox gambar: swipe, keyboard, tombol back — porting jadi `ImageViewer` Dioxus.
- Toast: Sonner -> komponen toast sendiri di crate `ui`.
- Animasi: GSAP untuk landing/parallax; transisi halaman Framer. Dioxus: animasi CSS
  ringan (hover, modal, page transition) + profil performa; jangan porting GSAP.

## 4. Utang UI/UX yang harus diperbaiki (bukan ditiru)

1. File raksasa: settings 2430 baris, feed 1289 — pecah per komponen kecil.
2. Dua sistem navbar hidup berdampingan (`Navbar.tsx` vs `shared/navbar/*`).
3. Style campur: Tailwind + inline style + CSS global dalam satu halaman.
4. Tidak ada `loading.tsx`/`error.tsx` per route yang konsisten (tidak ditemukan);
   empty/error state sebagian hanya toast.
5. Aksesibilitas: banyak kontrol ikon tanpa label (title ada di sebagian);
   target Dioxus: focus visible, aria-label, kontras token gelap dites.
6. Warna teks muted redup (`--text-muted` alpha 0.55) — cek kontras WCAG saat gelap/terang.

## 5. Pemetaan ke design system 2.0 (Phase 3)

Token (warna/tipografi/spacing/radius) -> animasi standar -> komponen:
Button, IconButton, Input, SearchBar, Dropdown, Dialog/Modal, Tooltip, Toast,
Navbar/Sidebar/BottomNav, Card, Avatar, Badge, Skeleton, Tabs,
FeedPost, ImageViewer, ProfileHeader, ObservationCard.
Komponen domain (FeedPost/ObservationCard) memanggil service, bukan DB langsung.
