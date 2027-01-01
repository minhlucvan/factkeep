#!/bin/bash
# Factkeep MVP SwiftUI host: one UniFFI-linked binary for fixture + live.
#
# Builds mobile/swift/Mvp/*.swift with the generated UniFFI Swift bindings
# (mobile/uniffi/generated/swift/, compiled in place, not copied) and links
# mobile/uniffi/target/release/libfactkeep_mobile_uniffi.a. The fixture path uses
# the generated AppHandle; live mode uses the generated LiveApp. No hand-written
# fk_app_*/fk_live_* C ABI calls remain in the host.
#
# Usage (from anywhere; paths resolve from the repo root):
#   run.sh build                             build factkeep-mvp (fixture + live)
#   run.sh run [appearance]                  open the fixture window (default)
#   run.sh smoke                             headless fixture --smoke
#   run.sh snapshot [DIR]                    fixture QA PNGs (default /tmp/fk-mvp-snapshots)
#   run.sh gallery [DIR]                     design-system gallery PNGs (default mobile/out/design-system/swift; QA only)
#   run.sh ui-tree-smoke URL KEYFILE [--kill-server-pid PID]
#                                            Round 20 UiTree-mode live proof (listener, refreshAsync, actions, error)
#   run.sh gui-smoke [seconds]               fixture window self-check
#   run.sh web-cookie-smoke                  Round 26: pure web session-cookie picker check (factkeep-<port> + __Host-factkeep)
#   run.sh web URL [KEYFILE] [appearance] [--remember]
#                                            Round 21: open the web-app shell (WKWebView) with native sign-in;
#                                            no key file and no saved sign-in -> the server sign-in page
#   run.sh web-snapshot DIR URL [KEYFILE] [--remember]
#                                            web QA PNGs via WKWebView (sign-in, Today, Page, Search; light+dark)
#   run.sh web-gui-smoke URL [KEYFILE] [seconds]
#                                            web shell window self-check
#   run.sh build-live                        alias for build (same single binary)
#   run.sh live URL KEYFILE [appearance] [--remember]
#                                            open the live window (key read from file; --remember saves it in the Keychain)
#   run.sh live-smoke URL KEYFILE            headless live smoke (consumes one waiting item)
#   run.sh live-thread-smoke URL KEYFILE     headless live thread check (adds threads to the page)
#   run.sh live-search-smoke URL KEYFILE     headless live search check (read-only: openSearch/find)
#   run.sh live-journal-smoke URL KEYFILE    headless live journal check (consumes one waiting item)
#   run.sh live-graph-smoke URL KEYFILE      headless live graph check (consumes one waiting item)
#   run.sh live-members-smoke URL KEYFILE    headless live members check (read-only)
#   run.sh live-trust-smoke URL KEYFILE      headless live trust check (read-only)
#   run.sh live-history-smoke URL KEYFILE    headless live page history check (edits notes/chioggia once; fresh lab)
#   run.sh live-tasks-smoke URL KEYFILE      headless live tasks check (creates 3 tasks; fresh lab + repo root)
#   run.sh live-edit-smoke URL KEYFILE       headless live page editor check (saves notes/chioggia + a writer edit; fresh lab + repo root)
#   run.sh live-devices-smoke URL KEYFILE    headless live devices check (ends the writer key + signs out; fresh lab)
#   run.sh live-snapshot DIR URL KEYFILE [--only a,b]
#                                            live QA PNGs (read-only, plus signed-out/refusal)
#   run.sh live-gui-smoke URL KEYFILE [seconds]
#                                            live window self-check
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT"

MODE="${1:-run}"
MVP_DIR="$ROOT/mobile/swift/Mvp"
BIN_DIR="$ROOT/mobile/core/target/mvp"
FIXTURE_BIN="$BIN_DIR/factkeep-mvp"
# Kept as an identical copy for the older live-command paths; the one binary does both.
LIVE_BIN="$BIN_DIR/factkeep-mvp-live"
FIXTURE="mobile/mvp/fixture.json"
UNIFFI_DIR="$ROOT/mobile/uniffi"
UNIFFI_GEN="$UNIFFI_DIR/generated/swift"
UNIFFI_SWIFT="$UNIFFI_GEN/factkeep_mobile_uniffi.swift"
UNIFFI_MODULEMAP="$UNIFFI_GEN/factkeep_mobile_uniffiFFI.modulemap"
UNIFFI_LIB="$UNIFFI_DIR/target/release/libfactkeep_mobile_uniffi.a"
MODULE_CACHE="/tmp/fk-mvp-swift-module-cache"

