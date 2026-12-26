#!/usr/bin/env bash
# Writes the release notes from the titles of the commits since the last finished version.
#
#   scripts/notes.sh v0.2.0    the notes of this tag, or of what is there now without one
source "$(dirname "$0")/common.sh"
[[ $# -le 1 ]] || { help; exit 2; }

# Nightly builds do not start new notes. By number, as develop does not have the tags of master.
last=$(git tag --list "v*" --sort=-v:refname |
    awk -v tag="${1:-}" '!/-nightly\./ && $0 != tag && !found { print; found = 1 }')

git log --no-merges --reverse --format=%s "${last:+$last..}HEAD" | awk '
    function add(group, line) {
        if (!seen[group, line]++) lines[group] = lines[group] "- " line "\n"
    }
    function upper(text) { return toupper(substr(text, 1, 1)) substr(text, 2) }
    BEGIN {
        split("New Fixed Faster Packages Other", names, " ")
        split("feat fix perf build ci", kinds, " ")
        for (i in kinds) group[kinds[i]] = i > 4 ? 4 : i
    }
    # A title in another form still shows up, under Other. Nothing is lost in silence.
    !/^[a-z]+(\([a-z0-9-]+\))?!?: / { add(5, upper($0)); next }
    {
        kind = $0
        sub(/[(!:].*/, "", kind)
        text = $0
        sub(/^[^:]*: */, "", text)
        scope = ""
        if (match($0, /^[a-z]+\([a-z0-9-]+\)/)) {
            scope = substr($0, length(kind) + 2, RLENGTH - length(kind) - 2)
            gsub(/-/, " ", scope)
            scope = "**" upper(scope) ":** "
        }
        if (kind in group) add(group[kind], scope upper(text))
        else if (kind !~ /^(docs|refactor|test|style|chore|revert)$/) add(5, upper($0))
    }
    END {
        for (i = 1; i <= 5; i++) if (lines[i]) printf "### %s\n\n%s\n", names[i], lines[i]
    }
'
