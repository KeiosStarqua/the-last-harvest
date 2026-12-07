#!/usr/bin/env bash
# Deploy a published build to Cloudflare Workers.
#
# CI tests, compiles the WASM and publishes the result as a GitHub Release
# asset; this script only downloads that asset, checks it, and hands it to
# Wrangler. Nothing is compiled here, and no Cloudflare credential lives in
# GitHub.
#
#   ./scripts/deploy.sh            # newest release
#   ./scripts/deploy.sh v0.2.0     # rollback to an older version
#   ./scripts/deploy.sh --dry-run  # download and check, do not publish
#
# Needs `gh` (logged in) and Wrangler (`cd web && npm ci`, `wrangler login`).
set -euo pipefail

usage() {
    echo "usage: $0 [tag] [--dry-run]"
    echo "       tag defaults to the latest release; version tags are v0.2.0"
}

repo="KeiosStarqua/the-last-harvest"
tag=""
dry_run=0
while [ $# -gt 0 ]; do
    case "$1" in
        -h|--help) usage; exit 0 ;;
        --dry-run) dry_run=1; shift ;;
        -*) echo "unknown flag: $1" >&2; usage >&2; exit 2 ;;
        *) tag="$1"; shift ;;
    esac
done

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
web="$root/web"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

if [ -z "$tag" ]; then
    tag=$(gh release view --repo "$repo" --json tagName -q .tagName)
    echo "latest release: $tag"
fi

echo "downloading $tag/web-dist.tar.gz"
gh release download "$tag" --repo "$repo" --pattern web-dist.tar.gz --dir "$work"

# The archive comes from a public release, so refuse absolute paths and `..`
# before unpacking it.
if tar -tzf "$work/web-dist.tar.gz" | grep -Eq '(^/|(^|/)\.\.(/|$))'; then
    echo "refusing to unpack an archive with paths outside dist/" >&2
    exit 1
fi
mkdir -p "$work/dist"
tar -xzf "$work/web-dist.tar.gz" -C "$work/dist"

fail() {
    echo "artifact check failed: $1" >&2
    exit 1
}
[ -s "$work/dist/index.html" ] || fail "no index.html"
grep -q 'assets/' "$work/dist/index.html" || fail "index.html has no asset bundle"
wasm=$(find "$work/dist" -name '*.wasm' -type f -print -quit)
[ -n "$wasm" ] || fail "no .wasm file"
js=$(find "$work/dist" -name '*.js' -type f -print -quit)
[ -n "$js" ] || fail "no .js bundle"
bytes=$(wc -c < "$wasm")
[ "$bytes" -lt $((25 * 1048576)) ] ||
    fail "wasm is $((bytes / 1048576)) MiB, over Cloudflare's 25 MiB asset limit"

if [ ! -x "$web/node_modules/.bin/wrangler" ]; then
    echo "installing web dependencies (Wrangler only)"
    (cd "$web" && npm ci)
fi

rm -rf "$web/dist"
cp -R "$work/dist/." "$web/dist/"
echo "deploying $tag ($((bytes / 1048576)) MiB wasm)"

if [ "$dry_run" = 1 ]; then
    (cd "$web" && npx --no-install wrangler deploy --dry-run)
else
    (cd "$web" && npx --no-install wrangler deploy)
    echo "deployed $tag"
fi
