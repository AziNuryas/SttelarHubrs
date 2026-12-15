#!/bin/sh
# Gerbang CI lokal — sama dengan .github/workflows/ci.yml, plus cek WASM bila dx tersedia.
set -eu
cd "$(dirname "$0")/.."
# Utamakan toolchain rustup pengguna bila ada (punya target wasm32);
# di CI tanpa rustup, cargo bawaan yang dipakai.
export PATH="$HOME/.cargo/bin:$PATH"

cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check -p stellarhub-web

if command -v cargo-audit >/dev/null 2>&1; then
  # Dua ignore: hanya di lockfile via backend opsional sqlx (sqlite/mysql)
  # yang tidak ter-link ke biner kita (fitur postgres saja) — lihat phase8-qa.md.
  cargo audit --ignore RUSTSEC-2026-0459 --ignore RUSTSEC-2023-0071
else
  echo "cargo-audit tidak ada — lewati audit dependensi (cargo install cargo-audit)"
fi

if command -v dx >/dev/null 2>&1; then
  # Release-only bug (mis. move pada rsx key) hanya tertangkap di sini.
  cargo check --release -p stellarhub-web --target wasm32-unknown-unknown
  echo "wasm release check: OK"
else
  echo "dx tidak ada — lewati cek wasm release (CI web memakai dx)"
fi

echo "CI LOCAL PASS"
