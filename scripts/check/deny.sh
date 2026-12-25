#!/usr/bin/env bash
# usage: scripts/check/deny.sh
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
[ -f Cargo.toml ] || { echo "skip: no Cargo.toml"; exit 0; }
retry cargo fetch --locked
retry cargo deny fetch db
cargo deny --offline check -D advisory-not-detected
