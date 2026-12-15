# Phase 4 — Core Astronomy (selesai sebagian jujur)

Tanggal: 2026-12-15.

## Selesai & terverifikasi

| Komponen | Isi |
|---|---|
| `crates/astronomy` | Port `lib/sky` lama: 9 hujan meteor (data sama), `next_peak`/`is_peak_day`, fase bulan sinodik (nama fase ambang sama), iluminasi, `compute_tonight`, `upcoming_events` (meteor + bulan baru/purnama). 8 test. |
| `GET /api/nasa/apod` | Port perilaku route lama: whitelist param, validasi tanggal/count/thumbs, timeout 5s + retry 2.5s, cache persisten `apod_cache` (DB) + stale fallback saat upstream down/429, header `X-NASA-APOD-Source` & Cache-Control sama, rate-limit 60/mnt/IP. |
| `GET /api/nasa/epic` | BARU: daftar gambar EPIC per tanggal + URL arsip terhitung server. |
| `GET /api/nasa/eonet` | BARU: proxy peristiwa bumi (status/limit tervalidasi). |
| `GET /api/sky/events?days=` | Event mendatang dari crate astronomy (offline, tanpa API eksternal). |
| `crates/api-client` | Method apod/epic/eonet/sky_events + tipe ApodResponse (untagged), EpicResponse. |
| Web `/nasa` | Halaman APOD memanggil API lewat api-client; state skeleton/error/sukses dari komponen Phase 3. |

## Verifikasi
- `cargo test --workspace`: **40 passed** (server 21, astronomy 8, ui 4, models 3, api-client 4).
- `cargo clippy -D warnings` + `fmt --check` bersih; `cargo check --workspace` bersih.
- Test handler tanpa network: sky events berisi meteor, APOD tanggal invalid = 400 sebelum upstream.

## Sengaja belum (dicatat, bukan dianggap selesai)
- Moonrise/sunset, gerhana, oposisi planet: tidak diporting (butuh ephemeris
  presisi; versi lama memakai astronomy-engine JS). Field moonrise/moonset = null.
- UI explorer EPIC/EONET + pencarian/filter/favorit NASA: API+client siap,
  halaman menyusul (Phase 5/6 polish bersama feed).
- Live call ke api.nasa.gov tidak diuji dari sesi ini (tidak ada NASA_API_KEY runtime);
  perilaku cache/stale diuji lewat unit & handler validation.
- Cache APOD tanpa DATABASE_URL: hanya live-fetch (tanpa stale) — sama seperti
  route lama tanpa service-role key.
- Rate limiter masih in-memory per instance (audit keamanan R2; Redis = tugas ops Phase 8/9).
