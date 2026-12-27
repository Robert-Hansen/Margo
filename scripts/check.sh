#!/usr/bin/env bash
# Runs what GitHub checks for a pull request, and says in one line each what passed.
#
#   scripts/check.sh              everything
#   scripts/check.sh lint test    only these: format, crates, licenses, lint, dependencies, test
source "$(dirname "$0")/common.sh"

log=$(mktemp)
trap 'rm -f "$log"' EXIT
wanted=" $* "
failed=
step() {
    local name=$1 start=$SECONDS word=ok
    shift
    [[ $wanted == *[a-z]* && $wanted != *" $name "* ]] && return
    if ! "$@" >"$log" 2>&1; then
        word=FAILED failed=yes
        grep -q "no such command" "$log" && word="not installed"
    fi
    printf "%-15s%-15s%4d s\n" "$name" "$word" $((SECONDS - start))
    [[ $word != FAILED ]] || tail -n 60 "$log"
}

step format cargo fmt --all --check
step crates bash scripts/crates.sh --check
step licenses bash scripts/notices.sh --check
step lint cargo clippy --workspace --all-targets --locked -- -D warnings
step dependencies cargo deny --locked check
step test cargo test --workspace --tests --locked
[[ -z $failed ]]
