#!/usr/bin/env bash
# Lists our crates by size, and checks the rules that keep them small and easy to find.
#
#   scripts/crates.sh            the list
#   scripts/crates.sh --check    only the check. It fails when a crate breaks a rule
source "$(dirname "$0")/common.sh"

known=$(cargo tree --workspace --depth 0 --prefix none --locked | grep -c " v") || true
{ find crates tests -name Cargo.toml; find crates tests -name "*.rs"; } |
    awk -v known="$known" -v only_check="${1:-}" '
    function wrong(text) { problems = problems text "\n" }

    # The manifests come first, so every folder of a crate is known before its code.
    /Cargo\.toml$/ {
        folder = $0; sub(/\/Cargo\.toml$/, "", folder)
        crates[++count] = folder; lines[folder] = longest[folder] = 0
        name = folder; sub(/^crates/, "margo", name); gsub(/\//, "-", name)
        # The programs have the names that people see.
        if (folder == "crates/app") name = "margo"
        if (folder == "crates/player/program") name = "margo-player"
        if (folder == "tests") name = "margo-tests"
        named = linted = part = 0
        while ((getline line < $0) > 0) {
            if (line == "name = \"" name "\"") named = 1
            if (line ~ /^\[/) part = line
            if (part == "[lints]" && line == "workspace = true") linted = 1
        }
        close($0)
        if (!named) wrong(folder ": the name should be " name)
        # Without this a crate silently skips every lint of the workspace.
        if (!linted) wrong(folder ": Cargo.toml needs [lints] with workspace = true")
        next
    }
    {
        n = 0
        while ((getline line < $0) > 0) n++
        close($0)
        folder = $0
        while (!(folder in lines) && sub(/\/[^\/]*$/, "", folder)) ;
        lines[folder] += n; all += n
        if (n > longest[folder]) longest[folder] = n
        if (n > 1000) wrong($0 ": " n " lines, split it at 1000")
    }
    END {
        list = "sort -k2,2nr"
        if (only_check != "--check") {
            printf "%-32s%7s%15s\n", "Crate", "Lines", "Longest file"
            fflush()
            for (i = 1; i <= count; i++) printf "%-32s%7d%15d\n", crates[i], lines[crates[i]], longest[crates[i]] | list
            close(list)
        }
        for (i = 1; i <= count; i++) if (lines[crates[i]] > 7000) wrong(crates[i] ": more than 7000 lines, split it")
        if (known != count) wrong("Cargo knows " known " crates, but there are " count ". Look at members in Cargo.toml")
        print count " crates, " all " lines."
        if (problems) { printf "%s", problems; exit 1 }
    }'
