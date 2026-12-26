#!/usr/bin/env bash
# Starts Margo with a folder of your own music instead of YouTube Music.
#
#   scripts/local-music.sh "D:/Music"
music=${1:+$(cd "$1" && pwd)}
source "$(dirname "$0")/common.sh"
[[ -n $music ]] || { help; exit 2; }

running() {
    if [[ -n $ending ]]; then
        tasklist //FI "IMAGENAME eq margo.exe" | grep -qi "^margo.exe"
    else
        pgrep -x margo >/dev/null
    fi
}

! running || fail "Quit Margo first, so that two of them do not share the same settings"
app=target/Margo-debug/margo$ending
[[ -x $app ]] || scripts/bundle.sh
[[ -z $ending ]] || music=$(cygpath --mixed "$music")
exec "$app" --music-folder "$music"
