#!/usr/bin/env python3
"""The size part of RULES.md: a store with 100,000 finished tasks, and 1,000 instances that wait. All times are measured from outside, over HTTP.

  bench.py                        one run against the real server
  bench.py --server stand-in --finished 5000 --waiting 100 --seconds 10
"""

import argparse
import asyncio
import json
import os
import platform
import shutil
import sqlite3
import subprocess
import sys
import tempfile
import time
from hashlib import sha256
from pathlib import Path

import api
import check
from swarm import new, person

WORKER, SINGLE = "agents/counter", "agents/writer"  # the crowd, and the one whose claims are timed: nobody else may take its tasks


def fill(server, count, agent):
    """Writes finished tasks straight into the file, in the form that the server itself writes: asked, claimed, done, with one output each."""
    db = sqlite3.connect(server.store("team"), isolation_level=None)
    commit, at = db.execute("SELECT max(id), max(recorded_at) FROM commits").fetchone()
    begun, author = at, json.dumps({"agent": WORKER, "session": "filler"})
    people = json.dumps({"person": "people/ana", "session": "ana-1"})
    fact = lambda value, rests=(), status=server.sys_status: json.dumps({"value": value, "kind": "asserted", "status": status, **({"rests_on": list(rests)} if rests else {})})
    source = {"key": "in/0", "version": db.execute("SELECT max(version) FROM versions WHERE key = 'in/0'").fetchone()[0]}
    source_text = "input 0\n"
    add_commit, add = "INSERT INTO commits VALUES (?,?,?)", "INSERT INTO versions (key, version, commit_id, fact) VALUES (?,?,?,?)"
    db.execute("BEGIN")
    for i in range(count):
        key, title = f"sys/tasks/old-{i:06}", f"old-{i}"
        task = {"title": title, "goal": json.dumps({"do": "hash"}), "asked_by": "people/ana", "depth": 0, "after": [], "inputs": [source], "locks": [], "tries": 0, "state": "open", **server.task_more(api_time(begun))}
        text = check.result(title, [(source["key"], source["version"], source_text)]).encode()
        sha = sha256(text).hexdigest()
        place = server.file("team", sha)
        place.parent.mkdir(exist_ok=True)
        place.write_bytes(text)
        claimed = {**task, "tries": 1, "state": {"claimed": {"by": WORKER, "instance": "filler", "agent": {"key": WORKER, "version": agent}, "until": api_time(begun + 1_800_000)}}}
        done = {**task, "tries": 1, "state": "done", "outputs": [{"key": f"out/{title}", "version": 1}], "note": ""}
        for who, rows in ((people, [(key, 1, fact({"_task": task}))]), (author, [(key, 2, fact({"_task": claimed}))]),
                          (author, [(f"out/{title}", 1, fact({"_artifact": api.artifact(f"out/{title}", sha, len(text))}, [source], "proposed")), (key, 3, fact({"_task": done}))])):
            commit += 1
            db.execute(add_commit, (commit, begun, who))
            db.executemany(add, [(k, v, commit, f) for k, v, f in rows])
    db.execute("COMMIT")
    db.close()


