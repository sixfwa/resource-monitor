#!/bin/sh
set -eu

cd "$(dirname "$0")"
cargo build --locked --release --target-dir target

bundle="target/Resource Monitor.app"
mkdir -p "$bundle/Contents/MacOS"
cp Info.plist "$bundle/Contents/Info.plist"
cp target/release/resource-monitor "$bundle/Contents/MacOS/resource-monitor"
codesign --force --sign - "$bundle"
printf 'Built %s\n' "$bundle"
