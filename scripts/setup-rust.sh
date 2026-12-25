#!/usr/bin/env bash
# usage: scripts/setup-rust.sh (installs the toolchain rust-toolchain.toml pins, trying again after a failed download)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
[ -f rust-toolchain.toml ] || { echo "skip: no rust-toolchain.toml"; exit 0; }
toolchain --pinned
