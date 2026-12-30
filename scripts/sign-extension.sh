#!/usr/bin/env bash
# usage: WEB_EXT_API_KEY=... WEB_EXT_API_SECRET=... scripts/sign-extension.sh [lint] (builds the extension and has Mozilla sign it for your own installs, into dist/)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
# shellcheck source=scripts/lib.sh
source scripts/lib.sh
scripts/build-extension.sh
# WHY: this runs beside the Mozilla keys, so every part of it comes from a hashed lockfile
(cd quality/web-ext && retry npm ci --ignore-scripts --no-audit --no-fund --silent)
web_ext() {
    quality/web-ext/node_modules/.bin/web-ext "$@" --source-dir=dist/extension
}
web_ext lint --self-hosted
[ "${1:-}" != lint ] || exit 0
: "${WEB_EXT_API_KEY:?set it to the JWT issuer from addons.mozilla.org}"
: "${WEB_EXT_API_SECRET:?set it to the JWT secret from addons.mozilla.org}"
# WHY: Mozilla asks for the source of anything compiled
git archive --format=zip --output=dist/source.zip HEAD
web_ext sign --channel=unlisted --artifacts-dir=dist --upload-source-code=dist/source.zip
