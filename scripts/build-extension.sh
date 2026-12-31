#!/usr/bin/env bash
# usage: scripts/build-extension.sh [check] (builds the browser extension into dist/extension; check then runs it in a real Firefox)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
need wasm-bindgen
cargo build --release --locked -p hash-gordon-web --target wasm32-unknown-unknown
rm -rf dist/extension
mkdir -p dist/extension
cp extension/* dist/extension/
# WHY: Mozilla signs a version once, so the extension takes the one each release has its own of
version=$(scripts/workspace.py version)
sed -i "s/\"version\": \"[^\"]*\"/\"version\": \"$version\"/" dist/extension/manifest.json
wasm-bindgen --target no-modules --no-typescript --out-dir dist/extension \
    "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/hash_gordon_web.wasm"
echo dist/extension
[ "${1:-}" != check ] || python3 features/browser/check.py
