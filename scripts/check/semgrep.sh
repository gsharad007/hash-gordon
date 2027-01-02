#!/usr/bin/env bash
# usage: scripts/check/semgrep.sh (fails on code that matches a structural rule in quality/semgrep, offline)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
mapfile -t files < <(tracked '*.rs' '*.h' '*.hpp' '*.inl' '*.c' '*.cc' '*.cpp' '*.cxx' '*.py' ':!**/ThirdParty/**' ':!**/Intermediate/**')
[ ${#files[@]} -gt 0 ] || { echo "skip: no Rust, C++ or Python files"; exit 0; }
need semgrep
semgrep scan --config quality/semgrep --error --metrics off --disable-version-check --quiet --emacs "${files[@]}" || { echo "rule matches above: the message says what to do"; exit 1; }
