#!/usr/bin/env python3
"""A toy with a small part of the real command line, only to prove that the harness and abuse.py can tell good from bad.

It is not Factkeep and says nothing about it. TOY_FAULT switches on one fault at a time.
"""

import argparse
import fcntl
import json
import os
import re
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

FAULT = os.environ.get("TOY_FAULT", "")
STORE = Path(".toy/store.json")
KEY = re.compile(r"[a-z0-9_][a-z0-9._-]*(/[a-z0-9_][a-z0-9._-]*)*")


def stop(message):
    print(f"error: {message}", file=sys.stderr)
    sys.exit(2)


def moment(text, end=False):
    try:
        if re.fullmatch(r"\d{4}-\d\d-\d\d", text):
            text += "T23:59:59.999999" if end else "T00:00:00"
        found = datetime.fromisoformat(text)
        return (found if found.tzinfo else found.replace(tzinfo=timezone.utc)).timestamp()
    except ValueError:
        if FAULT == "loose-dates":
            return time.time()
        stop(f"`{text}` is not a date. Write it as 2026-12-31 or 2026-12-31T10:00:00Z")


def now(records):
    clock = os.environ.get("FACTKEEP_NOW")
    here = moment(clock) if clock else time.time()
    last = max((v["recorded"] for h in records.values() for v in h), default=0)
    return here if FAULT == "clock" else max(here, last)


def load():
    if not STORE.exists():
        stop("there is no store here. Run `factkeep init` first")
    return json.loads(STORE.read_text())


def save(records):
    if FAULT == "torn":
        with STORE.open("w") as file:
            for part in re.findall(r"(?s).{1,60}", json.dumps(records)):
                file.write(part), file.flush(), time.sleep(0.002)
        return
    new = STORE.with_suffix(f".{os.getpid()}")
    new.write_text(json.dumps(records))
    new.replace(STORE)


def view(records, as_of=None, public_by=None):
    """The newest version of each key that may be shown."""
    if as_of is not None:
        at = moment(as_of, True)
        return {k: s[-1] for k, h in records.items() if (s := [v for v in h if v["recorded"] <= at])}
    if public_by is None or FAULT == "leak":
        return {k: h[-1] for k, h in records.items()}
    at = moment(public_by, True)

    def shown(v):
        since = moment(v["public"]) if v["public"] and v["kind"] != "derived" else v["recorded"]
        return since <= at and all(shown(records[k][n - 1]) for k, n in v["rests"])

    return {k: s[-1] for k, h in records.items() if (s := [v for v in h if shown(v)])}


def stale(records):
    found = set()
    while True:
        more = {k for k, h in records.items() for s, n in h[-1]["rests"] if len(records.get(s, [])) != n or s in found}
        if more <= found or FAULT == "shallow":
            return more | found
        found |= more


def apply():
    """One change after the other. Enough for the harness, which never sends a bad batch."""
    waiting = json.loads(sys.stdin.read())
    records = load()
    while waiting:
        for change in waiting[:]:
            new, history = change["set"], records.setdefault(change["key"], [])
            rests = [r["key"] for r in new.get("rests_on", [])]
            if all(records.get(k) for k in rests):
                proof = (new.get("evidence") or [{}])[0]
                history.append({"value": new["value"], "kind": new["kind"], "status": new["status"], "text": new.get("text", ""),
                                "source": proof.get("source", ""), "quote": proof.get("quote", ""), "public": new.get("public_at", ""),
                                "rests": [[k, len(records[k])] for k in rests], "recorded": now(records)})
                waiting.remove(change)
    save(records)


def write(options):
    if FAULT != "any-key" and not KEY.fullmatch(options.key):
        stop(f"`{options.key}` is not a key. Use lower case letters, digits, `.`, `_`, `-` and `/`")
    if options.as_of is not None or options.public_by is not None:
        stop("a past view is read-only. Leave out the date to write")
    if options.public:
        moment(options.public)
    if not STORE.exists():
        load()
    lock = open(".toy/lock", "w") if FAULT != "race" else None
    if lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
    records = load()
    history = records.setdefault(options.key, [])
    if options.command == "add" and history:
        stop(f"{options.key} is already there, at version {len(history)}. Use `set`")
    if options.command == "set" and options.saw != len(history):
        stop(f"{options.key} moved to version {len(history)}. Read it again")
    if missing := [k for k in options.rests_on if k not in records]:
        stop(f"it rests on {missing[0]}, which does not exist")
    value = json.loads(options.value)
    new = {"value": value, "kind": options.kind, "status": options.status, "text": options.text, "source": options.source,
           "quote": options.quote, "public": options.public, "rests": [[k, len(records[k])] for k in options.rests_on]}
    if history and FAULT != "echo" and {k: v for k, v in history[-1].items() if k != "recorded"} == new:
        return print(f"unchanged: {options.key} version {len(history)}")
    if FAULT == "race":
        time.sleep(0.05)
    history.append({**new, "recorded": now(records)})
    save(records)
    print(f"{options.key} version {len(history)}")