if ! command -v xcrun >/dev/null 2>&1; then echo "run.sh: xcrun is required (macOS host)" >&2; exit 2; fi
SDK="$(xcrun --show-sdk-path)"
mkdir -p "$BIN_DIR" "$MODULE_CACHE"
SOURCES=()
while IFS= read -r file; do SOURCES+=("$file"); done < <(find "$MVP_DIR" -maxdepth 1 -name "*.swift" | sort)
if [ "${#SOURCES[@]}" -eq 0 ]; then echo "No Swift sources under $MVP_DIR" >&2; exit 1; fi

build_host() {
  if [ ! -f "$UNIFFI_LIB" ]; then
    echo "Building UniFFI staticlib (missing $UNIFFI_LIB) ..." >&2
    (cd "$UNIFFI_DIR" && CARGO_HOME="${CARGO_HOME:-$UNIFFI_DIR/target/cargo-home}" cargo build --locked --release)
  fi
  if [ ! -f "$UNIFFI_SWIFT" ] || [ ! -f "$UNIFFI_MODULEMAP" ]; then
    echo "Missing generated UniFFI Swift bindings under $UNIFFI_GEN (run mobile/uniffi/scripts/prove.sh to regenerate)." >&2
    exit 1
  fi
  local log
  log="$(mktemp "${TMPDIR:-/tmp}/fk-mvp-build.XXXXXX")"
  if ! swiftc \
    -sdk "$SDK" \
    -target arm64-apple-macosx14.0 \
    -module-cache-path "$MODULE_CACHE" \
    -Xcc -fmodule-map-file="$UNIFFI_MODULEMAP" \
    -Xcc -I"$UNIFFI_GEN" \
    "${SOURCES[@]}" \
    "$UNIFFI_SWIFT" \
    "$UNIFFI_LIB" \
    -framework WebKit \
    -o "$FIXTURE_BIN" >"$log" 2>&1; then
    cat "$log" >&2
    rm -f "$log"
    exit 1
  fi
  # The UniFFI staticlib was built for the host SDK (macOS 27); linking at 14.0 emits
  # one benign deployment-target warning per object. Keep every other diagnostic.
  local suppressed
  suppressed="$(grep -c "was built for newer 'macOS' version" "$log" || true)"
  grep -v "was built for newer 'macOS' version" "$log" >&2 || true
  if [ "${suppressed:-0}" -gt 0 ]; then
    echo "[mvp] note: $suppressed UniFFI staticlib deployment-target linker warning(s) filtered (built for host SDK, linked at 14.0)." >&2
  fi
  rm -f "$log"
  cp -f "$FIXTURE_BIN" "$LIVE_BIN"
}

