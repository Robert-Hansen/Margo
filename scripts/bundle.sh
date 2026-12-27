#!/usr/bin/env bash
# Builds Margo and its player into one folder.
#
#   scripts/bundle.sh              target/Margo-debug
#   scripts/bundle.sh --release    target/Margo-release, small and fast
#   scripts/bundle.sh --setup      also the Windows installer, target/Margo-Setup.exe
source "$(dirname "$0")/common.sh"

kind=debug
setup=
for option in "$@"; do
    case $option in
        --release) kind=release ;;
        --setup) kind=release setup=yes ;;
        *) help; exit 2 ;;
    esac
done
[[ -z $setup || -n $ending ]] || fail "The installer is only for Windows"

build() {
    if [[ $kind == release ]]; then
        cargo build --locked --release "$@"
    else
        cargo build --locked "$@"
    fi
}

# About names the commit. Only of a release, as every new commit would build a lot again.
if [[ $kind == release && -z ${MARGO_COMMIT:-} ]] && commit=$(git rev-parse HEAD 2>/dev/null); then
    export MARGO_COMMIT=$commit
fi

if [[ $kind == release ]]; then
    # The licenses of others are inside the program, and beside it.
    bash scripts/notices.sh
    export MARGO_NOTICES=yes
fi

build --package margo --package margo-player
folder=target/Margo-$kind
mkdir -p "$folder"
cp -f "target/$kind/margo$ending" "target/$kind/margo-player$ending" "$folder/"
if [[ $kind == release ]]; then
    # These belong to every copy that is given to others.
    cp -f LICENSE THIRD_PARTY_NOTICES.txt "$folder/"
fi
echo "Built $folder"

if [[ -n $setup ]]; then
    # The installer holds the files from the folder above.
    MARGO_PACK=1 build --package margo-installer
    cp -f target/release/margo-installer.exe target/Margo-Setup.exe
    echo "Built target/Margo-Setup.exe"
fi

# Where that library is missing the programs would not even start. .cargo/config.toml puts it in.
if [[ $kind == release && -n $ending ]]; then
    for file in "$folder/margo.exe" "$folder/margo-player.exe" ${setup:+target/Margo-Setup.exe}; do
        ! grep -aqi "vcruntime140[_0-9]*\.dll" "$file" || fail "$file needs VCRUNTIME140.dll"
    done
fi
