#!/usr/bin/env bash
# usage: scripts/publish-release.sh <tag> <commit> [dir] (publishes the tag with its changelog section as notes, and any packages in dir, default dist, with SHA256SUMS)
set -euo pipefail
tag=${1:?tag} commit=${2:?commit} dir=${3:-dist}
cd "$(git rev-parse --show-toplevel)"
notes=$(mktemp)
trap 'rm -f "$notes"' EXIT
scripts/changelog.py notes "${tag#v}" > "$notes"
shopt -s nullglob
packages=("$dir"/*.tar.gz "$dir"/*.zip "$dir"/*-setup.exe)
sums=("$dir"/*.sha256)
if [ ${#sums[@]} -gt 0 ]; then
  cat "${sums[@]}" > "$dir/SHA256SUMS"
  rm "${sums[@]}"
  packages+=("$dir/SHA256SUMS")
fi
gh release create "$tag" "${packages[@]}" --target "$commit" --title "$tag" --notes-file "$notes"
