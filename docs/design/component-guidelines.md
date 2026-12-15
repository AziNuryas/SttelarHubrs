# Component Guidelines — crate `stellarhub-ui`

## Komponen yang ada (Phase 3 batch 1)

| Komponen | Props kunci | Aturan pakai |
|---|---|---|
| `Button` | label, variant (Primary/Ghost/Danger), disabled, onclick | Satu CTA utama per region (Primary); min-height 44px dari CSS. |
| `IconButton` | aria_label (wajib), disabled, onclick, children | Ikon bermakna WAJIB nama aksesibel; ikon dekoratif di samping teks diberi `aria-hidden` oleh pemanggil. Tanpa emoji sebagai ikon struktural — pakai SVG/teks glyph yang digambar. |
| `Input` | id, label, value, type, autocomplete, error, oninput | Label terhubung `for/id`. Error inline + `aria-describedby` + `role=alert` (bukan warna saja). Field auth: `autocomplete="email"/"current-password"`, paste password tidak pernah diblokir. |
| `ErrorSummary` | errors: Vec<String> | `role="alert" tabindex="-1"`, tampil setelah submit gagal, fokus dipindah pemanggil. Selalu dampingi error inline per field. |
| `Card` | children | Permukaan konten; radius lg, border token. |
| `Avatar` | name, url?, size | Fallback inisial gradien deterministik (`initials`, `palette_for_name` di tokens) — porting palet feed lama. |
| `Badge` | label, tone | Status singkat; tone warnai tapi teks tetap terbaca (>= 4.5:1). |
| `Skeleton` | width, height | State loading wajib untuk data async; `aria-hidden`. |
| `TabBar` | labels, active, on_select | `role=tablist/tab`, `aria-selected`; state milik pemanggil. |
| `FeedPostCard` | author, time_label, content, image_url, liked, like_count, on_like, children | Presentational saja; komentar Phase 5 masuk lewat `children`. Tombol suka memakai `aria-pressed`. |

## Prinsip

- Komponen presentational: menerima props + callback, tidak memanggil API/DB.
- State data tinggal di halaman/service (api-client), bukan di dalam komponen ui.
- Setiap komponen interaktif: focus-visible dari CSS global, target sentuh
  >= 44px, keadaan disabled semantik (`disabled`), tidak ada transform yang
  menggeser layout (hover hanya `translateY(-1px)` pada tombol).
- Batch berikutnya (sesuai kebutuhan fase): SearchBar, Dropdown, Dialog/Modal
  (fokus jebakan + Escape), Tooltip, Toast, Sidebar/BottomNav, ImageViewer,
  ProfileHeader, ObservationCard.