def shape(key, history, v):
    recorded = datetime.fromtimestamp(v["recorded"], timezone.utc).isoformat()
    fact = {k: v[k] for k in ("value", "kind", "status", "text")}
    fact["evidence"] = [{"source": v["source"], "quote": v["quote"]}]
    return {"key": key, "version": history.index(v) + 1, "recorded_at": recorded, "fact": fact}


def read(options):
    records = load()
    if options.command == "history":
        return print(json.dumps({"versions": [shape(options.key, records.get(options.key, []), v) for v in records.get(options.key, [])]}))
    found = view(records, options.as_of, options.public_by).get(options.key)
    if not found:
        stop(f"there is no fact named {options.key} in this view")
    print(json.dumps({"facts": [shape(options.key, records[options.key], found)]}))


def find(_options):
    records = load()
    old = stale(records)
    print(json.dumps({"facts": [{**shape(k, h, h[-1]), "reasons": [{"reason": "stale"}] if k in old else []} for k, h in sorted(records.items())]}))


def check(_options):
    out = [{"key": k, "reasons": [{"reason": "stale"}]} for k in sorted(stale(load()))]
    problems = []
    notes = {p.stem: p.read_text() for p in Path(".").rglob("*.md")}
    head = {n: dict(re.findall(r"(?m)^(\w+): ?(.*)$", t.split("---")[1])) for n, t in notes.items() if t.startswith("---")}
    rests = {n: re.findall(r'- "\[\[(.+?)\]\]"', notes[n]) for n in head}
    old = set()
    while more := {n for n in head for r in rests[n] if r in head and (r in old or head[r]["changed"] > head[n]["checked"])} - old:
        old |= more
    for n, h in head.items():
        if h.get("status") == "superseded":
            continue
        links = re.findall(r"\[\[(.+?)\]\]", notes[n])
        for reason, true in (("broken", any(x not in notes for x in links)), ("overdue", bool(h.get("due")) and h["due"] <= "2026-12-25"),
                             ("unsupported", not h.get("source") and not rests[n]), ("stale", n in old)):
            if true and reason == "broken":
                problems.append({"path": f"x/{n}.md"})
            elif true:
                out.append({"key": f"x/{n}", "reasons": [{"reason": reason}]})
    if FAULT == "touches":
        for p in Path(".").rglob("*.md"):
            p.write_text(p.read_text() + "\n")
    print(json.dumps({"findings": out, "problems": problems}))
    sys.exit(1 if out or problems else 0)


def main():
    parser = argparse.ArgumentParser()
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("init").add_argument("--store")
    commands.add_parser("apply").add_argument("file")
    listing = commands.add_parser("find")
    listing.add_argument("--json", action="store_true"), listing.add_argument("--limit")
    for word in ("add", "set", "get", "history", "check"):
        sub = commands.add_parser(word)
        sub.add_argument("--json", action="store_true")
        sub.add_argument("--as-of"), sub.add_argument("--public-by")
        if word != "check":
            sub.add_argument("key")
        if word in ("add", "set"):
            for option in ("--value", "--text", "--source", "--quote", "--public"):
                sub.add_argument(option, default="")
            sub.add_argument("--kind", default="asserted"), sub.add_argument("--status", default="supported")
            sub.add_argument("--rests-on", action="append", default=[]), sub.add_argument("--saw", type=int)
    options = parser.parse_args()
    if options.command == "init":
        STORE.parent.mkdir(exist_ok=True)
        STORE.exists() or STORE.write_text("{}")
    elif options.command == "apply":
        apply()
    elif options.command in ("add", "set"):
        write(options)
    elif options.command == "check":
        check(options)
    elif options.command == "find":
        find(options)
    else:
        read(options)


if __name__ == "__main__":
    try:
        main()
    except PermissionError as error:
        stop(f"cannot write here: {error}. Make the folder writable")
