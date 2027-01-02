#!/usr/bin/env bash
# usage: source scripts/lib.sh (tracked lists files git sees that exist; need fails when a tool is missing; held_public says whether the repo is public; default_base names the default branch; as_owner runs git as the repo owner; retry runs a download again after a pause, three tries in all; toolchain installs a Rust toolchain so, or with --pinned the one rust-toolchain.toml pins, removing a half-installed one between tries)
set -euo pipefail
for bin in .tools/bin .tools/lean/bin .tools/Scripts quality/node/node_modules/.bin; do
  [ ! -d "$bin" ] || PATH="$PWD/$bin:$PATH"
done
tracked() {
  local f
  while IFS= read -r -d '' f; do
    if [ -e "$f" ]; then printf '%s\n' "$f"; fi
  done < <(git ls-files -z --deduplicate --cached --others --exclude-standard -- "$@")
}
held_public() {
  local declared=public
  [ ! -f quality/visibility.txt ] || declared=$(tr -d '[:space:]' < quality/visibility.txt)
  case $declared in
    public | private) ;;
    *) echo "quality/visibility.txt says \"$declared\": write public or private"; exit 1 ;;
  esac
  [ "$declared" = public ] || [ "${REPO_VISIBILITY:-}" = public ]
}
need() {
  local tool
  for tool in "$@"; do
    command -v "$tool" > /dev/null || { echo "$tool is missing: scripts/setup.sh installs it"; exit 1; }
  done
}
crates_at_least() {
  [ -f quality/levels.txt ] || return 0
  awk -v least="$1" 'NF == 2 && $2 ~ /^L[0-4]$/ && substr($2, 2) + 0 >= least { print $1 }' quality/levels.txt
}
crate_dir() {
  scripts/workspace.py crates | awk -F'\t' -v c="$1" '$1 == c { print $2 }'
}
default_base() {
  local ref
  for ref in origin/HEAD origin/main origin/master "$(git rev-parse --abbrev-ref --symbolic-full-name '@{upstream}' 2> /dev/null)"; do
    if [ -n "$ref" ] && git rev-parse --verify --quiet "$ref^{commit}" > /dev/null; then
      echo "$ref"
      return
    fi
  done
  echo 0000000000000000000000000000000000000000
}
as_owner() {
  local ref owner
  ref=$(default_base)
  case $ref in *[!0]*) ;; *) ref=HEAD ;; esac
  owner=$(git log -1 --format='%an%x09%ae' "$ref" 2> /dev/null) || { echo "no commit to take the owner from: make the first commit by hand"; exit 2; }
  local name=${owner%%$'\t'*} email=${owner#*$'\t'}
  GIT_AUTHOR_NAME=$name GIT_AUTHOR_EMAIL=$email GIT_COMMITTER_NAME=$name GIT_COMMITTER_EMAIL=$email git "$@"
}
retry() {
  local wait
  for wait in ${RETRY_WAITS:-10 30}; do
    "$@" && return 0
    echo "retrying in ${wait}s: $*" >&2
    sleep "$wait"
  done
  "$@"
}
toolchain() {
  local name=$1 wait install=("$@")
  if [ "$name" = --pinned ]; then
    name=$(sed -n 's/^channel *= *"\([^"]*\)".*/\1/p' rust-toolchain.toml)
    install=()
  fi
  for wait in ${RETRY_WAITS:-10 30}; do
    # WHY: rustup trusts a toolchain already on disk, and one a runner left without cargo installs as done
    rustup toolchain install "${install[@]}" && rustup run "$name" cargo --version > /dev/null && return 0
    echo "retrying in ${wait}s, after removing what is installed of $name" >&2
    rustup toolchain uninstall "$name" >&2 || echo "nothing of $name to remove" >&2
    sleep "$wait"
  done
  rustup toolchain install "${install[@]}" && rustup run "$name" cargo --version > /dev/null
}
