"""A server of our own in a temporary folder, spoken to from outside, as people and agents do."""

import http.client
import json
import os
import shutil
import subprocess
import tempfile
import threading
from pathlib import Path


class Refused(Exception):
    def __init__(self, status, said):
        super().__init__(f"{status}: {str(said)[:300]}")
        self.status, self.said = status, said


class Server:
    def __init__(self, program, twist=None):
        """`twist(path, answer)` may change an answer before a check reads it. Only the self-test uses it."""
        self.program, self.twist, self.process = str(Path(program).resolve()), twist, None
        self.home = Path(tempfile.mkdtemp(prefix="enterprise-"))
        self.folder = self.home / "team"
        self.env = {name: value for name, value in os.environ.items() if not name.startswith("FACTKEEP_")}
        # Whoever runs this may be logged in somewhere, and nothing may be written there.
        self.env["XDG_CONFIG_HOME"] = str(self.home / "nobody")
        try:
            self.command("init", self.folder)
            for name in ("acme", "beta"):
                self.command("workspace", "add", name, "--dir", self.folder)
            self.ana = self.key("acme", "people/ana", "manage")
            self.agent = self.key("acme", "agents/scout", "work")
            self.start()
        except BaseException:
            self.close()
            raise

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close()

    def command(self, *args):
        done = subprocess.run([self.program, "server", *map(str, args)], capture_output=True, text=True, env=self.env, timeout=60)
        if done.returncode:
            raise RuntimeError(f"`server {args[0]}` failed: {done.stderr[-300:]}")
        return done.stdout

    def key(self, space, name, role):
        return self.named_key(space, name, role)["secret"]

    def named_key(self, space, name, role):
        return json.loads(self.command("key", "add", "--workspace", space, "--name", name, "--role", role, "--dir", self.folder, "--json"))

    def start(self, folder=None):
        self.process = subprocess.Popen([self.program, "server", "run", str(folder or self.folder), "--listen", "127.0.0.1:0"], stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True, env=self.env)
        first = self.process.stderr.readline()
        if "http://127.0.0.1:" not in first:
            raise RuntimeError(f"the server did not start: {first}")
        self.port = int(first.rsplit(":", 1)[1])
        # A full pipe would stop the server.
        threading.Thread(target=self.process.stderr.read, daemon=True).start()

    def stop(self):
        if self.process and self.process.poll() is None:
            self.process.terminate()
            try:
                self.process.wait(20)
            except subprocess.TimeoutExpired:
                self.process.kill()
                self.process.wait()

    def close(self):
        self.stop()
        shutil.rmtree(self.home, ignore_errors=True)

    def ask(self, key, method, path, body=None, head=None):
        line = http.client.HTTPConnection("127.0.0.1", self.port, timeout=60)
        try:
            line.request(method, path, None if body is None else json.dumps(body), {"Authorization": f"Bearer {key}", "Content-Type": "application/json", "X-Factkeep-Instance": "bench", **(head or {})})
            got = line.getresponse()
            data = got.read()
        finally:
            line.close()
        try:
            said = json.loads(data)
        except ValueError:
            said = data.decode(errors="replace")
        status = got.status
        if self.twist:
            status, said = self.twist(path, status, said)
        if status >= 300:
            raise Refused(status, said)
        return said

    def get(self, key, path):
        return self.ask(key, "GET", path)

    def post(self, key, path, body):
        return self.ask(key, "POST", path, body)

    def tool(self, key, name, /, **given):
        call = {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": given}}
        got = self.ask(key, "POST", "/mcp", call, {"Accept": "application/json, text/event-stream", "MCP-Protocol-Version": "2025-06-18"})
        result = got.get("result")
        if not result:
            raise Refused(400, got)
        said = json.loads(result["content"][0]["text"])
        if result.get("isError"):
            raise Refused(400, said)
        if self.twist:
            _, said = self.twist(f"tool:{name}", 200, said)
        return said

    def commit(self, key, writes):
        """`writes`: (key, value, version that was seen, more fields of the fact)."""
        self.post(key, "/v1/store/commit", {
            "writes": [{"key": at, "fact": {"value": value, "kind": "observed", "status": "proposed", **more}} for at, value, _, more in writes],
            "expected": [{"key": at, "version": saw} for at, _, saw, _ in writes],
        })

    def save(self, key, at, title, text, saw=None, **more):
        self.commit(key, [(at, page(title, text), saw, more)])

    def move(self, key, old, version, new, value):
        self.post(key, "/v1/store/commit", {
            "writes": [{"key": new, "from": old, "fact": {"value": value, "kind": "observed", "status": "proposed"}}],
            "expected": [{"key": old, "version": version}, {"key": new, "version": None}],
        })

    def decide(self, key, at, saw, act="approve", text=""):
        return self.post(key, "/v1/do/page.decide", {"key": at, "saw": saw, "act": act, "text": text})

    def history(self, key, at):
        return self.post(key, "/v1/store/history", {"keys": [at]})["histories"][0]


def page(title, text):
    return {"_artifact": {"title": title, "body": {"markdown": text}}}
