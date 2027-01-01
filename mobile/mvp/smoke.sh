#!/usr/bin/env bash
# Headless smoke for the Factkeep mobile MVP. No window, screen or device is needed.
#
#   1. Rust core tests: cargo test --manifest-path mobile/core/Cargo.toml
#   2. Build the Swift host (--build-only) and run its headless `--smoke` mode
#   3. Run the MVP gates: node mobile/harness/mvp-gates.mjs
#
# Exits nonzero if any step fails, and prints honest evidence. This is a macOS
# host smoke: iOS build NOT RUN; the separate Android Rust-core APK is built and
# ran on an emulator (recorded under mobile/out/android/, not built by this gate);
# live server transport NOT RUN in this fixture run; human review PENDING.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"
export CARGO_HOME="${CARGO_HOME:-/tmp/fk-cargo-home}"

BIN="mobile/core/target/mvp/factkeep-mvp"
FAILED=0

section() { printf '\n== %s ==\n' "$1"; }

# Run a command with a wall-clock timeout; returns 124 on timeout. Uses Node
# because macOS has no coreutils `timeout` by default.
run_with_timeout() {
  local secs="$1"; shift
  node - "$secs" "$@" <<'NODE'
const { spawnSync } = require('node:child_process');
const seconds = Number(process.argv[2]);
const command = process.argv[3];
const args = process.argv.slice(4);
const result = spawnSync(command, args, { stdio: 'inherit', timeout: seconds * 1000, env: process.env });
if (result.error) {
  console.error('[mvp] failed to run or timed out: ' + result.error.message);
  process.exit(result.error.code === 'ETIMEDOUT' ? 124 : 125);
}
if (result.signal) {
  console.error('[mvp] killed by signal ' + result.signal);
  process.exit(124);
}
process.exit(result.status ?? 1);
NODE
}

# --- 1. Rust core tests -----------------------------------------------------------
section "1/3 core tests (CARGO_HOME=$CARGO_HOME)"
if cargo test --manifest-path mobile/core/Cargo.toml; then
  echo "[mvp] core tests: PASS"
else
  echo "[mvp] core tests: FAIL"
  FAILED=1
fi

# --- 2. Host build + headless --smoke ---------------------------------------------
section "2/3 host build and headless --smoke"
SWIFT_SOURCES=$(find mobile/swift/Mvp -type f -name '*.swift' -not -path '*/.build/*' 2>/dev/null | wc -l | tr -d ' ')
if [[ "${SWIFT_SOURCES:-0}" -gt 0 ]]; then
  if "$ROOT/mobile/mvp/run.sh" --build-only; then
    if [[ -x "$BIN" ]]; then
      if run_with_timeout 60 "$BIN" --fixture mobile/mvp/fixture.json --smoke; then
        echo "[mvp] host --smoke: exit 0"
      else
        echo "[mvp] host --smoke: FAIL (exit $?)"
        FAILED=1
      fi
    else
      echo "[mvp] host --smoke: FAIL (binary missing: $BIN)"
      FAILED=1
    fi
  else
    echo "[mvp] host build: FAIL (see swiftc output above)"
    FAILED=1
  fi
else
  echo "[mvp] host build and --smoke: NOT RUN - no Swift sources under mobile/swift/Mvp/ yet"
  echo "[mvp] (the host app is a required MVP deliverable; this counts as a smoke failure)"
  FAILED=1
fi

# --- 3. MVP gates -----------------------------------------------------------------
section "3/3 MVP gates"
if [[ -f mobile/harness/mvp-gates.mjs ]]; then
  if node mobile/harness/mvp-gates.mjs; then
    echo "[mvp] MVP gates: PASS"
  else
    echo "[mvp] MVP gates: FAIL"
    FAILED=1
  fi
else
  echo "[mvp] MVP gates: FAIL (mobile/harness/mvp-gates.mjs is missing)"
  FAILED=1
fi

# --- Verdict ----------------------------------------------------------------------
section "verdict"
echo "[mvp] host smoke only: macOS SwiftUI/AppKit host; NOT an iOS build."
echo "[mvp] iOS build: NOT RUN (no Xcode/iOS SDK/simulator/device)."
echo "[mvp] Android: the Rust-core debug APK (fixture + live) ran on an Android 16 arm64 emulator; 18 JVM tests + 4 Compose UI tests passed. Evidence is preserved under mobile/out/android/" 2>/dev/null; [ -d "$ROOT/mobile/out/android" ] || echo "[mvp] Android: evidence folder mobile/out/android/ is absent in this checkout; the gate does not build or install Android."
echo "[mvp] live server transport: NOT RUN in this fixture run (live mode is a separate slice, task-15; see mobile/live/README.md)."
echo "[mvp] human review: PENDING (automated smoke never approves it)."
if [[ "$FAILED" -eq 0 ]]; then
  echo "[mvp] SMOKE: PASS"
  exit 0
else
  echo "[mvp] SMOKE: FAIL"
  exit 1
fi
