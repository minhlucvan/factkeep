#!/usr/bin/env bash
# Live UniFFI proof: build the facade with LiveApp, regenerate the Swift
# bindings, compile the live Swift consumer and run it against a real
# mobile/live/serve.sh lab server on loopback.
#
# It uses its own throw-away server folder and free loopback port, so it does
# not disturb another server. Set FK_LIVE_PORT to force a port and
# FK_LIVE_KEEP=1 to keep the folder for inspection.
#
# Host-only: macOS Swift + generated Swift + Rust dylib. Not an iOS or Android
# build. Run scripts/prove.sh for the fixture-only proof (no server needed).
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
root="$(cd "$here/../.." && pwd)"
cd "$here"

if [ -z "${CARGO_HOME:-}" ] && [ -d "$here/target/cargo-home" ]; then
  export CARGO_HOME="$here/target/cargo-home"
fi

FK_BIN="${FK_BIN:-$root/target/debug/factkeep}"
if [ ! -x "$FK_BIN" ]; then
  echo "[prove-live] missing $FK_BIN" >&2
  echo "[prove-live] build it first: cargo build -p factkeep --bin factkeep" >&2
  exit 2
fi

echo "== release library (fixture AppHandle + live LiveApp) =="
cargo build --release --quiet

echo "== generate Swift bindings (uniffi-bindgen, library mode) =="
mkdir -p generated/swift
cargo run --quiet --features cli --bin uniffi-bindgen -- generate \
  --library target/release/libfactkeep_mobile_uniffi.dylib \
  --language swift --out-dir generated/swift

echo "== compile live Swift consumer (generated Swift + Rust dylib) =="
mkdir -p "$here/target/swift-module-cache"
swiftc -O -module-cache-path "$here/target/swift-module-cache" \
  -Xcc -fmodule-map-file="$here/generated/swift/factkeep_mobile_uniffiFFI.modulemap" \
  -Xcc -I"$here/generated/swift" \
  -L "$here/target/release" -lfactkeep_mobile_uniffi \
  -Xlinker -rpath -Xlinker "$here/target/release" \
  generated/swift/factkeep_mobile_uniffi.swift consumers/swift/live.swift \
  -o target/swift-live

tmpbase="${TMPDIR:-/tmp}"
tmpbase="${tmpbase%/}"
RUNDIR="$(mktemp -d "$tmpbase/fk-uniffi-live.XXXXXX")"
chmod 700 "$RUNDIR"
if [ -n "${FK_LIVE_PORT:-}" ]; then
  PORT="$FK_LIVE_PORT"
else
  PORT="$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1]); s.close()')"
fi
STORE="http://127.0.0.1:$PORT"
SERVE_PID=""

cleanup() {
  if [ -n "$SERVE_PID" ] && kill -0 "$SERVE_PID" 2>/dev/null; then
    kill "$SERVE_PID" 2>/dev/null || true
    wait "$SERVE_PID" 2>/dev/null || true
  fi
  if [ -n "${RUNDIR:-}" ] && [ -d "$RUNDIR" ]; then
    # The server is a child of serve.sh; make sure it does not outlive the proof.
    pkill -f "$RUNDIR/server" 2>/dev/null || true
    case "$RUNDIR" in
      "$tmpbase"/fk-uniffi-live.*)
        if [ "${FK_LIVE_KEEP:-0}" = 1 ]; then echo "[prove-live] kept $RUNDIR"; else rm -rf "$RUNDIR"; fi ;;
      *) echo "[prove-live] not removing unexpected folder $RUNDIR" >&2 ;;
    esac
  fi
}
trap cleanup EXIT

echo "== start real lab server (mobile/live/serve.sh) on $STORE =="
"$root/mobile/live/serve.sh" --dir "$RUNDIR" --port "$PORT" >"$RUNDIR/serve.log" 2>&1 &
SERVE_PID=$!
READY=0
for _ in $(seq 1 150); do
  if [ -f "$RUNDIR/.seeded" ] && curl -fsS --max-time 1 "$STORE/healthz" >/dev/null 2>&1; then READY=1; break; fi
  if ! kill -0 "$SERVE_PID" 2>/dev/null; then break; fi
  sleep 0.1
done
if [ "$READY" != 1 ]; then
  echo "[prove-live] server did not become ready; log:" >&2
  tail -20 "$RUNDIR/serve.log" >&2 || true
  exit 1
