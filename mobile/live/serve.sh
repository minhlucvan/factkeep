#!/usr/bin/env bash
# Runs a real Factkeep lab server with invented data, for the native host's live mode.
#
# Usage: mobile/live/serve.sh [--dir DIR] [--port N] [--behind-tls-proxy]
#   --dir   where the server folder goes (default: a fresh folder under /tmp)
#   --port  loopback port (default: the next free one)
#   --behind-tls-proxy  run the server as behind a TLS proxy (https Origin, __Host- Secure cookie);
#                       mobile/live/serve-tls.sh sets this behind its TLS reverse proxy
#
# It prints the address and the two key files, then runs the server until Ctrl-C.
# The folder and keys are expendable: server data only, invented examples.
# This is a host-only lab against 127.0.0.1. It is not an iOS/Android build.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"
FK_BIN="${FK_BIN:-$ROOT/target/debug/factkeep}"
DIR=""
PORT=""
BEHIND=""
while [ $# -gt 0 ]; do
  case "$1" in
    --dir) DIR="${2:?--dir needs a folder}"; shift 2 ;;
    --port) PORT="${2:?--port needs a number}"; shift 2 ;;
    --behind-tls-proxy) BEHIND=1; shift ;;
    -h|--help) sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) echo "[live-serve] unknown argument $1" >&2; exit 2 ;;
  esac
done

if [ ! -x "$FK_BIN" ]; then
  echo "[live-serve] missing $FK_BIN\n[live-serve] build it first: cargo build -p factkeep --bin factkeep" >&2
  exit 2
fi
if [ -z "$DIR" ]; then DIR="$(mktemp -d "${TMPDIR:-/tmp}/fk-live-serve.XXXXXX")"; fi
if [ -z "$PORT" ]; then PORT="$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1]); s.close()')"; fi
mkdir -p "$DIR"; chmod 700 "$DIR"

STORE="http://127.0.0.1:$PORT"
[ -d "$DIR/server" ] || "$FK_BIN" server init "$DIR/server" >/dev/null
if ! "$FK_BIN" server workspace add larkmoor --dir "$DIR/server" >/dev/null 2>"$DIR/workspace.err"; then
  if ! grep -qi "already" "$DIR/workspace.err"; then cat "$DIR/workspace.err" >&2; exit 1; fi
fi
if [ ! -s "$DIR/person.key" ]; then
  "$FK_BIN" server key add --workspace larkmoor --name people/ana --role manage --dir "$DIR/server" >"$DIR/person.out" 2>&1
  grep '^fk_' "$DIR/person.out" | head -1 >"$DIR/person.key"
fi
if [ ! -s "$DIR/agent.key" ]; then
  "$FK_BIN" server key add --workspace larkmoor --name agents/writer --role work --dir "$DIR/server" >"$DIR/agent.out" 2>&1
  grep '^fk_' "$DIR/agent.out" | head -1 >"$DIR/agent.key"
fi
chmod 600 "$DIR/person.key" "$DIR/agent.key"

# Seed only once, and only into an empty workspace (a fresh folder).
if [ ! -f "$DIR/.seeded" ]; then
  # Wait for the server to answer before seeding, then leave it running for the host.
  "$FK_BIN" server run "$DIR/server" --listen "127.0.0.1:$PORT" ${BEHIND:+--behind-tls-proxy} >"$DIR/server.log" 2>&1 &
  SERVER_PID=$!
  trap 'kill "$SERVER_PID" 2>/dev/null || true' EXIT INT TERM
  for _ in $(seq 1 100); do curl -fsS --max-time 1 "$STORE/healthz" >/dev/null 2>&1 && break; sleep 0.1; done
  PERSON_KEY="$(cat "$DIR/person.key")"
  AGENT_KEY="$(cat "$DIR/agent.key")"
  printf '# Chioggia\n\nThe price of a kilo of Chioggia is 50.\n\nIt is sweet, and a little salty.\n' >"$DIR/chioggia.md"
  printf '# How we work here\n\n- Say where it comes from.\n- A person says yes.\n' >"$DIR/handbook.md"
  FACTKEEP_STORE="$STORE" FACTKEEP_KEY="$PERSON_KEY" "$FK_BIN" add price/chioggia --value 50 --kind extracted --status supported --source https://example.test/prices --quote 'Chioggia is 50' >/dev/null 2>&1 || true
  FACTKEEP_STORE="$STORE" FACTKEEP_KEY="$AGENT_KEY" FACTKEEP_AGENT=writer "$FK_BIN" artifact put notes/chioggia "$DIR/chioggia.md" >/dev/null 2>&1 || true
  FACTKEEP_STORE="$STORE" FACTKEEP_KEY="$AGENT_KEY" FACTKEEP_AGENT=writer "$FK_BIN" artifact put handbook/how-we-work "$DIR/handbook.md" >/dev/null 2>&1 || true
  touch "$DIR/.seeded"
  echo "[live-serve] address   $STORE"
  echo "[live-serve] key file  $DIR/person.key   (people/ana, manage)"
  echo "[live-serve] agent key $DIR/agent.key    (agents/writer, work)"
  echo "[live-serve] data      $DIR/server   (invented Larkmoor Seeds workspace)"
  echo "[live-serve] waiting   1 handbook version needs a yes; 1 page in the news"
  echo "[live-serve] Ctrl-C stops the server."
  wait "$SERVER_PID"
else
  echo "[live-serve] reusing $DIR; starting it on $STORE"
  echo "[live-serve] key file  $DIR/person.key"
  exec "$FK_BIN" server run "$DIR/server" --listen "127.0.0.1:$PORT" ${BEHIND:+--behind-tls-proxy}
fi
