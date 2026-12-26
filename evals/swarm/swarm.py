#!/usr/bin/env python3
"""Part 1 of RULES.md: many client processes against one server, with kills, restarts, late instances and conflicts. No model.

  swarm.py --seed 1                      one run at full size
  swarm.py --seed 1 --tasks 200          smaller, in proportion
"""

import argparse
import json
import os
import random
import shutil
import signal
import sqlite3
import subprocess
import sys
import tempfile
import threading
import time
from collections import Counter
from pathlib import Path

import api
import check

HERE = Path(__file__).resolve().parent
AGENTS = ("agents/counter", "agents/writer")


# ---------- the client: one process, many instances one after another


class Worker:
    def __init__(self, spec):
        self.spec, self.rng = spec, random.Random(spec["seed"])
        self.journal = os.open(spec["journal"], os.O_WRONLY | os.O_CREAT | os.O_APPEND)
        self.minute, self.number, self.stop = spec["minute"], 0, Path(spec["stop"])
        self.next_instance()

    def next_instance(self):
        self.number, self.left = self.number + 1, self.rng.randrange(3, 20)
        agent = self.rng.choice(AGENTS)
        self.api = api.CLIENTS[self.spec["kind"]](self.spec["port"], self.spec["keys"][agent], f"{self.spec['name']}-{self.number}")

    def note(self, did, **more):
        os.write(self.journal, json.dumps({"did": did, "instance": self.api.instance, **more}).encode() + b"\n")

    def sure(self, call, *given, **named):
        """For requests that may be sent twice."""
        while True:
            try:
                return call(*given, **named)
            except api.Lost:
                if self.stop.exists():
                    raise SystemExit
                time.sleep(0.05)

    def run(self):
        while not self.stop.exists():
            if self.left <= 0:
                self.next_instance()
            try:
                got = self.api.claim(minutes=1)
            except api.Lost:
                self.note("claim without an answer")
                self.after_lost_claim()
                continue
            if got.busy:
                self.note("told to wait")
                time.sleep(0.5)
            elif not got.ok:
                self.note("claim refused", status=got.status, body=got.body)
                time.sleep(0.2)
            elif "held" not in got.body:
                time.sleep(0.1)
                if self.rng.random() < 0.1:
                    self.next_instance()  # perhaps as the other agent, whose tasks wait
            else:
                self.left -= 1
                self.work(got.body["held"], got.body["task"])

    def after_lost_claim(self):
        """Perhaps we hold a task and do not know it."""
        inbox = self.sure(self.api.inbox)
        for line in inbox.body.get("holds", []) if inbox.ok else []:
            now = self.sure(self.api.get, line["key"])
            if now.ok:
                self.work({"task": line["key"], "claim": now.body["version"]}, now.body["fact"]["value"]["_task"])

    def work(self, held, task):
        goal, end = json.loads(task["goal"]), check.moment(task["state"]["claimed"]["until"]) / 1000
        if self.rng.random() < 0.03:
            try:
                self.note("dropped" if self.api.drop(held, "not today").ok else "drop refused")
            except api.Lost:
                self.note("drop without an answer")
            return
        if task["tries"] == 1 and goal.get("habit") == "late":
            time.sleep(max(0, end - time.time()) + self.rng.random() * self.minute * 0.2)
        elif task["tries"] == 2 and goal.get("habit") == "late":
            time.sleep(self.minute * 0.3)  # still at work when the late one comes back
        elif task["tries"] == 1 and goal.get("habit") == "edge":
            time.sleep(max(0, end - time.time() - 0.1 + self.rng.random() * 0.2))
        elif self.rng.random() < 0.1:
            try:
                renewed = self.api.renew(held, 1)
            except api.Lost:
                self.note("renew without an answer")
                return self.after_lost_claim()
            if not renewed.ok:
                return self.note("renew refused")
            held = renewed.body["held"]
        for _ in range(400):
            push, texts = self.make(goal, task)
            if not push:
                return self.note("could not read an input", task=held["task"])
            try:
                done = self.api.push(held=held, done=True, note=self.api.instance, **push)
            except api.Lost:
                self.note("push without an answer", task=held["task"])
                now = self.sure(self.api.get, held["task"])
                if now.ok and now.body["version"] == held["claim"] and time.time() < end:
                    continue  # it was not done, and the task is still ours
                return
            if goal["do"] == "over":
                self.note("limit not kept", what="one task asked for 201 others") if done.ok else self.note("201 tasks refused", status=done.status)
                if not done.ok and not done.late:
                    goal = {"do": "end"}
                    continue
            if done.ok:
                return self.note("push accepted", task=held["task"], written=done.body["written"], texts=texts)
            if done.busy:
                self.note("told to wait")
                time.sleep(0.5)
                continue
            if done.conflict:
                self.note("conflict under a lock" if goal.get("locked") else "conflict", task=held["task"])
                continue
            if goal["do"] == "deep" and task["depth"] == 10 and "next" in push:
                self.note("eleventh level refused")
                goal = {"do": "end"}
                continue
            return self.note("late push refused" if done.late else "push refused", task=held["task"], status=done.status, body=done.body)
        self.note("gave up after 400 conflicts", task=held["task"])

    def make(self, goal, task):
        """What to push for this task, and the texts in it."""
        do, name = goal["do"], task["title"]
        if do == "hash":
            inputs = [(i["key"], i["version"], self.sure(self.api.text, i["key"], i["version"])[0]) for i in task.get("inputs", [])]
            if any(t is None for _, _, t in inputs):
                return None, None
            key, text, saw = f"out/{name}", check.result(name, inputs), None
        elif do == "edit":
            old, saw = self.sure(self.api.text, goal["key"])
            if old is None:
                return None, None
            key, text = goal["key"], old + goal["mark"] + "\n"
        elif do == "split":
            parts = [new(f"{name}-{i}", for_=AGENTS[i % 2]) for i in range(goal["n"])]
            return {"next": [*parts, new(f"{name}-last", after=[p["name"] for p in parts])]}, {}
        elif do == "over":
            return {"next": [new(f"{name}-{i}") for i in range(201)]}, {}
        elif do == "deep":
            return {"next": [new(f"{name}-x", {"do": "deep"})]}, {}
        else:
            return {"artifacts": []}, {}
        return {"artifacts": [self.sure(self.api.made, key, text, saw)]}, {key: text}


