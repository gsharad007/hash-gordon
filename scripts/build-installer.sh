#!/usr/bin/env bash
# usage: scripts/build-installer.sh <setup.exe> <binaries-folder> [signed.xpi] | check (makes the Windows installer with NSIS; check builds one and installs it)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
# WHY: it builds, installs and uninstalls for real, so it is for Windows or a throwaway wine prefix
if [ "${1:-}" = check ]; then
  cargo build --release --locked
  "$0" dist/setup.exe target/release
  exec installer/check.sh dist/setup.exe
fi
out=${1:?setup.exe to write} bin=${2:?folder of built programs} xpi=${3:-}
nsis='/c/Program Files (x86)/NSIS'
if ! command -v makensis > /dev/null; then
  if command -v choco > /dev/null && [ ! -d "$nsis" ]; then choco install nsis --version=3.11.0 --no-progress -y; fi
  PATH="$PATH:$nsis"
fi
need makensis
# WHY: makensis runs in installer/, so every path it is given is made whole
whole() {
  local path
  path=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
  command -v cygpath > /dev/null && cygpath -w "$path" || printf '%s' "$path"
}
mkdir -p "$(dirname "$out")"
defines=("-DOUT=$(whole "$out")" "-DBIN=$(whole "$bin")" "-DVERSION=$(scripts/workspace.py version)")
[ -z "$xpi" ] || defines+=("-DXPI=$(whole "$xpi")")
MSYS2_ARG_CONV_EXCL='*' makensis -V2 "${defines[@]}" installer/hash-gordon.nsi
echo "$out"
