#!/usr/bin/env bash
# Writes THIRD_PARTY_NOTICES.txt: the licenses of everything built into Margo, which must come
# with every copy of it. about.toml and about.hbs say how. scripts/bundle.sh does it for a release.
#
#   scripts/notices.sh            writes the file
#   scripts/notices.sh --check    only says whether a license or a copyright line is missing
source "$(dirname "$0")/common.sh"

[[ $# == 0 || $* == --check ]] || { help; exit 2; }
cargo about --version >/dev/null 2>&1 ||
    fail "no such command: cargo about. Run: cargo install --locked --features cli cargo-about"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
file=$work/notices.txt
if ! cargo about generate --locked --fail --workspace about.hbs >"$file" 2>"$work/log"; then
    cat "$work/log" >&2
    fail "A license is not in about.toml"
fi

# A package without a license file gets the bare text of its license. about.hbs then has the
# copyright line. `objc2` there also stands for `objc2-foundation`.
awk '
    /^\* [^ ]+: / { name = $2; sub(/:$/, "", name); known[name] = 1 }
    /^====/ { count = 0 }
    /^- / { names[++count] = $2 }
    /<copyright holders>/ {
        for (i = 1; i <= count; i++) {
            name = names[i]
            while (!(name in known) && sub(/[-_][^-_]*$/, "", name)) ;
            if (name in known) continue
            print names[i] " names no authors. Add its copyright line to about.hbs"
            failed = 1
        }
    }
    END { exit failed }' "$file" >&2

# Rune lists what it took from others in files that Cargo does not know about.
rune=$(cargo metadata --locked --format-version 1 |
    grep -oE '"manifest_path":"[^"]*[/\\]crates[/\\]+rune[/\\]+Cargo\.toml"' | head -n 1 |
    sed 's/^"manifest_path":"//; s/[/\\]*crates[/\\]*rune[/\\]*Cargo\.toml"$//; s/\\\\/\//g')
[[ -f $rune/THIRD_PARTY_NOTICES.md ]] || fail "The notices of Rune are not where they were"
for part in "$rune"/THIRD_PARTY_NOTICES.md "$rune"/crates/*/THIRD_PARTY_NOTICES.md; do
    printf '\n%s\n\n' "================================================================================"
    cat "$part"
done >>"$file"
tr -d '\r' <"$file" >"$work/clean.txt"

if [[ $* != --check ]]; then
    cp -f "$work/clean.txt" THIRD_PARTY_NOTICES.txt
    echo "Wrote THIRD_PARTY_NOTICES.txt"
fi
