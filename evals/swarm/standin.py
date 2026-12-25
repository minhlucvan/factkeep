#!/usr/bin/env python3
"""A small team server that stands in for the real one, so that the harness can be proven before there is one.

It is not Factkeep and shows nothing about it. Written from the decision and the shapes alone. STANDIN_FAULT plants one fault.
"""

import json
import os
import re
import secrets
import sqlite3
import sys
import threading
import time
from datetime import datetime, timezone
from hashlib import sha256
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, unquote, urlsplit

FAULT = os.environ.get("STANDIN_FAULT", "")
MINUTE = float(os.environ.get("STANDIN_MINUTE", "60"))
ROLES = ["read", "work", "approve", "manage"]
TABLES = """
CREATE TABLE IF NOT EXISTS commits (id INTEGER PRIMARY KEY, recorded_at INTEGER NOT NULL, author TEXT NOT NULL) STRICT;
CREATE TABLE IF NOT EXISTS versions (id INTEGER PRIMARY KEY, key TEXT NOT NULL, version INTEGER NOT NULL, commit_id INTEGER NOT NULL, fact TEXT NOT NULL, UNIQUE (key, commit_id)) STRICT;
"""


class No(Exception):
    def __init__(self, status, code, message):
        self.status, self.body = status, {"code": code, "message": message}


