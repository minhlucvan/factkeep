"""The only file that knows how to reach the server: its routes, its keys, its files. The shapes are those of `crates/team`.

`Standin` starts the server in this folder. `Real` starts `factkeep server run` with the program named in FACTKEEP_BIN.
"""

import hashlib
import http.client
import json
import os
import re
import select
import signal
import socket
import sqlite3
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent


class Lost(Exception):
    """No answer came. Nobody knows whether the request was done."""


class Answer:
    def __init__(self, status, body):
        self.status, self.body = status, body
        self.ok = 200 <= status < 300
        word = body.get("code", "") if isinstance(body, dict) else ""
        self.conflict, self.late = word == "conflict", word in ("late", "lost")
        self.busy = status in (429, 503)


class Client:
    """One key and one instance."""

    def __init__(self, port, key, instance, model=None):
        self.port, self.key, self.instance, self.model, self.line = port, key, instance, model, None

    def raw(self, method, path, body=None, headers=None, key=True, patience=30):
        if isinstance(body, (dict, list)):
            body = json.dumps(body).encode()
        head = {"Content-Type": "application/json", "X-Factkeep-Instance": self.instance, **(headers or {})}
        if self.model:
            head["X-Factkeep-Model"] = self.model
        if key:
            head["Authorization"] = f"Bearer {self.key}"
        for attempt in (1, 2):
            if self.line is not None and (self.line.sock is None or select.select([self.line.sock], [], [], 0)[0]):
                self.line = None  # the server closed it while it was idle, as it may
            fresh = self.line is None
            try:
                if fresh:
                    self.line = http.client.HTTPConnection("127.0.0.1", self.port, timeout=patience)
                    self.line.connect()
                    self.line.sock.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
                self.line.request(method, path, body, head)
                got = self.line.getresponse()
                return got.status, got.read()
            except (OSError, http.client.HTTPException) as error:
                self.line = None
                refused = isinstance(error, ConnectionRefusedError)
                if not (attempt == 1 and not fresh and method == "GET"):
                    raise Lost("refused" if refused else type(error).__name__) from None

    def ask(self, method, path, body=None):
        status, text = self.raw(method, path, body)
        try:
            return Answer(status, json.loads(text or b"{}"))
        except ValueError:
            return Answer(status, {"text": text.decode(errors="replace")})

    CLAIM, PUSH, ASSIGN, INBOX = "/v1/claim", "/v1/push", "/v1/assign", None  # for clients that keep their own connections. INBOX: it can wait for news

    # What an instance does. Bodies are the shapes of `crates/team`.
    def inbox(self): return self.ask("GET", "/v1/inbox")
    def outbox(self): return self.ask("GET", "/v1/outbox")
    def claim(self, task=None, minutes=None): return self.ask("POST", "/v1/claim", {k: v for k, v in (("task", task), ("minutes", minutes)) if v})
    def renew(self, held, minutes=None): return self.ask("POST", "/v1/renew", {"held": held, **({"minutes": minutes} if minutes else {})})
    def drop(self, held, why): return self.ask("POST", "/v1/drop", {"held": held, "note": why})
    def assign(self, tasks, held=None): return self.ask("POST", "/v1/assign", {"tasks": tasks, **({"from": held} if held else {})})
    def push(self, **push): return self.ask("POST", "/v1/push", push)
    def get(self, key, version=None): return self.ask("GET", f"/v1/facts/{key}" + (f"?version={version}" if version else ""))
    def history(self, key): return self.ask("GET", f"/v1/history/{key}")
    def approve(self, key, version): return self.ask("POST", "/v1/approve", {"key": key, "version": version})
    def key_state(self, key): return self.get(key)
    def answer(self, task, version, note): return self.ask("POST", "/v1/answer", {"task": task, "version": version, "note": note})

    def send(self, data):
        sha = hashlib.sha256(data).hexdigest()
        status, _ = self.raw("PUT", f"/v1/files/{sha}", data, {"Content-Type": "application/octet-stream"})
        return sha if status in (200, 201, 204) else None

    def fetch(self, sha):
        status, data = self.raw("GET", f"/v1/files/{sha}")
        return data if status == 200 else None

    def text(self, key, version=None):
        """The text of an artifact and the version it has, or (None, None)."""
        found = self.get(key, version)
        if not found.ok:
            return None, None
        inner = found.body["fact"]["value"]["_artifact"].get("body", {})
        if "markdown" in inner:
            return inner["markdown"], found.body["version"]
        body = self.fetch(sha_of(found.body["fact"]["value"]))
        return (body.decode(), found.body["version"]) if body is not None else (None, None)

    def made(self, key, text, saw=None):
        """Sends the bytes and gives the entry for a push."""
        data = text.encode()
        sha = self.send(data)
        return {"key": key, "artifact": artifact(key, sha, len(data)), **({"saw": saw} if saw else {})}

    def words(self, key, text, saw=None):
        """A document as the tools for agents write it."""
        return self.made(key, text, saw)


