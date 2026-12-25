#!/usr/bin/env bash
# usage: scripts/check/audit.sh
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
[ -f Cargo.toml ] || { echo "skip: no Cargo.toml"; exit 0; }
mapfile -t ignores < <(grep -oE 'RUSTSEC-[0-9]+-[0-9]+' deny.toml | sed 's/^/--ignore=/')
retry cargo audit update-db
cargo audit --no-fetch --deny warnings "${ignores[@]}"
