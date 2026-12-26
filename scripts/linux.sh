#!/usr/bin/env bash
# Puts target/Margo-release into the Linux packages: target/packages/margo.deb, .rpm,
# .pkg.tar.zst and .AppImage.
#
#   scripts/linux.sh            after scripts/bundle.sh --release
#   scripts/linux.sh --check    installs them in other systems with Docker and starts Margo
source "$(dirname "$0")/common.sh"

[[ $# == 0 || $* == --check ]] || { help; exit 2; }
[[ $(uname -sm) == "Linux x86_64" ]] || fail "Only Linux on x86_64 can make these packages"
programs=target/Margo-release
out=target/packages
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

if [[ $* == --check ]]; then
    names=()
    jobs=()
    # Looks for every library, and lets Margo try itself.
    start="ldd /usr/lib/margo/margo /usr/lib/margo/margo-player >/tmp/libraries
        if grep 'not found' /tmp/libraries; then exit 1; fi
        test -s /usr/share/applications/margo.desktop
        mkdir -p /tmp/settings/update
        margo --check-update /tmp/settings"
    # try <name> <image> <commands>
    try() {
        docker run --rm -v "$PWD/$out:/packages:ro" "$2" sh -ec "$3" >"$work/$1.log" 2>&1 &
        names+=("$1")
        jobs+=($!)
    }
    apt="export DEBIAN_FRONTEND=noninteractive
        apt-get update -q
        apt-get install -qy --no-install-recommends /packages/margo.deb
        $start"
    try Ubuntu ubuntu:22.04 "$apt"
    try Debian debian:13 "$apt"
    try Fedora fedora:latest "dnf install -yq /packages/margo.rpm
        $start"
    # Its downloads can take ten minutes, so this only asks whether it has all that Margo needs.
    try openSUSE opensuse/tumbleweed:latest \
        "zypper -nq install --dry-run --allow-unsigned-rpm --no-recommends /packages/margo.rpm"
    try Arch archlinux:latest "pacman -Syu --noconfirm
        pacman -U --noconfirm /packages/margo.pkg.tar.zst
        $start"
    failed=
    for i in "${!names[@]}"; do
        if wait "${jobs[$i]}"; then
            echo "${names[$i]}: works"
        else
            tail -n 30 "$work/${names[$i]}.log"
            echo "${names[$i]}: failed"
            failed=yes
        fi
    done
    # Unpacked, because not every system can mount it. It uses the libraries of this one.
    mkdir -p "$work/settings/update"
    if APPIMAGE_EXTRACT_AND_RUN=1 "$out/margo.AppImage" --check-update "$work/settings"; then
        echo "AppImage: works"
    else
        echo "AppImage: failed"
        failed=yes
    fi
    [[ -z $failed ]]
    exit
fi

[[ -x $programs/margo ]] || fail "First run scripts/bundle.sh --release"
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
# A nightly has its own number, which comes before that of the finished version.
case ${MARGO_RELEASE:-} in v*) VERSION=${MARGO_RELEASE#v} ;; esac
export VERSION

# get <file> <checksum> <address>
get() {
    curl --proto '=https' --retry 5 -sSLf -o "$work/$1" "$3"
    echo "$2  $work/$1" | sha256sum --quiet -c
}
github=https://github.com
runtime=20251108
get nfpm.tgz 494554fc9105c0bcea5c5e8e6cb9b4ac155ff5b22f27501c9e9e8d8803ca1c15 \
    $github/goreleaser/nfpm/releases/download/v2.49.2/nfpm_2.49.2_Linux_x86_64.tar.gz
get appimagetool ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0 \
    $github/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage
get runtime 2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d \
    $github/AppImage/type2-runtime/releases/download/$runtime/runtime-x86_64
get runtime.txt aa154fc9070614bbe7921f89db11efd1dba7a1f3a41685958110e2230f9c0ca1 \
    https://raw.githubusercontent.com/AppImage/type2-runtime/$runtime/LICENSE
tar -xzf "$work/nfpm.tgz" -C "$work" nfpm
chmod +x "$work/appimagetool"

rm -rf "$out"
mkdir -p "$out"
for kind in deb rpm archlinux; do
    ending=$kind
    version=$VERSION
    if [[ $kind == archlinux ]]; then
        ending=pkg.tar.zst
        # Only without the hyphen does pacman put a nightly before the finished version.
        version=${VERSION/-nightly/nightly}
    fi
    VERSION=$version "$work/nfpm" package --config assets/linux/packages.yaml --packager $kind \
        --target "$out/margo.$ending"
done

# The AppImage starts AppRun, and takes the name and icon from the top of its folder.
app=$work/Margo.AppDir
mkdir -p "$app/usr/lib/margo" "$app/usr/share/licenses/margo"
cp "$programs/margo" "$programs/margo-player" "$app/usr/lib/margo/"
cp "$programs/LICENSE" "$programs/THIRD_PARTY_NOTICES.txt" "$app/usr/share/licenses/margo/"
{
    echo "The part that opens this file is type2-runtime $runtime. It contains libfuse (LGPL-2.1)."
    echo "Its source: $github/AppImage/type2-runtime/tree/$runtime"
    echo
    cat "$work/runtime.txt"
} >"$app/usr/share/licenses/margo/runtime.txt"
cp assets/linux/margo.desktop assets/margo.png "$app/"
ln -s usr/lib/margo/margo "$app/AppRun"
APPIMAGE_EXTRACT_AND_RUN=1 ARCH=x86_64 "$work/appimagetool" --no-appstream \
    --runtime-file "$work/runtime" "$app" "$out/margo.AppImage"
ls -lh "$out"
