#!/usr/bin/env bash
# usage: scripts/check/comments.sh [path...]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
found=$(scripts/comments.py list "$@")
if [ -n "$found" ]; then
  echo "$found"
  echo "comments above: delete them, keep one HACK:, WORKAROUND:, WHY: or source-link line, or keep only examples a tool runs (skill check-comments)"
  exit 1
fi
