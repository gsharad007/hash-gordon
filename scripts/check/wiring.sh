#!/usr/bin/env bash
# usage: scripts/check/wiring.sh, with DATA_REPO=<dir> to read the skills and guide there (fails on a check missing from verify.sh, the workflows, quality/planted.txt or, where there are skills, a skill; a part docs/choosing.md does not name where there is one; a check quality/ruleset.json requires that no job reports; or a skill that types inline Python)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
docs=${DATA_REPO:-.}
[ -d "$docs" ] || { echo "DATA_REPO=$docs is not a folder"; exit 1; }
mapfile -t skills < <(cd "$docs" && tracked '.claude/skills/*/SKILL.md' | sed "s|^|$docs/|")
bad=0
grouped=$(awk -F'"' '/^(fast|full|deep)="/ { print $2 }' scripts/verify.sh | tr ' ' '\n')
planted=""
[ ! -f quality/planted.txt ] || planted=$(cut -f1 quality/planted.txt)
reasons=""
if [ -f quality/unplanted.txt ]; then
  awk -F'\t' 'NF && !/^#/ && (NF != 2 || $2 == "") { print "quality/unplanted.txt:" NR ": write the check, a tab and why it has no planted case"; bad = 1 } END { exit bad }' quality/unplanted.txt || bad=1
  reasons=$(awk -F'\t' 'NF && !/^#/ { print $1 }' quality/unplanted.txt)
fi
for script in scripts/check/*.sh; do
  name=$(basename "$script" .sh)
  [ "$name" = commits ] || grep -qxF "$name" <<< "$grouped" || { echo "$name: not in a group of scripts/verify.sh"; bad=1; }
  grep -q "scripts/check/$name.sh" .github/workflows/*.yml || { echo "$name: not run by a workflow in .github/workflows"; bad=1; }
  [ ${#skills[@]} -eq 0 ] || grep -qs "scripts/check/$name.sh" "${skills[@]}" || { echo "$name: no skill in .claude/skills names it"; bad=1; }
  grep -q '^# .*usage: scripts/check/' < <(head -2 "$script") || { echo "$script: second line must say what it fails on and its usage"; bad=1; }
  if grep -qxF "$name" <<< "$planted"; then
    ! grep -qxF "$name" <<< "$reasons" || { echo "$name: it has planted cases, so take it out of quality/unplanted.txt"; bad=1; }
  else
    grep -qxF "$name" <<< "$reasons" || { echo "$name: no planted case in quality/planted.txt, and no reason in quality/unplanted.txt"; bad=1; }
  fi
done
while IFS= read -r name; do
  [ -z "$name" ] || [ -f "scripts/check/$name.sh" ] || { echo "$name in quality/unplanted.txt: no such check"; bad=1; }
done <<< "$reasons"
guide=docs/choosing.md
if [ -f "$docs/$guide" ]; then
  while IFS= read -r part; do
    grep -qF "\`$part\`" "$docs/$guide" || { echo "$part: $guide does not name it"; bad=1; }
  done < <({
    tracked 'scripts/*.sh' 'scripts/*.py' '.github/workflows/*.yml' '.githooks/*' ':!scripts/test_*.py'
    cd "$docs" && tracked '.claude/agents/*.md' && tracked '.claude/skills/*/SKILL.md' | sed 's|/SKILL\.md$||'
  } | sort -u)
fi
if [ -f quality/ruleset.json ] && [ -f scripts/protect.py ]; then
  scripts/protect.py --check || bad=1
fi
inline='\bpython3? +(-[A-Za-z]+ +)*-c +["\x27]'
if [ ${#skills[@]} -gt 0 ] && grep -nP "$inline" "${skills[@]}"; then
  echo "inline Python above: move it to a script in scripts/ with parameters"; bad=1
fi
exit $bad
