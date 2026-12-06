#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

bin="${BIN:-target/release}"
version="${VERSION:-$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)}"
identity="${IDENTITY:--}"
read -r -a sign_flags <<< "${SIGN_FLAGS:-}"
sparkle="${SPARKLE:-}"

app=target/macos/EpubSync.app
plist="$app/Contents/Info.plist"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$bin/epubsync-app" "$bin/epubsync" "$app/Contents/MacOS/"
cp macos/Info.plist "$plist"
/usr/bin/plutil -replace CFBundleShortVersionString -string "$version" "$plist"
/usr/bin/plutil -replace CFBundleVersion -string "$version" "$plist"

# actool compiles the Icon Composer package into Assets.car, which holds the
# layered Liquid Glass icon and flat renditions, and EpubSync.icns for older
# systems. It needs an Xcode that reads .icon packages (26 or later). The Nix
# shell points DEVELOPER_DIR at its own SDK, which has no actool.
case "${DEVELOPER_DIR:-}" in /nix/store/*) unset DEVELOPER_DIR ;; esac
partial="$(mktemp)"
/usr/bin/xcrun actool --compile "$PWD/$app/Contents/Resources" --platform macosx \
    --minimum-deployment-target 11.0 --app-icon EpubSync \
    --output-partial-info-plist "$partial" "$PWD/macos/EpubSync.icon" >/dev/null
rm -f "$partial"
for f in Assets.car EpubSync.icns; do
    [ -s "$app/Contents/Resources/$f" ] || { echo "actool did not write $f" >&2; exit 1; }
done

sign() { /usr/bin/codesign --force ${sign_flags[@]+"${sign_flags[@]}"} --sign "$identity" "$@"; }

if [ -n "$sparkle" ]; then
    if /usr/bin/plutil -extract SUPublicEDKey raw "$plist" | grep -qx SPARKLE_PUBLIC_KEY; then
        echo "macos/Info.plist has no Sparkle public key: set SUPublicEDKey" >&2
        exit 1
    fi
    mkdir -p "$app/Contents/Frameworks"
    /usr/bin/ditto "$sparkle" "$app/Contents/Frameworks/Sparkle.framework"
    framework="$app/Contents/Frameworks/Sparkle.framework"
    sign "$framework/Versions/B/XPCServices/Installer.xpc"
    sign --preserve-metadata=entitlements "$framework/Versions/B/XPCServices/Downloader.xpc"
    sign "$framework/Versions/B/Autoupdate"
    sign "$framework/Versions/B/Updater.app"
    sign "$framework"
else
    /usr/bin/plutil -remove SUFeedURL "$plist"
    /usr/bin/plutil -remove SUPublicEDKey "$plist"
fi

sign "$app/Contents/MacOS/epubsync"
sign "$app"
/usr/bin/codesign --verify --strict --deep "$app"
echo "built $app ($version)"
