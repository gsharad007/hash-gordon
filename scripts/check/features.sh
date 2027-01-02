#!/usr/bin/env bash
# usage: scripts/check/features.sh [behave option...] (fails on a failing scenario in features/, run by behave where the steps are Python)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
[ -d features/steps ] || { echo "skip: no Python steps in features/steps"; exit 0; }
need behave
behave --format progress --no-color --no-capture "$@" features
