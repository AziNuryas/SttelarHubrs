# Phase 1 PoC — Dioxus Web + Axum

Tanggal: 2026-12-15. Status: server TERVERIFIKASI (test + live curl 200);
web lolos `cargo check` native; build web penuh menunggu Dioxus CLI
(`dx`) + target WASM di mesin ini.

## Yang dibuat

| Komponen | Lokasi | Isi |
|---|---|---|
| Workspace | `Cargo.toml` | members: server, apps/web, crates/ui |
| Server Axum | `server/src/main.rs` | `GET /health`, tracing, test oneshot |
| Web Dioxus | `apps/web/src/main.rs` | Router 3 halaman (`/`, `/sky`, `/feed`), state klik |
| UI crate | `crates/ui/src/lib.rs` | Komponen `Button` + `BASE_CSS` token lama |
| Config web | `apps/web/Dioxus.toml`, `assets/` | judul, favicon (dari app lama), main.css |
| ADR | `docs/decisions/adr/ADR-001`, `ADR-002` | auth token ganda; kolom `verified` |

## Verifikasi

```bash
cargo test -p stellarhub-server   # HASIL: 2 passed (health_payload_shape, health_endpoint_returns_ok)
cargo check -p stellarhub-web -p stellarhub-ui  # HASIL: Finished (native check)
PORT=18080 cargo run -p stellarhub-server & curl localhost:18080/health
                                  # HASIL: {"status":"ok",...} HTTP 200 (lalu server dimatikan)
```

## Yang belum terverifikasi di mesin ini (jujur)

- `dx serve/build` belum bisa: `dx` tidak terpasang dan target
  `wasm32-unknown-unknown` tidak ada (rustc sistem Arch, tanpa rustup).
- Build desktop/mobile belum dicoba (butuh WebView deps & toolchain platform).

## Cara menyelesaikan PoC web (pilih salah satu)

```bash
# Opsi A: install dx dari crates.io (berat, ~10+ menit compile)
cargo install dioxus-cli --locked
rustup target add wasm32-unknown-unknown   # butuh rustup; atau paket distro setara

# Opsi B: binary release dioxus-cli dari GitHub releases, taruh di PATH
dx --version
cd apps/web && dx serve   # http://localhost:8080
```

Target Axum jalan di port 8080 (`PORT` env). Halaman web PoC belum memanggil
Axum (integrasi api-client masuk Phase 2, sesuai risk-register).
