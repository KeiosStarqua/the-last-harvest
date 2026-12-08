#!/usr/bin/env bash
# Print the next SemVer from Conventional Commits since the last release.
#
#   $1  last release tag (v1.2.3, empty when there is none)
#   $2  fallback version from Cargo.toml when there is no tag yet
#   stdin  commit subjects, newest first
#
# A breaking change bumps major, `feat:` bumps minor, anything else bumps patch,
# so every push to main can cut a release without touching Cargo.toml by hand.
set -euo pipefail

last=${1:-}
fallback=${2:-0.0.0}
commits=$(cat)

if [ -z "$last" ]; then
    echo "${fallback#v}"
    exit 0
fi

base=${last#v}
IFS=. read -r major minor patch <<<"$base"
major=${major:-0}
minor=${minor:-0}
patch=${patch:-0}

# `feat!:`, `fix(ui)!:` and the `BREAKING CHANGE:` footer all break semantics.
if grep -Eq '^[a-z]+(\([^)]*\))?!:' <<<"$commits" || grep -q 'BREAKING CHANGE' <<<"$commits"; then
    echo "$((major + 1)).0.0"
elif grep -Eq '^feat(\([^)]*\))?:' <<<"$commits"; then
    echo "$major.$((minor + 1)).0"
else
    echo "$major.$minor.$((patch + 1))"
fi
