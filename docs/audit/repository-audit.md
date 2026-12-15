# Audit Repository — StellarHUB (lama)

Sumber: `/home/einsteinn/Proyek/StellarHUB`, diperiksa 2026-12-15 (read-only).
Target: `StellarHubRust`.

## 1. Stack terbukti (dari `package.json`)

| Area | Teknologi | Catatan porting ke Rust |
|---|---|---|
| Framework | Next.js 16.1.6 App Router, React 19.2 | Diganti Dioxus (web/desktop/mobile) |
| Bahasa | TypeScript 5, React Hook Form + Zod 4 | Logika validasi ditulis ulang di Rust (`validator`) |
| DB/Auth | Supabase (`@supabase/ssr` 0.8, `supabase-js` 2.94) | Postgres dipertahankan; akses via SQLx di Axum |
| Styling | Tailwind CSS 4, `tw-animate-css`, CSS token manual | Token lama dipindah ke design system Dioxus |
| Animasi | GSAP 3.14 + `@gsap/react`, Framer Motion 12 | Animasi CSS di Dioxus; GSAP tidak dibawa |
| Data | TanStack Query 5.90 | Diganti state/fetch Dioxus + `api-client` crate |
| UI | Radix UI, shadcn-ui, Lucide, react-icons, Sonner | Komponen dibangun sendiri di crate `ui` |
| Astronomy | `astronomy-engine` 2.1 (offline) | Diporting ke crate `astronomy` Rust |
| Test | Node test runner (`node --test lib/`) | `cargo test` di Rust |
| CI | GitHub Actions: `npm ci`, typecheck, test, build | CI Rust: cargo test/clippy/fmt + build web |

Versi Node di CI: 22. ~20 file `*.test.mjs` di `lib/` — pola terbaik lama:
logika murni dipisah ke `.mjs` + unit test, route hanya I/O. Pola ini dipertahankan.

## 2. Struktur folder lama

```
app/          20 page.tsx + 4 API route + auth/callback + contexts
components/   feed, nasa, explore, sky, observations, shared, ui (shadcn), providers
lib/          supabase/, nasa/, api/ (rate-limit, translate-policy), auth/, sky/, posts/, notifications/, observations/, account/, async/
supabase/     migrations/ (12 file), config.jsonc
types/        feed.ts, nasa.ts
docs/         specs + plans superpowers (8 topik, Des 2026)
```

File terbesar (utang refactor, jangan ditiru): `app/settings/page.tsx` 2430 baris,
`app/feed/page.tsx` 1289, `app/explore/page.tsx` 911, `app/page.tsx` 809,
`app/profile/page.tsx` 789. Di Rust target: komponen kecil per tanggung jawab.

## 3. Environment variables (nama saja, tanpa nilai)

| Nama | Pakai di | Rollout Rust |
|---|---|---|
| `NEXT_PUBLIC_SUPABASE_URL` | client+server | `SUPABASE_URL` (server) / config publik klien |
| `NEXT_PUBLIC_SUPABASE_ANON_KEY` / `..._PUBLISHABLE_KEY` | client+middleware | anon key hanya bila tetap PostgREST; idealnya tidak diekspos |
| `SUPABASE_SERVICE_ROLE_KEY` | server saja (APOD cache, delete account) | server Axum saja, tidak pernah ke klien |
| `NASA_API_KEY` / `NEXT_PUBLIC_NASA_API_KEY` | server APOD (fallback `DEMO_KEY`) | server Axum saja |
| `DEEPL_API_KEY` | server translate | server Axum saja |
| `NEXT_PUBLIC_SITE_URL` | URL publik | config per environment |

Middleware lama hanya refresh token sesi, tidak ada guard rute.
`app/auth/callback/route.ts` menangani OAuth code exchange + buat profil bila belum ada.

## 4. API lama (4 route) — inti yang diporting ke Axum

| Route | Perilaku terbukti | Di target |
|---|---|---|
| `GET /api/nasa/apod` | Proxy NASA APOD, cache persisten `apod_cache`, timeout 5s+retry 2.5s, stale-cache saat upstream down, rate-limit 60/mnt/IP | `GET /api/nasa/apod` di Axum + cache sama |
| `POST /api/translate` | DeepL (`:fx` free) -> fallback MyMemory; body maks 32KB; rate-limit user 60/mnt, IP 20/mnt | Service translate di Axum |
| `POST /api/account/delete` | Wajib sesi + teks konfirmasi; hapus auth user via service-role; cascade | Endpoint Axum terproteksi |
| `GET /api/news` | **Stub** hanya `OK` — dead code, dibuang | — |

## 5. Komunikasi data lama

- 114 panggilan `.from()` langsung dari halaman/komponen ke Supabase (client-side).
- Realtime: channel `postgres_changes` pada `notifications` di `AppNav`/`Navbar`/`notifications/page`.
- Storage: bucket `images`, URL publik (`getPublicUrl`) untuk post & avatar.
- RPC dipakai: `get_trending_hashtags`, `share_observation`, `unshare_observation`.

Di target: semua akses DB lewat Axum (SQLx). Klien Dioxus hanya bicara ke API sendiri.

## 6. Komponen tidak dipakai / catatan

- `app/api/news/route.ts` stub.
- `components/DebugAuth.tsx`, `test-supabase.js` — utilitas debug, tidak dibawa.
- Dua navbar (`Navbar.tsx` 458 baris & `shared/navbar/*`) — pilih satu pola di Dioxus.
