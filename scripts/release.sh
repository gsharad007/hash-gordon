#!/usr/bin/env bash
# usage: scripts/release.sh X.Y.Z [branch] (dates the changelog, sets the version with quality/set-version.sh, commits on the branch as the repo owner, pushes it and opens a pull request; with no branch, the current one, or releasing-X.Y.Z when on the default branch)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
version="${1:?usage: scripts/release.sh X.Y.Z [branch]}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "not X.Y.Z: $version"; exit 1; }
[ -z "$(git status --porcelain)" ] || { echo "working tree not clean"; exit 1; }
need gh
default=$(gh api 'repos/{owner}/{repo}' --jq .default_branch)
current=$(git rev-parse --abbrev-ref HEAD)
branch=${2:-$current}
if [ -z "${2:-}" ] && [ "$current" = "$default" ]; then branch=releasing-$version; fi
[ "$branch" != "$default" ] || { echo "a release goes through a pull request: name a branch other than $default"; exit 1; }
printf '%s' "$branch" | scripts/message.sh branch || exit 1
git fetch -q origin "$default"
tagged=$(git tag --list "v$version")$(git ls-remote --tags origin "refs/tags/v$version")
[ -z "$tagged" ] || { echo "v$version exists: pick the next version"; exit 1; }
subject="Releasing $version"
if [ "$branch" != "$current" ] || [ "$(scripts/changelog.py newest)" != "$version" ]; then
  if [ "$current" = "$default" ]; then
    git merge-base --is-ancestor "origin/$default" HEAD || { echo "$default is behind origin: update it first"; exit 1; }
  fi
  if [ "$branch" != "$current" ] && git rev-parse --verify --quiet "refs/heads/$branch" > /dev/null; then
    echo "branch $branch exists: switch to it, or name a new one"; exit 1
  fi
  scripts/changelog.py release "$version"
  if [ -f quality/set-version.sh ] && ! quality/set-version.sh "$version"; then
    git restore .
    echo "quality/set-version.sh failed: nothing was released"
    exit 1
  fi
  [ "$branch" = "$current" ] || git switch -q -c "$branch"
  git add -A
  as_owner commit -qm "$subject"
fi
scripts/push.sh "origin/$default"
url=$(gh api "repos/{owner}/{repo}/pulls?head={owner}:$branch&state=open" --jq '.[0].html_url // empty')
[ -n "$url" ] || url=$(gh api -X POST 'repos/{owner}/{repo}/pulls' -f "title=$subject" -f "head=$branch" \
  -f "base=$default" -f "body=Merging this releases v$version" --jq .html_url)
echo "$url"
echo "merging it tags v$version and publishes the release"
