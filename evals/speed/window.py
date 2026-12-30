#!/usr/bin/env python3
"""What a person waits for in a window: Safari's engine, Chrome, and the packed app. macOS only, no packages, invented data.

  window.py --bin PROGRAM --webkit TOOL          both engines in turns, the server near and 100 ms away: about a minute
  window.py --bin PROGRAM --app "PATH/X.app"     the packed app against the limits of open-in-a-window: about a minute
  window.py --bin PROGRAM --app ... --soak 120   opens pages for two hours and watches the memory each minute

TOOL is `swiftc -O evals/webkit/webkit.swift -o TOOL`. The app must be packed with `--trial`. Run it on a quiet computer.
"""

import argparse
import base64
import http.client
import json
import os
import random
import re
import shutil
import socket
import statistics
import struct
import subprocess
import tempfile
import threading
import time
from collections import deque
from pathlib import Path

import routes

CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
AWAY = 100  # ms there and back
PAGES = 5000
LIMITS = {"start": 1000, "open": 100, "again": 32, "long": 150, "letter": 16, "memory": 400}
SAYS = {"start": "start to a usable list, ms", "open": "open a page first, ms", "again": "open it again, ms", "table": "the table, ms", "long": "1,000 paragraphs, ms", "letter": "one letter there, ms", "memory": "memory after a rest, MB"}

# Every wait has a limit, also when nothing is drawn: a window that nobody sees gets no frames.
HELP = """
const nap = ms => new Promise(r => setTimeout(r, ms)), frame = () => Promise.race([new Promise(r => requestAnimationFrame(r)), nap(50)]);
const until = async f => { const end = performance.now() + 6000; while (!f()) { if (performance.now() > end) throw new Error('late: ' + f); await frame(); } await frame(); };
const link = n => [...document.querySelectorAll('a[href]')].find(x => x.innerText.trim() === n), body = () => (document.querySelector('main') ?? document.body).innerText;
const go = async (n, least) => { const was = body(), b = performance.now(); link(n).click(); await until(() => document.title.startsWith(n + ' ') && body().length > least && body() !== was); return performance.now() - b; };
"""
WORK = HELP + """
await until(() => link('Page 1')); const start = performance.timeOrigin + performance.now(); await nap(400);
const open = [], again = []; for (const l of [open, again]) for (const i of [1, 2, 3, 4, 5, 6, 7]) { l.push(await go('Page ' + i, 1000)); await nap(50); }
const long = await go('Page 0', 50000); await nap(600);
const p = [...document.querySelectorAll('main p')].find(x => x.innerText.length > 100); p.scrollIntoView({block: 'center'}); p.click(); await nap(250);
const e = document.querySelector('main [contenteditable="true"]'), q = [...e.querySelectorAll('p')].find(x => x.innerText.length > 100); e.focus(); getSelection().collapse(q.firstChild, 3); await nap(150);
const letters = []; for (let i = 0; i < 30; i++) { const b = performance.now(); document.execCommand('insertText', false, 'x'); await nap(0); letters.push(performance.now() - b); await nap(15); }
if (!q.innerText.includes('xxxxx')) throw new Error('nothing was written');
const b = performance.now(); link('Varieties').click(); await until(() => document.title.startsWith('Varieties') && document.querySelectorAll('main a[href*="/varieties/p"]').length > 20); const table = performance.now() - b;
return JSON.stringify({start, open, again, long, letters, table});
"""
REST = WORK.replace("return JSON", "await nap(13000); return JSON")
# Two pages a second. Without a rest, Safari's engine refuses the changes of the history, and the page goes blank.
SOAK = HELP + "await until(() => link('Page 1')); const end = performance.now() + MS; let n = 0, slow = 0; while (performance.now() < end) { for (const i of [1, 2, 3, 4, 5, 6, 7, 0]) { slow = Math.max(slow, await go('Page ' + i, 1000)); n++; await nap(500); } } return JSON.stringify({n, slow});"


def middle(values): return statistics.median(values)
def small(got): return {"open": middle(got["open"]), "again": middle(got["again"]), "table": got["table"], "long": got["long"], "letter": middle(got["letters"])}
def pids(pattern): return set(subprocess.run(["pgrep", "-f", pattern], capture_output=True, text=True).stdout.split())


def memory(ids):
    """MB of these programs together, as the Activity Monitor counts it."""
    total = 0.0
    for one in ids:
        said = subprocess.run(["footprint", one], capture_output=True, text=True).stdout
        found = re.search(r"Footprint:\s*([\d.]+)\s*(KB|MB|GB)", said)
        if not found:
            raise SystemExit(f"no footprint of {one}")
        total += float(found[1]) * {"KB": 1 / 1024, "MB": 1, "GB": 1024}[found[2]]
    return total


def fill(server):
    words = random.Random(1)
    long = routes.page(0)
    long["artifact"]["_artifact"]["body"]["markdown"] = "\n\n".join(" ".join(words.choices(routes.WORDS, k=40)) for _ in range(1000))
    for at in range(0, PAGES, 250):
        server.ask(*routes.saved([long if i == 0 else routes.page(i) for i in range(at, at + 250)]))


