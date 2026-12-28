#!/usr/bin/env bash
# usage: WEB_EXT_API_KEY=... WEB_EXT_API_SECRET=... scripts/sign-extension.sh [lint] (has Mozilla sign the extension for your own installs, into dist/)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
web_ext() {
    npx --yes web-ext@10.10.0 "$@" --source-dir=extension
}
web_ext lint --self-hosted
[ "${1:-}" != lint ] || exit 0
: "${WEB_EXT_API_KEY:?set it to the JWT issuer from addons.mozilla.org}"
: "${WEB_EXT_API_SECRET:?set it to the JWT secret from addons.mozilla.org}"
web_ext sign --channel=unlisted --artifacts-dir=dist
