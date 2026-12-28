#!/usr/bin/env bash
# usage: scripts/release-kind.sh (writes kind=binaries when a crate of the Cargo workspace has a binary, else kind=source, to GITHUB_OUTPUT or stdout)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
kind=source
if [ -f Cargo.toml ]; then
  bins=$(scripts/workspace.py bins)
  [ -z "$bins" ] || kind=binaries
fi
echo "kind=$kind" >> "${GITHUB_OUTPUT:-/dev/stdout}"
