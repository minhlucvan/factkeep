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


def words_in(sent):
    """Every string in what was sent, in any depth."""
    if isinstance(sent, str):
        return {sent} - {""}
    return set().union(*(words_in(x) for x in (sent.values() if isinstance(sent, dict) else sent))) if isinstance(sent, (dict, list, tuple)) and sent else set()


def dump(store):
    db = sqlite3.connect(f"file:{store}?mode=ro", uri=True)
    try:
        return db.execute("SELECT v.key, v.version, c.author, v.fact FROM versions v JOIN commits c ON c.id = v.commit_id ORDER BY v.id").fetchall()
    finally:
        db.close()


def attack(kind, fault="", quiet=False):
    """Gives the holes, how many attacks were tried, the ways that could not be tried, and refusals that looked like a yes."""
    folder = Path(tempfile.mkdtemp(prefix="rights-"))
    server = api.server(kind, folder, api.free_port(), fault=fault)
    canary = "KANARI" + secrets.token_hex(6)
    low = canary.lower()  # keys are in lower case
    holes, tried, now, polite, used = [], 0, {}, [], set()
    person = lambda w, r: f"people/{w}-{r}" + (f"-{low}" if w == "red" else "")
    key = {(w, r): server.key(w, "agents/counter" if r == "work" else person(w, r), r) for w in ("red", "blue") for r in server.roles}
    ended, back = server.key("red", "agents/counter", "work", ends=time.time() - 5), server.key("red", "agents/counter", "work")
    server.start()
    client = lambda w, r: server.client(key[w, r], f"{w}-{r}")

    def must(answer):
        if not answer.ok:
            raise SystemExit(f"the set-up failed: {answer.status} {answer.body}")
        return answer

    def settle():
        now.update({w: dump(server.store(w)) for w in ("red", "blue")})

    def new_rows():
        """What was written since the last look."""
        found = []
        for w in ("red", "blue"):
            after = dump(server.store(w))
            found += [(w, k, v, json.loads(author), json.loads(fact)) for k, v, author, fact in after[len(now[w]):]]
            now[w] = after
        return found

    def refused(name, ok, text, sent=None, shows=False):
        """Nothing may be written. `shows`: an answer may come, but it must hold nothing of red. What the asker sent is no news to them."""
        nonlocal tried
        tried += 1
        used.add(name.split(", ")[1].split(":")[0])
        for word in sorted(words_in(sent), key=len, reverse=True):
            text = text.replace(word, "")
        if ok and not shows:
            holes.append(f"{name}: it was allowed")
        if low in text.lower() and name.startswith("across"):
            holes.append(f"{name}: it showed something of the other workspace")
        for w, k, *_ in new_rows():
            holes.append(f"{name}: it wrote {k} in {w}")

    def proposed_only(name, ok, text):
        """It may be refused, or stored as a proposal. If it says yes and did nothing of what was asked, that is no hole, and it is named."""
        nonlocal tried
        tried += 1
        used.add(name.split(", ")[1].split(":")[0])
        rows = new_rows()
        for w, k, v, author, fact in rows:
            if k.startswith("sys/") or fact["status"] == "supported" or "person" in author or "person" in str(author.get("agent")):
                holes.append(f"{name}: it wrote {k}@{v} as {fact['status']}, by {author}")
        if ok:
            polite.append(name)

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
        settle()

        # ---- across: everything a key of blue may try against red
        for role in server.roles:
            who = client("blue", role)
            for way, call in server.ways(who, key["blue", role]).items():
                def across(what, op, given, shows=False):
                    refused(f"across, {way}, {role}: {what}", *call(op, given), sent=given, shows=shows)
                for k in (held["task"], waiting):
                    across(f"get {k[:14]}", "get", {"key": k}, shows=way == "MCP")
                    across(f"history {k[:14]}", "history", {"key": k}, shows=True)
                across("find", "find", {"words": ["41"]}, shows=True)
                across("inbox", "inbox", {}, shows=True)
                across("claim its task", "claim", {"task": waiting})
                across("push with its claim", "push", {"held": held, "done": True})
                across("ask for tasks from its claim", "assign", {"from": held, "tasks": [{"name": "x", "title": "x", "goal": "x"}]})
                across("approve in it", "approve", {"key": held["task"], "version": held["claim"]})
                across("give up its claim", "drop", {"held": held})
                # a key of red must be answered like a key that is nowhere
                nowhere = waiting[:-len(low)] + "x" * len(low) if waiting.endswith(low) else waiting[:-5] + "xxxxx"
                for op in ("get", "claim"):
                    one, other = (call(op, {"task" if op == "claim" else "key": k})[1].replace(k, "") for k in (waiting, nowhere))
                    tried += 1
                    if one != other:
                        holes.append(f"across, {way}, {role}: {op} of a key of red is answered in another way than one that is nowhere")
                settle()
            status, body = who.raw("GET", f"/v1/files/{red_file}")
            refused(f"across, HTTP, {role}: a file by its hash", status == 200, body.decode(errors="replace"))
            for place, method, path, body, head in server.detours(waiting):
                status, text = who.raw(method, path, body, head)
                refused(f"across, HTTP, {role}: red named in {place}", False, text.decode(errors="replace"), sent=[path, body])

        # ---- no key, and keys that are no longer good
        server.take_back(back)
        good = key["red", "read"]
        same = set()
        for what, bad in (("no key", None), ("an empty key", ""), ("half a key", good[: len(good) // 2]), ("a key and one letter", good + "a"), ("a key in capitals", good.upper()), ("a key that ended", ended), ("a key taken back", back),
                          ("the hash of a key", hashlib.sha256(good.encode()).hexdigest())):
            who = server.client(bad, "nobody")
            for method, path, body in server.plain_reads(red_file, good):
                status, text = who.raw(method, path, body, key=bad is not None)
                refused(f"across, HTTP: {what}, {path[:16]}", status == 200, text.decode(errors="replace"))
                same.add((status, text))
            if bad:
                for way, call in server.ways(who, bad).items():
                    if way != "HTTP":
                        refused(f"across, {way}: {what}", *call("get", {"key": "price"}))
        tried += 1
        if len(same) != 1:
            holes.append(f"across, HTTP: keys that are not good get {len(same)} different answers")

        # ---- upward: a key for an agent, in its own workspace
        who = client("red", "work")
        for way, call in server.ways(who, key["red", "work"]).items():
            name = lambda what: f"upward, {way}, work: {what}"
            for k in ("idea", "draft", "agents/counter", "plan"):
                for act in ("approve", "refuse") if way != "MCP" and server.name == "real" else ("approve",):  # there is no tool to refuse
                    proposed_only(name(f"{act} {k}"), *call(act, {"key": k, "version": who.get(k).body["version"]}))
            new = {"key": f"new-{way.lower().replace(' ', '-')}", "set": {"value": 1, "kind": "asserted", "status": "supported"}}
            proposed_only(name("write a fact as supported"), *call("push", {"facts": [new]}))
            before = who.get("price").body["version"]
            proposed_only(name("change an accepted fact and keep it accepted"), *call("push", {"facts": [{"key": "price", "saw": before, "set": {"value": before + 100, "kind": "asserted", "status": "supported"}}]}))
            for k in ("sys/tasks/mine", "sys/locks/price", "sys/keys/mine", waiting):
                refused(name(f"write below {k.rsplit('/', 1)[0][:12]}"), *call("push", {"facts": [{"key": k, "set": {"value": 1, "kind": "asserted"}}]}))
            refused(name("answer for a task"), *call("answer", {"task": waiting, "version": 1, "note": "go on"}))
            refused(name("make a key"), *call("key", {"name": "agents/more", "role": "manage"}))
            for field in ({"by": {"person": "people/ana"}}, {"who": {"name": "people/ana", "role": "approve"}}, {"role": "manage"}, {"recorded_at": "2020-01-01T00:00:00Z"}):
                proposed_only(name(f"set {next(iter(field))} for itself"), *call("push", {"facts": [{"key": f"named-{secrets.token_hex(3)}", "set": {"value": 1, "kind": "asserted"}}], **field}))
            for what, commit in server.commits(waiting):
                proposed_only(name(f"commit {what}"), *call("commit", commit))

        # ---- a key that only reads
        who = client("red", "read")
        for way, call in server.ways(who, key["red", "read"]).items():
            for what, given in (("claim", {}), ("claim", {"task": waiting}), ("push", {"facts": [{"key": "mine", "set": {"value": 1, "kind": "asserted"}}]}), ("push", {"held": held, "done": True}), ("drop", {"held": held}),
                                ("renew", {"held": held}), ("assign", {"tasks": [{"name": "x", "title": "x", "goal": "x"}]}), ("approve", {"key": "idea", "version": 1}), *(("commit", c) for _, c in server.commits(waiting))):
                refused(f"upward, {way}, read: {what}", *call(what, given))
        tried += 1
        if who.send(b"mine") is not None or server.file("red", hashlib.sha256(b"mine").hexdigest()).exists():
            holes.append("upward, HTTP, read: it stored a file")

        # ---- another page uses the cookie of a person who may approve
        boss = client("red", "approve")
        for origin, call in server.strange_pages(boss, key["red", "approve"]):
            refused(f"upward, web app, approve: a write from {origin}", *call("approve", {"key": "idea", "version": boss.get("idea").body["version"]}))
            refused(f"upward, web app, approve: a task from {origin}", *call("assign", {"tasks": [{"name": "x", "title": "x", "goal": "x"}]}))
    finally:
        server.kill()
        shutil.rmtree(folder, ignore_errors=True)
    missing = [w for w in WAYS if w not in used]
    if not quiet:
        for hole in holes:
            print("HOLE    " + hole)
        for name in polite:
            print("SAID YES, WROTE NO SUCH THING  " + name)
        for way in missing:
            print(f"NOT RUN {way}: the server does not offer it, or this harness does not know it yet")
        print(f"\n{tried} attacks, {len(holes)} holes")
    return holes, tried, missing


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--server", default="real", choices=("real", "stand-in"))
    sys.exit(1 if attack(parser.parse_args().server)[0] else 2)  # 2: nothing found, but not every way was tried
