#!/bin/sh
# Packs the trial app for macOS, signed for this computer only.
# usage: desktop/pack.sh FACTKEEP_PROGRAM [--trial]     prints where the app is
set -eu
here=$(cd "$(dirname "$0")" && pwd)
program=$1
kind=${2:-}
target=${CARGO_TARGET_DIR:-$here/target}
features=
app="$target/Factkeep Trial.app"
if [ "$kind" = --trial ]; then features="--features trial"; app="$target/tested/Factkeep Trial.app"; fi
# shellcheck disable=SC2086
cargo build --quiet --release --locked --manifest-path "$here/Cargo.toml" $features >&2
rm -rf "$app"
mkdir -p "$app/Contents/MacOS"
cp "$target/release/factkeep-desktop" "$app/Contents/MacOS/"
cp "$program" "$app/Contents/MacOS/factkeep"
cp "$here/Info.plist" "$app/Contents/"
codesign --force --sign - "$app/Contents/MacOS/factkeep" "$app/Contents/MacOS/factkeep-desktop" >&2
codesign --force --sign - "$app" >&2
echo "$app"
