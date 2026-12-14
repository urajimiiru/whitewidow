#!/bin/bash
# Run from any directory on a Mac with Rust and the Command Line Tools.
set -euo pipefail
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=13.0
app="$PWD/dist/WhiteWidow.app"
bin="$app/Contents/MacOS/whitewidow"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp packaging/Info.plist "$app/Contents/"
cp packaging/WhiteWidow.icns "$app/Contents/Resources/"
case "$#" in
  0)
    cargo build --locked --release
    cp target/release/whitewidow "$bin"
    ;;
  1)
    if [[ "$1" != "--universal" ]]; then echo "Use --universal or no arguments" >&2; exit 2; fi
    cargo build --locked --release --target aarch64-apple-darwin --target x86_64-apple-darwin
    lipo -create target/{aarch64,x86_64}-apple-darwin/release/whitewidow -output "$bin"
    lipo "$bin" -verify_arch arm64 x86_64
    ;;
  *) exit 2 ;;
esac
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - "$app"
codesign --verify --strict --verbose=2 "$app"
ditto -c -k --keepParent "$app" dist/WhiteWidow-macOS.zip
shasum -a 256 dist/WhiteWidow-macOS.zip