class Begun(routes.Server):
    """A server whose first space a person made in a browser. Only for that person does the app sign its window in."""

    def __init__(self, program):
        self.program, self.home = str(Path(program).resolve()), Path(tempfile.mkdtemp(prefix="speed-"))
        self.folder, self.errors = str(self.home / "server"), self.home / "errors"
        with self.errors.open("w") as errors:
            self.process = subprocess.Popen([self.program, "server", "new", self.folder, "--listen", "127.0.0.1:0"], stdout=subprocess.DEVNULL, stderr=errors)
        try:
            end, link = time.time() + 20, None
            while not link:
                if time.time() > end:
                    raise SystemExit(f"the server gave no link: {self.errors.read_text()[-300:]}")
                time.sleep(0.02)
                link = re.search(r"http://127\.0\.0\.1:(\d+)/begin#(\w+)\s", self.errors.read_text())
            self.port = int(link[1])
            got, page = self.fetch("POST", "/begin", f"code={link[2]}&name=Ana&space=Speed", {"Content-Type": "application/x-www-form-urlencoded", "Origin": f"http://127.0.0.1:{self.port}"})
            key = re.search(rb"fk_\w+", page)
            if got.status != 200 or not key:
                raise SystemExit(f"no space was made: {got.status}")
            self.keys = [key[0].decode()]
        except BaseException:
            self.close()
            raise


def far(port):
    """A door to the server at which every byte comes later, half of `AWAY` each way."""
    door = socket.create_server(("127.0.0.1", 0), backlog=64)

    def pipe(a, b):
        line, more = deque(), threading.Semaphore(0)

        def out():
            while True:
                more.acquire()
                at, data = line.popleft()
                time.sleep(max(0, at - time.monotonic()))
                try:
                    if not data:
                        return b.shutdown(socket.SHUT_WR)
                    b.sendall(data)
                except OSError:
                    return
        threading.Thread(target=out, daemon=True).start()
        data = b"-"
        while data:
            try:
                data = a.recv(1 << 16)
            except OSError:
                data = b""
            line.append((time.monotonic() + AWAY / 2000, data))
            more.release()

    def take():
        while True:
            one, _ = door.accept()
            other = socket.create_connection(("127.0.0.1", port))
            for a, b in ((one, other), (other, one)):
                a.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
                threading.Thread(target=pipe, args=(a, b), daemon=True).start()
    threading.Thread(target=take, daemon=True).start()
    return door.getsockname()[1]


