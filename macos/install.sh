#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
[ "$(uname -sm)" = "Darwin arm64" ] || { echo "Requires Apple Silicon macOS" >&2; exit 1; }
tool=$(command -v m1ddc) || { echo "Install m1ddc first (see README)" >&2; exit 1; }
"$tool" display list all | grep -F '] LG ULTRAGEAR+ (' || { echo "No LG ULTRAGEAR+ found" >&2; exit 1; }
cargo build --release --locked
app="$HOME/Applications/Portflip.app"
mkdir -p "$app/Contents/MacOS"
install -m 644 macos/Info.plist "$app/Contents/"
install -m 755 target/release/portflip "$app/Contents/MacOS/"
install -m 755 "$tool" "$app/Contents/MacOS/m1ddc"
codesign --force --deep --sign - "$app"
open "$app"
