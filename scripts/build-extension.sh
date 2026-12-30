#!/usr/bin/env bash
# usage: scripts/build-extension.sh (builds the browser extension, with the core library in it, into dist/extension)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
need wasm-bindgen
cargo build --release --locked -p hash-gordon-web --target wasm32-unknown-unknown
rm -rf dist/extension
mkdir -p dist/extension
cp extension/* dist/extension/
wasm-bindgen --target no-modules --no-typescript --out-dir dist/extension \
    "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/hash_gordon_web.wasm"
echo dist/extension
