#!/usr/bin/env bash
# usage: scripts/check/fuzz.sh [seconds] (fails on a crash in any fuzz target within the seconds given each, default 60, or a fuzz/ with no targets)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
[ -d fuzz ] || { echo "skip: no fuzz/"; exit 0; }
nightly=$(tr -d '[:space:]' < quality/nightly.txt)
seconds=${1:-60}
toolchain "$nightly" --profile minimal > /dev/null
cd fuzz
listed=$(cargo "+$nightly" fuzz list)
[ -n "$listed" ] || { echo "fuzz/ has no targets: add one with cargo fuzz add, or remove fuzz/"; exit 1; }
mapfile -t targets <<< "$listed"
for target in "${targets[@]}"; do
  cargo "+$nightly" fuzz run --target x86_64-unknown-linux-gnu "$target" -- -max_total_time="$seconds"
done
