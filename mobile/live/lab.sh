#!/usr/bin/env bash
# Reproducible LIVE lab for the native app's transport slice.
#
# Starts a real Factkeep server in a throw-away folder, with invented Larkmoor
# data and real keys, then drives it through mobile/live's core:
#   - sign in, open what waits, approve it, and confirm the server records it
#   - edit the handbook as an agent, refuse it with a reason
#   - open a page from a news line
#   - capture a note and confirm the server has the real page
# It also checks the auth and offline paths, and that no key is in a report.
#
# This is a host-only lab against 127.0.0.1. It is not an iOS/Android build.
#
# Usage: mobile/live/lab.sh [--keep]
#   The root server binary must exist at target/debug/factkeep, built with:
#     cargo build -p factkeep --bin factkeep
#   Reports are written to mobile/out/live/ (git-ignored).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

export CARGO_HOME="${CARGO_HOME:-/tmp/fk-cargo-home}"
FK_BIN="${FK_BIN:-$ROOT/target/debug/factkeep}"
LIVE_BIN="$ROOT/mobile/live/target/debug/factkeep-live"
OUT="$ROOT/mobile/out/live"
KEEP=0
[ "${1:-}" = "--keep" ] && KEEP=1

PASS=0
FAIL=0
pass() { PASS=$((PASS + 1)); printf 'PASS     %-28s %s\n' "$1" "$2"; }
fail() { FAIL=$((FAIL + 1)); printf 'FAIL     %-28s %s\n' "$1" "$2"; }

if [ ! -x "$FK_BIN" ]; then
  echo "[live-lab] missing $FK_BIN" >&2
  echo "[live-lab] build it first: CARGO_HOME=$CARGO_HOME cargo build -p factkeep --bin factkeep" >&2
  exit 2
fi

mkdir -p "$OUT"
RUNDIR="$(mktemp -d "${TMPDIR:-/tmp}/fk-live-lab.XXXXXX")"
chmod 700 "$RUNDIR"
SERVER_PID=""
cleanup() {
  if [ -n "$SERVER_PID" ] && kill -0 "$SERVER_PID" 2>/dev/null; then
    kill "$SERVER_PID" 2>/dev/null || true
    wait "$SERVER_PID" 2>/dev/null || true
  fi
  if [ "$KEEP" = 1 ]; then echo "[live-lab] kept $RUNDIR"; else rm -rf "$RUNDIR"; fi
}
trap cleanup EXIT

PORT="${FK_LIVE_PORT:-$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1]); s.close()')}"
STORE="http://127.0.0.1:$PORT"

echo "[live-lab] building the live CLI (CARGO_HOME=$CARGO_HOME)"
if cargo build --manifest-path mobile/live/Cargo.toml --bin factkeep-live >/dev/null 2>"$RUNDIR/build.err"; then
  pass "build" "factkeep-live built; core tests: see cargo test --manifest-path mobile/live/Cargo.toml"
else
  fail "build" "cargo build failed: $(tail -3 "$RUNDIR/build.err" | tr '\n' ' ')"
  echo "[live-lab] stopping: no binary"
  exit 1
fi

echo "[live-lab] starting a real server on $STORE"
"$FK_BIN" server init "$RUNDIR/server" >"$RUNDIR/init.out" 2>&1
"$FK_BIN" server workspace add larkmoor --dir "$RUNDIR/server" >"$RUNDIR/workspace.out" 2>&1
"$FK_BIN" server key add --workspace larkmoor --name people/ana --role manage --dir "$RUNDIR/server" >"$RUNDIR/person.out" 2>&1
"$FK_BIN" server key add --workspace larkmoor --name agents/writer --role work --dir "$RUNDIR/server" >"$RUNDIR/agent.out" 2>&1
grep '^fk_' "$RUNDIR/person.out" | head -1 >"$RUNDIR/person.key"
grep '^fk_' "$RUNDIR/agent.out" | head -1 >"$RUNDIR/agent.key"
chmod 600 "$RUNDIR/person.key" "$RUNDIR/agent.key"
[ -s "$RUNDIR/person.key" ] && [ -s "$RUNDIR/agent.key" ] || { fail "keys" "server did not print two keys"; exit 1; }
"$FK_BIN" server run "$RUNDIR/server" --listen "127.0.0.1:$PORT" >"$RUNDIR/server.log" 2>&1 &
SERVER_PID=$!
READY=0
for _ in $(seq 1 100); do
  if curl -fsS --max-time 1 "$STORE/healthz" >/dev/null 2>&1; then READY=1; break; fi
  sleep 0.1
done
if [ "$READY" = 1 ]; then pass "server" "healthz ok at $STORE (invented workspace larkmoor)"; else fail "server" "did not start: $(tail -5 "$RUNDIR/server.log" | tr '\n' ' ')"; exit 1; fi

