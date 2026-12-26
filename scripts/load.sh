#!/usr/bin/env bash
# Shows what a running Margo costs: processor and memory.
#
#   scripts/load.sh [seconds, default 10]
source "$(dirname "$0")/common.sh"
seconds=${1:-10}
[[ $seconds =~ ^[1-9][0-9]*$ ]] || { help; exit 2; }

# Prints for each program: number, name, processor seconds so far, memory in MB.
look() {
    if [[ -n $ending ]]; then
        powershell.exe -NoProfile -Command 'Get-Process margo, margo-player -ErrorAction Ignore | ForEach-Object {
            [string]::Format([cultureinfo]::InvariantCulture, "{0} {1} {2} {3}", $_.Id, $_.Name,
                $_.TotalProcessorTime.TotalSeconds, [int]($_.PrivateMemorySize64 / 1MB)) }; exit 0' | tr -d '\r'
    else
        # The time is [days-]hours:minutes:seconds.
        ps -A -o pid=,time=,rss=,comm= | awk '
            $4 ~ /(^|\/)margo(-player)?$/ {
                n = split($2, part, /[-:]/)
                time = part[n] + 60 * part[n - 1] + (n > 2 ? 3600 * part[n - 2] : 0) + (n > 3 ? 86400 * part[n - 3] : 0)
                sub(/.*\//, "", $4)
                print $1, $4, time, int($3 / 1024)
            }'
    fi
}

before=$(look)
[[ -n $before ]] || fail "Start Margo first"
sleep "$seconds"
printf "%-15s%8s%16s%12s\n" Program Number "% of one core" "Memory MB"
{ echo "$before"; look; } | awk -v seconds="$seconds" '
    $1 in time { printf "%-15s%8d%16.1f%12d\n", $2, $1, ($3 - time[$1]) / seconds * 100, $4; next }
    { time[$1] = $3 }'
