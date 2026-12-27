"""The only file of the speed command that knows the addresses of the server and how it is started. If a step changes them, change this file and nothing else."""

import http.client
import json
import os
import random
import re
import shutil
import socket
import subprocess
import tempfile
import time
from pathlib import Path
from urllib.parse import urljoin

KEYS = 20  # people with a key
PLACE = "varieties"
TABLE = ("POST", "/api/collection", {"in": PLACE})
NEWS = "/v1/team/changed"
WORDS = [f"word{i}" for i in range(3000)]
now = time.monotonic  # one clock for all processes of a computer


def search(*words): return "GET", "/api/pages/find?words=" + "+".join(words)
def opened(i): return "GET", f"/api/page?key={key(i)}"
def key(i): return f"{PLACE}/p{i:06}"
def saved(pages): return "POST", "/v1/team/push", {"artifacts": pages}
def news(since, wait): return {"since": since, "limit": 200, "wait": wait}


def page(i, saw=None):
    """An invented page of 300 words. The same number and version always give the same words."""
    rnd = random.Random(f"{i} {saw}")
    front = f'---\nkind: {rnd.choice(["tomato", "bean", "carrot"])}\nstatus: {rnd.choice(["for sale", "trial"])}\nstock_g: {rnd.randrange(2000)}\nsupplier: "[[s{i % 50}]]"\n---\n\n'
    return {"key": key(i), "saw": saw, "artifact": {"_artifact": {"title": f"Page {i}", "body": {"markdown": front + " ".join(rnd.choices(WORDS, k=300)) + f" version {saw or 0}"}}}}


class Server:
    """A server of our own in a temporary folder, on a free port. `close` stops it and removes the folder."""

    def __init__(self, program):
        self.program, self.home, self.process = str(Path(program).resolve()), Path(tempfile.mkdtemp(prefix="speed-")), None
        self.folder, self.errors = str(self.home / "server"), self.home / "errors"
        try:
            self.command("init", self.folder)
            self.command("workspace", "add", "acme", "--dir", self.folder)
            self.keys = [self.new_key(f"people/p{i}", "manage" if i == 0 else "work") for i in range(KEYS)]
            self.start()
        except BaseException:
            self.close()
            raise

    def command(self, *args):
        done = subprocess.run([self.program, "server", *args], capture_output=True, text=True)
        if done.returncode:
            raise SystemExit(f"`server {args[0]}` failed: {done.stderr[-300:]}")
        return done.stdout

    def new_key(self, name, role):
        said = self.command("key", "add", "--workspace", "acme", "--name", name, "--role", role, "--dir", self.folder)
        return next(word for word in said.replace("`", " ").split() if word.startswith("fk_"))

    def start(self):
        """Gives the milliseconds until the first answer."""
        with socket.socket() as free:
            free.bind(("127.0.0.1", 0))
            self.port = free.getsockname()[1]
        begun = now()
        with self.errors.open("a") as errors:
            self.process = subprocess.Popen([self.program, "server", "run", self.folder, "--listen", f"127.0.0.1:{self.port}"], stdout=subprocess.DEVNULL, stderr=errors)
        while True:
            try:
                self.ask("GET", "/v1/me")
                return (now() - begun) * 1000
            except OSError:
                if self.process.poll() is not None or now() - begun > 60:
                    raise SystemExit(f"the server did not start: {self.errors.read_text()[-300:]}") from None
                time.sleep(0.005)

    def stop(self):
        if self.process and self.process.poll() is None:
            self.process.terminate()
            self.process.wait()

    def close(self):
        self.stop()
        shutil.rmtree(self.home, ignore_errors=True)

    def ask(self, method, path, body=None):
        """Gives the answer and its milliseconds."""
        line = http.client.HTTPConnection("127.0.0.1", self.port, timeout=300)
        begun = now()
        line.request(method, path, json.dumps(body) if body is not None else None, {"Authorization": f"Bearer {self.keys[0]}", "Content-Type": "application/json", "X-Factkeep-Instance": "speed"})
        got = line.getresponse()
        data = got.read()
        took = (now() - begun) * 1000
        line.close()
        if got.status != 200:
            raise SystemExit(f"{method} {path.split('?')[0]} gave {got.status}: {data[:200]}")
        return data, took

    def newest(self):
        """The place in the list of changes at which nothing newer is there."""
        at = 0
        while True:
            got = json.loads(self.ask("POST", NEWS, news(at, 0))[0])
            if got["upto"] == at:
                return at
            at = got["upto"]

    def sign_in(self):
        """The cookie of a person who signs in with a browser."""
        got, _ = self.fetch("POST", "/sign-in", f"key={self.keys[0]}", {"Content-Type": "application/x-www-form-urlencoded", "Origin": f"http://127.0.0.1:{self.port}"})
        return {"Cookie": (got.headers.get("Set-Cookie") or "").split(";")[0], "Accept": "text/html"}

    def fetch(self, method, path, body=None, head=None):
        line = http.client.HTTPConnection("127.0.0.1", self.port, timeout=30)
        line.request(method, path, body, head or {})
        got = line.getresponse()
        data = got.read()
        line.close()
        return got, data

    def app(self, cookie):
        """Loads the first page and every script and style that it needs, one after the other. Gives milliseconds, files and bytes. No browser draws anything."""
        begun, todo, seen, size = now(), ["/today"], set(), 0
        while todo:
            path = todo.pop()
            if path in seen:
                continue
            seen.add(path)
            got, data = self.fetch("GET", path, head=cookie)
            if got.status != 200:
                raise SystemExit(f"GET {path} gave {got.status}")
            size += len(data)
            kind, text = got.headers.get("Content-Type", ""), data.decode(errors="replace")
            named = re.findall(r'(?:src|href)="(/[^"#]+\.(?:js|mjs|css)[^"]*)"', text) if "html" in kind else re.findall(r'(?:from|import)\s*"([./][^"]+\.m?js)"', text) if "javascript" in kind else []
            todo += [urljoin(path, name) for name in named]
        return (now() - begun) * 1000, len(seen), size

    def memory(self):
        """MB in use now."""
        return int(self.status("rss")) // 1024

    def processor(self):
        """Milliseconds of the processor that the server has used."""
        parts = self.status("time").replace("-", ":").split(":")
        return 1000 * sum(float(x) * 60**i for i, x in enumerate(reversed(parts)))

    def status(self, what):
        return subprocess.run(["ps", "-o", f"{what}=", "-p", str(self.process.pid)], capture_output=True, text=True).stdout.strip()
