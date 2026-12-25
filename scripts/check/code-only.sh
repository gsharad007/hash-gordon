#!/usr/bin/env bash
# usage: scripts/check/code-only.sh (in a public repo, fails on a doc or agent file such as AGENTS.md, CLAUDE.md, docs/, .claude/ or Markdown beyond LICENSE, README.md, SECURITY.md, CHANGELOG.md, GitHub templates, test data and the docs its code includes: those belong in its data repo)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
held_public || { echo "skip: quality/visibility.txt says private"; exit 0; }
scripts/code_only.py || { echo "move each file above to the data repo beside this one (docs/public-private.md)"; exit 1; }