fi
PERSON_KEY="$(cat "$RUNDIR/person.key")"
AGENT_KEY="$(cat "$RUNDIR/agent.key")"

echo "== Swift live smoke: refuse the seeded waiting version with a reason =="
./target/swift-live refuse "$STORE" "$RUNDIR/person.key" 2>&1 | tee "$RUNDIR/refuse.out"

# Server truth: the refusal and its words are recorded, and nothing waits.
REFUSED="$(curl -fsS -H "Authorization: Bearer $PERSON_KEY" "$STORE/v1/page?key=handbook%2Fhow-we-work" | python3 -c 'import json,sys; d=json.load(sys.stdin); r=d["review"]; dec=r.get("decision") or {}; words=[c.get("words","") for c in r.get("comments",[]) if c.get("open")]; print(dec.get("act","none") + "|" + (words[0] if words else ""))')"
case "$REFUSED" in
  refuse*"Name the source of every number"*) echo "PASS server truth: refusal with reason recorded (${REFUSED%%|*})" ;;
  *) echo "FAIL server truth: refusal not recorded: $REFUSED" >&2; exit 1 ;;
esac
YES_NOW="$(curl -fsS -H "Authorization: Bearer $PERSON_KEY" "$STORE/v1/today" | python3 -c 'import json,sys; print(json.load(sys.stdin)["yes"]["total"])')"
if [ "$YES_NOW" = 0 ]; then echo "PASS server truth: 0 items wait after the refusal"; else echo "FAIL server truth: $YES_NOW items still wait" >&2; exit 1; fi

echo "== agent edits the handbook (new waiting version) =="
if ! FACTKEEP_STORE="$STORE" FACTKEEP_KEY="$AGENT_KEY" FACTKEEP_AGENT=writer "$FK_BIN" artifact edit handbook/how-we-work --saw 1 --old 'Say where it comes from' --new 'Name the source of every number' >"$RUNDIR/edit.out" 2>&1; then
  echo "[prove-live] artifact edit failed:" >&2
  tail -20 "$RUNDIR/edit.out" >&2
  exit 1
fi
WAITING="$(curl -fsS -H "Authorization: Bearer $PERSON_KEY" "$STORE/v1/today" | python3 -c 'import json,sys; print(json.load(sys.stdin)["yes"]["total"])')"
if [ "$WAITING" = 1 ]; then echo "PASS seed: the agent edit created 1 waiting version (v2)"; else echo "FAIL seed: expected 1 waiting version, saw $WAITING" >&2; exit 1; fi

echo "== Swift live smoke: approve the new waiting version =="
./target/swift-live approve "$STORE" "$RUNDIR/person.key" 2>&1 | tee "$RUNDIR/approve.out"

# Server truth: the approval is recorded and nothing waits.
APPROVED="$(curl -fsS -H "Authorization: Bearer $PERSON_KEY" "$STORE/v1/page?key=handbook%2Fhow-we-work" | python3 -c 'import json,sys; d=json.load(sys.stdin); r=d["review"].get("decision") or {}; print(r.get("act","none"))')"
YES_NOW="$(curl -fsS -H "Authorization: Bearer $PERSON_KEY" "$STORE/v1/today" | python3 -c 'import json,sys; print(json.load(sys.stdin)["yes"]["total"])')"
if [ "$APPROVED" = "approve" ] && [ "$YES_NOW" = 0 ]; then echo "PASS server truth: approve recorded; 0 items wait"; else echo "FAIL server truth: decision=$APPROVED waiting=$YES_NOW" >&2; exit 1; fi

# The keys must never appear in the proof's captured state outputs. (serve.sh's
# own person.out/agent.out are the key files it creates, so they are not scanned.)
for f in "$RUNDIR/refuse.out" "$RUNDIR/approve.out" "$RUNDIR/edit.out" "$RUNDIR/serve.log"; do
  [ -f "$f" ] || continue
  if grep -q -F "$PERSON_KEY" "$f" || grep -q -F "$AGENT_KEY" "$f"; then
    echo "FAIL key leak: a key appeared in $(basename "$f")" >&2; exit 1
  fi
done
echo "PASS no key in the proof's captured outputs (state JSON, editor output, server log)"

echo
echo "LIVE UNIFFI SMOKE: ALL CHECKS PASSED (refuse with reason -> agent edit -> approve)"
