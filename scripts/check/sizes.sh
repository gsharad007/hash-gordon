#!/usr/bin/env bash
# usage: scripts/check/sizes.sh
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
mapfile -t files < <(tracked '*.rs' ':!vendor')
[ ${#files[@]} -gt 0 ] || exit 0
long=$(for f in "${files[@]}"; do
  n=$(wc -l < "$f")
  [ "$n" -le 500 ] || echo "$f: $n lines (cap 500)"
done)
[ -z "$long" ] || { echo "$long"; echo "split the files above by concept"; exit 1; }
blocks=$(awk 'FNR == 1 { depth = 0 }
  /^ *(pub(\([a-z]+\))? )?(impl|struct|enum|trait|union)[ <]/ && /\{$/ {
    depth++; pad[depth] = substr($0, 1, match($0, /[^ ]/) - 1); start[depth] = FNR; next }
  depth > 0 && $0 == pad[depth] "}" {
    if (FNR - start[depth] + 1 > 200) print FILENAME ":" start[depth] ": " FNR - start[depth] + 1 " lines (cap 200)"
    depth-- }' "${files[@]}")
[ -z "$blocks" ] || { echo "$blocks"; echo "move methods out with scripts/move-methods.py"; exit 1; }
