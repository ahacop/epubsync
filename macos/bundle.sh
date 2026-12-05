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

iconset="$(mktemp -d)/EpubSync.iconset"
mkdir "$iconset"
for size in 16 32 128 256 512; do
    /usr/bin/sips -z "$size" "$size" macos/icon.png --out "$iconset/icon_${size}x${size}.png" >/dev/null
    double=$((size * 2))
    /usr/bin/sips -z "$double" "$double" macos/icon.png --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
/usr/bin/iconutil -c icns "$iconset" -o "$app/Contents/Resources/EpubSync.icns"
rm -rf "$(dirname "$iconset")"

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
