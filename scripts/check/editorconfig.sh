#!/usr/bin/env bash
# usage: scripts/check/editorconfig.sh (fails on a file that breaks .editorconfig: indentation, line endings, final newline, charset)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
mapfile -t files < <(tracked .)
need ec
ec "${files[@]}" || { echo "files above break .editorconfig: tabs for C++ and C#, spaces elsewhere"; exit 1; }
