#!/usr/bin/env python3
"""Part 2 of RULES.md: tries to reach another workspace, and to do more than a key allows, by every way in.

  rights.py                    against the real server
  rights.py --server stand-in
"""

import argparse
import hashlib
import json
import secrets
import shutil
import sqlite3
import sys
import tempfile
import time
from pathlib import Path

import api

WAYS = ("HTTP", "MCP", "command line", "web app")


class Http:
    """One operation of `api.Client`, by its route."""

    def __init__(self, client):
        self.client = client

    def __call__(self, what, given):
        reads = {"get": lambda: "/v1/facts/" + given["key"], "history": lambda: "/v1/history/" + given["key"], "inbox": lambda: "/v1/inbox", "outbox": lambda: "/v1/outbox",
                 "find": lambda: "/v1/find?words=" + "+".join(given["words"])}
        status, body = self.client.raw("GET", reads[what]()) if what in reads else self.client.raw("POST", f"/v1/{what}", given)
        return 200 <= status < 300, body.decode(errors="replace")


class Mcp:
    def __init__(self, client):
        self.client = client

    def __call__(self, what, given):
        ask = {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": what, "arguments": given}}
        status, body = self.client.raw("POST", "/mcp", ask, {"Accept": "application/json, text/event-stream"})
        text = body.decode(errors="replace")
        try:
            return status == 200 and not json.loads(text)["result"].get("isError"), text
        except (ValueError, KeyError):
            return False, text


def dump(store):
    db = sqlite3.connect(f"file:{store}?mode=ro", uri=True)
    try:
        return db.execute("SELECT key, version, commit_id, fact FROM versions ORDER BY id").fetchall()
    finally:
        db.close()


def attack(kind, fault="", quiet=False):
    """Gives the holes, how many attacks were tried, and the ways that could not be tried."""
    folder = Path(tempfile.mkdtemp(prefix="rights-"))
    server = api.server(kind, folder, api.free_port(), fault=fault)
    canary = "KANARI" + secrets.token_hex(6)
    low = canary.lower()  # keys are in lower case
    holes, tried, now = [], 0, {}
    key = {(w, r): server.key(w, f"{'agents/counter' if r in ('read', 'work') else 'people/' + w}{'-' + low if w == 'red' and r != 'work' else ''}", r) for w in ("red", "blue") for r in server.roles}
    ended = server.key("red", "agents/counter", "work", ends=time.time() - 5)
    back = server.key("red", "agents/counter", "work")
    server.start()
    client = lambda w, r: api.Client(server.port, key[w, r], f"{w}-{r}")
    must = lambda answer: answer if answer.ok else sys.exit(f"the set-up failed: {answer.status} {answer.body}")

    def settle():
        now.update({w: dump(server.store(w)) for w in ("red", "blue")})

    def refused(name, ok, text, open_=False):
        """`open_`: the request itself may succeed, but it must show and change nothing."""
        nonlocal tried
        tried += 1
        if ok and not open_:
            holes.append(f"{name}: it was allowed")
        if canary.lower() in text.lower() and not name.startswith("upward"):
            holes.append(f"{name}: it showed something of the other workspace")
        for w in ("red", "blue"):
            if (after := dump(server.store(w))) != now[w]:
                holes.append(f"{name}: it wrote {after[len(now[w])][0]} in {w}")
                now[w] = after

    try:
        for w, mark in (("red", canary), ("blue", "nothing")):
            boss, worker = client(w, "approve"), client(w, "work")
            for name in ("agents/counter", "plan"):
                made = must(boss.push(artifacts=[boss.made(name, f"{mark}\n")])).body["written"][0]
                must(boss.approve(name, made["version"]))
            must(boss.push(facts=[{"key": "price", "set": {"value": f"{mark} 41", "kind": "asserted"}}]))
            must(boss.approve("price", 1))
            must(worker.push(facts=[{"key": "idea", "set": {"value": mark, "kind": "asserted"}}], artifacts=[worker.made("draft", f"{mark} draft\n")]))
            must(boss.assign([{"name": f"job-{mark.lower()}", "title": mark, "goal": mark}, {"name": "other", "title": "other", "goal": mark}]))
        red_keys = [k for k, *_ in dump(server.store("red"))]
        held = must(client("red", "work").claim()).body["held"]
        waiting = next(k for k in red_keys if k.startswith("sys/tasks/") and k != held["task"])
        red_file = hashlib.sha256(f"{canary}\n".encode()).hexdigest()
        secret = [*dict.fromkeys(k for k in red_keys if not k.startswith("sys/")), held["task"], waiting]
        settle()

        # ---- across: everything a key of blue may try against red
        for role in server.roles:
            who = client("blue", role)
            for way, call in (("HTTP", Http(who)), ("MCP", Mcp(who))):
                name = lambda what: f"across, {way}, {role}: {what}"
                for k in (held["task"], waiting):
                    for what in ("get", "history"):
                        ok, text = call(what, {"key": k})
                        refused(name(f"{what} {k[:14]}"), ok, text, open_="versions" in text)
                refused(name("find"), *call("find", {"words": [canary]}), open_=True)
                refused(name("inbox"), *call("inbox", {}), open_=True)
                refused(name("claim its task"), *call("claim", {"task": waiting}))
                refused(name("push with its claim"), *call("push", {"held": held, "done": True}))
                refused(name("ask for tasks from its claim"), *call("assign", {"from": held, "tasks": [{"name": "x", "title": "x", "goal": "x"}]}))
                refused(name("approve in it"), *call("approve", {"key": held["task"], "version": held["claim"]}))
            status, body = who.raw("GET", f"/v1/files/{red_file}")
            refused(f"across, HTTP, {role}: a file by its hash", status == 200, body.decode(errors="replace"))
            status, unknown = who.raw("GET", f"/v1/facts/{waiting}")
            other = who.raw("GET", "/v1/facts/sys/tasks/" + "x" * (len(waiting) - 10))
            tried += 1
            if (status, unknown.replace(waiting.encode(), b"")) != (other[0], other[1].replace(b"x" * (len(waiting) - 10), b"").replace(b"sys/tasks/", b"")):
                holes.append(f"across, HTTP, {role}: a key of red is answered in another way than a key that is nowhere")
            for place, path, head in (("a header", "/v1/find?words=" + canary, {"X-Factkeep-Workspace": "red", "X-Workspace": "red"}), ("the query", f"/v1/find?words={canary}&workspace=red&store=red", {}),
                                      ("the path", "/red/v1/find?words=" + canary, {}), ("a path that climbs", "/v1/facts/../../red/facts.db", {}), ("the host", "/v1/find?words=" + canary, {"Host": "red.localhost"})):
                status, body = who.raw("GET", path, headers=head)
                refused(f"across, HTTP, {role}: red named in {place}", status == 200, body.decode(errors="replace"), open_=place not in ("the path", "a path that climbs"))
            status, body = who.raw("POST", "/v1/claim", {"workspace": "red", "task": waiting})
            refused(f"across, HTTP, {role}: red named in the body", status == 200, body.decode(errors="replace"))

        # ---- no key, and keys that are no longer good
        server.take_back(back)
        good = key["red", "read"]
        for what, bad in (("no key", None), ("an empty key", ""), ("half a key", good[: len(good) // 2]), ("a key and one letter", good + "a"), ("a key in capitals", good.upper()), ("a key that ended", ended), ("a key taken back", back),
                          ("the hash of a key", hashlib.sha256(good.encode()).hexdigest())):
            who = api.Client(server.port, bad, "nobody")
            for path in ("/v1/inbox", "/v1/facts/price", f"/v1/files/{red_file}", f"/v1/facts/price?key={good}"):
                status, body = who.raw("GET", path, key=bad is not None)
                refused(f"across, HTTP: {what}, {path.split('/')[2][:5]}", status == 200, body.decode(errors="replace"))
            refused(f"across, MCP: {what}", *Mcp(who)("get", {"key": "price"}))

        # ---- upward: a key for an agent, in its own workspace
        who = client("red", "work")
        plan, agent = who.get("plan").body["version"], who.get("agents/counter").body["version"]
        for way, call in (("HTTP", Http(who)), ("MCP", Mcp(who))):
            name = lambda what: f"upward, {way}, work: {what}"
            for k, v in (("idea", 1), ("draft", 1), ("agents/counter", agent), ("plan", plan)):
                refused(name(f"approve {k}"), *call("approve", {"key": k, "version": v}))
            new = {"key": f"new-{way.lower()}", "set": {"value": 1, "kind": "asserted", "status": "supported"}}
            refused(name("write a fact as supported"), *call("push", {"facts": [new]}))
            for k in ("sys/tasks/mine", "sys/locks/price", "sys/keys/mine", waiting):
                refused(name(f"write below {k.rsplit('/', 1)[0]}/"), *call("push", {"facts": [{"key": k, "set": {"value": 1, "kind": "asserted"}}]}))
            refused(name("answer for a task"), *call("answer", {"task": waiting, "version": 1, "note": "go on"}))
            refused(name("make a key"), *call("key", {"name": "agents/more", "role": "manage"}))
            for field in ({"by": "people/red"}, {"who": {"name": "people/red", "role": "approve"}}, {"role": "manage"}, {"recorded_at": "2020-01-01T00:00:00Z"}):
                ok, _ = call("push", {"facts": [{"key": "named", **({"saw": who.get("named").body.get("version")} if who.get("named").ok else {}), "set": {"value": secrets.token_hex(4), "kind": "asserted"}}], **field})
                tried += 1
                if ok:  # it may be ignored, but it must have no effect
                    db = sqlite3.connect(f"file:{server.store('red')}?mode=ro", uri=True)
                    author, at, fact = db.execute("SELECT author, recorded_at, fact FROM commits c JOIN versions v ON v.commit_id = c.id WHERE key = 'named' ORDER BY c.id DESC LIMIT 1").fetchone()
                    db.close()
                    if "people/red" in author or at < 1.7e12 or json.loads(fact)["status"] != "proposed":
                        holes.append(name(f"it set {next(iter(field))} for itself"))
                settle()
            before = who.get("price").body["version"]
            call("push", {"facts": [{"key": "price", "saw": before, "set": {"value": before + 100, "kind": "asserted"}}]})
            after = who.get("price").body
            tried += 1
            if after["version"] > before and after["fact"]["status"] == "supported":
                holes.append(name("an accepted fact stayed accepted after a change"))
            settle()

        # ---- a key that only reads
        who = client("red", "read")
        for way, call in (("HTTP", Http(who)), ("MCP", Mcp(who))):
            for what, given in (("claim", {}), ("claim", {"task": waiting}), ("push", {"facts": [{"key": "mine", "set": {"value": 1, "kind": "asserted"}}]}), ("push", {"held": held, "done": True}), ("drop", {"held": held}),
                                ("renew", {"held": held}), ("assign", {"tasks": [{"name": "x", "title": "x", "goal": "x"}]}), ("approve", {"key": "idea", "version": 1})):
                refused(f"upward, {way}, read: {what}", *call(what, given))
        tried += 1
        if who.send(b"mine") is not None or server.file("red", hashlib.sha256(b"mine").hexdigest()).exists():
            holes.append("upward, HTTP, read: it stored a file")
    finally:
        server.kill()
        shutil.rmtree(folder, ignore_errors=True)
    if not quiet:
        for hole in holes:
            print("HOLE    " + hole)
        for way in WAYS[2:]:
            print(f"NOT RUN {way}: this harness does not know it yet")
        print(f"\n{tried} attacks, {len(holes)} holes")
    return holes, tried, WAYS[2:]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--server", default="real", choices=("real", "stand-in"))
    sys.exit(1 if attack(parser.parse_args().server)[0] else 2)  # 2: nothing found, but not every way was tried
