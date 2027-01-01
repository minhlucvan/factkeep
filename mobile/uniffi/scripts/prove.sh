#!/usr/bin/env bash
# Rebuild the UniFFI facade, regenerate Swift and Kotlin bindings, compile the
# macOS Swift consumer against them and run the state-transition smoke.
#
# This proves the shared Rust core is callable through generated UniFFI 0.32
# bindings on a macOS host. It does NOT build an iOS or Android app: no Xcode,
# no Android SDK/JDK, no Kotlin compilation.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$here"

# In this sandbox the default ~/.cargo cache was not readable and a CARGO_HOME
# under /tmp broke askama's path resolution (the /tmp -> private/tmp symlink),
# so the proof keeps a cargo home under the git-ignored target/ (never a
# source folder: it holds downloaded crates and their own example paths).
# Any normal CARGO_HOME works too.
if [ -z "${CARGO_HOME:-}" ] && [ -d "$here/target/cargo-home" ]; then
  export CARGO_HOME="$here/target/cargo-home"
fi

echo "== rust tests (facade over mobile/core) =="
cargo test --quiet

echo "== release library (cdylib + staticlib) =="
cargo build --release --quiet

echo "== generate Swift + Kotlin bindings (uniffi-bindgen, library mode) =="
rm -rf generated/swift generated/kotlin
mkdir -p generated/swift generated/kotlin
cargo run --quiet --features cli --bin uniffi-bindgen -- generate \
  --library target/release/libfactkeep_mobile_uniffi.dylib \
  --language swift --out-dir generated/swift
cargo run --quiet --features cli --bin uniffi-bindgen -- generate \
  --library target/release/libfactkeep_mobile_uniffi.dylib \
  --language kotlin --out-dir generated/kotlin

echo "== compile Swift consumer (generated Swift + Rust dylib) =="
mkdir -p "$here/target/swift-module-cache"
swiftc -O -module-cache-path "$here/target/swift-module-cache" \
  -Xcc -fmodule-map-file="$here/generated/swift/factkeep_mobile_uniffiFFI.modulemap" \
  -Xcc -I"$here/generated/swift" \
  -L "$here/target/release" -lfactkeep_mobile_uniffi \
  -Xlinker -rpath -Xlinker "$here/target/release" \
  generated/swift/factkeep_mobile_uniffi.swift consumers/swift/main.swift \
  -o target/swift-smoke

echo "== run Swift smoke (dynamic) =="
./target/swift-smoke ../mvp/fixture.json ../spec/today.json

echo "== compile + run Swift smoke against the static archive (iOS-style link) =="
swiftc -O -module-cache-path "$here/target/swift-module-cache" \
  -Xcc -fmodule-map-file="$here/generated/swift/factkeep_mobile_uniffiFFI.modulemap" \
  -Xcc -I"$here/generated/swift" \
  generated/swift/factkeep_mobile_uniffi.swift consumers/swift/main.swift \
  target/release/libfactkeep_mobile_uniffi.a \
  -o target/swift-smoke-static
./target/swift-smoke-static ../mvp/fixture.json ../spec/today.json

echo "== compile + run Swift bridge smoke (UiListener + uiJson + revision + refreshAsync) =="
swiftc -O -module-cache-path "$here/target/swift-module-cache" \
  -Xcc -fmodule-map-file="$here/generated/swift/factkeep_mobile_uniffiFFI.modulemap" \
  -Xcc -I"$here/generated/swift" \
  generated/swift/factkeep_mobile_uniffi.swift consumers/swift/bridge.swift \
  target/release/libfactkeep_mobile_uniffi.a -o target/swift-bridge-smoke
./target/swift-bridge-smoke ../mvp/fixture.json

echo "== generated files =="
find generated -type f | sort