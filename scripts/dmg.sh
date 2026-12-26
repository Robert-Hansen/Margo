#!/usr/bin/env bash
# Puts target/Margo-release into target/Margo.app, and that into target/Margo.dmg.
#
#   scripts/dmg.sh            after scripts/bundle.sh --release
#   scripts/dmg.sh --check    opens the .dmg, starts the app in it and tries an update
source "$(dirname "$0")/common.sh"

[[ $# == 0 || $* == --check ]] || { help; exit 2; }
[[ $(uname -s) == Darwin ]] || fail "Only macOS can make a .dmg"
programs=target/Margo-release
app=target/Margo.app
image=target/Margo.dmg
work=$(mktemp -d)
pid=
finish() {
    [[ -z $pid ]] || kill "$pid" 2>/dev/null || true
    [[ ! -d $work/disk ]] || hdiutil detach -quiet -force "$work/disk" || true
    rm -rf "$work"
}
trap finish EXIT

if [[ $* == --check ]]; then
    mkdir -p "$work/disk" "$work/settings" "$work/updated/update"
    hdiutil attach -quiet -nobrowse -readonly -mountpoint "$work/disk" "$image"
    [[ $(readlink "$work/disk/Applications") == /Applications ]] || fail "No link to Applications"
    # Like somebody who drags it to a folder.
    cp -R "$work/disk/Margo.app" "$work/"
    codesign --verify --deep --strict "$work/Margo.app"

    # It must still be there after a while, with a log that says it started.
    open -n --env "MARGO_SETTINGS=$work/settings" "$work/Margo.app"
    sleep 20
    pid=$(pgrep -f "$work/Margo.app/Contents/MacOS/margo" | head -n 1) || true
    [[ -n $pid ]] || fail "Margo.app did not stay open"
    grep -rq "starts on macOS" "$work/settings/log" || fail "Margo.app wrote no log"
    kill "$pid"
    pid=

    # An update puts the programs of the .tar.gz into the app.
    cp -f "$programs/margo" "$programs/margo-player" "$work/Margo.app/Contents/MacOS/"
    "$work/Margo.app/Contents/MacOS/margo" --check-update "$work/updated" ||
        fail "Margo.app does not start after an update"
    echo "Margo.dmg works"
    exit
fi

[[ -x $programs/margo ]] || fail "First run scripts/bundle.sh --release"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
# The oldest macOS that the program itself asks for.
oldest=$(otool -l "$programs/margo" | awk '$1 == "minos" && !found { print $2; found = 1 }')

# A text from the folder of one language.
text() {
    sed -n "s/^$2 = //p" "$1/mac.ftl"
}

rm -rf "$app" "$image"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$programs/margo" "$programs/margo-player" "$app/Contents/MacOS/"
cp "$programs/LICENSE" "$programs/THIRD_PARTY_NOTICES.txt" assets/margo.icns \
    "$app/Contents/Resources/"
cat >"$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key><string>en</string>
    <key>CFBundleExecutable</key><string>margo</string>
    <key>CFBundleIconFile</key><string>margo</string>
    <key>CFBundleIdentifier</key><string>io.github.robert-hansen.margo</string>
    <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
    <key>CFBundleName</key><string>Margo</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>$version</string>
    <key>CFBundleVersion</key><string>$version</string>
    <key>LSApplicationCategoryType</key><string>public.app-category.utilities</string>
    <key>LSMinimumSystemVersion</key><string>$oldest</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>NSAppleEventsUsageDescription</key><string>$(text locales/en-US mac-apple-events)</string>
    <key>NSLocalNetworkUsageDescription</key><string>$(text locales/en-US mac-local-network)</string>
</dict>
</plist>
EOF
plutil -lint "$app/Contents/Info.plist"
for file in locales/*/mac.ftl; do
    language=$(dirname "$file")
    name=$(basename "$language")
    folder=$app/Contents/Resources/${name%%-*}.lproj
    mkdir -p "$folder"
    : >"$folder/InfoPlist.strings"
    # A text that is missing in a language appears in English.
    for entry in NSAppleEventsUsageDescription:mac-apple-events \
        NSLocalNetworkUsageDescription:mac-local-network; do
        words=$(text "$language" "${entry#*:}")
        [[ -z $words ]] || echo "\"${entry%%:*}\" = \"$words\";" >>"$folder/InfoPlist.strings"
    done
    plutil -lint "$folder/InfoPlist.strings"
done

# Without a certificate of Apple. macOS then asks once, but would call an app without any
# signature damaged and offer no way to open it.
codesign --force --sign - "$app/Contents/MacOS/margo-player"
codesign --force --sign - "$app"

mkdir "$work/image"
cp -R "$app" "$work/image/"
ln -s /Applications "$work/image/Applications"
# Something in macOS may still look at the new files, and then this says "Resource busy".
for try in 1 2 3; do
    hdiutil create -quiet -ov -volname Margo -srcfolder "$work/image" -fs HFS+ -format UDZO \
        "$image" && break
    [[ $try -lt 3 ]] || fail "Could not make $image"
    sleep 5
done
echo "Built $image"
