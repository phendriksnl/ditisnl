#!/usr/bin/env bash
# Bouwt de ditisnl-frontend (egui -> wasm32 + wasm-bindgen) naar dist/ditisnl.
#   nix shell nixpkgs#wasm-bindgen-cli_0_2_129 -c scripts/build-ditisnl.sh
set -euo pipefail
cd "$(dirname "$0")/.."
source "$HOME/.cargo/env" 2>/dev/null || true
cargo build --release -p ditisnl-ui --target wasm32-unknown-unknown
rm -rf dist/ditisnl && mkdir -p dist/ditisnl
wasm-bindgen --target web --no-typescript --out-dir dist/ditisnl \
  target/wasm32-unknown-unknown/release/ditisnl-ui.wasm
cp crates/ditisnl-ui/web/index.html dist/ditisnl/
ls -la dist/ditisnl