def api_time(ms):
    from datetime import datetime, timezone
    return datetime.fromtimestamp(ms / 1000, timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z")


class Line:
    """One instance with a connection of its own."""

    def __init__(self, port, key, instance):
        self.port, self.key, self.instance, self.to = port, key, instance, None
        self.waited = self.turned_away = 0

    async def ask(self, method, path, body=None):
        if self.to is None or self.come.at_eof():
            for attempt in range(100):
                try:
                    self.come, self.to = await asyncio.open_connection("127.0.0.1", self.port)
                    break
                except OSError:  # the system's queue for new connections is short, 128 on macOS
                    self.turned_away += 1
                    await asyncio.sleep(0.05)
            else:
                raise SystemExit("no connection after 100 attempts")
        data = b"" if body is None else json.dumps(body).encode()
        begun = time.perf_counter()
        self.to.write(f"{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nAuthorization: Bearer {self.key}\r\nX-Factkeep-Instance: {self.instance}\r\nContent-Type: application/json\r\nContent-Length: {len(data)}\r\n\r\n".encode() + data)
        await self.to.drain()
        head = (await self.come.readuntil(b"\r\n\r\n")).decode().lower()
        size = int(head.split("content-length:")[1].split("\r\n")[0])
        text = await self.come.readexactly(size)
        status, ms = int(head.split()[1]), (time.perf_counter() - begun) * 1000
        if status in (429, 503):  # told to come back later
            self.waited += 1
            await asyncio.sleep(1)
            return await self.ask(method, path, body)
        return status, json.loads(text or b"{}") or {}, ms


def shown(name, times):
    times = sorted(times)
    at = lambda part: times[min(len(times) - 1, int(len(times) * part))]
    print(f"{name:<44}{len(times):>7}{at(0.5):>10.1f}{at(0.99):>10.1f}{times[-1]:>10.1f}")
    return at(0.99)


async def measure(ways, port, worker_key, single_key, boss, waiting, seconds, every):
    lines = [Line(port, worker_key, f"wait-{i}") for i in range(waiting)]
    arrived, waits, polls, pushes, wrong = {}, [], [], [], []
    stop = asyncio.Event()

    async def finish(line, got):
        status, body, ms = await line.ask("POST", ways.PUSH, {"held": got["held"], "done": True, "note": ""})
        pushes.append(ms)
        if status != 200:
            wrong.append(body)

    empty = 0

    async def wait(number, line):
        nonlocal empty
        await asyncio.sleep(every * number / len(lines))
        while not stop.is_set():
            if ways.INBOX:  # the server offers to wait for news
                status, body, _ = await line.ask("POST", ways.INBOX, {"wait": 50})
                if status != 200:
                    wrong.append(body)
                if stop.is_set() or not body.get("ready_total"):
                    continue
            status, body, ms = await line.ask("POST", ways.CLAIM, {"minutes": 1})
            polls.append(ms)
            if status != 200:
                wrong.append(body)
            elif "held" in body:
                if body["task"]["title"] in arrived:
                    waits.append((time.perf_counter() - arrived[body["task"]["title"]]) * 1000)
                await finish(line, body)
                continue
            empty += 1
            if not ways.INBOX:
                await asyncio.sleep(every)

    print(f"\n{'milliseconds':<44}{'count':>7}{'median':>10}{'99%':>10}{'longest':>10}")
    crowd = [asyncio.create_task(wait(i, line)) for i, line in enumerate(lines)]
    await asyncio.sleep(every)  # all are connected and wait
    asker = Line(port, boss, "ana-2")
    for i in range(seconds * 20):
        name = f"arrive-{i}"
        arrived[name] = time.perf_counter()
        status, body, _ = await asker.ask("POST", ways.ASSIGN, {"tasks": [new(name, {"do": "nothing"})]})
        if status != 200:
            wrong.append(body)
        await asyncio.sleep(0.05)
    # 200 claims one after another, while the others still wait
    one, claims, inboxes = Line(port, single_key, "single"), [], []
    for i in range(200):
        await asker.ask("POST", ways.ASSIGN, {"tasks": [new(f"mine-{i}", {"do": "nothing"}, SINGLE)]})
        status, body, ms = await one.ask("POST", ways.CLAIM, {"minutes": 1})
        claims.append(ms)
        if "held" in body:
            await finish(one, body)
        else:
            wrong.append(f"claim {i} got nothing")
        inboxes.append((await one.ask("POST", ways.INBOX, {}) if ways.INBOX else await one.ask("GET", "/v1/inbox"))[2])
    await asyncio.sleep(2 * every)
    stop.set()
    if ways.INBOX:  # one task for each, so that every wait ends
        for i in range(0, waiting, 200):
            await asker.ask("POST", ways.ASSIGN, {"tasks": [new(f"end-{i + j}", {"do": "nothing"}) for j in range(min(200, waiting - i))]})
    await asyncio.gather(*crowd)
    while "held" in (left := (await lines[0].ask("POST", ways.CLAIM, {"minutes": 1}))[1]):
        await finish(lines[0], left)
    slow = shown("claim, one after another, others waiting", claims)
    shown("inbox", inboxes), shown("push that ends a task", pushes), shown("claim by those who wait", polls)
    if waits:
        shown("from a task's arrival to its claim", waits)
    print(f"an instance that waits {'uses the wait of the server' if ways.INBOX else f'asks every {every:g} s'}. Told to come back later: {sum(x.waited for x in [*lines, one, asker])} times. Claims that got nothing: {empty}")
    # everyone at once
    for i in range(0, waiting, 200):
        await asker.ask("POST", ways.ASSIGN, {"tasks": [new(f"rush-{i + j}", {"do": "nothing"}) for j in range(min(200, waiting - i))]})
    got = await asyncio.gather(*(line.ask("POST", ways.CLAIM, {"minutes": 1}) for line in lines))
    shown("claim, all at once", [ms for _, _, ms in got])
    print(f"connections that the system refused at first: {sum(line.turned_away for line in lines)}")
    held = [body["held"]["task"] for _, body, _ in got if "held" in body]
    if len(held) != len(set(held)):
        wrong.append("two instances got the same task")
    await asyncio.gather(*(finish(line, body) for line, (_, body, _) in zip(lines, got) if "held" in body))
    return slow, wrong


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--server", default="real", choices=("real", "stand-in"))
    parser.add_argument("--finished", type=int, default=100_000)
    parser.add_argument("--waiting", type=int, default=1000)
    parser.add_argument("--seconds", type=int, default=60, help="how long tasks arrive, 20 a second")
    parser.add_argument("--every", type=float, default=5, help="seconds between two questions of an instance that waits")
    given = parser.parse_args()
    folder = Path(tempfile.mkdtemp(prefix="bench-"))
    server = api.server(given.server, folder, api.free_port())
    worker, single, boss = server.key("team", WORKER, "work"), server.key("team", SINGLE, "work"), server.key("team", "people/ana", "approve")
    print(f"{platform.platform()}, {os.cpu_count()} cores, load {os.getloadavg()[0]:.1f}, server: {server.name} {Path(os.environ.get('FACTKEEP_BIN', '')).name if server.name == 'real' else ''}")
    try:
        server.start()
        ana = server.client(boss, "ana-1")
        person(server, ana, WORKER, "version one\n"), person(server, ana, SINGLE, "version one\n"), person(server, ana, "in/0", "input 0\n")
        agent = ana.get(WORKER).body["version"]
        server.kill()
        begun = time.monotonic()
        fill(server, given.finished, agent)
        print(f"{given.finished} finished tasks written in {time.monotonic() - begun:.0f} s, store {server.store('team').stat().st_size / 1e6:.0f} MB")
        begun = time.monotonic()
        server.start()
        ana.line = None
        ana.inbox()
        print(f"first answer after a start: {time.monotonic() - begun:.1f} s")
        # and some through the server itself, so that the checker can compare
        hand = server.client(worker, "hand")
        through = min(1000, given.finished)
        for i in range(0, through, 200):
            made = ana.assign([new(f"through-{j}", for_=WORKER, inputs=[{"key": "in/0"}]) for j in range(i, min(i + 200, through))])
            for _ in made.body["tasks"]:
                got = hand.claim(minutes=30).body
                name = got["task"]["title"]
                text = check.result(name, [(x["key"], x["version"], "input 0\n") for x in got["task"].get("inputs", [])])
                if not hand.push(held=got["held"], done=True, note="", artifacts=[hand.made(f"out/{name}", text)]).ok:
                    sys.exit("a plain push was refused")
        slow, wrong = asyncio.run(measure(api.CLIENTS[server.name], server.port, worker, single, boss, given.waiting, given.seconds, given.every))
        memory = subprocess.run(["ps", "-o", "rss=", "-p", str(server.process.pid)], capture_output=True, text=True).stdout.strip()
        print(f"\nmemory of the server {int(memory) / 1024:.0f} MB, store {server.store('team').stat().st_size / 1e6:.0f} MB")
        server.kill()
        found = check.Check(server.store("team"), server.files("team")).run()
        for rule, text in found[:10]:
            print(f"FAIL  rule {rule}: {text}")
        for text in wrong[:10]:
            print(f"FAIL  {text}")
        holds = slow < 100 and not found and not wrong
        print(f"load at the end {os.getloadavg()[0]:.1f}")
        print(f"\nslowest hundredth of a claim: {slow:.1f} ms, goal under 100. {len(found)} findings, {len(wrong)} wrong answers. {'It holds' if holds else 'It does NOT hold'}")
        return 0 if holds else 1
    finally:
        if server.process and server.process.poll() is None:
            server.kill()
        shutil.rmtree(folder, ignore_errors=True)


if __name__ == "__main__":
    sys.exit(main())
