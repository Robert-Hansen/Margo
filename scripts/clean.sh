#!/usr/bin/env bash
# Frees the space of old builds. The finished programs in target/ always stay.
#
#   scripts/clean.sh          old builds of our own crates, and leftovers of other tools
#   scripts/clean.sh --all    also the built dependencies, so the next build takes minutes
source "$(dirname "$0")/common.sh"
case "${1:-}" in
    "" | --all) ;;
    *) help; exit 2 ;;
esac
[[ -d target ]] || exit 0

# The free space of the disk. Adding up the files of target/ takes minutes.
free() { df -Pm target | awk 'END { print $(NF - 2) }'; }

# Prints the builds of our crates that are an hour older than the newest one of the same crate.
old_builds() {
    local format=(-c "%Y %n")
    stat "${format[@]}" . >/dev/null 2>&1 || format=(-f "%m %N")
    find "$1"/build/margo* -type f -exec stat "${format[@]}" {} + 2>/dev/null | awk '
        {
            split($2, part, "/")
            crate = part[4]; build = part[1] "/" part[2] "/" part[3] "/" crate "/" part[5]
            of[build] = crate
            if ($1 > last[build]) last[build] = $1
            if ($1 > newest[crate]) newest[crate] = $1
        }
        END { for (build in of) if (last[build] < newest[of[build]] - 3600) print build }'
}

before=$(free)
for path in target/*; do
    case $path in
        # What bundle.sh and showcase.py make, and a copy that somebody runs.
        target/Margo-debug | target/Margo-release | target/Margo-try | target/Margo-Setup.exe | target/showcase | target/CACHEDIR.TAG) ;;
        target/debug | target/release)
            if [[ ${1:-} == --all ]]; then
                rm -rf "$path" || true
            else
                rm -rf "$path/incremental" || true
                # A program that runs right now cannot be removed on Windows, and stays.
                old_builds "$path" | while read -r build; do rm -rf "$build" || true; done
            fi
            ;;
        *) rm -rf "$path" || true ;;
    esac
done
after=$(free)
echo "Freed $((after - before)) MB. The disk has $after MB free."
