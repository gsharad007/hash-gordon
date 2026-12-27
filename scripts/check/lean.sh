#!/usr/bin/env bash
# usage: scripts/check/lean.sh (fails on sorry or admit, trusted code outside quality/axioms.txt, a failing lake build or Lean proof in a doc comment, or a claimed theorem on an axiom outside quality/lean-axioms.txt)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
mapfile -t files < <(tracked '*.lean')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mapfile -t fenced < <(scripts/comments.py lean "$work/fenced")
proofs=("${files[@]}" "${fenced[@]}")
[ ${#proofs[@]} -gt 0 ] || { echo "skip: no Lean files or Lean proofs in doc comments"; exit 0; }
bad=0
if grep -nwE 'sorry|admit|sorryAx' "${proofs[@]}"; then
  echo "placeholders above: finish the proof or drop the claim"; bad=1
fi
reviewed=""
[ ! -f quality/axioms.txt ] || reviewed=$(awk 'NF && !/^#/ { print $1 }' quality/axioms.txt)
for f in "${proofs[@]}"; do
  if grep -qxF "$f" <<< "$reviewed"; then continue; fi
  if grep -nHE '^\s*(private |protected )?axiom\b|\b(native_decide|bv_decide|implemented_by|extern)\b' "$f"; then
    echo "trusted code above: prove it in the kernel, or list $f with the reason in quality/axioms.txt"; bad=1
  fi
done
if [ -f lakefile.lean ] || [ -f lakefile.toml ]; then
  for pin in lean-toolchain lake-manifest.json; do
    [ -f "$pin" ] || { echo "$pin is missing: pin Lean and lock the proof dependencies"; bad=1; }
  done
  command -v lake > /dev/null || { echo "lake is missing: install elan, which reads lean-toolchain"; exit 1; }
  lake build || bad=1
  for f in "${fenced[@]}"; do
    lake env lean "$f" || { echo "$f: the Lean proof in this doc comment does not check"; bad=1; }
  done
  lists=1
  [ -f quality/theorems.txt ] || { echo "quality/theorems.txt is missing: list each theorem the project claims"; lists=0; bad=1; }
  [ -f quality/lean-axioms.txt ] || { echo "quality/lean-axioms.txt is missing: list the axioms a theorem may rest on"; lists=0; bad=1; }
  if [ "$lists" = 1 ]; then
    claimed=$(grep -Ev '^(#|$)' quality/theorems.txt || [ $? -eq 1 ])
    [ -n "$claimed" ] || { echo "quality/theorems.txt lists no theorem: list each one the project claims"; bad=1; }
    scripts/lean_axioms.py source quality/theorems.txt > "$work/Audit.lean"
    lake env lean "$work/Audit.lean" > "$work/out" 2>&1 || { cat "$work/out"; bad=1; }
    scripts/lean_axioms.py check quality/theorems.txt quality/lean-axioms.txt "$work/out" || bad=1
  fi
elif [ ${#fenced[@]} -gt 0 ]; then
  printf '%s\n' "${fenced[@]}"
  echo "Lean proofs in doc comments above need a Lake project (lakefile.toml, lean-toolchain, lake-manifest.json) to check them"; bad=1
fi
exit $bad