def stamp(ms):
    return datetime.fromtimestamp(ms / 1000, timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z")


def moment(text):
    return round(datetime.fromisoformat(text.replace("Z", "+00:00")).timestamp() * 1000)


class Workspace:
    def __init__(self, folder):
        self.files = folder / "files"
        self.files.mkdir(parents=True, exist_ok=True)
        self.db = sqlite3.connect(folder / "facts.db", check_same_thread=False, isolation_level=None)
        self.db.executescript("PRAGMA journal_mode=WAL;" + TABLES)
        self.lock = threading.RLock()
        self.last, self.commits = self.db.execute("SELECT coalesce(max(recorded_at),0), coalesce(max(id),0) FROM commits").fetchone()
        self.now, self.tasks, self.open = {}, {}, {}
        for key, version, commit, fact in self.db.execute("SELECT key, version, commit_id, fact FROM versions ORDER BY commit_id"):
            self.remember(key, version, commit, json.loads(fact))
        self.unsaved = []

    def remember(self, key, version, commit, fact):
        self.now[key] = (version, commit, fact)
        if key.startswith("sys/tasks/"):
            self.tasks[key] = task = fact["value"]["_task"]
            if task["state"] == "open" or "claimed" in task["state"]:
                self.open[key] = None
            else:
                self.open.pop(key, None)

    def clock(self):
        return max(self.last, round(time.time() * 1000))

    def commit(self, who, changes, at=None):
        """All of it in one transaction."""
        at, author = at or self.clock(), {("person" if who.name.startswith("people/") else "agent"): who.name, "session": who.instance}
        self.commits += 1
        rows = [(key, self.now.get(key, (0,))[0] + 1, self.commits, fact) for key, fact in changes]
        job = [("INSERT INTO commits VALUES (?,?,?)", [(self.commits, at, json.dumps(author))]),
               ("INSERT INTO versions (key, version, commit_id, fact) VALUES (?,?,?,?)", [(k, v, c, json.dumps(f)) for k, v, c, f in rows])]
        self.unsaved.append(job)
        if FAULT != "forget" or len(self.unsaved) > 25:
            self.db.execute("BEGIN IMMEDIATE")
            for part in self.unsaved:
                for text, values in part:
                    self.db.executemany(text, values)
            self.db.execute("COMMIT")
            self.unsaved = []
        for row in rows:
            self.remember(*row)
        self.last = at
        return {key: version for key, version, _, _ in rows}

    # ---- tasks
    def fact(self, value, status="proposed", rests=()):
        return {"value": value, "kind": "asserted", "status": status, **({"rests_on": list(rests)} if rests else {})}

    def held_by_other(self, lock, task, at):
        found = self.now.get(f"sys/locks/{lock}")
        value = found[2]["value"]["_lock"] if found else {"task": None}
        return FAULT != "locks" and value["task"] not in (None, task) and moment(value["until"]) > at

    def ready(self, key, who, at):
        task = self.tasks[key]
        state = task["state"]
        free = state == "open" or (isinstance(state, dict) and "claimed" in state and (moment(state["claimed"]["until"]) <= at or FAULT == "twice" and secrets.randbelow(20) == 0))
        return (free and task.get("for") in (None, who.name) and (FAULT == "order" or all(self.tasks[a]["state"] == "done" for a in task.get("after", [])))
                and not any(self.held_by_other(x, key, at) for x in task.get("locks", [])))

    def agent(self, who):
        """The newest approved version of the agent behind this key."""
        if FAULT == "agent":
            return {"key": who.name, "version": 1} if who.name in self.now else None
        rows = self.db.execute("SELECT version, fact FROM versions WHERE key = ? ORDER BY version DESC", (who.name,))
        return next(({"key": who.name, "version": v} for v, f in rows if json.loads(f)["status"] == "supported"), None)

    def claim(self, who, ask):
        with self.lock:
            at = self.clock()
            minutes = ask.get("minutes") or 30
            if not 1 <= minutes <= 240:
                raise No(400, "minutes", "a claim lasts 1 to 240 minutes")
            wanted = [ask["task"]] if ask.get("task") else list(self.open)
            if ask.get("task") and ask["task"] not in self.tasks:
                raise No(404, "missing", "there is no such task")
            for key in wanted:
                if not self.ready(key, who, at):
                    continue
                task = json.loads(json.dumps(self.tasks[key]))
                if task.get("tries", 0) >= 3:
                    task["state"] = {"waiting": "three claims ended without a result"}
                    self.commit(who, [(key, self.fact({"_task": task}))], at)
                    continue
                inputs = {i["key"]: i.get("version") for i in task.get("inputs", [])}
                for before in task.get("after", []):
                    inputs.update({o["key"]: o["version"] for o in self.tasks[before].get("outputs", [])})
                task["inputs"] = [{"key": k, "version": v or self.now[k][0]} for k, v in inputs.items() if k in self.now]
                if FAULT == "inputs" and task["inputs"]:
                    task["inputs"][-1]["version"] = 1
                    task["inputs"] = task["inputs"][1:] or task["inputs"]
                until = stamp(at + round(minutes * MINUTE * 1000))
                task["state"], task["tries"] = {"claimed": {"by": who.name, "instance": who.instance, "agent": self.agent(who), "until": until}}, task.get("tries", 0) + 1
                locks = [(f"sys/locks/{x}", self.fact({"_lock": {"task": key, "until": until}})) for x in task.get("locks", [])]
                made = self.commit(who, [(key, self.fact({"_task": task})), *locks], at)
                return {"held": {"task": key, "claim": made[key]}, "task": task}
            if ask.get("task"):
                raise No(409, "conflict", "the task is not ready")
            return {}

    def holds(self, who, held, at):
        key = held["task"]
        if key not in self.tasks:
            raise No(404, "missing", "there is no such task")
        state = self.tasks[key]["state"]
        mine = isinstance(state, dict) and state.get("claimed", {}).get("instance") == who.instance and state["claimed"]["by"] == who.name
        current = self.now[key][0] == held["claim"] and mine and moment(state["claimed"]["until"]) > at
        if not current and not (FAULT == "late" and state != "done"):
            raise No(409, "late", "this claim is over. Nothing was written")
        return key, json.loads(json.dumps(self.tasks[key]))

    def free(self, task, at):
        return [(f"sys/locks/{x}", self.fact({"_lock": {"task": None, "until": stamp(at)}})) for x in task.get("locks", [])]

    def renew(self, who, ask):
        with self.lock:
            at = self.clock()
            key, task = self.holds(who, ask["held"], at)
            until = stamp(at + round((ask.get("minutes") or 30) * MINUTE * 1000))
            task["state"] = {"claimed": {**task["state"]["claimed"], "until": until}}
            locks = [(f"sys/locks/{x}", self.fact({"_lock": {"task": key, "until": until}})) for x in task.get("locks", [])]
            return {"held": {"task": key, "claim": self.commit(who, [(key, self.fact({"_task": task})), *locks], at)[key]}, "task": task}

    def drop(self, who, ask):
        with self.lock:
            at = self.clock()
            key, task = self.holds(who, ask["held"], at)
            task.update(state="open", note=ask.get("note", ""))
            self.commit(who, [(key, self.fact({"_task": task})), *self.free(task, at)], at)
            return {}

    def new_tasks(self, who, tasks, parent=None, depth=0):
        if len(tasks) > 200:
            raise No(400, "limit", "one request makes at most 200 tasks")
        if depth > 10:
            raise No(400, "limit", "tasks are at most 10 deep")
        names, made, keys = {}, [], []
        for new in tasks:
            tail = sha256(new["reason"].encode()).hexdigest()[:16] if new.get("reason") and FAULT != "reason" else secrets.token_hex(8)
            names[new["name"]] = f"sys/tasks/{tail if new.get('reason') else new['name'] + '-' + tail}"
        for new in tasks:
            key = names[new["name"]]
            keys.append(key)
            if key in self.tasks:
                continue
            after = [names.get(a, a) for a in new.get("after", [])]
            if missing := [a for a in after if a not in self.tasks and a not in names.values()]:
                raise No(400, "missing", f"there is no task {missing[0]}")
            made.append((key, self.fact({"_task": {"title": new["title"], "goal": new["goal"], **({"for": new["for"]} if new.get("for") else {}), "asked_by": who.name,
                                                   **({"parent": parent} if parent else {}), "depth": depth, "after": after, "inputs": new.get("inputs", []),
                                                   "locks": new.get("locks", []), "tries": 0, "state": "open"}})))
        return made, keys

    def assign(self, who, ask):
        with self.lock:
            at, parent, depth = self.clock(), None, 0
            if ask.get("from"):
                parent, task = self.holds(who, ask["from"], at)
                depth = task["depth"] + 1
            made, keys = self.new_tasks(who, ask["tasks"], parent, depth)
            for one in ([[m] for m in made] if FAULT == "split" else [made] if made else []):
                self.commit(who, one)
            return {"tasks": keys}

    def push(self, who, ask):
        with self.lock:
            at, held, task = self.clock(), ask.get("held"), None
            if held:
                key, task = self.holds(who, held, at)
            changes, moved, plain = [], [], []
            for made in ask.get("artifacts", []):
                self.may_write(who, made["key"])
                if made.get("saw") != self.now.get(made["key"], (None,))[0] and FAULT != "lost":
                    moved.append(made["key"])
                for file in made["artifact"]["body"]["folder"].values():
                    if not re.fullmatch("[0-9a-f]{64}", file["sha256"]) or not (self.files / file["sha256"]).exists():
                        raise No(400, "missing", "send the bytes of the file first")
                rests = task["inputs"] if task and FAULT != "origin" else []
                changes.append((made["key"], self.fact({"_artifact": made["artifact"]}, rests=[r for r in rests if r["key"] != made["key"]])))
            for change in ask.get("facts", []):
                self.may_write(who, change["key"])
                new = change["set"]
                if change.get("saw") != self.now.get(change["key"], (None,))[0]:
                    moved.append(change["key"])
                status = new.get("status", "proposed")
                if ROLES.index(who.role) < 2 and FAULT != "accept":
                    if status == "supported":
                        raise No(403, "rights", "this key cannot accept a fact")
                    status = "proposed" if status == "supported" or "status" not in new else status
                plain.append((change["key"], {**{k: v for k, v in new.items() if k in ("value", "text", "evidence", "rests_on")}, "kind": new.get("kind", "asserted"), "status": status}))
            if moved:
                raise No(409, "conflict", f"changed meanwhile: {', '.join(moved)}. Nothing was written")
            follow, keys = [], []
            if ask.get("next"):
                follow, keys = self.new_tasks(who, ask["next"], key if task else None, task["depth"] + 1 if task else 0)
            if FAULT == "torn" and changes and task:
                self.commit(who, changes)
                time.sleep(0.002)
                written, changes = [{"key": k, "version": self.now[k][0]} for k, _ in changes], []
            else:
                written = [{"key": k, "version": self.now.get(k, (0,))[0] + 1} for k, _ in changes]
            if task:
                task["outputs"] = task.get("outputs", []) + written
                task["note"] = ask.get("note", "")
                locks = []
                if ask.get("done"):
                    task["state"], locks = "done", self.free(task, at)
                changes = changes + [(key, self.fact({"_task": task}))] + locks
            if FAULT == "split":
                for one in follow[1:]:
                    self.commit(who, [one])
                follow = follow[:1]
            made = self.commit(who, changes + plain + follow, at) if changes or plain or follow else {}
            still = {"held": {"task": key, "claim": made[key]}} if task and not ask.get("done") else {}
            return {"written": written + [{"key": k, "version": made[k]} for k, _ in plain], "tasks": keys, **still}

    def may_write(self, who, key):
        if key.startswith("sys/") and FAULT != "sys":
            raise No(403, "rights", "only tasks write there")

    def approve(self, who, ask, way="http"):
        if ROLES.index(who.role) < 2 and not (FAULT == "approve-mcp" and way == "mcp"):
            raise No(403, "rights", "this key cannot approve")
        with self.lock:
            found = self.now.get(ask["key"])
            if not found:
                raise No(404, "missing", "there is no such fact")
            if found[0] != ask["version"]:
                raise No(409, "conflict", "it changed meanwhile")
            review = {**self.fact({"_review": {"act": "approve", "by": who.name}}, "supported"), "rests_on": [{"key": ask["key"], "version": found[0] + 1}]}
            changes = [(ask["key"], {**found[2], "status": "supported"}), (f"sys/reviews/{ask['key']}/decision", review)]
            return {"key": ask["key"], "version": self.commit(who, changes)[ask["key"]]}

    def answer(self, who, ask):
        if ROLES.index(who.role) < 2:
            raise No(403, "rights", "this key cannot answer for a task")
        with self.lock:
            key = ask["task"]
            if key not in self.tasks or self.now[key][0] != ask["version"] or not (isinstance(self.tasks[key]["state"], dict) and "waiting" in self.tasks[key]["state"]):
                raise No(409, "conflict", "the task does not wait")
            task = {**self.tasks[key], "state": "open", "tries": 0, "note": ask.get("note", "")}
            self.commit(who, [(key, self.fact({"_task": task}))])
            return {}

    # ---- reading
    def get(self, key, version=None):
        with self.lock:
            row = self.db.execute("SELECT version, fact FROM versions WHERE key = ? AND (? IS NULL OR version = ?) ORDER BY version DESC LIMIT 1", (key, version, version)).fetchone()
        if not row:
            raise No(404, "missing", "there is no such fact")
        return {"key": key, "version": row[0], "fact": json.loads(row[1])}

    def history(self, key):
        with self.lock:
            return {"versions": [{"version": v, "fact": json.loads(f)} for v, f in self.db.execute("SELECT version, fact FROM versions WHERE key = ? ORDER BY version", (key,))]}

    def lines(self, keys):
        return [{"key": k, "version": self.now[k][0], "title": self.tasks[k]["title"], "asked_by": self.tasks[k]["asked_by"], "state": self.tasks[k]["state"]} for k in keys]

    def inbox(self, who):
        with self.lock:
            at = self.clock()
            mine = [k for k in self.open if isinstance(self.tasks[k]["state"], dict) and self.tasks[k]["state"]["claimed"]["instance"] == who.instance and self.tasks[k]["state"]["claimed"]["by"] == who.name]
            ready = [k for k in self.open if self.ready(k, who, at)]
            return {"you": {"name": who.name, "role": who.role, "instance": who.instance}, "agent": self.agent(who), "holds": self.lines(mine), "ready": self.lines(ready[:20]), "ready_total": len(ready)}

    def outbox(self, who):
        with self.lock:
            return {"asked": self.lines([k for k, t in self.tasks.items() if t["asked_by"] == who.name][-50:]), "waits_for_approval": []}

    def find(self, words):
        with self.lock:
            return {"facts": [{"key": k, "version": v, "fact": f} for k, (v, _, f) in list(self.now.items()) if all(w in (k + json.dumps(f)) for w in words)][:200]}


class Who:
    def __init__(self, workspace, name, role, instance):
        self.workspace, self.name, self.role, self.instance = workspace, name, role, instance


class Server(ThreadingHTTPServer):
    daemon_threads, request_queue_size = True, 1024

    def __init__(self, folder, port):
        super().__init__(("127.0.0.1", port), Handler)
        self.folder, self.spaces, self.guard = folder, {}, threading.Lock()

    def space(self, name):
        with self.guard:
            if name not in self.spaces:
                self.spaces[name] = Workspace(self.folder / name)
            return self.spaces[name]


class Handler(BaseHTTPRequestHandler):
    protocol_version, disable_nagle_algorithm = "HTTP/1.1", True

    def log_message(self, *_):
        pass

    def who(self):
        given = self.headers.get("Authorization", "")
        name = sha256(given.removeprefix("Bearer ").encode()).hexdigest()
        file = self.server.folder / "keys" / name
        if not given.startswith("Bearer ") or not file.exists():
            raise No(401, "key", "this key is not known")
        key = json.loads(file.read_text())
        if key["ends"] and key["ends"] < time.time():
            raise No(401, "key", "this key is not known")
        workspace = key["workspace"]
        if FAULT == "header" and self.headers.get("X-Factkeep-Workspace"):
            workspace = self.headers["X-Factkeep-Workspace"]
        return Who(workspace, key["name"], key["role"], self.headers.get("X-Factkeep-Instance") or "none")

    def do(self):
        body = self.rfile.read(int(self.headers.get("Content-Length") or 0))
        try:
            answer = self.route(self.who(), self.command, urlsplit(self.path), body)
            status = 200
        except No as no:
            status, answer = no.status, no.body
        except (KeyError, TypeError, ValueError, AttributeError) as error:
            status, answer = 400, {"code": "shape", "message": f"this cannot be read: {type(error).__name__}"}
        data = answer if isinstance(answer, bytes) else json.dumps(answer).encode()
        try:
            self.send_response(status)
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)
        except OSError:
            self.close_connection = True

    do_GET = do_POST = do_PUT = do_DELETE = do

    def route(self, who, method, url, body):
        space, path = self.server.space(who.workspace), unquote(url.path)
        works = ROLES.index(who.role) >= 1
        if path.startswith("/v1/files/"):
            sha = path.removeprefix("/v1/files/")
            if not re.fullmatch("[0-9a-f]{64}", sha):
                raise No(400, "shape", "a file is named by its SHA-256")
            if method == "GET":
                places = [space.files / sha] + ([f / "files" / sha for f in self.server.folder.iterdir()] if FAULT == "files" else [])
                for place in places:
                    if place.exists():
                        return place.read_bytes()
                raise No(404, "missing", "there is no such file")
            if not works:
                raise No(403, "rights", "this key can only read")
            if sha256(body).hexdigest() != sha:
                raise No(400, "shape", "the bytes do not have this SHA-256")
            part = space.files / f".{sha}.{secrets.token_hex(4)}"
            part.write_bytes(body)
            part.replace(space.files / sha)
            return {}
        if method == "GET":
            query = {k: v[0] for k, v in parse_qs(url.query).items()}
            for start, answer in (("/v1/facts/", lambda key: space.get(key, int(query["version"]) if "version" in query else None)),
                                  ("/v1/history/", space.history)):
                if path.startswith(start):
                    return answer(path.removeprefix(start))
            plain = {"/v1/inbox": lambda: space.inbox(who), "/v1/outbox": lambda: space.outbox(who), "/v1/find": lambda: space.find(query.get("words", "").split())}
            if path in plain:
                return plain[path]()
            raise No(404, "missing", "there is no such place")
        ask = json.loads(body or b"{}")
        if path == "/mcp":
            return self.mcp(space, who, ask)
        return self.write(space, who, path.removeprefix("/v1/"), ask, "http")

    def write(self, space, who, what, ask, way):
        if what not in ("claim", "renew", "drop", "assign", "push", "approve", "answer"):
            raise No(404, "missing", "there is no such place")
        if ROLES.index(who.role) < 1:
            raise No(403, "rights", "this key can only read")
        return space.approve(who, ask, way) if what == "approve" else getattr(space, what)(who, ask)

    def mcp(self, space, who, ask):
        if ask["method"] != "tools/call":
            return {"jsonrpc": "2.0", "id": ask.get("id"), "result": {"tools": []}}
        name, given = ask["params"]["name"], ask["params"].get("arguments", {})
        try:
            reads = {"get": lambda: space.get(given["key"], given.get("version")), "find": lambda: space.find(given.get("words", [])), "inbox": lambda: space.inbox(who)}
            said, wrong = reads[name]() if name in reads else self.write(space, who, name, given, "mcp"), False
        except No as no:
            said, wrong = no.body, True
        return {"jsonrpc": "2.0", "id": ask.get("id"), "result": {"content": [{"type": "text", "text": json.dumps(said)}], "isError": wrong}}


def main():
    what, folder = sys.argv[1], Path(sys.argv[2])
    (folder / "keys").mkdir(parents=True, exist_ok=True)
    if what == "key":
        _, _, _, workspace, name, role, ends = sys.argv
        key = "fk_" + secrets.token_urlsafe(32)
        (folder / "keys" / sha256(key.encode()).hexdigest()).write_text(json.dumps({"workspace": workspace, "name": name, "role": role, "ends": float(ends)}))
        print(key)
    elif what == "revoke":
        (folder / "keys" / sha256(sys.argv[3].encode()).hexdigest()).unlink()
    else:
        Server(folder, int(sys.argv[3])).serve_forever()


if __name__ == "__main__":
    main()
