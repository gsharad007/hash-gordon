#!/usr/bin/env bash
# usage: scripts/check/examples.sh (fails on a public function whose documentation has no example that rustdoc compiles)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
mapfile -t files < <(tracked '*.rs' ':!*/tests/*' ':!*/tests.rs')
[ ${#files[@]} -gt 0 ] || { echo "skip: no Rust files"; exit 0; }
need python3
scripts/examples.py "${files[@]}"
