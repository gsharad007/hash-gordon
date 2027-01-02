#!/usr/bin/env bash
# usage: quality/set-version.sh X.Y.Z (this repo's own: writes the version into each file that holds it; scripts/release.sh commits what it changes)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
version=${1:?usage: quality/set-version.sh X.Y.Z}
if [ -f Cargo.toml ]; then
  scripts/workspace.py version "$version"
  cargo update --workspace
fi
