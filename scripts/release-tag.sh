#!/usr/bin/env bash
# usage: scripts/release-tag.sh (run on the default branch after a merge: when CHANGELOG.md's newest version has no tag on origin, tags the commit that added it, as its author, and pushes the tag; writes tag=vX.Y.Z, or tag= when nothing is due, to GITHUB_OUTPUT or stdout)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
if [ -n "${GH_TOKEN:-}" ]; then
  auth=$(printf 'x-access-token:%s' "$GH_TOKEN" | base64 -w0)
  export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=http.https://github.com/.extraheader
  export GIT_CONFIG_VALUE_0="AUTHORIZATION: basic $auth"
fi
version=$(scripts/changelog.py newest)
tag=
if [ -n "$version" ]; then
  found=$(git ls-remote --tags origin "refs/tags/v$version")
  if [ -z "$found" ]; then
    commit=$(git log -1 --first-parent --format=%H -S"## [$version] - " -- CHANGELOG.md)
    [ -n "$commit" ] || { echo "no commit adds $version to CHANGELOG.md: fetch the whole history"; exit 1; }
    tag=v$version
    name=$(git log -1 --format=%an "$commit")
    email=$(git log -1 --format=%ae "$commit")
    GIT_COMMITTER_NAME=$name GIT_COMMITTER_EMAIL=$email git tag -f -a "$tag" -m "Releasing $version" "$commit"
    git push -q origin "refs/tags/$tag"
  fi
fi
echo "tag=$tag" >> "${GITHUB_OUTPUT:-/dev/stdout}"
