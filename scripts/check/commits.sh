#!/usr/bin/env bash
# usage: scripts/check/commits.sh [base] (default: the default branch, else the upstream; all zeros checks every commit)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
base=${1:-$(default_base)}
range="$base..HEAD"
case $base in
  *[!0]*) git rev-parse --verify --quiet "$base^{commit}" > /dev/null || { echo "base ref $base not found"; exit 1; } ;;
  *) range=HEAD ;;
esac
bad=0
if git log --format='%an <%ae>%n%cn <%ce>' "$range" | grep -niE 'claude|anthropic|openai|copilot|\[bot\]'; then
  echo "tool or bot identity in commit authors above: author and committer are the repo owner"; bad=1
fi
for c in $(git rev-list --no-merges "$range"); do
  if ! git log -1 --format=%B "$c" | scripts/message.sh subject; then
    echo "commit $c: message above breaks the commit rule"; bad=1
  fi
done
notes=$(git for-each-ref --format='%(refname)' refs/notes)
[ -z "$notes" ] || { echo "$notes"; echo "git notes above: remove them (git notes remove), no metadata rides beside commits"; bad=1; }
exit $bad
