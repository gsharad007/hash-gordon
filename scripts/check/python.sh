#!/usr/bin/env bash
# usage: scripts/check/python.sh (fails on a failing test or doctest, a ruff or strict pyright finding, or a script without its header)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
mapfile -t files < <(tracked '*.py')
[ ${#files[@]} -gt 0 ] || exit 0
need ruff pyright
bad=0
for f in "${files[@]}"; do
  case $(basename "$f") in test_*) continue ;; esac
  case $f in features/*) continue ;; esac
  [ "$(head -1 "$f")" = '#!/usr/bin/env python3' ] || { echo "$f: first line must be #!/usr/bin/env python3"; bad=1; }
  grep -q '^# usage: ' < <(sed -n 2p "$f") || { echo "$f: second line must be # usage: ..."; bad=1; }
done
ruff format --check "${files[@]}" || bad=1
ruff check "${files[@]}" || bad=1
pyright "${files[@]}" || bad=1
python3 -I -B -m unittest discover -s scripts -p 'test_*.py' || bad=1
mapfile -t doctests < <(grep -lE '^\s*>>> ' "${files[@]}" || [ $? -eq 1 ])
for f in "${doctests[@]}"; do
  python3 -I -B -m doctest "$f" || bad=1
done
exit $bad