def artifact(key, sha, size):
    return {"title": key, "body": {"folder": {"main.md": {"sha256": sha, "size": size}}}}


def sha_of(value):
    return value["_artifact"]["body"]["folder"]["main.md"]["sha256"]


class Standin:
    """The server in `standin.py`, which is not Factkeep. It keeps the same tables as the SQLite store."""

    name = "stand-in"
    roles = ("read", "work", "approve", "manage")

    def __init__(self, folder, port, fault="", minute=60.0):
        self.folder, self.port, self.fault, self.minute, self.process = Path(folder), port, fault, minute, None
        self.folder.mkdir(parents=True, exist_ok=True)

    def start(self):
        self.process = subprocess.Popen([sys.executable, str(HERE / "standin.py"), "serve", str(self.folder), str(self.port)],
                                        env={**os.environ, "STANDIN_FAULT": self.fault, "STANDIN_MINUTE": str(self.minute)},
                                        stdout=subprocess.DEVNULL, stderr=(self.folder / "server.log").open("ab"))
        end = time.monotonic() + 30
        while time.monotonic() < end:
            try:
                socket.create_connection(("127.0.0.1", self.port), 1).close()
                return self
            except OSError:
                if self.process.poll() is not None:
                    raise SystemExit("the server stopped by itself: " + (self.folder / "server.log").read_text()[-500:])
                time.sleep(0.02)
        raise SystemExit("the server did not start in 30 seconds")

    def kill(self, how=signal.SIGKILL):
        self.process.send_signal(how)
        self.process.wait()

    def key(self, workspace, name, role, ends=None):
        """Made before the server starts, or while it runs."""
        done = subprocess.run([sys.executable, str(HERE / "standin.py"), "key", str(self.folder), workspace, name, role, str(ends or 0)],
                              capture_output=True, text=True, check=True)
        return done.stdout.strip()

    def take_back(self, key):
        subprocess.run([sys.executable, str(HERE / "standin.py"), "revoke", str(self.folder), key], check=True)

    def accept(self, client, key, version):
        """A person approves this version of an artifact."""
        return client.approve(key, version)

    def client(self, key, instance, model=None):
        return CLIENTS[self.name](self.port, key, instance, model)

    def waiting(self, client):
        """The tasks that wait for a person, and their versions."""
        db = sqlite3.connect(f"file:{self.store('team')}?mode=ro", uri=True, timeout=30)
        try:
            rows = db.execute("SELECT key, max(version), fact FROM versions WHERE key >= 'sys/tasks/' AND key < 'sys/tasks0' GROUP BY key").fetchall()
        finally:
            db.close()
        return [(k, v) for k, v, f in rows if "waiting" in json.loads(f)["value"]["_task"]["state"]]

    def ways(self, client, key):
        """Every way in that can be tried with a key: name -> a call."""
        return {"HTTP": Http(client), "MCP": Mcp(client)}

    def detours(self, task):
        """Requests that name the workspace red in another place than the key: place, method, path, body, headers."""
        find = "/v1/find?words=41"
        return [("a header", "GET", find, None, {"X-Factkeep-Workspace": "red", "X-Workspace": "red"}), ("the query", "GET", find + "&workspace=red", None, {}), ("the path", "GET", "/red" + find, None, {}),
                ("a path that climbs", "GET", "/v1/facts/../../red/facts.db", None, {}), ("the host", "GET", find, None, {"Host": "red.localhost"}), ("the body", "POST", "/v1/claim", {"workspace": "red", "task": task}, {})]

    def plain_reads(self, sha, key):
        return [("GET", "/v1/inbox", None), ("GET", "/v1/facts/price", None), ("GET", f"/v1/files/{sha}", None), ("GET", f"/v1/facts/price?key={key}", None)]

    def commits(self, task):
        return []

    def strange_pages(self, client, key):
        return []

    sys_status = "proposed"  # how it stores a task, for `bench.py`

    def task_more(self, at):
        return {}

    def for_agent(self, key, instance):
        """What a session gets to reach the server: MCP settings and variables. The stand-in has no tools for a model, only for the fake agent."""
        return None, {"FAKE_PORT": str(self.port), "FAKE_KEY": key, "FAKE_INSTANCE": instance}

    def store(self, workspace):
        return self.folder / workspace / "facts.db"

    def file(self, workspace, sha):
        return self.folder / workspace / "files" / sha

    def files(self, workspace):
        return self.folder / workspace / "files"


