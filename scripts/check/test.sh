#!/usr/bin/env bash
# usage: scripts/check/test.sh [--debug | --affected base] (fails on a failing test in a debug or release build, every feature on, or a test only one of them runs; --debug runs the debug build alone; --affected runs the debug build of the crates a change since base reaches)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
[ -f Cargo.toml ] || { echo "skip: no Cargo.toml"; exit 0; }
if [ "${1:-}" = --affected ]; then
  base=${2:?usage: scripts/check/test.sh --affected <base>}
  reached=$(scripts/workspace.py affected "$base")
  [ -n "$reached" ] || { echo "skip: no crate reached by a change since $base"; exit 0; }
  picked=(--workspace)
  [ "$reached" = "*" ] || mapfile -t picked < <(awk '{ print "-p"; print }' <<< "$reached")
  exec cargo test "${picked[@]}" --all-features --locked
fi
logs=$(mktemp -d)
trap 'rm -rf "$logs"' EXIT
summary() { grep -E '^(running [0-9]+ tests?|\s+(Running|Doc-tests) .*)$' "$1" | sed -E 's/^\s+//; s/ \(.*\)$//'; }
cargo test --workspace --all-features --locked 2>&1 | tee "$logs/debug"
[ "${1:-}" != --debug ] || exit 0
cargo test --workspace --all-features --locked --release 2>&1 | tee "$logs/release"
if ! diff <(summary "$logs/debug") <(summary "$logs/release") > "$logs/diff"; then
  echo "tests that run in one profile but not the other (< debug, > release): gate on a feature, not on debug_assertions"
  cat "$logs/diff"
  exit 1
fi
