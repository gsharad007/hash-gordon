#!/usr/bin/env bash
# usage: scripts/check-hygiene.sh [base-ref] (default: the default branch, see default_base in scripts/lib.sh)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
bad=0
scripts/check/ascii.sh || bad=1
scripts/check/commits.sh ${1:+"$1"} || bad=1
scripts/check/comments.sh || bad=1
scripts/check/prose.sh || bad=1
exit $bad
