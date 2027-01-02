#!/usr/bin/env bash
# usage: scripts/setup.sh [package...] (installs the tools locked in quality/requirements.txt into .tools, and those in quality/go/go.mod and quality/node and, with a Cargo.toml, the Rust toolchain, trying each download again after a failure; given Python packages, only those and what they need)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
bins=("$PWD/.tools/bin" "$HOME/go/bin" "$PWD/quality/node/node_modules/.bin")
if [ ! -x .tools/bin/python ] && [ ! -x .tools/Scripts/python ]; then
  py=python3
  "$py" --version > /dev/null 2>&1 || py=python
  "$py" -m venv .tools
fi
venv=.tools/bin
[ -x "$venv/python" ] || venv=.tools/Scripts
locked=quality/requirements.txt
if [ $# -gt 0 ]; then
  mkdir -p target
  locked=target/requirements-needed.txt
  "$venv/python" scripts/requirements.py needs "$@" > "$locked"
fi
retry "$venv/python" -m pip install --quiet --disable-pip-version-check --require-hashes --no-deps -r "$locked"
[ $# -eq 0 ] || exit 0
if command -v go > /dev/null; then
  (cd quality/go && retry go install tool)
else
  echo "go is missing: install Go 1.21 or later, which fetches the toolchain quality/go/go.mod names, then rerun"; exit 1
fi
if command -v npm > /dev/null; then
  (cd quality/node && retry npm ci --ignore-scripts --no-audit --no-fund --silent)
else
  echo "npm is missing: install Node.js 18 or later, then rerun"; exit 1
fi
if [ -n "${GITHUB_PATH:-}" ]; then printf '%s\n' "${bins[@]}" >> "$GITHUB_PATH"; fi
[ ! -f Cargo.toml ] || scripts/setup-rust.sh