class Tab:
    """The first page of an engine that speaks Chrome's protocol for tests."""

    def __init__(self, program):
        self.home, self.asked, self.begun = tempfile.mkdtemp(prefix="window-"), 0, time.time()
        self.process = subprocess.Popen([program, f"--user-data-dir={self.home}", "--headless=new", "--remote-debugging-port=0", "--no-first-run", "--disable-background-networking", "--disable-component-update", "--disable-extensions", "--disable-sync", "--use-mock-keychain", "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1", "--window-size=1200,900", "about:blank"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        port, end = Path(self.home, "DevToolsActivePort"), time.time() + 15
        while not (port.exists() and "\n" in port.read_text()):
            if time.time() > end:
                self.close()
                raise SystemExit(f"{program} opened no page")
            time.sleep(0.005)
        number = int(port.read_text().split()[0])
        # Chrome keeps this line open whatever it is asked, so `http.client` reads as much as was announced.
        line = http.client.HTTPConnection("127.0.0.1", number, timeout=10)
        line.request("GET", "/json/list")
        got = line.getresponse().read()
        line.close()
        page = next(one for one in json.loads(got) if one["type"] == "page")
        self.line = socket.create_connection(("127.0.0.1", number), timeout=40)
        self.line.sendall(f"GET /{page['webSocketDebuggerUrl'].split('/', 3)[3]} HTTP/1.1\r\nHost: 127.0.0.1:{number}\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: {base64.b64encode(bytes(16)).decode()}\r\n\r\n".encode())
        self.stream = self.line.makefile("rb")
        while self.stream.readline() != b"\r\n":
            pass

    def call(self, method, **given):
        self.asked += 1
        body = json.dumps({"id": self.asked, "method": method, "params": given}).encode()
        size = bytes([0x80 | len(body)]) if len(body) < 126 else b"\xfe" + struct.pack(">H", len(body))
        self.line.sendall(b"\x81" + size + bytes(4) + body)
        while True:
            _, size = self.stream.read(2)
            size = struct.unpack(">H", self.stream.read(2))[0] if size == 126 else struct.unpack(">Q", self.stream.read(8))[0] if size == 127 else size
            said = json.loads(self.stream.read(size))
            if said.get("id") == self.asked:
                if "error" in said or "exceptionDetails" in said["result"]:
                    raise SystemExit(f"{method}: {json.dumps(said)[:400]}")
                return said["result"]

    def work(self, port, cookie):
        name, value = cookie.split("=", 1)
        self.call("Page.enable")
        self.call("Emulation.setFocusEmulationEnabled", enabled=True)
        self.call("Network.setCookie", name=name, value=value, url=f"http://127.0.0.1:{port}/")
        self.call("Page.navigate", url=f"http://127.0.0.1:{port}/today")
        got = json.loads(self.call("Runtime.evaluate", expression=f"(async () => {{{WORK}}})()", awaitPromise=True, returnByValue=True)["result"]["value"])
        return {"start": got["start"] - self.begun * 1000, **small(got)}

    def close(self):
        self.process.terminate()
        self.process.wait()
        time.sleep(0.2)
        shutil.rmtree(self.home, ignore_errors=True)


def engines(program, tool, rounds):
    server = routes.Server(program)
    try:
        fill(server)
        cookie = server.sign_in()["Cookie"]
        for where, port, times in (("near", server.port, rounds), (f"{AWAY} ms away", far(server.port), 2)):
            all_ = {"Safari's engine": [], "Chrome": []}
            for i in range(times):
                for name, one in list(zip(all_, (tool, CHROME)))[:: 1 if i % 2 else -1]:
                    tab = Tab(one)
                    try:
                        all_[name].append(tab.work(port, cookie))
                    finally:
                        tab.close()
            print(f"\nServer {where}, {times} rounds: the middle, and from the lowest to the highest")
            for key in list(all_["Chrome"][0]):
                print(f"  {SAYS[key]:28}" + "".join(f"  {name}: {shown([one[key] for one in got]):22}" for name, got in all_.items()))
    finally:
        server.close()


def shown(values): return f"{middle(values):.0f} ({min(values):.0f} to {max(values):.0f})"


def packed(program, app, rounds, soak):
    """The app has the server inside. Its folder is made and filled before, in the way of the app."""
    home = Path(tempfile.mkdtemp(prefix="window-app-"))
    main = f"{app}/Contents/MacOS/factkeep-desktop"
    try:
        server = Begun(program)
        try:
            fill(server)
            server.stop()
            (home / "data").mkdir()
            shutil.copytree(server.folder, home / "data/server")
        finally:
            server.close()

        def run(script, meanwhile=None):
            (home / "script").write_text(script)
            before, begun = pids("com.apple.WebKit"), time.time()
            process = subprocess.Popen([main], env={**os.environ, "FACTKEEP_DESKTOP_DATA": str(home / "data"), "FACTKEEP_TRIAL_SCRIPT": str(home / "script"), "FACTKEEP_TRIAL_TOLD": str(home / "told")}, stdout=subprocess.DEVNULL)
            said = meanwhile(lambda: memory({str(process.pid), *pids(f"{app}/Contents/MacOS/factkeep server"), *(pids("com.apple.WebKit") - before)}), process) if meanwhile else None
            try:
                process.wait(90)
            except subprocess.TimeoutExpired:
                process.kill()
                raise SystemExit("the app did not end") from None
            told = (home / "told").read_text()
            if not told.startswith("{"):
                raise SystemExit(told)
            return json.loads(told), begun, said

        if soak:
            def watch(look, process):
                time.sleep(4)
                said, end = [], time.time() + soak * 60 - 6
                while time.time() < end:
                    said.append(round(look()))
                    time.sleep(min(60, soak * 10))
                return said
            got, _, seen = run(SOAK.replace("MS", str(int(soak * 60_000))), watch)
            return print(f"{got['n']} pages in {soak} minutes, the slowest {got['slow']:.0f} ms. Memory on the way, MB: {seen}")
        runs = []
        for _ in range(rounds):
            got, begun, _ = run(WORK)
            runs.append({"start": got["start"] - begun * 1000, **small(got)})

        def rest(look, process):
            time.sleep(15)
            return look()
        found = {key: [one[key] for one in runs] for key in runs[0]} | {"memory": [run(REST, rest)[2]]}
        print(f"The packed app, {rounds} rounds, memory once: the middle, and from the lowest to the highest")
        missed = 0
        for key, values in found.items():
            limit = LIMITS.get(key)
            bad = limit is not None and middle(values) > limit
            missed += bad
            print(f"  {SAYS[key]:28} {shown(values):22} {'no limit' if limit is None else f'limit {limit}'}{'  MISSED' if bad else ''}")
        raise SystemExit(1 if missed else 0)
    finally:
        shutil.rmtree(home, ignore_errors=True)


if __name__ == "__main__":
    ask = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument("--bin", required=True)
    ask.add_argument("--webkit")
    ask.add_argument("--app")
    ask.add_argument("--rounds", type=int, default=5)
    ask.add_argument("--soak", type=float, default=0)
    given = ask.parse_args()
    if bool(given.webkit) == bool(given.app):
        ask.error("say --webkit or --app")
    print("load", " ".join(f"{one:.1f}" for one in os.getloadavg()))
    packed(given.bin, given.app, given.rounds, given.soak) if given.app else engines(given.bin, given.webkit, given.rounds)
