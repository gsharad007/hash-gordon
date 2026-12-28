#!/usr/bin/env bash
# usage: scripts/package.sh <label> <os> [exe-suffix]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
label=${1:?label} os=${2:?os} exe=${3:-}
name="$(basename "$PWD")-$label-$os-$(uname -m)"
if [[ $label == v* ]]; then
  version=$(scripts/workspace.py version)
  [ "v$version" = "$label" ] || { echo "tag $label, but Cargo.toml says $version"; exit 1; }
fi
mapfile -t bins < <(scripts/workspace.py bins | sort -u)
[ ${#bins[@]} -gt 0 ] || { echo "the workspace has no binaries to package"; exit 1; }
rm -rf "dist/$name"
mkdir -p "dist/$name"
for bin in "${bins[@]}"; do cp "target/release/$bin$exe" "dist/$name/"; done
for doc in README.md LICENSE*; do [ -f "$doc" ] && cp "$doc" "dist/$name/"; done
xpi=$(find dist -maxdepth 1 -name '*.xpi' -print -quit)
if [ "$os" = linux ]; then
  cp scripts/install-linux.sh "dist/$name/install.sh"
  [ -z "$xpi" ] || cp "$xpi" "dist/$name/hash-gordon.xpi"
fi
cargo cyclonedx --format json --all-features --no-build-deps --spec-version 1.5 -q
mkdir -p "dist/$name/sbom"
while IFS= read -r -d '' sbom; do mv "$sbom" "dist/$name/sbom/"; done < <(find . -name '*.cdx.json' -not -path './target/*' -not -path './dist/*' -print0)
if [ "$os" = windows ]; then (cd dist && 7z a -bso0 "$name.zip" "$name"); else tar -czf "dist/$name.tar.gz" -C dist "$name"; fi
if [ "$os" = windows ]; then scripts/build-installer.sh "dist/$name-setup.exe" "target/release" "$xpi"; fi
(cd dist && shopt -s nullglob && sha256sum "$name".zip "$name".tar.gz "$name"-setup.exe > "$name.sha256")
echo "dist/$name"
