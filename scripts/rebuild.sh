#!/usr/bin/env bash
# Times how long a small change takes to build, to see whether a crate has become too big.
#
#   scripts/rebuild.sh                           a few typical files
#   scripts/rebuild.sh crates/look/src/lib.rs    these files
source "$(dirname "$0")/common.sh"
for path in "$@"; do [[ -f $path ]] || { help; exit 2; }; done
[[ $# -gt 0 ]] || set -- crates/{themes/pixel,ui/dice,ui/settings,ui/kit,core,platform}/src/lib.rs

file=
backup=$(mktemp)
restore() { [[ -z $file ]] || cat "$backup" >"$file"; }
trap 'restore; rm -f "$backup"' EXIT

build() { cargo build --quiet --package margo; }

build
TIMEFORMAT=%1R
for path in "$@"; do
    cat "$path" >"$backup"
    file=$path
    # A new function, because a comment changes nothing for the crates above.
    printf "\npub fn rebuild_%s() {}\n" "$RANDOM" >>"$file"
    took=$({ time build; } 2>&1)
    restore
    file=
    printf "%-40s%6s s\n" "$path" "$took"
    build
done
