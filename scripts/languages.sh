#!/usr/bin/env bash
# Counts how much of Margo each language has, and writes the table in docs/languages.md.
# Run it when texts were translated.
source "$(dirname "$0")/common.sh"

[[ $# == 0 ]] || { help; exit 2; }
page=docs/languages.md
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The names of all texts in a folder. The name of the language itself is not a translation.
texts() {
    cat "$1"/*.ftl | sed -n 's/^\([a-z][a-z0-9-]*\) *=.*/\1/p' | grep -vx "language-name" | sort -u
}

texts locales/en-US >"$work/english"
all=$(wc -l <"$work/english")
{
    echo "| Language | Folder | Translated |"
    echo "| --- | --- | --- |"
    for folder in locales/*/; do
        folder=${folder%/}
        name=$(sed -n 's/^language-name = //p' "$folder/language.ftl" | tr -d '\r')
        texts "$folder" >"$work/own"
        own=$(comm -12 "$work/english" "$work/own" | wc -l)
        # Rounded down, so that 100 % means every text.
        echo "| $name | \`${folder#locales/}\` | $((own * 100 / all)) % |"
    done
} >"$work/table"

# Everything between the two marks is the table.
tr -d '\r' <"$page" | awk -v table="$work/table" '
    /<!-- languages end -->/ { inside = 0 }
    !inside { print }
    /<!-- languages -->/ {
        inside = 1
        while ((getline line <table) > 0) print line
    }' >"$work/page"

cp -f "$work/page" "$page"
cat "$work/table"