def new(name, goal=None, for_=None, **more):
    return {"name": name, "title": name, "goal": json.dumps(goal or {"do": "hash"}), **({"for": for_} if for_ else {}), **more}


# ---------- the plan


def plan(rng, size):
    """All tasks that are asked for at the start: a list of requests, and the pairs that give the same reason."""
    part = lambda n: max(1, round(n * size / 2000))
    who = lambda: rng.choice([*AGENTS, None])
    requests = []
    for c in range(part(100)):
        names = [f"chain-{c}-{i}" for i in range(rng.randrange(4, 7))]
        requests.append([new(n, for_=who(), after=names[i - 1:i], inputs=[{"key": f"in/{rng.randrange(10)}"}] if i == 0 else []) for i, n in enumerate(names)])
    requests.append([new(f"fan-{i}", {"do": "split", "n": rng.randrange(3, 31)}) for i in range(part(40))])
    requests.append([new("fan-wide", {"do": "split", "n": 199 if size >= 1000 else 20}), new("deep", {"do": "deep"}), new("fan-over", {"do": "over"})])
    edits = [new(f"edit-{a}-{i}", {"do": "edit", "key": f"shared/{a}", "mark": f"mark-{a}-{i}"}) for a in range(10) for i in range(part(30))]
    locked = [new(f"locked-{a}-{i}", {"do": "edit", "key": f"shared/locked-{a}", "mark": f"mark-{a}-{i}", "locked": True}, locks=[f"shared/locked-{a}"]) for a in range(5) for i in range(part(30))]
    habits = [new(f"{h}-{i}", {"do": "hash", "habit": h}, inputs=[{"key": "in/0"}]) for h in ("late", "edge") for i in range(part(40))]
    single = [new(f"single-{i}", for_=who(), inputs=[{"key": f"in/{rng.randrange(10)}"}]) for i in range(part(400))]
    rest = edits + locked + habits + single
    rng.shuffle(rest)
    requests += [rest[i:i + 150] for i in range(0, len(rest), 150)]
    return requests, [new(f"same-{i}", reason=f"issue {i}") for i in range(part(40))]


# ---------- the run


def states(store):
    db = sqlite3.connect(f"file:{store}?mode=ro", uri=True, timeout=30)
    try:
        rows = db.execute("SELECT key, max(version), fact FROM versions WHERE key >= 'sys/tasks/' AND key < 'sys/tasks0' GROUP BY key").fetchall()
    finally:
        db.close()
    return {k: (v, check.word(json.loads(f)["value"]["_task"]["state"])) for k, v, f in rows}


def person(client, key, text):
    """Writes an artifact and approves it."""
    old = client.get(key)
    done = client.push(artifacts=[client.made(key, text, old.body["version"] if old.ok else None)])
    if not done.ok:
        raise SystemExit(f"a person could not write {key}: {done.status} {done.body}")
    version = done.body["written"][0]["version"]
    if not client.approve(key, version).ok:
        raise SystemExit(f"a person could not approve {key}")


