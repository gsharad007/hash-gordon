#!/usr/bin/env bash
# usage: scripts/release.sh X.Y.Z (dates the changelog's Unreleased section, sets the workspace version if there is one, commits and tags as the repo owner)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
version="${1:?usage: scripts/release.sh X.Y.Z}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "not X.Y.Z: $version"; exit 1; }
[ -z "$(git status --porcelain)" ] || { echo "working tree not clean"; exit 1; }
! git rev-parse --verify --quiet "refs/tags/v$version" > /dev/null || { echo "v$version exists: pick the next version"; exit 1; }
[ ! -f Cargo.toml ] || scripts/workspace.py version > /dev/null
scripts/changelog.py release "$version"
if [ -f Cargo.toml ]; then
  scripts/workspace.py version "$version"
  cargo update --workspace
fi
as_owner commit -qam "Releasing $version"
as_owner tag -a "v$version" -m "Releasing $version"
echo "tagged v$version; run: git push --follow-tags"
