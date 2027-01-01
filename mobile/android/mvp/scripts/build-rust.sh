#!/usr/bin/env bash
# Build the shared Rust core (mobile/uniffi) for Android and stage the JNI libraries.
#
# Usage: mobile/android/mvp/scripts/build-rust.sh
# Output (git-ignored, packaged by Gradle from app/target/jniLibs):
#   mobile/android/mvp/app/target/jniLibs/arm64-v8a/libfactkeep_mobile_uniffi.so
#   mobile/android/mvp/app/target/jniLibs/armeabi-v7a/libfactkeep_mobile_uniffi.so
#   mobile/android/mvp/app/target/jniLibs/x86_64/libfactkeep_mobile_uniffi.so
#
# Needs: an Android NDK r27+ in ANDROID_NDK_HOME, a Rust toolchain with the targets
# aarch64-linux-android, armv7-linux-androideabi and x86_64-linux-android, and cargo on PATH.
# On this lab host, ANDROID_NDK_HOME/RUSTUP_HOME/CARGO_HOME live in /tmp/fk-android-toolchain;
# the script sources that env file when it is present and ANDROID_NDK_HOME is not already set.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../../.." && pwd)"
APP="$ROOT/mobile/android/mvp/app"
UNIFFI="$ROOT/mobile/uniffi"
TARGET_DIR="$APP/target/rust"
JNI_DIR="$APP/target/jniLibs"

if [ -z "${ANDROID_NDK_HOME:-}" ] && [ -f /tmp/fk-android-toolchain/env-android-rust.sh ]; then
  # shellcheck disable=SC1091
  . /tmp/fk-android-toolchain/env-android-rust.sh
fi
: "${ANDROID_NDK_HOME:?Set ANDROID_NDK_HOME to an Android NDK (r27+), or source the lab env file.}"
command -v cargo >/dev/null 2>&1 || { echo "build-rust: cargo is not on PATH" >&2; exit 2; }

case "$(uname -s)" in
  Darwin) HOST_TAG=darwin-x86_64 ;;
  Linux) HOST_TAG=linux-x86_64 ;;
  *) echo "build-rust: unsupported build host $(uname -s)" >&2; exit 2 ;;
esac
TOOLS="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/$HOST_TAG/bin"
API=26   # the app's minSdk
[ -x "$TOOLS/aarch64-linux-android$API-clang" ] || { echo "build-rust: NDK clang not found under $TOOLS" >&2; exit 2; }

# NDK linkers and 16 KB page alignment (Android 15+ devices; NDK r27 does not default to it).
# --remap-path-prefix: Rust panic messages embed source paths; remap the repository root to
# /factkeep so the shipped .so carries no home-folder path (R25 security finding L-01).
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$TOOLS/aarch64-linux-android$API-clang"
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER="$TOOLS/armv7a-linux-androideabi$API-clang"
export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$TOOLS/x86_64-linux-android$API-clang"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384 --remap-path-prefix=$ROOT=/factkeep"
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384 --remap-path-prefix=$ROOT=/factkeep"
export CARGO_TARGET_X86_64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384 --remap-path-prefix=$ROOT=/factkeep"
# C dependencies (aws-lc-sys through cc) use the NDK clang and LLVM ar.
export CC_aarch64_linux_android="$TOOLS/aarch64-linux-android$API-clang"
export CC_armv7_linux_androideabi="$TOOLS/armv7a-linux-androideabi$API-clang"
export CC_x86_64_linux_android="$TOOLS/x86_64-linux-android$API-clang"
export AR_aarch64_linux_android="$TOOLS/llvm-ar"
export AR_armv7_linux_androideabi="$TOOLS/llvm-ar"
export AR_x86_64_linux_android="$TOOLS/llvm-ar"

abi_for() {
  case "$1" in
    aarch64-linux-android) echo arm64-v8a ;;
    armv7-linux-androideabi) echo armeabi-v7a ;;
    x86_64-linux-android) echo x86_64 ;;
    *) echo "unknown target $1" >&2; exit 2 ;;
  esac
}

mkdir -p "$JNI_DIR"
for triple in aarch64-linux-android armv7-linux-androideabi x86_64-linux-android; do
  abi="$(abi_for "$triple")"
  echo "[build-rust] mobile/uniffi -> $triple ($abi)"
  cargo build --locked --release --manifest-path "$UNIFFI/Cargo.toml" --target "$triple" --target-dir "$TARGET_DIR"
  so="$TARGET_DIR/$triple/release/libfactkeep_mobile_uniffi.so"
  [ -f "$so" ] || { echo "[build-rust] missing $so" >&2; exit 1; }
  mkdir -p "$JNI_DIR/$abi"
  cp "$so" "$JNI_DIR/$abi/libfactkeep_mobile_uniffi.so"
  if [ -x "$TOOLS/llvm-strip" ]; then
    "$TOOLS/llvm-strip" --strip-unneeded "$JNI_DIR/$abi/libfactkeep_mobile_uniffi.so" || true
  fi
  symbols="$("$TOOLS/llvm-nm" -D --defined-only "$JNI_DIR/$abi/libfactkeep_mobile_uniffi.so" 2>/dev/null | grep -c 'uniffi_factkeep_mobile_uniffi' || true)"
  if [ "${symbols:-0}" -lt 10 ]; then
    echo "[build-rust] $abi exports only ${symbols:-0} UniFFI symbols; refusing to stage it" >&2
    exit 1
  fi
  echo "[build-rust] $abi: $(wc -c < "$JNI_DIR/$abi/libfactkeep_mobile_uniffi.so" | tr -d ' ') bytes, $symbols UniFFI symbols"
done

echo "[build-rust] staged in $JNI_DIR"
ls -lh "$JNI_DIR"/*/libfactkeep_mobile_uniffi.so