def run(kind, seed, size=2000, clients=40, kills=60, restarts=3, minute=60.0, fault="", keep=None, limit=3600, quiet=False, approvals=1):
    """One run. Gives the findings, what was counted, and the folder if it is kept."""
    folder = Path(keep) if keep else Path(tempfile.mkdtemp(prefix="swarm-"))
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "journals").mkdir()
    rng, begun = random.Random(seed), time.monotonic()
    server = api.server(kind, folder / "server", api.free_port(), fault=fault, minute=minute)
    keys = {a: server.key("team", a, "work") for a in AGENTS}
    boss_key = server.key("team", "people/ana", "approve")
    server.start()
    boss, workers, stop, counted = server.client(boss_key, "ana-1"), {}, folder / "stop", Counter()

    def again(call, *given, **named):
        while True:
            try:
                return call(*given, **named)
            except api.Lost:
                time.sleep(0.05)

    def spawn(number):
        spec = {"seed": f"{seed}-{number}", "name": f"w{number}", "kind": kind, "port": server.port, "keys": keys, "minute": minute, "stop": str(stop), "journal": str(folder / f"journals/w{number}.jsonl")}
        workers[number] = subprocess.Popen([sys.executable, str(HERE / "swarm.py"), "worker", json.dumps(spec)], stderr=(folder / "workers.log").open("ab"))

    try:
        for agent in AGENTS:
            person(boss, agent, "version one\n")
        for i in range(10):
            person(boss, f"in/{i}", f"input {i}\n")
            person(boss, f"shared/{i}", "begin\n")
        for i in range(5):
            person(boss, f"shared/locked-{i}", "begin\n")
        requests, pairs = plan(rng, size)
        for tasks in requests:
            made = boss.assign(tasks)
            if not made.ok:
                raise SystemExit(f"asking for tasks failed: {made.status} {made.body}")
        for number in range(clients):
            spawn(number)

        def ask_together(task):
            both = [threading.Thread(target=lambda n=n: again(server.client(boss_key, f"ana-{n}").assign, [task])) for n in (2, 3)]
            [t.start() for t in both], [t.join() for t in both]

        [ask_together(task) for task in pairs]
        total = sum(len(r) for r in requests)
        todo = [("kill", f) for f in sorted(rng.random() * 0.8 for _ in range(kills))] + [("restart", (i + 1) / (restarts + 1) * 0.8) for i in range(restarts)] + [("agent", 0.4 if approvals == 1 else (i + 1) / (approvals + 1) * 0.9) for i in range(approvals)]
        todo.sort(key=lambda t: t[1])
        next_worker, last, seen = clients, 0, begun
        while True:
            now = states(server.store("team"))
            done = sum(s == "done" for _, s in now.values())
            if done == len(now):
                break
            if done > last:
                last, seen = done, time.monotonic()
            if time.monotonic() - seen > max(20, 6 * minute) or time.monotonic() - begun > limit:
                break  # the checker names what is not finished
            for key, version in again(server.waiting, boss):
                counted["answered by a person"] += again(boss.answer, key, version, "try again").ok
            while todo and done / max(len(now), total) >= todo[0][1]:
                what, _ = todo.pop(0)
                time.sleep(rng.random() * 0.02)
                if what == "kill":
                    number = rng.choice([n for n, p in workers.items() if p.poll() is None])
                    workers[number].kill(), workers[number].wait()
                    spawn(next_worker)
                    next_worker += 1
                elif what == "restart":
                    server.kill()
                    server.start()
                else:
                    counted["versions"] += 1
                    again(person, boss, AGENTS[0], f"version {counted['versions'] + 1}\n")
                    if approvals > 1 and counted["versions"] % 3 == 0:  # and takes it back at once, so that the one before is in force again
                        counted["approvals taken back"] += again(lambda: boss.approve(AGENTS[0], boss.get(AGENTS[0]).body["version"], "refuse").ok)
                counted[f"done to it: {what}"] += 1
            time.sleep(0.05)
    finally:
        stop.touch()
        end = time.monotonic() + 5
        for process in workers.values():
            try:
                process.wait(max(0.1, end - time.monotonic()))
            except subprocess.TimeoutExpired:
                process.kill(), process.wait()
        if server.process and server.process.poll() is None:
            server.kill(signal.SIGTERM)
    looked = check.Check(server.store("team"), server.files("team"), folder / "journals")
    found = looked.run()
    counted.update(looked.count)
    counted["seconds"] = round(time.monotonic() - begun)
    crashed = (folder / "workers.log").read_text().count("Traceback")
    if crashed:
        found.append((0, f"{crashed} clients of the harness failed: see {folder / 'workers.log'}"))
    if not keep and not found:
        shutil.rmtree(folder, ignore_errors=True)
    if not quiet:
        for name, number in sorted(counted.items()):
            print(f"{number:>8}  {name}")
        for rule, text in found[:30]:
            print(f"FAIL  rule {rule}: {text}")
        print(f"\nseed {seed}: {len(found)} findings" + (f". Everything is kept in {folder}" if found else ""))
    return found, counted, folder


def main():
    if sys.argv[1:2] == ["worker"]:
        return Worker(json.loads(sys.argv[2])).run()
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--server", default="real", choices=("real", "stand-in"))
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--tasks", type=int, default=2000, help="about how many tasks")
    parser.add_argument("--clients", type=int, default=40)
    parser.add_argument("--minute", type=float, default=60.0, help="seconds in a minute of a claim. Only the stand-in can shorten it")
    parser.add_argument("--approvals", type=int, default=1, help="how often a person approves a new version of an agent during the run. With more than one, each third is refused again")
    parser.add_argument("--keep", help="keep everything in this new folder")
    given = parser.parse_args()
    scale = given.tasks / 2000
    found, _, _ = run(given.server, given.seed, given.tasks, given.clients, max(1, round(60 * scale)), 3, given.minute, keep=given.keep, approvals=given.approvals)
    sys.exit(1 if found else 0)


if __name__ == "__main__":
    main()
