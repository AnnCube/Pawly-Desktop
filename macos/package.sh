#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' rust/desktop/Cargo.toml | head -1)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
app="$tmp/disk/Pawly.app"
mkdir -p "$app/Contents/"{MacOS,Resources} "$tmp/Pawly.iconset" out
if [[ $# == 0 ]]; then
    export MACOSX_DEPLOYMENT_TARGET=12.0
    export RUSTFLAGS="--remap-path-prefix=$HOME=/build --remap-path-prefix=$PWD=/pawly"
    for arch in aarch64 x86_64; do
        cargo build --manifest-path rust/desktop/Cargo.toml --locked --release --target "$arch-apple-darwin"
        set -- "$@" "${CARGO_TARGET_DIR:-rust/desktop/target}/$arch-apple-darwin/release/pawly"
    done
fi
bin="$app/Contents/MacOS/pawly"
lipo -create "$@" -output "$bin"
chmod 755 "$bin"
lipo "$bin" -verify_arch arm64 x86_64
for size in 16 32 128 256 512; do
    for scale in 1 2; do
        px=$((size*scale))
        suffix=""
        if [[ $scale == 2 ]]; then suffix=@2x; fi
        sips -z "$px" "$px" rust/desktop/assets/pawly-128.png --out "$tmp/Pawly.iconset/icon_${size}x${size}$suffix.png" >/dev/null
    done
done
iconutil -c icns "$tmp/Pawly.iconset" -o "$app/Contents/Resources/Pawly.icns"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>io.github.anncube.pawly</string>
<key>CFBundleName</key><string>Pawly</string>
<key>CFBundleExecutable</key><string>pawly</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleIconFile</key><string>Pawly</string>
<key>CFBundleVersion</key><string>$version</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>LSMinimumSystemVersion</key><string>12.0</string>
<key>LSUIElement</key><true/>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - --timestamp=none "$app"
codesign --verify --strict --verbose "$app"
ln -s /Applications "$tmp/disk/Applications"
dmg="out/Pawly-$version-macOS-universal.dmg"
hdiutil create -ov -volname Pawly -srcfolder "$tmp/disk" -format UDZO "$dmg"
hdiutil verify "$dmg"
shasum -a 256 "$dmg"