case "$MODE" in
  build)
    build_host
    echo "built $FIXTURE_BIN (fixture + live via UniFFI; copy at $LIVE_BIN)"
    ;;
  build-live)
    build_host
    echo "built $FIXTURE_BIN + $LIVE_BIN (same UniFFI binary; fixture + live)"
    ;;
  smoke)
    build_host
    exec "$FIXTURE_BIN" --fixture "$FIXTURE" --smoke
    ;;
  snapshot)
    build_host
    exec "$FIXTURE_BIN" --fixture "$FIXTURE" --snapshot "${2:-/tmp/fk-mvp-snapshots}"
    ;;
  gallery)
    build_host
    exec "$FIXTURE_BIN" --fixture "$FIXTURE" --gallery "${2:-mobile/out/design-system/swift}"
    ;;
  gui-smoke)
    build_host
    exec "$FIXTURE_BIN" --fixture "$FIXTURE" --gui-smoke "${2:-1.5}"
    ;;
  web-cookie-smoke)
    build_host
    exec "$FIXTURE_BIN" --web-cookie-smoke
    ;;
  run)
    build_host
    exec "$FIXTURE_BIN" --fixture "$FIXTURE" --appearance "${2:-system}"
    ;;
  live)
    URL="${2:?usage: run.sh live URL KEYFILE [appearance] [--remember]}"
    KEY="${3:?usage: run.sh live URL KEYFILE [appearance] [--remember]}"
    build_host
    APPEARANCE="system"
    REMEMBER_FLAG=""
    shift 3
    while [ "$#" -gt 0 ]; do
      case "$1" in
        --remember) REMEMBER_FLAG="--remember" ;;
        light|dark|system) APPEARANCE="$1" ;;
        *) echo "run.sh live: unknown option $1 (usage: run.sh live URL KEYFILE [appearance] [--remember])" >&2; exit 2 ;;
      esac
      shift
    done
    if [ -n "$REMEMBER_FLAG" ]; then
      exec "$FIXTURE_BIN" --live "$URL" --key-file "$KEY" --appearance "$APPEARANCE" "$REMEMBER_FLAG"
    else
      exec "$FIXTURE_BIN" --live "$URL" --key-file "$KEY" --appearance "$APPEARANCE"
    fi
    ;;
  live-smoke)
    URL="${2:?usage: run.sh live-smoke URL KEYFILE}"
    KEY="${3:?usage: run.sh live-smoke URL KEYFILE}"
    build_host
    exec "$FIXTURE_BIN" --live "$URL" --key-file "$KEY" --live-smoke
    ;;
  live-thread-smoke)
    URL="${2:?usage: run.sh live-thread-smoke URL KEYFILE}"
    KEY="${3:?usage: run.sh live-thread-smoke URL KEYFILE}"
    build_host
    exec "$FIXTURE_BIN" --live "$URL" --key-file "$KEY" --live-thread-smoke
    ;;
  live-search-smoke)
    URL="${2:?usage: run.sh live-search-smoke URL KEYFILE}"
    KEY="${3:?usage: run.sh live-search-smoke URL KEYFILE}"
    build_host
    exec "$FIXTURE_BIN" --live "$URL" --key-file "$KEY" --live-search-smoke
    ;;
  live-journal-smoke)
    URL="${2:?usage: run.sh live-journal-smoke URL KEYFILE}"
    KEY="${3:?usage: run.sh live-journal-smoke URL KEYFILE}"
    build_host
    exec "$FIXTURE_BIN" --live "$URL" --key-file "$KEY" --live-journal-smoke
    ;;
  live-graph-smoke)
    URL="${2:?usage: run.sh live-graph-smoke URL KEYFILE}"
    KEY="${3:?usage: run.sh live-graph-smoke URL KEYFILE}"
    build_host
    exec "$FIXTURE_BIN" --live "$URL" --key-file "$KEY" --live-graph-smoke
    ;;
  live-members-smoke)
    URL="${2:?usage: run.sh live-members-smoke URL KEYFILE}"
    KEY="${3:?usage: run.sh live-members-smoke URL KEYFILE}"
    build_host
    exec "$FIXTURE_BIN" --live "$URL" --key-file "$KEY" --live-members-smoke
    ;;
  live-trust-smoke)
    URL="${2:?usage: run.sh live-trust-smoke URL KEYFILE}"
    KEY="${3:?usage: run.sh live-trust-smoke URL KEYFILE}"
    build_host
    exec "$FIXTURE_BIN" --live "$URL" --key-file "$KEY" --live-trust-smoke
    ;;
  live-history-smoke)
    URL="${2:?usage: run.sh live-history-smoke URL KEYFILE}"
    KEY="${3:?usage: run.sh live-history-smoke URL KEYFILE}"
    build_host
    exec "$FIXTURE_BIN" --live "$URL" --key-file "$KEY" --live-history-smoke
    ;;
  live-tasks-smoke)
    URL="${2:?usage: run.sh live-tasks-smoke URL KEYFILE}"
    KEY="${3:?usage: run.sh live-tasks-smoke URL KEYFILE}"
    build_host
    exec "$FIXTURE_BIN" --live "$URL" --key-file "$KEY" --live-tasks-smoke
    ;;
  live-edit-smoke)
    URL="${2:?usage: run.sh live-edit-smoke URL KEYFILE}"
    KEY="${3:?usage: run.sh live-edit-smoke URL KEYFILE}"
    build_host
    exec "$FIXTURE_BIN" --live "$URL" --key-file "$KEY" --live-edit-smoke
    ;;
  live-devices-smoke)
    URL="${2:?usage: run.sh live-devices-smoke URL KEYFILE}"
    KEY="${3:?usage: run.sh live-devices-smoke URL KEYFILE}"
    build_host
    exec "$FIXTURE_BIN" --live "$URL" --key-file "$KEY" --live-devices-smoke
    ;;
  live-snapshot)
    DIR="${2:?usage: run.sh live-snapshot DIR URL KEYFILE [--only a,b]}"
    URL="${3:?usage: run.sh live-snapshot DIR URL KEYFILE [--only a,b]}"
    KEY="${4:?usage: run.sh live-snapshot DIR URL KEYFILE [--only a,b]}"
    shift 4
    build_host
    exec "$FIXTURE_BIN" --live "$URL" --key-file "$KEY" --live-snapshot "$DIR" "$@"
    ;;
  live-gui-smoke)
    URL="${2:?usage: run.sh live-gui-smoke URL KEYFILE [seconds]}"
    KEY="${3:?usage: run.sh live-gui-smoke URL KEYFILE [seconds]}"
    SECS="${4:-1.5}"
    build_host
    exec "$FIXTURE_BIN" --live "$URL" --key-file "$KEY" --gui-smoke "$SECS"
    ;;
  web)
    URL="${2:?usage: run.sh web URL [KEYFILE] [appearance] [--remember]}"
    shift 2
    KEY=""
    APPEARANCE="system"
    REMEMBER_FLAG=""
    while [ "$#" -gt 0 ]; do
      case "$1" in
        --remember) REMEMBER_FLAG="--remember" ;;
        light|dark|system) APPEARANCE="$1" ;;
        *) KEY="$1" ;;
      esac
      shift
    done
    build_host
    if [ -n "$KEY" ] && [ -n "$REMEMBER_FLAG" ]; then
      exec "$FIXTURE_BIN" --web "$URL" --key-file "$KEY" --appearance "$APPEARANCE" "$REMEMBER_FLAG"
    elif [ -n "$KEY" ]; then
      exec "$FIXTURE_BIN" --web "$URL" --key-file "$KEY" --appearance "$APPEARANCE"
    else
      exec "$FIXTURE_BIN" --web "$URL" --appearance "$APPEARANCE"
    fi
    ;;
  web-snapshot)
    DIR="${2:?usage: run.sh web-snapshot DIR URL [KEYFILE] [--remember]}"
    URL="${3:?usage: run.sh web-snapshot DIR URL [KEYFILE] [--remember]}"
    shift 3
    KEY=""
    REMEMBER_FLAG=""
    while [ "$#" -gt 0 ]; do
      case "$1" in
        --remember) REMEMBER_FLAG="--remember" ;;
        *) KEY="$1" ;;
      esac
      shift
    done
    build_host
    if [ -n "$KEY" ] && [ -n "$REMEMBER_FLAG" ]; then
      exec "$FIXTURE_BIN" --web "$URL" --key-file "$KEY" --snapshot "$DIR" "$REMEMBER_FLAG"
    elif [ -n "$KEY" ]; then
      exec "$FIXTURE_BIN" --web "$URL" --key-file "$KEY" --snapshot "$DIR"
    else
      exec "$FIXTURE_BIN" --web "$URL" --snapshot "$DIR"
    fi
    ;;
  web-gui-smoke)
    URL="${2:?usage: run.sh web-gui-smoke URL [KEYFILE] [seconds]}"
    KEY="${3:-}"
    SECS="${4:-1.5}"
    build_host
    if [ -n "$KEY" ]; then
      exec "$FIXTURE_BIN" --web "$URL" --key-file "$KEY" --gui-smoke "$SECS"
    else
      exec "$FIXTURE_BIN" --web "$URL" --gui-smoke "$SECS"
    fi
    ;;
  ui-tree-smoke)
    URL="${2:?usage: run.sh ui-tree-smoke URL KEYFILE [--kill-server-pid PID]}"
    KEY="${3:?usage: run.sh ui-tree-smoke URL KEYFILE [--kill-server-pid PID]}"
    shift 3
    build_host
    exec "$FIXTURE_BIN" --live "$URL" --key-file "$KEY" --ui-tree-smoke "$@"
    ;;
  *)
    echo "usage: $0 [build|run|smoke|snapshot|gallery [DIR]|ui-tree-smoke URL KEYFILE|web URL [KEYFILE]|web-snapshot DIR URL [KEYFILE]|web-gui-smoke URL [KEYFILE]|gui-smoke|build-live|live URL KEYFILE|live-smoke URL KEYFILE|live-thread-smoke URL KEYFILE|live-search-smoke URL KEYFILE|live-journal-smoke URL KEYFILE|live-graph-smoke URL KEYFILE|live-members-smoke URL KEYFILE|live-trust-smoke URL KEYFILE|live-history-smoke URL KEYFILE|live-tasks-smoke URL KEYFILE|live-edit-smoke URL KEYFILE|live-devices-smoke URL KEYFILE|live-snapshot DIR URL KEYFILE|live-gui-smoke URL KEYFILE]" >&2
    exit 2
    ;;
esac
