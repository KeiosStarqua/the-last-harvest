#!/usr/bin/env bash
# Write manifest.json for one immutable release: the page asks the Worker for a
# path, the manifest says which flat release asset holds it, with what type.
#
#   $1  tag (v1.2.3)
#   $2  commit sha
#   $3  directory to index (manifest.json is written into it)
#
# Asset names replace "/" with "__" because a GitHub release asset name cannot
# contain a slash; the manifest is the only place the mapping lives.
set -euo pipefail

tag=$1
sha=$2
dir=$3
[ -d "$dir" ] || { echo "no such directory: $dir" >&2; exit 2; }

out=$(mktemp)
jq -n --arg version "$tag" --arg sha "$sha" \
    '{version: $version, sha: $sha, assets: {}}' >"$out"

while IFS= read -r file; do
    path=/${file#"$dir"/}
    asset=${path#/}
    asset=${asset//\//__}

    case ${file##*.} in
        html) type="text/html; charset=utf-8" ;;
        js) type="text/javascript; charset=utf-8" ;;
        css) type="text/css; charset=utf-8" ;;
        json) type="application/json" ;;
        wasm) type="application/wasm" ;;
        wesl) type="text/plain; charset=utf-8" ;;
        svg) type="image/svg+xml" ;;
        png) type="image/png" ;;
        webp) type="image/webp" ;;
        *) type="application/octet-stream" ;;
    esac

    jq --arg path "$path" --arg asset "$asset" --arg type "$type" \
        --argjson size "$(stat -c%s "$file")" \
        --arg sha256 "$(sha256sum "$file" | cut -d' ' -f1)" \
        '.assets[$path] = {asset: $asset, type: $type, size: $size, sha256: $sha256}' \
        "$out" >"$out.next"
    mv "$out.next" "$out"
done < <(find "$dir" -type f ! -name manifest.json | sort)

mv "$out" "$dir/manifest.json"
jq -c '{version, sha, files: (.assets | length)}' "$dir/manifest.json"