export FACTKEEP_STORE="$STORE"
PERSON_KEY="$(cat "$RUNDIR/person.key")"
AGENT_KEY="$(cat "$RUNDIR/agent.key")"

# --- seed invented data ---------------------------------------------------- #
printf '# Chioggia\n\nThe price of a kilo of Chioggia is 50.\n\nIt is sweet, and a little salty.\n' >"$RUNDIR/chioggia.md"
printf '# How we work here\n\n- Say where it comes from.\n- A person says yes.\n' >"$RUNDIR/handbook.md"
FACTKEEP_KEY="$PERSON_KEY" "$FK_BIN" add price/chioggia --value 50 --kind extracted --status supported --source https://example.test/prices --quote 'Chioggia is 50' >"$RUNDIR/seed-fact.out" 2>&1
FACTKEEP_KEY="$AGENT_KEY" FACTKEEP_AGENT=writer "$FK_BIN" artifact put notes/chioggia "$RUNDIR/chioggia.md" >"$RUNDIR/seed-page.out" 2>&1
FACTKEEP_KEY="$AGENT_KEY" FACTKEEP_AGENT=writer "$FK_BIN" artifact put handbook/how-we-work "$RUNDIR/handbook.md" >"$RUNDIR/seed-handbook.out" 2>&1
WAITING="$(curl -fsS -H "Authorization: Bearer $PERSON_KEY" "$STORE/v1/today" | python3 -c 'import json,sys; print(json.load(sys.stdin)["yes"]["total"])')"
if [ "$WAITING" = 1 ]; then pass "seed" "1 approved fact, 2 agent pages, 1 thing waiting for a yes"; else fail "seed" "expected 1 waiting item, saw $WAITING"; exit 1; fi

run_live() { # name, report, args...
  local name="$1"; shift
  local report="$1"; shift
  if "$LIVE_BIN" --address "$STORE" --key-file "$RUNDIR/person.key" --offset 420 "$@" >"$OUT/$report" 2>"$RUNDIR/$name.err"; then
    return 0
  else
    fail "$name" "exited $? : $(tail -2 "$RUNDIR/$name.err" | tr '\n' ' ')"; return 1
  fi
}

# --- approve a real waiting version ---------------------------------------- #
if run_live live-approve approve-report.json smoke --act approve; then
  if python3 - "$OUT/approve-report.json" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
assert d["ok"] is True, d
assert d["itemId"] == "handbook/how-we-work" and d["action"] == "approve"
assert d["before"]["waitingCount"] == 1 and d["after"]["waitingCount"] == 0
assert d["opened"]["item"]["title"] == "How we work here" and len(d["opened"]["item"]["body"]) >= 1
assert d["after"]["toast"]["kind"] == "ok" and "Approved" in d["after"]["toast"]["text"]
assert {c["name"] for c in d["checks"] if c["ok"]} >= {"signed_in", "key_not_in_state", "item_opened", "decided_and_gone", "wrong_key_signed_out", "closed_port_offline"}
print("opened + approved", d["itemId"], "->", d["checks"][3]["detail"])
PY
  then pass "live-approve" "signed in, opened, approved, item gone; wrong key signed out; closed port offline"; else fail "live-approve" "report checks failed (see $OUT/approve-report.json)"; fi
fi
DECISION="$(curl -fsS -H "Authorization: Bearer $PERSON_KEY" "$STORE/v1/page?key=handbook%2Fhow-we-work" | python3 -c 'import json,sys; d=json.load(sys.stdin); r=d["review"].get("decision") or {}; print(r.get("act","none"))')"
YES_NOW="$(curl -fsS -H "Authorization: Bearer $PERSON_KEY" "$STORE/v1/today" | python3 -c 'import json,sys; print(json.load(sys.stdin)["yes"]["total"])')"
if [ "$DECISION" = "approve" ] && [ "$YES_NOW" = 0 ]; then pass "server-truth-approve" "server decision is approve; 0 items wait"; else fail "server-truth-approve" "server decision=$DECISION waiting=$YES_NOW"; fi

# --- refuse a real waiting version with a reason --------------------------- #
FACTKEEP_KEY="$AGENT_KEY" FACTKEEP_AGENT=writer "$FK_BIN" artifact edit handbook/how-we-work --saw 1 --old 'Say where it comes from' --new 'Name the source of every number' >"$RUNDIR/edit-refuse.out" 2>&1
WAITING="$(curl -fsS -H "Authorization: Bearer $PERSON_KEY" "$STORE/v1/today" | python3 -c 'import json,sys; print(json.load(sys.stdin)["yes"]["total"])')"
if [ "$WAITING" = 1 ]; then pass "seed-refuse" "agent edited the handbook; v2 waits for a yes"; else fail "seed-refuse" "expected 1 waiting item, saw $WAITING"; fi
if run_live live-refuse refuse-report.json smoke --act refuse; then
  if python3 - "$OUT/refuse-report.json" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
