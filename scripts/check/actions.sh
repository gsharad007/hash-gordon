#!/usr/bin/env bash
# usage: scripts/check/actions.sh (fails on an actionlint or zizmor finding, an action not pinned to a commit, a run step that is not one script, a push base that a forced push removes, or a template workflow pinned other than the live ones)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
mapfile -t live < <(tracked '.github/workflows/*.yml' '.github/workflows/*.yaml')
mapfile -t templates < <(tracked 'quality/templates/*/.github/workflows/*.yml')
workflows=("${live[@]}" "${templates[@]}")
[ -n "${workflows[*]}" ] || { echo "skip: no workflows"; exit 0; }
need actionlint zizmor
bad=0
actionlint "${workflows[@]}" || bad=1
zizmor --offline --no-progress "${workflows[@]}" || bad=1
pinned='uses: (\./|[^@ ]+@([0-9a-f]{40}|[0-9a-f]{64}) # v[0-9]+(\.[0-9]+)*$)'
if grep -nE '^\s*(- )?uses:' "${workflows[@]}" | grep -vE "$pinned"; then
  echo "actions above: pin each to a full commit id followed by # vX.Y.Z"; bad=1
fi
if grep -nE '^\s*(- )?run:\s*\S' "${workflows[@]}" | grep -vE 'run: scripts/[A-Za-z0-9_./-]+\.(sh|py)( |$)'; then
  echo "run steps above: each step runs one script from scripts/, so CI and a laptop run the same thing"; bad=1
fi
for w in "${workflows[@]}"; do
  if grep -qF github.event.before "$w" && ! grep -qF github.event.forced "$w"; then
    echo "$w: github.event.before is gone after a forced push; when github.event.forced, pass all zeros so every commit is checked"; bad=1
  fi
done
if [ -n "${templates[*]}" ] && [ -n "${live[*]}" ]; then
  stale=$(awk 'match($0, /uses: [^@ ]+@[0-9a-f]+/) { split(substr($0, RSTART + 6, RLENGTH - 6), p, "@"); if (FNR == NR) pin[p[1]] = p[2]; else if ((p[1] in pin) && pin[p[1]] != p[2]) print FILENAME ":" FNR ": " p[1] " is pinned to " pin[p[1]] " in .github/workflows" }' <(cat "${live[@]}") "${templates[@]}")
  [ -z "$stale" ] || { echo "$stale"; echo "template actions above: pin each as the live workflows do, which Dependabot keeps current"; bad=1; }
fi
exit $bad
