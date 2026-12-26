#!/usr/bin/env bash
# Starts a run on GitHub again if all that went wrong is that no machine was free. GitHub gives
# up after 15 minutes, which happens with Macs. Runs in again.yml.
#
#   scripts/again.sh 51990834900              the number of the run
#   scripts/again.sh 51990834900 --dry-run    say what would happen
source "$(dirname "$0")/common.sh"
[[ ${1:-} =~ ^[0-9]+$ ]] || { help; exit 2; }
run=repos/{owner}/{repo}/actions/runs/$1
most=5

read -r tries workflow event branch < <(gh api "$run" \
    --jq '"\(.run_attempt) \(.workflow_id) \(.event) \(.head_branch)"')
jobs=$(gh api "$run/jobs?per_page=100" --jq '.jobs[]
    | select(.conclusion == "failure" or .conclusion == "cancelled") | .id')
[[ -n $jobs ]] || { echo "Nothing went wrong."; exit; }
for job in $jobs; do
    gh api "repos/{owner}/{repo}/check-runs/$job/annotations" --jq '.[].message' |
        grep "was not acquired by Runner" >/dev/null ||
        { echo "Job $job had a machine, so it has another problem."; exit; }
done
[[ $tries -lt $most ]] || { echo "No machine was free $tries times. That is enough."; exit; }
# An older run would stop the one of a newer commit.
newest=$(gh run list --workflow "$workflow" --event "$event" --branch "$branch" --limit 1 \
    --json databaseId --jq '.[0].databaseId')
[[ $newest == "$1" ]] || { echo "Run $newest is newer."; exit; }

echo "No machine was free. Starting again after try $tries."
[[ ${2:-} == --dry-run ]] || gh run rerun "$1" --failed
