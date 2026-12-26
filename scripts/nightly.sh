#!/usr/bin/env bash
# Tags develop for a nightly build, starts it, and removes old ones. Runs in nightly.yml.
#
#   scripts/nightly.sh --dry-run    say what would happen
source "$(dirname "$0")/common.sh"
keep=7
dry=
[[ ${1:-} != --dry-run ]] || dry=yes

act() {
    echo "$ $*"
    [[ -n $dry ]] || "$@"
}

# Newest first. The time at the end puts them in order.
tags=$(git tag --list "v*-nightly.*" | awk -F. '{ print $NF, $0 }' | sort -r | cut -d" " -f2)
newest=$(head -n 1 <<<"$tags")
if [[ -n $newest && $(git rev-list -1 "$newest") == "$(git rev-parse HEAD)" ]]; then
    echo "Nothing new since $newest."
    exit
fi

# The version after the one in Cargo.toml: 0.1.3 becomes 0.2.0.
version=$(awk -F'[".]' '/^version = "/ { print $2 "." $3 + 1 ".0"; exit }' Cargo.toml)
tag=v$version-nightly.$(date -u +%Y%m%d%H%M)
act git tag "$tag"
act git push origin "$tag"
# A tag that a workflow pushes starts no other workflow.
act gh workflow run release.yml --ref "$tag"

tail -n "+$keep" <<<"$tags" | while read -r old; do
    [[ -n $old ]] || continue
    # A build that failed has a tag but no release.
    [[ -n $dry ]] || gh release delete "$old" --yes >/dev/null 2>&1 || true
    act git push origin --delete "$old"
done
