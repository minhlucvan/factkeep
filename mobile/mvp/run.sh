#!/usr/bin/env bash
# Build and launch the Factkeep mobile MVP host app.
#
# This builds the macOS SwiftUI/AppKit host (sources under mobile/swift/Mvp/),
# links the generated UniFFI bindings + UniFFI static library (AppHandle + LiveApp),
# and launches it from the repo root.
# It is a host app for this machine, NOT an iOS build: no Xcode, simulator or
# device is involved. Android Compose source is generated/authored separately
# and is NOT BUILT here.
#
# Usage (from the repo root, or anywhere - paths resolve from the script):
#   mobile/mvp/run.sh                 build if needed, then launch the app
#   mobile/mvp/run.sh --build-only    build only; never opens a window
#   mobile/mvp/run.sh --smoke         build, then run the headless smoke mode
#   mobile/mvp/run.sh --force         rebuild even if the binary is up to date
#   mobile/mvp/run.sh --help          show this help
#
# Any other arguments are passed to the app binary (run from the repo root).
# The binary is written to mobile/core/target/mvp/factkeep-mvp (git-ignored).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

UNIFFI_DIR="mobile/uniffi"
UNIFFI_LIB="$UNIFFI_DIR/target/release/libfactkeep_mobile_uniffi.a"
UNIFFI_GEN="$UNIFFI_DIR/generated/swift"
UNIFFI_SWIFT="$UNIFFI_GEN/factkeep_mobile_uniffi.swift"
UNIFFI_MODULEMAP="$UNIFFI_GEN/factkeep_mobile_uniffiFFI.modulemap"
SRC_DIR="mobile/swift/Mvp"
BIN_DIR="mobile/core/target/mvp"
BIN="$BIN_DIR/factkeep-mvp"
MODULE_CACHE="/tmp/fk-mvp-swift-module-cache"
export CARGO_HOME="${CARGO_HOME:-/tmp/fk-cargo-home}"

MODE="launch"
FORCE=0
PASSTHRU=()
for arg in "$@"; do
  case "$arg" in
    --help|-h)
      sed -n '2,24p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    --build-only) MODE="build" ;;
    --force) FORCE=1 ;;
    --smoke) MODE="smoke"; PASSTHRU+=("$arg") ;;
    *) PASSTHRU+=("$arg") ;;
  esac
done

# --- 1. UniFFI static library (fixture AppHandle + live LiveApp) -------------------
if [[ ! -f "$UNIFFI_LIB" ]]; then
  echo "[mvp] UniFFI staticlib missing; building $UNIFFI_DIR"
  (cd "$UNIFFI_DIR" && CARGO_HOME="$UNIFFI_DIR/target/cargo-home" cargo build --locked --release)
fi
# Rebuild the staticlib when the core/live/uniffi sources it wraps are newer: otherwise a
# host can be linked against an old core state/event implementation (stale page versions, etc.).
if [[ -f "$UNIFFI_LIB" ]] && find "$ROOT/mobile/core/src" "$ROOT/mobile/live/src" "$ROOT/mobile/uniffi/src" -type f -newer "$UNIFFI_LIB" -print -quit 2>/dev/null | grep -q .; then
  echo "[mvp] UniFFI staticlib is older than core/live sources; rebuilding $UNIFFI_DIR"
  (cd "$UNIFFI_DIR" && CARGO_HOME="$UNIFFI_DIR/target/cargo-home" cargo build --locked --release)
fi
if [[ ! -f "$UNIFFI_LIB" || ! -f "$UNIFFI_SWIFT" || ! -f "$UNIFFI_MODULEMAP" ]]; then
  echo "[mvp] FAIL: UniFFI library or generated Swift bindings are missing under $UNIFFI_DIR" >&2
  echo "[mvp] regenerate them with mobile/uniffi/scripts/prove.sh" >&2
  exit 2
fi

