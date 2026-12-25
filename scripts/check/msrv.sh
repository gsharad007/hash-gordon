#!/usr/bin/env bash
# usage: scripts/check/msrv.sh
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
[ -f Cargo.toml ] || { echo "skip: no Cargo.toml"; exit 0; }
msrv=$(sed -n 's/^rust-version = "\(.*\)"/\1/p' Cargo.toml)
[ -n "$msrv" ] || { echo "Cargo.toml sets no rust-version"; exit 1; }
toolchain "$msrv" --profile minimal > /dev/null
cargo "+$msrv" check --workspace --all-targets --locked
