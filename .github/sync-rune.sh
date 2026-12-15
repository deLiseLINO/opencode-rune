#!/usr/bin/env bash
set -euo pipefail

base=$(cat .github/rune-upstream)
target=${1:?Expected an upstream commit}
[[ $base =~ ^[0-9a-f]{40}$ && $target =~ ^[0-9a-f]{40}$ ]]
git merge-base --is-ancestor "$base" "$target"
git diff --quiet && git diff --cached --quiet || { echo 'Expected a clean checkout' >&2; exit 1; }
if [[ $base == "$target" ]]; then exit 0; fi

# Apply the upstream delta to the combined fork, not to each historical customization.
git diff --binary --no-renames "$base" "$target" -- . ':(exclude).github/workflows' | git apply --allow-empty --3way --index
echo "$target" > .github/rune-upstream
git add .github/rune-upstream
