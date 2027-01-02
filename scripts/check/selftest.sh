#!/usr/bin/env bash
# usage: scripts/check/selftest.sh [--changed base] [check] (each check must pass a clean copy and fail every case in quality/planted.txt with its expected output; with --changed, skips when no check or config changed since base)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
root=$(pwd)
shapes_checks() {
  case $1 in
    quality/ratchet.txt | quality/coverage.txt | quality/levels.txt | quality/mutants.txt | quality/deps.txt | quality/api/*) return 1 ;;
    scripts/* | quality/* | .githooks/* | .github/* | .cargo/* | .config/*) return 0 ;;
    */* | *.md | Cargo.lock) return 1 ;;
  esac
}
only=() chosen=no
if [ "${1:-}" = --changed ]; then
  base=${2:?usage: scripts/check/selftest.sh [--changed base] [check]}
  shift 2
  if git rev-parse --verify --quiet "$base^{commit}" > /dev/null && fork=$(git merge-base "$base" HEAD); then
    changed=no every=no
    while IFS= read -r f; do
      shapes_checks "$f" || continue
      changed=yes
      case $f in
        scripts/check/selftest.sh) every=yes ;;
        scripts/check/*.sh) name=${f#scripts/check/} && only+=("${name%.sh}") ;;
        quality/planted.txt) mapfile -t -O "${#only[@]}" only < <(git diff -U0 "$fork" -- "$f" | awk -F'\t' 'NF > 1 && /^[+-][a-z]/ { print substr($1, 2) }') ;;
        *) every=yes ;;
      esac
    done < <(git diff --name-only --no-renames "$fork" && git ls-files --others --exclude-standard)
    [ "$changed" = yes ] || { echo "skip: no check or config changed since $base"; exit 0; }
    [ "$every" = no ] || only=()
    chosen=$changed
  fi
fi
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
export CARGO_TARGET_DIR=$scratch/target
# WHY: CI colours cargo output, so a check that reads it must work coloured on a laptop too
export CARGO_TERM_COLOR=always
export GIT_AUTHOR_NAME=owner GIT_AUTHOR_EMAIL=owner@example.com GIT_COMMITTER_NAME=owner GIT_COMMITTER_EMAIL=owner@example.com
export PATH="$root/.tools/bin:$root/.tools/lean/bin:$root/quality/node/node_modules/.bin:$PATH"
copy() {
  local into=$1
  shift
  mkdir -p "$into"
  git ls-files -z --deduplicate --cached --others --exclude-standard -- "$@" | while IFS= read -r -d '' f; do
    [ ! -f "$f" ] || printf '%s\0' "$f"
  done | xargs -0 -r cp -p --parents -t "$into"
  # WHY: a copy is a repo of its own, where the test owner is the one person who commits
  [ ! -f "$into/quality/authors.txt" ] || printf '%s <%s>\n' "$GIT_AUTHOR_NAME" "$GIT_AUTHOR_EMAIL" > "$into/quality/authors.txt"
  git -C "$into" init -q -b main
  git -C "$into" add -A
  git -C "$into" commit -q -m "Start"
}
plant() {
  local into=$1 path=$2 content=$3
  case $path in
    commit:*) git -C "$into" commit -q --allow-empty -m "$(printf '%b' "$content")" ;;
    env:*) printf '%s=%b\n' "${path#env:}" "$content" >> "$into.env" ;;
    sh:) (cd "$into" && bash -c "$content") > "$into.plant.log" 2>&1 || { echo "planting failed: $content"; cat "$into.plant.log"; return 1; } ;;
    *) mkdir -p "$into/$(dirname "$path")"; printf '%b' "$content" > "$into/$path"; git -C "$into" add -f "$path" ;;
  esac
}
run() {
  local check=$1 into=$2
  shift 2
  local args=() envs=("$@")
  [ "$check" != commits ] || args=(HEAD~1)
  [ ! -f "$into.env" ] || mapfile -t -O "${#envs[@]}" envs < "$into.env"
  (cd "$into" && env "${envs[@]}" "scripts/check/$check.sh" "${args[@]}") > "$into.$check.log" 2>&1
}
mapfile -t checks < <(cut -f1 "$root/quality/planted.txt" | grep . | sort -u)
if [ -n "${1:-}" ]; then
  only=("$1")
elif [ "$chosen" = yes ] && [ ${#only[@]} -gt 0 ]; then
  mapfile -t only < <(printf '%s\n' "${only[@]}" | grep -xF -f <(printf '%s\n' "${checks[@]}") | sort -u)
  [ ${#only[@]} -gt 0 ] || { echo "skip: no changed check has a planted case"; exit 0; }
fi
wanted() { [ ${#only[@]} -eq 0 ] || grep -qxF -- "$1" < <(printf '%s\n' "${only[@]}"); }
[ -z "${1:-}" ] || grep -qxF -- "$1" < <(printf '%s\n' "${checks[@]}") || { echo "$1 has no planted case in quality/planted.txt"; exit 1; }
bad=0 n=0
clean=$scratch/clean
copy "$clean"
plant "$clean" commit: "Checking the checks"
plant "$clean" env:PR_TITLE "Checking the checks"
plant "$clean" env:PR_BODY "Each check fails on its planted case"
for check in "${checks[@]}"; do
  wanted "$check" || continue
  # WHY: on a clean tree mutants.sh is the whole nightly mutation run, and its planted case fakes cargo
  [ "$check" != mutants ] || continue
  run "$check" "$clean" || { echo "$check fails on a clean tree, so its planted cases prove nothing (log below)"; cat "$clean.$check.log"; bad=1; }
done
while IFS=$'\t' read -r check path content expect; do
  [ -n "$check" ] || continue
  wanted "$check" || continue
  n=$((n + 1))
  case=$scratch/case$n
  copy "$case" ':(exclude,attr:filter=lfs)'
  plant "$case" "$path" "$content" || { bad=1; continue; }
  if run "$check" "$case" REPO_VISIBILITY=public; then
    echo "$check passed on planted $path: the check cannot fail"; bad=1
  elif [ -z "${expect:-}" ] || ! grep -qF -- "$expect" "$case.$check.log"; then
    echo "$check failed on planted $path, but without the expected output \"${expect:-}\" (log below)"; cat "$case.$check.log"; bad=1
  fi
done < "$root/quality/planted.txt"
echo "$n planted violations tried"
exit $bad
