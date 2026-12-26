#!/usr/bin/env bash
# Checks the title of a pull request, because the release notes are made from it.
#
#   scripts/title.sh "feat(music): play albums"
source "$(dirname "$0")/common.sh"
[[ $# -eq 1 ]] || { help; exit 2; }

kinds="feat|fix|perf|build|ci|docs|refactor|test|style|chore|revert"
if [[ ! $1 =~ ^($kinds)(\([a-z0-9-]+\))?!?:\ [^\ ].*[^.\ ]$ ]]; then
    fail "The title should look like one of these, without a dot at the end:
  feat(music): play albums      something new
  fix(tasks): show every app    something works again
  perf: draw less               faster or lighter
  build: ... or ci: ...         packages and installers
These are not in the release notes: docs, refactor, test, style, chore, revert.
It is now: $1"
fi
echo "The title is fine."