# --- 2. Discover the Swift host sources ------------------------------------------
if [[ ! -d "$SRC_DIR" ]]; then
  echo "[mvp] FAIL: Swift host sources are missing: $SRC_DIR/" >&2
  echo "[mvp] The MVP host app is not built yet (pending the SwiftUI host under mobile/swift/Mvp/)." >&2
  exit 2
fi
SOURCES=()
while IFS= read -r file; do
  [[ -n "$file" ]] && SOURCES+=("$file")
done < <(find "$SRC_DIR" -type f -name '*.swift' -not -path '*/.build/*' -not -path '*/target/*' | sort)
# The generated UniFFI Swift binding is compiled in place (never copied into mobile/swift/Mvp).
SOURCES+=("$UNIFFI_SWIFT")
if [[ ${#SOURCES[@]} -eq 0 ]]; then
  echo "[mvp] FAIL: no .swift sources found under $SRC_DIR/" >&2
  exit 2
fi

# --- 3. Build if needed (sources, header or staticlib changed) -------------------
NEED_BUILD=$FORCE
if [[ ! -x "$BIN" ]]; then NEED_BUILD=1; fi
if [[ -f "$UNIFFI_LIB" && "$UNIFFI_LIB" -nt "$BIN" ]]; then NEED_BUILD=1; fi
for src in "${SOURCES[@]}"; do
  if [[ "$src" -nt "$BIN" ]]; then NEED_BUILD=1; fi
done
# Keep the Swift module cache out of the repo and out of unwritable home caches.
mkdir -p "$MODULE_CACHE" "$BIN_DIR"

if [[ "$NEED_BUILD" -eq 1 ]]; then
  SDK="$(xcrun --show-sdk-path)"
  echo "[mvp] swiftc: ${#SOURCES[@]} source file(s) incl. generated UniFFI Swift + UniFFI staticlib -> $BIN"
  echo "[mvp] host target: arm64-apple-macosx14.0 (macOS host app; NOT an iOS build)"
  swiftc \
    -sdk "$SDK" \
    -target arm64-apple-macosx14.0 \
    -module-cache-path "$MODULE_CACHE" \
    -Xcc -fmodule-map-file="$UNIFFI_MODULEMAP" \
    -Xcc -I"$UNIFFI_GEN" \
    "${SOURCES[@]}" \
    "$UNIFFI_LIB" \
    -o "$BIN"
  echo "[mvp] built $BIN ($(stat -f%z "$BIN") bytes)"
else
  echo "[mvp] up to date: $BIN ($(stat -f%z "$BIN") bytes); pass --force to rebuild"
fi

if [[ "$MODE" == "build" ]]; then
  echo "[mvp] build-only: not launching. Run 'mobile/mvp/run.sh' to open the host app."
  exit 0
fi

# --- 4. Launch from the repo root ------------------------------------------------
FINAL_ARGS=()
if [[ ${#PASSTHRU[@]} -gt 0 ]]; then FINAL_ARGS=("${PASSTHRU[@]}"); fi
if [[ "$MODE" == "smoke" ]]; then
  has_fixture=0
  if [[ ${#PASSTHRU[@]} -gt 0 ]]; then
    for arg in "${PASSTHRU[@]}"; do
      if [[ "$arg" == "--fixture" ]]; then has_fixture=1; fi
    done
  fi
  if [[ "$has_fixture" -eq 0 ]]; then
    if [[ ${#PASSTHRU[@]} -gt 0 ]]; then
      FINAL_ARGS=("--fixture" "mobile/mvp/fixture.json" "${PASSTHRU[@]}")
    else
      FINAL_ARGS=("--fixture" "mobile/mvp/fixture.json")
    fi
  fi
  echo "[mvp] running headless smoke: $BIN ${FINAL_ARGS[*]}"
else
  echo "[mvp] launching host app (macOS window; not iOS): $BIN"
fi
if [[ ${#FINAL_ARGS[@]} -gt 0 ]]; then
  exec "$BIN" "${FINAL_ARGS[@]}"
else
  exec "$BIN"
fi
