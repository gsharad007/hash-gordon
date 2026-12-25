#!/usr/bin/env bash
# usage: scripts/check/skips.sh
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
mapfile -d '' sources < <(git ls-files -z '*.rs' ':!examples/*' ':!*/examples/*')
[ ${#sources[@]} -gt 0 ] || exit 0
found=$(grep -Pzl -- 'eprintln!\([^;]*\);\s*return\b' "${sources[@]}") || [ $? -eq 1 ] ||
  { echo "the search for silent skips failed: fix the error above"; exit 1; }
[ -z "$found" ] || { echo "$found"; echo "a test above skips silently: fail with expect or assert, or mark it #[ignore] with the reason"; exit 1; }
