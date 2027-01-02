#!/usr/bin/env bash
# usage: scripts/check/commits.sh [base] (default: the default branch, else the upstream; all zeros checks every commit; with quality/authors.txt, only the identities it lists may author or commit; Dependabot's commits pass as they are)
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
dependabot='dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>'
identities=$(git log --format='%an <%ae>%x09%cn <%ce>' "$range" | awk -F '\t' -v bot="$dependabot" '
  $1 != bot { print $1 }
  $2 != bot && !($1 == bot && $2 == "GitHub <noreply@github.com>") { print $2 }')
if grep -niE 'claude|anthropic|openai|copilot|\[bot\]' <<< "$identities"; then
  echo "tool or bot identity in commit authors above: author and committer are the repo owner"; bad=1
fi
if [ -f quality/authors.txt ] && grep . <<< "$identities" | sort -u | grep -vxF -f <(grep -v '^$' quality/authors.txt); then
  echo "commit identities above are not in quality/authors.txt: map them with scripts/fix_git_authors.py, or list them there"; bad=1
fi
for c in $(git rev-list --no-merges "$range"); do
  [ "$(git log -1 --format='%an <%ae>' "$c")" != "$dependabot" ] || continue
  if ! git log -1 --format=%B "$c" | scripts/message.sh subject; then
    echo "commit $c: message above breaks the commit rule"; bad=1
  fi
done
notes=$(git for-each-ref --format='%(refname)' refs/notes)
[ -z "$notes" ] || { echo "$notes"; echo "git notes above: remove them (git notes remove), no metadata rides beside commits"; bad=1; }
exit $bad