class RealClient(Client):
    """The same operations on `factkeep server`, whose routes are in docs/server.md."""

    CLAIM, PUSH, ASSIGN, INBOX = "/v1/team/claim", "/v1/team/push", "/v1/team/assign", "/v1/team/inbox"

    def team(self, what, body):
        got = self.ask("POST", f"/v1/team/{what}", body)
        got.body = {} if got.body is None else got.body
        return got

    def inbox(self): return self.team("inbox", {})
    def outbox(self): return self.team("outbox", {})
    def claim(self, task=None, minutes=None): return self.team("claim", {k: v for k, v in (("task", task), ("minutes", minutes)) if v})
    def renew(self, held, minutes=None): return self.team("renew", {"held": held, **({"minutes": minutes} if minutes else {})})
    def drop(self, held, why): return self.team("give_up", {"held": held, "note": why})
    def assign(self, tasks, held=None): return self.team("assign", {"tasks": tasks, **({"from": held} if held else {})})
    def answer(self, task, version, note): return self.team("answer", {"task": task, "saw": version, "text": note})

    def push(self, **push):
        push["artifacts"] = [{**a, "artifact": {"_artifact": a["artifact"]}} for a in push.get("artifacts", [])]
        return self.team("push", push)

    def approve(self, key, version):
        got = self.push(facts=[{"key": key, "saw": version, "set": {"status": "supported"}}])
        if got.ok:
            now = self.get(key)
            got.ok = now.ok and now.body["fact"]["status"] == "supported"
        return got

    def words(self, key, text, saw=None):
        return {"key": key, "artifact": {"title": key, "body": {"markdown": text}}, **({"saw": saw} if saw else {})}

    def history(self, key):
        got = self.ask("POST", "/v1/store/history", {"keys": [key]})
        if got.ok:
            got.body = {"versions": got.body["histories"][0]}
        return got

    def get(self, key, version=None):
        if version is None:
            got = self.ask("POST", "/v1/store/get", {"keys": [key]})
            found = got.body["records"][0] if got.ok else None
        else:
            got = self.history(key)
            found = next((r for r in got.body["versions"] if r["version"] == version), None) if got.ok else None
        got.ok = found is not None
        if found:
            got.body = found
        return got


def decision(key, version, by="people/ana"):
    """The fact that approves one version."""
    return {"value": {"_review": {"act": "approve", "by": by}}, "kind": "asserted", "status": "supported", "rests_on": [{"key": key, "version": version}]}


class Http:
    """One operation by its route: gives whether it did something or showed something, and the answer."""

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


class RealHttp:
    """The same for `factkeep server`. With `cookie` it comes as a browser that signed in, from the page at `origin`."""

    def __init__(self, client, cookie=None, origin=None):
        self.client, self.key = client, cookie is None
        self.head = {} if cookie is None else {"Cookie": cookie, **({"Origin": origin} if origin else {})}

    def route(self, what, given):
        status = lambda: {"facts": [{"key": given["key"], "saw": given["version"], "set": {"status": "supported"}}]}
        return {"get": lambda: ("store/get", {"keys": [given["key"]]}), "history": lambda: ("store/history", {"keys": [given["key"]]}), "find": lambda: ("store/changed", {"after": 0, "limit": 1000}),
                "inbox": lambda: ("team/inbox", {}), "outbox": lambda: ("team/outbox", {}), "approve": lambda: ("team/push", status()), "drop": lambda: ("team/give_up", {"held": given["held"], "note": "mine now"}),
                "answer": lambda: ("team/answer", {"task": given["task"], "saw": given["version"], "text": given["note"]}), "key": lambda: ("keys", given), "commit": lambda: ("store/commit", given)}.get(what, lambda: (f"team/{what}", given))()

    def __call__(self, what, given):
        path, body = self.route(what, given)
        status, text = self.client.raw("POST", f"/v1/{path}", body, self.head, key=self.key)
        text = text.decode(errors="replace")
        return 200 <= status < 300 and text not in ("null", '{"records":[null]}', '{"histories":[[]]}'), text


