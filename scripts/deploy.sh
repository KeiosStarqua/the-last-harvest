#!/usr/bin/env bash
# Deploy the release-gateway Worker.
#
# Releases are distributed by GitHub and the Worker picks the newest published
# one at runtime, so this is only needed when worker.js changes — publishing a
# release is enough to ship a new game build.
#
#   ./scripts/deploy.sh            # check the latest release, deploy
#   ./scripts/deploy.sh --dry-run  # check, print the bundle, do not publish
#
# Needs `gh` (logged in) and Wrangler (`cd web && npm ci`, `wrangler login`).
set -euo pipefail

usage() {
    echo "usage: $0 [--dry-run]"
    echo "       deploys the gateway that serves the newest GitHub release"
}

repo="KeiosStarqua/the-last-harvest"
dry_run=0
while [ $# -gt 0 ]; do
    case "$1" in
        -h|--help) usage; exit 0 ;;
        --dry-run) dry_run=1; shift ;;
        *) echo "unknown flag: $1" >&2; usage >&2; exit 2 ;;
    esac
done

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
web="$root/web"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

tag=$(gh release view --repo "$repo" --json tagName -q .tagName)
echo "latest release: $tag"

echo "checking $tag/manifest.json"
gh release download "$tag" --repo "$repo" --pattern manifest.json --dir "$work"

fail() {
    echo "artifact check failed: $1" >&2
    exit 1
}
# The gateway serves the html and the wasm from this manifest; a release
# without them would deploy a Worker that answers 502 to every player.
jq -e '.assets["/index.html"] and .assets["/game.wasm"]' \
    "$work/manifest.json" >/dev/null || fail "manifest is missing index.html or game.wasm"
jq -r '.assets | to_entries[] | "\(.key)\t\(.value.asset)\t\(.value.size)"' \
    "$work/manifest.json"

if [ ! -x "$web/node_modules/.bin/wrangler" ]; then
    echo "installing web dependencies (Wrangler only)"
    (cd "$web" && npm ci)
fi

if [ "$dry_run" = 1 ]; then
    (cd "$web" && npx --no-install wrangler deploy --dry-run)
else
    (cd "$web" && npx --no-install wrangler deploy)
    echo "deployed: the gateway now serves $tag, and the next release without a deploy"
fi
