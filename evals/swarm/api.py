"""The only file that knows how to reach the server: its routes, its keys, its files. The shapes are those of `crates/team`.

`Standin` starts the server in this folder. `Real` waits for the builders: until its routes are known it refuses to start.
"""

import hashlib
import http.client
import json
import os
import signal
import socket
import subprocess
import sys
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
        self.conflict, self.late = word == "conflict", word == "late"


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
        body = self.fetch(sha_of(found.body["fact"]["value"]))
        return (body.decode(), found.body["version"]) if body is not None else (None, None)

    def made(self, key, text, saw=None):
        """Sends the bytes and gives the entry for a push."""
        data = text.encode()
        sha = self.send(data)
        return {"key": key, "artifact": artifact(key, sha, len(data)), **({"saw": saw} if saw else {})}


def artifact(key, sha, size):
    return {"kind": "document", "title": key, "files": [{"path": "main.md", "sha256": sha, "bytes": size}]}


def sha_of(value):
    return value["_artifact"]["files"][0]["sha256"]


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

    def for_agent(self, key, instance):
        """What a session gets to reach the server: MCP settings and variables. The stand-in has no tools for a model, only for the fake agent."""
        return None, {"FAKE_PORT": str(self.port), "FAKE_KEY": key, "FAKE_INSTANCE": instance}

    def store(self, workspace):
        return self.folder / workspace / "facts.db"

    def file(self, workspace, sha):
        return self.folder / workspace / "files" / sha


def server(kind, folder, port, **more):
    if kind == "stand-in":
        return Standin(folder, port, **more)
    raise SystemExit("The real server is not known here yet. Its routes, how it makes keys and where it keeps files go into api.py")


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]
