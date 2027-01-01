#!/usr/bin/env bash
# usage: scripts/check/javascript.sh (fails on a failing test in scripts/test_*.mjs, or on JavaScript that breaks a lint rule or a size bar of the coding standard, or on a type error in the extension)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
mapfile -t files < <(tracked '*.js' '*.mjs')
[ ${#files[@]} -gt 0 ] || { echo "skip: no JavaScript"; exit 0; }
need node eslint tsc
bad=0
eslint --config quality/node/eslint.config.mjs "${files[@]}" || bad=1
# WHY: a copy of this repo holds no node_modules, so the types are found beside the tsc running
tsc -p quality/node --typeRoots "$(dirname "$(command -v tsc)")/../@types" || bad=1
mapfile -t tests < <(tracked 'scripts/test_*.mjs')
[ ${#tests[@]} -eq 0 ] || node --test "${tests[@]}" || bad=1
exit $bad
