# Phase 7 — Cross-Platform (web & desktop terbukti, mobile scaffold)

Tanggal: 2026-12-15.

## Toolchain yang dipasang sesi ini (lokal pengguna, tanpa sudo)
- `dx` 0.6.3 (dioxus-cli) — binary resmi GitHub release v0.6.3 di `~/.local/bin/dx`.
  CLI terbaru 0.7.x TIDAK dipakai: proyek mem-pin dioxus 0.6.
- rustup minimal (`~/.rustup`, stable) + target `wasm32-unknown-unknown`
  karena rustc sistem Arch tidak membawa std WASM dan tidak ada rustup sebelumnya.
- Komponen rustfmt+clippy ditambah ke toolchain rustup untuk gerbang CI lokal.

## Hasil per platform

| Platform | Bukti |
|---|---|
| Web (WASM) | `dx build --platform web` di `apps/web` **sukses** setelah (a) `Dioxus.toml` ditambah `[web.resource.dev]`, (b) fitur tokio workspace dipersempit: `full` -> `macros/rt/time/sync`; `net`+`rt-multi-thread` hanya di crate server (mio & tokio multi-thread tidak bisa untuk wasm32). Output di `target/dx/stellarhub-web/debug/web/public`: index.html + wasm 67 MB (debug). Disajikan via http.server: `/` 200, wasm 200. |
| Desktop (Linux) | Crate baru `apps/desktop` (di luar workspace utama agar fitur renderer tidak tercampur). `cargo build` sukses (156 MB debug) setelah workaround `LIBRARY_PATH`: sistem tidak punya `libxdo.so` (hanya libxdot), jadi paket Arch `xdotool` diunduh & diekstrak manual ke `/tmp/opencode/xdo/usr/lib`. Binary dijalankan 8 detik di DISPLAY=:0 — tetap hidup sampai timeout (GUI jalan). |
| Mobile | Crate baru `apps/mobile` + Dioxus.toml platform mobile. `cargo check` host **lolos** (exit 0, dengan LIBRARY_PATH yang sama). Build Android/iOS asli BELUM: tidak ada Android SDK/NDK/Xcode di mesin ini. |

## Perubahan arsitektur terkait
- Fitur `web` dioxus dipindah dari workspace root ke crate `apps/web` saja,
  supaya crate ui netral renderer (dipakai web/desktop/mobile).
- `apps/desktop` & `apps/mobile` memakai `[workspace]` kosong (terpisah)
  dan hanya membuktikan shell + design system; porting halaman router web
  ke desktop/mobile adalah pekerjaan lanjutan (butuh adapter navigasi per platform).
- `.gitignore`: `target/` kini berlaku di semua level (folder target desktop/mobile).

## Reproduksi
```bash
# web
cd apps/web && dx build --platform web   # butuh dx 0.6 + target wasm32 (rustup)
# desktop (Linux, butuh webkit2gtk-4.1 + libxdo)
cd apps/desktop && LIBRARY_PATH=/tmp/opencode/xdo/usr/lib cargo build && ./target/debug/stellarhub-desktop
```
Di CI/produksi, libxdo dipasang normal via paket distro (`xdotool`) — workaround /tmp hanya untuk mesin ini yang tanpa sudo.

## Sengaja belum
- Build release web (`dx build --release`, ukuran wasm menyusut jauh dari 67 MB debug).
- Paket installer desktop (AppImage/deb/dmg) & signing.
- Build Android (APK/AAB) & iOS — butuh SDK masing-masing.
- Halaman lengkap di desktop/mobile (baru shell pembuktian).