assert d["ok"] is True, d
assert d["action"] == "refuse" and d["itemId"] == "handbook/how-we-work"
assert d["after"]["waitingCount"] == 0
assert d["after"]["toast"]["kind"] == "warn" and "Refused" in d["after"]["toast"]["text"]
assert d["after"]["savedStory"]["refused"] == 1
print("opened + refused with a reason ->", d["after"]["toast"]["text"])
PY
  then pass "live-refuse" "refused with a reason; the item is gone"; else fail "live-refuse" "report checks failed (see $OUT/refuse-report.json)"; fi
fi
REFUSED="$(curl -fsS -H "Authorization: Bearer $PERSON_KEY" "$STORE/v1/page?key=handbook%2Fhow-we-work" | python3 -c 'import json,sys; d=json.load(sys.stdin); r=d["review"].get("decision") or {}; print(r.get("act","none"), "|", r.get("words","")[:40] if isinstance(r.get("words"), str) else "")')"
case "$REFUSED" in refuse*) pass "server-truth-refuse" "server decision is refuse with words: ${REFUSED#*| }";; *) fail "server-truth-refuse" "server decision: $REFUSED";; esac

# --- open a page from a news line ------------------------------------------ #
if run_live live-page page-report.json page notes/chioggia; then
  if python3 - "$OUT/page-report.json" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
p = d.get("page") or {}
assert d["screen"] == "page", d.get("screen")
assert p.get("title") == "Chioggia", p.get("title")
assert p.get("author") == "writer", p.get("author")
assert any("price of a kilo" in line for line in p.get("body", [])), p.get("body")
print("opened", p["id"], "rev", "title=" + p["title"], "author=" + p["author"])
PY
  then pass "live-page" "a news page opens at its key with real text and author"; else fail "live-page" "report checks failed (see $OUT/page-report.json)"; fi
fi

# --- capture a note and confirm the server has the page -------------------- #
if run_live live-capture capture-report.json capture 'Trial note' 'First line.' 'Second line.'; then
  if python3 - "$OUT/capture-report.json" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
p = d.get("page") or {}
assert d["screen"] == "page" and d["tab"] == "today", (d.get("screen"), d.get("tab"))
assert p.get("id") == "notes/trial-note" and p.get("title") == "Trial note", (p.get("id"), p.get("title"))
assert p.get("body") == ["First line.", "Second line."], p.get("body")
assert d["savedStory"]["added"] == 1
assert d["toast"]["kind"] == "ok" and "Saved" in d["toast"]["text"]
print("saved", p["id"], "->", p["body"])
PY
  then pass "live-capture" "a note became a real page: title and 2 paragraphs"; else fail "live-capture" "report checks failed (see $OUT/capture-report.json)"; fi
fi
CAPTURED="$(curl -fsS -H "Authorization: Bearer $PERSON_KEY" "$STORE/v1/page?key=notes%2Ftrial-note" | python3 -c 'import json,sys; d=json.load(sys.stdin); t=d["text"]; print(t["title"], "|", "First line." in t["markdown"] and "Second line." in t["markdown"], "|", t["markdown"].count(chr(10)+chr(10)))')"
case "$CAPTURED" in "Trial note | True |"*) pass "server-truth-capture" "server page title is Trial note; markdown has two paragraphs";; *) fail "server-truth-capture" "server page: $CAPTURED";; esac

# --- the key is never in a report ------------------------------------------ #
if python3 - "$OUT" "$PERSON_KEY" "$AGENT_KEY" <<'PY'
import json, pathlib, sys
folder = pathlib.Path(sys.argv[1])
keys = [k for k in sys.argv[2:] if k]
files = sorted(p for p in folder.glob("*-report.json"))
assert files, "no reports were written"
for path in files:
    text = path.read_text()
    for key in keys:
        assert key not in text, f"{path.name} holds a key"
    json.loads(text)
print(f"{len(files)} reports parsed; no key in any of them")
PY
then pass "no-key-in-reports" "scanned every report for both keys"; else fail "no-key-in-reports" "a key or a report was wrong"; fi

echo
printf '[live-lab] %d pass, %d fail\n' "$PASS" "$FAIL"
if [ "$FAIL" = 0 ]; then
  echo "[live-lab] PASS — live server transport slice (host-only; not iOS/Android)"
  exit 0
else
  echo "[live-lab] FAIL"
  exit 1
fi
