"""What the scripts of this folder share: a server of our own on 127.0.0.1, a program with a home of its own, and a list of findings."""

import hashlib
import json
import os
import shutil
import signal
import sqlite3
import subprocess
import sys
import tempfile
import time
from datetime import datetime, timedelta, timezone
from pathlib import Path

sys.dont_write_bytecode = True  # Such a file holds the path of this folder.
sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "enterprise"))

from server import Refused, Server, page  # noqa: E402, F401  the same server as the checks for companies

CROWD = int(os.environ.get("RETEST_CROWD") or 8)  # who write at the same moment. 1 for a trial on a busy computer
ROOM = 5  # GB. Below it everything stops.


def room():
    free = shutil.disk_usage("/").free / 1e9
    if free < ROOM:
        raise SystemExit(f"STOPPED: {free:.1f} GB free, and the limit is {ROOM}")


class Team(Server):
    """`Server` with what an attack needs beside it."""

    def kill(self):
        self.process.send_signal(signal.SIGKILL)
        self.process.wait()

    def start(self, folder=None):
        """On the same port as before, as after a crash."""
        room()
        port = getattr(self, "port", 0)
        self.process = subprocess.Popen([self.program, "server", "run", str(folder or self.folder), "--listen", f"127.0.0.1:{port}"], stdout=subprocess.DEVNULL, stderr=self.log(), env=self.env)
        end = time.monotonic() + 60
        while time.monotonic() < end:
            said = (self.home / "server.log").read_text(errors="replace")[self.read:]
            line = next((line for line in said.splitlines(True) if "http://127.0.0.1:" in line and line.endswith("\n")), None)
            if line:
                self.port = int(line.rsplit(":", 1)[1])
                return
            if self.process.poll() is not None:
                raise RuntimeError(f"the server did not start: {said[-400:]}")
            time.sleep(0.01)
        raise RuntimeError("the server did not start in 60 seconds")

    def log(self):
        file = (self.home / "server.log").open("ab")
        self.read = file.tell()
        return file

    def rows(self, space):
        """Everything that is stored in a space, read past the server."""
        db = sqlite3.connect(f"file:{self.folder}/workspaces/{space}/facts.db?mode=ro", uri=True, timeout=30)
        try:
            return db.execute("SELECT v.key, v.version, v.commit_id, c.author, v.fact FROM versions v JOIN commits c ON c.id = v.commit_id ORDER BY v.id").fetchall()
        finally:
            db.close()

    def state(self, space):
        """All that is stored about a space: its facts, and its keys, stars and rounds."""
        db = sqlite3.connect(f"file:{self.folder}/keys.db?mode=ro", uri=True, timeout=30)
        try:
            kept = []
            for (table,) in db.execute("SELECT name FROM sqlite_schema WHERE type = 'table' ORDER BY name").fetchall():
                if table != "heard":  # when somebody last asked for something
                    names = [row[1] for row in db.execute(f"PRAGMA table_info({table})")]
                    where = next(name for name in ("workspace", "address") if name in names)
                    kept.append((table, sorted(map(repr, db.execute(f"SELECT * FROM {table} WHERE {where} = ?", (space,)).fetchall()))))
        finally:
            db.close()
        db = sqlite3.connect(f"file:{self.folder}/workspaces/{space}/facts.db?mode=ro", uri=True, timeout=30)
        try:
            return self.rows(space), db.execute("SELECT * FROM moves ORDER BY id").fetchall(), kept
        finally:
            db.close()

    def keep(self):
        """Remembers all of the server as it is now."""
        self.stop()
        shutil.rmtree(self.home / "kept", ignore_errors=True)
        shutil.copytree(self.folder, self.home / "kept")
        self.start()

    def put_back(self):
        self.stop()
        shutil.rmtree(self.folder)
        shutil.copytree(self.home / "kept", self.folder)
        self.start()

    def record(self, who, key):
        return self.post(who, "/v1/store/get", {"keys": [key]})["records"][0]

    def write(self, who, key, value, saw="newest", **more):
        """Over the newest version, so that nothing is refused because it is old."""
        if saw == "newest":
            saw = (self.record(who, key) or {}).get("version")
        self.commit(who, [(key, value, saw, more)])

    def is_accepted(self, who, key):
        """Whether a mandate accepted the newest version."""
        ruling, now = self.record(who, f"sys/reviews/{key}/ruling"), self.record(who, key)
        return bool(ruling) and ruling["fact"]["value"]["_ruling"]["accepted"] is True and ruling["fact"]["rests_on"][0]["version"] == now["version"]

    def put(self, who, data):
        import http.client
        sha = hashlib.sha256(data).hexdigest()
        line = http.client.HTTPConnection("127.0.0.1", self.port, timeout=60)
        line.request("PUT", f"/v1/files/{sha}", data, {"Authorization": f"Bearer {who}", "Content-Type": "application/octet-stream"})
        got = line.getresponse()
        got.read(), line.close()
        if got.status >= 300:
            raise Refused(got.status, "a file")
        return sha

    def hand_in(self, who, key, percent=None, saw=None, **terms):
        """The next version of a mandate, as an agent hands it in."""
        until = (datetime.now(timezone.utc) + timedelta(days=30)).date()
        lines = [f'covers = {{ scope = "{terms.pop("scope", "shop/market")}", from = ["agents"] }}', f"until = {until}", "sample = 0", *(f"{name} = {json.dumps(value)}" for name, value in terms.items())]
        if percent:
            lines.append(f'\n[[check]]\nrule = "moves-at-most"\npercent = {percent}')
        files = {}
        for name, text in (("mandate.toml", "\n".join(lines) + "\n"), ("README.md", "Invented, for a test.\n")):
            files[name] = {"sha256": self.put(who, text.encode()), "size": len(text.encode())}
        self.commit(who, [(key, {"_artifact": {"title": "A mandate", "body": {"folder": files}}}, saw, {})])

    def cli(self, key, name="cli"):
        return Cli(self, key, self.home / "homes" / name)


