#!/usr/bin/env bash
# usage: scripts/check/mutants.sh [--shard k/n | --diff base]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
[ -f Cargo.toml ] || { echo "skip: no Cargo.toml"; exit 0; }
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
# WHY: cargo mutants exits 3 on a timeout even when other mutants survived, so the list decides
mutate() {
  local out=$1 status=0
  shift
  cargo mutants --no-shuffle "$@" --output "$out" || status=$?
  [ "$status" -eq 3 ] || return "$status"
  [ -f "$out/mutants.out/missed.txt" ] && [ ! -s "$out/mutants.out/missed.txt" ] ||
    { echo "timeouts and survivors: a mutant no test catches fails the run"; return 2; }
  echo "timeouts only: a mutant that hangs the tests is caught"
}
if [ "${1:-}" = "--diff" ]; then
  base=${2:-$(default_base)}
  git rev-parse --verify --quiet "$base^{commit}" > /dev/null || { echo "skip: base $base is not a commit (a new branch or a forced push); the deep job mutates every held crate"; exit 0; }
  fork=$(git merge-base "$base" HEAD) || { echo "skip: $base shares no history with HEAD; the deep job mutates every held crate"; exit 0; }
  mkdir -p target
  git diff "$fork" -- '*.rs' > target/mutants.diff
  mutate target/mutants --workspace --in-diff target/mutants.diff
  exit
fi
mkdir -p target
shard=()
if [ "${1:-}" = "--shard" ]; then shard=(--shard "$2"); fi
held=$(grep -v '^#' quality/mutants.txt || [ $? -eq 1 ])
mapfile -t crates < <(awk '{ print $1 }' <<< "$held" | sort -u)
for crate in "${crates[@]}"; do
  files=()
  awk -v c="$crate" '$1 == c && NF == 1 { found = 1 } END { exit !found }' <<< "$held" ||
    mapfile -t files < <(awk -v c="$crate" '$1 == c && NF == 2 { print "--file"; print $2 }' <<< "$held")
  mutate "target/mutants-$crate" -p "$crate" "${files[@]}" "${shard[@]}"
done
