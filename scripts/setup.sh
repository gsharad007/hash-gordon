#!/usr/bin/env bash
# usage: scripts/setup.sh (installs the tools locked in quality/requirements.txt into .tools, and those in quality/go/go.mod and quality/node and, with a Cargo.toml, the Rust toolchain, trying each download again after a failure)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
bins=("$PWD/.tools/bin" "$HOME/go/bin" "$PWD/quality/node/node_modules/.bin")
[ -x .tools/bin/python ] || python3 -m venv .tools
retry .tools/bin/python -m pip install --quiet --disable-pip-version-check --require-hashes --no-deps -r quality/requirements.txt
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
