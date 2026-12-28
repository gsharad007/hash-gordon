#!/usr/bin/env bash
# usage: scripts/setup-lean.sh (installs the Lean lean-toolchain pins into .tools/lean, checked against its SHA-256)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
version=4.37.1
sha256=dd354d8f12414de3ca9c53290c70c38f4272bd6d6c9b659da24fd3438873bea1
grep -qx "leanprover/lean4:v$version" lean-toolchain || { echo "lean-toolchain and scripts/setup-lean.sh name different versions"; exit 1; }
[ ! -x .tools/lean/bin/lake ] || { echo "Lean is installed"; exit 0; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
retry curl --fail --silent --show-error --location --connect-timeout 30 --max-time 900 --output "$work/lean.tar.zst" \
    "https://github.com/leanprover/lean4/releases/download/v$version/lean-$version-linux.tar.zst"
echo "$sha256  $work/lean.tar.zst" | sha256sum --check --quiet
mkdir -p .tools/lean
tar --zstd --extract --file "$work/lean.tar.zst" --directory .tools/lean --strip-components=1
