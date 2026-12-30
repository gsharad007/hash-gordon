#!/usr/bin/env bash
# usage: scripts/setup-wasm.sh (installs the wasm target and, into .tools, the wasm-bindgen that matches Cargo.lock)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
version=$(grep -A1 '^name = "wasm-bindgen"$' Cargo.lock | sed -n 's/^version = "\(.*\)"$/\1/p')
[ -n "$version" ] || { echo "Cargo.lock names no wasm-bindgen"; exit 1; }
rustup target add wasm32-unknown-unknown
if [ "$(wasm-bindgen --version 2> /dev/null || echo none)" = "wasm-bindgen $version" ]; then
  echo "wasm-bindgen $version is installed"
else
  retry cargo install wasm-bindgen-cli --version "$version" --locked --root .tools
fi
