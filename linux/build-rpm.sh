#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
manifest=rust/desktop/Cargo.toml
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' "$manifest" | head -n1)
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/rust/desktop/target}"
# Keep local user, checkout, toolchain and dependency paths out of distributed binaries.
export RUSTFLAGS="--remap-path-prefix=$HOME=/build --remap-path-prefix=$PWD=/pawly"
cargo build --locked --release --manifest-path "$manifest"
desktop-file-validate linux/pawly.desktop
top=$(mktemp -d)
trap 'rm -rf -- "$top"' EXIT
mkdir -p "$top/SOURCES" out
cp "$CARGO_TARGET_DIR/release/pawly" linux/pawly.desktop linux/gnome/pawly@anncube.github.io/{metadata.json,extension.js} "$top/SOURCES/"
cp rust/desktop/assets/pawly-128.png "$top/SOURCES/pawly.png"
rpmbuild -bb --define "_topdir $top" --define "_buildhost pawly" \
    --define "pawly_version $version" linux/pawly.spec
for file in "$top"/RPMS/*/pawly-*.rpm; do
    rpm -K "$file"
    cp "$file" out/
    sha256sum "out/$(basename "$file")"
done