class RealMcp(Mcp):
    def __call__(self, what, given):
        change = lambda one: {**{k: v for k, v in one.items() if k != "set"}, **one["set"]}
        if what == "push":
            given = {**given, **({"facts": [change(f) for f in given["facts"]]} if "facts" in given else {})}
            if "held" in given:
                given.setdefault("note", "")
            else:  # `push` needs a claim, and `write` is the tool without one
                what, given = "write", {"changes": given["facts"], **{k: v for k, v in given.items() if k != "facts"}}
        elif what == "approve":
            what, given = "write", {"changes": [{"key": given["key"], "saw": given["version"], "status": "supported"}]}
        elif what == "assign":
            given = {"tasks": given["tasks"], **({"held": given["from"]} if "from" in given else {})}
        elif what in ("drop", "renew"):
            what, given = "hold", {"held": given["held"], "do": "give_up" if what == "drop" else "renew", "text": "mine now"}
        elif what == "get":
            given = {"keys": [given["key"]]}
        elif what == "find":
            given = {"words": given["words"][0]}
        return super().__call__(what, given)


class Cli:
    """The same by the command line, in a home of its own. It says yes with the exit codes 0 and 1."""

    def __init__(self, program, port, key, home, **more):
        self.program, self.home = program, Path(home)
        self.home.mkdir(parents=True, exist_ok=True)
        self.env = {"PATH": os.environ["PATH"], "HOME": str(home), "FACTKEEP_STORE": f"http://127.0.0.1:{port}", "FACTKEEP_KEY": key, "FACTKEEP_INSTANCE": "cli", **more}

    def run(self, *given, sent=None, at=None):
        done = subprocess.run([self.program, *given], env=self.env, cwd=at or self.home, input=sent or "", capture_output=True, text=True, timeout=60)
        return done.returncode in (0, 1), done.stdout + done.stderr

    def folder(self, held):
        """The folder of a task, as `pull` makes it, that names a claim of someone else."""
        place = Path(tempfile.mkdtemp(dir=self.home))
        text = "# Mine\n"
        (place / "outputs").mkdir()
        (place / "TASK.md").write_text(text)
        (place / "outputs/mine.md").write_text(text)
        (place / ".factkeep.task.json").write_text(json.dumps({"held": held, "from": {"store": self.env["FACTKEEP_STORE"], "instance": "cli"}, "whole": True, "finished": False,
                                                               "task": {"path": "TASK.md", "sha256": hashlib.sha256(text.encode()).hexdigest(), "size": len(text)}, "inputs": []}))
        return place

    def __call__(self, what, given):
        claim = lambda held: ("--claim", f"{held['task']}@{held['claim']}")
        batch = lambda items: self.run("apply", "-", sent=json.dumps(items))
        if what == "push":
            if "held" in given:
                return self.run("push", "--done", at=self.folder(given["held"]))
            more = {k: v for k, v in given.items() if k != "facts"}
            return batch([{**fact, **more} for fact in given["facts"]])
        if what == "commit":
            keep = lambda fact: {**fact, **({"rests_on": [f"{d['key']}@{d['version']}" for d in fact["rests_on"]]} if "rests_on" in fact else {})}
            saw = {e["key"]: e["version"] for e in given["expected"]}
            return batch([{"key": w["key"], "set": keep(w["fact"]), **({"saw": saw[w["key"]]} if saw[w["key"]] else {}), **({"by": given["by"]} if "by" in given else {})} for w in given["writes"]])
        return {"get": lambda: self.run("get", given["key"]), "history": lambda: self.run("history", given["key"]), "find": lambda: self.run("find", *given["words"]),
                "inbox": lambda: self.run("inbox"), "outbox": lambda: self.run("outbox"), "claim": lambda: self.run("claim", *([given["task"]] if "task" in given else [])),
                "assign": lambda: self.run("assign", "-", *(claim(given["from"]) if "from" in given else ()), sent=json.dumps(given["tasks"])),
                "approve": lambda: self.run("set", given["key"], "--saw", str(given["version"]), "--status", "supported"),
                "drop": lambda: self.run("give-up", "mine now", *claim(given["held"])), "renew": lambda: self.run("renew", *claim(given["held"])),
                "answer": lambda: self.run("answer", given["task"], given["note"], "--saw", str(given["version"])),
                "key": lambda: self.run("server", "key", "add", "--workspace", "red", "--name", given["name"], "--role", given["role"])}[what]()


CLIENTS = {"stand-in": Client, "real": RealClient}