class Cli:
    """The command line in a home of its own, so that no login of this computer is read or changed."""

    def __init__(self, server, key, home):
        self.program, self.home = server.program, Path(home)
        self.home.mkdir(parents=True, exist_ok=True)
        self.env = {"PATH": os.environ["PATH"], "HOME": str(home), "XDG_CONFIG_HOME": str(self.home / "config"), "FACTKEEP_STORE": f"http://127.0.0.1:{server.port}", "FACTKEEP_KEY": key}

    def run(self, *args, at=None, sent="", patience=120):
        return subprocess.run([self.program, *map(str, args)], cwd=at or self.home, env=self.env, input=sent, capture_output=True, text=True, timeout=patience)

    def begin(self, *args, at=None):
        return subprocess.Popen([self.program, *map(str, args)], cwd=at or self.home, env=self.env, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


class Findings:
    """`held` and `broke` count what was tried. A part that raises is a fault of its own and never a pass."""

    def __init__(self):
        self.held, self.broke, self.notes = 0, [], []

    def expect(self, true, what):
        if true:
            self.held += 1
        else:
            self.broke.append(what)
            print(f"  FAULT  {what}", flush=True)
        return true

    def note(self, what):
        self.notes.append(what)
        print(f"  note   {what}", flush=True)

    def part(self, name, work, *given):
        room()
        begun, held, broke = time.monotonic(), self.held, len(self.broke)
        print(f"\n{name}", flush=True)
        try:
            work(self, *given)
        except Exception as error:  # The others go on.
            self.broke.append(f"{name}: did not run to its end: {type(error).__name__}: {str(error)[:300]}")
            print(f"  NOT RUN TO THE END  {type(error).__name__}: {str(error)[:300]}", flush=True)
        print(f"  {self.held - held} held, {len(self.broke) - broke} did not, {time.monotonic() - begun:.0f} s", flush=True)

    def end(self):
        print(f"\n{self.held} held, {len(self.broke)} did not")
        for one in self.broke:
            print(f"  FAULT  {one}")
        return 1 if self.broke else 0


def refused(work, *statuses):
    """None if it was refused, else what it answered."""
    try:
        said = work()
    except Refused as no:
        return None if not statuses or no.status in statuses else f"refused with {no}"
    return f"allowed: {json.dumps(said)[:200]}"


def temporary(name):
    return Path(tempfile.mkdtemp(prefix=f"retest-{name}-")).resolve()
