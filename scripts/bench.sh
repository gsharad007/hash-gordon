#!/usr/bin/env bash
# usage: scripts/bench.sh [megabytes] (times hashing a file of random bytes on one core and on all)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
size=${1:-1000}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cargo build --release --locked --quiet -p hash-gordon
head -c "$((size * 1000000))" /dev/urandom > "$work/file"
timed() {
    local from to status=0
    from=$(date +%s%N)
    "$@" target/release/hash-gordon verify "$work/file" --history "$work/history.tsv" > /dev/null || status=$?
    to=$(date +%s%N)
    [ "$status" -le 2 ] || exit "$status"
    echo "$((size * 1000000000 / (to - from))) MB/s"
}
echo "all cores: $(timed)"
if command -v taskset > /dev/null; then echo "one core: $(timed taskset -c 0)"; fi
