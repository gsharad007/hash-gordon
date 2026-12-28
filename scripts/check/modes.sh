#!/usr/bin/env bash
# usage: scripts/check/modes.sh
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
found=$(git ls-files -z -s | while IFS= read -r -d '' entry; do
  file=${entry#*$'\t'}
  if [ "${entry%% *}" = 100644 ] && [ -f "$file" ] && [ "$(head -c 3 "$file")" = '#!/' ]; then echo "$file"; fi
done)
[ -z "$found" ] || { echo "$found"; echo "the scripts above start with #! but are not executable: git update-index --chmod=+x <file>"; exit 1; }