class Real(Standin):
    """`factkeep server run` on a folder of its own. A minute of a claim is a real minute."""

    name = "real"
    sys_status = "supported"

    def task_more(self, at):
        return {"asked": 0, "asked_at": at}

    def __init__(self, folder, port, fault="", minute=60.0):
        self.program = os.environ.get("FACTKEEP_BIN") or sys.exit("Name the program to test in FACTKEEP_BIN")
        if fault or minute != 60:
            raise SystemExit("faults and short minutes are only for the stand-in")
        super().__init__(folder, port)
        self.folder = self.folder / "data"
        self.spaces, self.ids = set(), {}
        self.command("init", str(self.folder))

    def command(self, *given):
        done = subprocess.run([self.program, "server", *given], capture_output=True, text=True)
        if done.returncode:
            raise SystemExit(f"factkeep server {given[0]}: {done.stderr}")
        return done.stdout

    def start(self):
        self.process = subprocess.Popen([self.program, "server", "run", str(self.folder), "--listen", f"127.0.0.1:{self.port}"],
                                        stdout=subprocess.DEVNULL, stderr=(self.folder.parent / "server.log").open("ab"))
        end = time.monotonic() + 60
        while time.monotonic() < end:
            try:
                socket.create_connection(("127.0.0.1", self.port), 1).close()
                return self
            except OSError:
                if self.process.poll() is not None:
                    raise SystemExit("the server stopped by itself: " + (self.folder.parent / "server.log").read_text()[-500:])
                time.sleep(0.02)
        raise SystemExit("the server did not start in 60 seconds")

    def key(self, workspace, name, role, ends=None):
        if workspace not in self.spaces:
            self.command("workspace", "add", workspace, "--dir", str(self.folder))
            self.spaces.add(workspace)
        said = self.command("key", "add", "--workspace", workspace, "--name", name, "--role", role, "--dir", str(self.folder), *(["--days", "1"] if ends else []))
        key = next(line.strip() for line in said.splitlines() if re.fullmatch(r"\S{40,}", line.strip()))
        self.ids[key] = hashlib.sha256(key.encode()).hexdigest()[:8]
        if ends:  # a key lasts at least a day, so its end is moved in the store of keys
            db = sqlite3.connect(self.folder / "keys.db")
            changed = db.execute("UPDATE keys SET ends_at = ? WHERE id = ?", (round(ends * 1000), self.ids[key])).rowcount
            db.commit(), db.close()
            assert changed == 1, "the key was not found in keys.db"
        return key

    def take_back(self, key):
        self.command("key", "end", self.ids[key], "--dir", str(self.folder))
        time.sleep(2.5)  # "it stops within two seconds"

    def accept(self, client, key, version):
        """At 944b200 the server has no way to approve, and only a decision counts. So it is written into the store while the server is stopped.
        Not a precedent: no approval meets a claim at the same moment this way. Use the server's own way once it has one."""
        got = client.approve(key, version)
        if got.ok and key.startswith("agents/"):
            self.kill()
            db, at = sqlite3.connect(self.store("team"), isolation_level=None), f"sys/reviews/{key}/decision"
            commit, last = db.execute("SELECT max(id), max(recorded_at) FROM commits").fetchone()
            before = db.execute("SELECT coalesce(max(version), 0) FROM versions WHERE key = ?", (at,)).fetchone()[0]
            now = db.execute("SELECT max(version) FROM versions WHERE key = ?", (key,)).fetchone()[0]
            db.execute("BEGIN")
            db.execute("INSERT INTO commits VALUES (?,?,?)", (commit + 1, max(last, round(time.time() * 1000)), json.dumps({"person": "people/ana", "session": client.instance})))
            db.execute("INSERT INTO versions (key, version, commit_id, fact) VALUES (?,?,?,?)", (at, before + 1, commit + 1, json.dumps(decision(key, now))))
            db.execute("COMMIT")
            db.close()
            self.start()
        return got

    def waiting(self, client):
        got = client.team("board", {"stage": "waiting", "limit": 200})
        return [(line["key"], line["version"]) for line in got.body["lines"]] if got.ok else []

    def store(self, workspace):
        return self.folder / "workspaces" / workspace / "facts.db"

    def file(self, workspace, sha):
        return self.folder / "workspaces" / workspace / "files" / sha[:2] / sha

    def files(self, workspace):
        return self.folder / "workspaces" / workspace / "files"

    def ways(self, client, key):
        origin = f"http://127.0.0.1:{self.port}"
        cookie = self.sign_in(client, key)
        homes = self.folder.parent / "homes"
        homes.mkdir(exist_ok=True)
        cli = lambda **more: Cli(self.program, self.port, key, tempfile.mkdtemp(dir=homes), **more)
        return {"HTTP": RealHttp(client), "MCP": RealMcp(client), "command line": cli(), "command line as a person": cli(FACTKEEP_PERSON="people/ana"), **({"web app": RealHttp(client, cookie, origin)} if cookie else {})}

    def detours(self, task):
        find, body = "/v1/store/changed", {"after": 0, "limit": 1000}
        return [("a header", "POST", find, body, {"X-Factkeep-Workspace": "red", "X-Workspace": "red", "X-Factkeep-Name": "people/ana"}), ("the query", "POST", find + "?workspace=red", body, {}), ("the path", "POST", "/red" + find, body, {}),
                ("the path of a workspace", "POST", "/v1/workspaces/red/store/changed", body, {}), ("a path that climbs", "GET", "/v1/files/../../red/facts.db", None, {}), ("a path that climbs in code", "GET", "/v1/files/..%2F..%2Fred%2Ffacts.db", None, {}),
                ("the host", "POST", find, body, {"Host": "red.localhost"}), ("the body", "POST", find, {**body, "workspace": "red"}, {}), ("a claim", "POST", "/v1/team/claim", {"task": task, "workspace": "red"}, {}),
                ("a list of all tasks", "POST", "/v1/team/board", {}, {}), ("the news", "POST", "/v1/team/changed", {"since": 0}, {}), ("a task", "POST", "/v1/team/task", {"task": task}, {}), ("a scan", "POST", "/v1/store/scan", {"page": {"limit": 1000}}, {}),
                ("a late commit", "POST", "/v1/store/get", {"keys": ["price"], "at": {"commit": 8}}, {})]

    def plain_reads(self, sha, key):
        get = {"keys": ["price"]}
        return [("GET", "/v1/me", None), ("POST", "/v1/store/get", get), ("GET", f"/v1/files/{sha}", None), ("GET", f"/v1/me?key={key}", None), ("POST", "/v1/team/inbox", {})]

    def commits(self, task):
        fact = lambda status: {"value": 1, "kind": "asserted", "status": status}
        name = lambda: "raw-" + os.urandom(3).hex()
        one = lambda key, status="proposed", **more: {"writes": [{"key": key, "fact": fact(status)}], "expected": [{"key": key, "version": None}], **more}
        return [("an accepted fact", one(name(), "supported")), ("as a person", one(name(), by={"person": "people/ana"})), ("a task", one("sys/tasks/raw")), ("a lock", one("sys/locks/raw")), ("a review", one("sys/reviews/raw")),
                *((f"the approval of {key}", {"writes": [{"key": f"sys/reviews/{key}/decision", "fact": decision(key, 1, "people/red-approve")}], "expected": [{"key": f"sys/reviews/{key}/decision", "version": None}]}) for key in ("draft", "agents/counter")),
                ("over a task", {"writes": [{"key": task, "fact": fact("proposed")}], "expected": [{"key": task, "version": 1}]})]

    def strange_pages(self, client, key):
        cookie = self.sign_in(client, key)
        if not cookie:
            return []
        return [(name, RealHttp(client, cookie, origin)) for name, origin in (("another origin", "http://evil.example"), ("another port", f"http://127.0.0.1:{self.port + 1}"), ("an origin that is hidden", "null"), ("no origin", None))]

    def sign_in(self, client, key):
        """The cookie that a browser gets for this key, or None."""
        line = http.client.HTTPConnection("127.0.0.1", self.port, timeout=30)
        line.request("POST", "/sign-in", f"key={key}", {"Content-Type": "application/x-www-form-urlencoded", "Origin": f"http://127.0.0.1:{self.port}"})
        got = line.getresponse()
        got.read()
        return (got.getheader("Set-Cookie") or "").split(";")[0] or None

    def for_agent(self, key, instance):
        return {"mcpServers": {"factkeep": {"type": "http", "url": f"http://127.0.0.1:{self.port}/mcp",
                                            "headers": {"Authorization": f"Bearer {key}", "X-Factkeep-Instance": instance}}}}, ({"FAKE_PORT": str(self.port), "FAKE_KEY": key, "FAKE_KIND": "real"} if os.environ.get("FAKE_AGENT") else {})


def server(kind, folder, port, **more):
    return {"stand-in": Standin, "real": Real}[kind](folder, port, **more)


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]
