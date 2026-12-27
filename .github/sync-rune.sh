#!/usr/bin/env bash
# Merges upstream's packages/desktop at a commit of anomalyco/opencode into the checked out fork.
set -euo pipefail

repo=https://github.com/anomalyco/opencode.git
base=$(cat .github/rune-upstream)
target=${1:?Expected an upstream commit}
[[ $base =~ ^[0-9a-f]{40}$ && $target =~ ^[0-9a-f]{40}$ ]]
git diff --quiet && git diff --cached --quiet || { echo 'Expected a clean checkout' >&2; exit 1; }
if [[ $base == "$target" ]]; then exit 0; fi

# Only the two trees are compared, so neither the history nor the other packages are downloaded.
git remote get-url opencode >/dev/null 2>&1 || git remote add opencode "$repo"
git fetch --quiet --no-tags --depth 1 --filter=blob:none opencode "$base" "$target"
if ! merged=$(git merge-tree --write-tree --name-only --merge-base="$base:packages/desktop" 'HEAD^{tree}' "$target:packages/desktop"); then
  printf 'Upstream conflicts with the fork:\n%s\n' "$merged" >&2
  exit 1
fi
git read-tree -u --reset "$merged"
echo "$target" > .github/rune-upstream
git add .github/rune-upstream
