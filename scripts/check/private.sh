#!/usr/bin/env bash
# usage: scripts/check/private.sh (in a public repo, fails on a home directory, private network address, internal host name, email outside example and noreply domains, local-only file or private term, in its files or history)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
held_public || { echo "skip: quality/visibility.txt says private"; exit 0; }
terms=${PRIVATE_TERMS:-$(git config --type=path --get private.terms || [ $? -eq 1 ])}
if [ -n "$terms" ]; then
  [ -f "$terms" ] || { echo "private terms file $terms is missing"; exit 1; }
  scripts/private.py "$terms"
else
  scripts/private.py
fi
