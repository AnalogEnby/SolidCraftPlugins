#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
cargo build --locked --release --lib --target wasm32-unknown-unknown
mkdir -p dist/package
"${WASM_TOOLS:-wasm-tools}" component new "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/solidcraft_diamond_knurl.wasm" -o dist/package/plugin.wasm
"${WASM_TOOLS:-wasm-tools}" validate dist/package/plugin.wasm
cp plugin.json dist/package/plugin.json
solidcraft-cli plugin check dist/package
python3 scripts/package.py
