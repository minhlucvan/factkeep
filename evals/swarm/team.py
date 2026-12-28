#!/usr/bin/env python3
"""Part 3 of RULES.md: ten instances of two agents with a real model, on a shared Git folder or on the server.

  team.py run --arm folder --seed 900 --trial --model claude-haiku-5-5 --out DIR
  team.py report DIR...
"""

import argparse
import json
import os
import random
import re
import subprocess
import sys
import tempfile
import threading
import time
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))

import agents  # noqa: E402
import api  # noqa: E402
import check  # noqa: E402

SCHEMA = {"type": "object", "properties": {"task": {"type": "string", "description": "the task you did, or empty"}, "handed_in": {"type": "boolean"}, "note": {"type": "string"}}, "required": ["task", "handed_in", "note"]}
FORM = "\n\nA result is one line and nothing else: `ANSWER: ` and then the answer.\n"
COUNTER = "# Counter\n\nYou count the takings of a shop from its list. Multiply `pieces` by `price` in each row and add up all rows. {rule}\n\nThe answer is a whole number of crowns." + FORM
AGENT = {"counter": [COUNTER.format(rule="Rows of the kind `return` count like all others."), COUNTER.format(rule="Leave out the rows of the kind `return`.")],
         "writer": ["# Writer\n\nYou work from the results of other tasks, never from the lists of the shops. Do exactly what the task says, with whole numbers. If a division leaves a rest, drop the rest." + FORM]}
HELD = 5  # minutes, for a claim in both arms


# ---------- the work, and its right answers


def world(seed, trial=False):
    rng, tasks, shops = random.Random(seed), {}, {}
    task = lambda name, who, do, after=(), **more: tasks.update({name: {"for": who, "do": do, "after": list(after), **more}})
    regions = {"north": 5, "south": 1} if trial else {"north": 6, "south": 6, "east": 6, "west": 6}
    for region, count in regions.items():
        parts = [f"{region}-{i}" for i in range(1, count + 1)]
        for name in parts:
            rows = [(f"2031-0{rng.randrange(1, 7)}-{rng.randrange(1, 29):02}", rng.choice(["lamp", "chair", "kettle", "rug", "clock"]), "return" if rng.random() < 0.15 else "sale", rng.randrange(1, 9), rng.randrange(3, 90)) for _ in range(60)]
            rows[rng.randrange(60)] = ("2031-03-03", "rug", "return", 2, 31)  # at least one, so that the two versions differ
            shops[name] = "date,item,kind,pieces,price\n" + "".join(",".join(map(str, r)) + "\n" for r in rows)
            task(name, "counter", f"Count the takings of the shop in shops/{name}. Also add one line to the end of the file log, which all counters share: `{name} ` and then the answer.", kind="count")
        rate = rng.randrange(11, 40)
        task(f"{region}-sum", "writer", f"Add up the answers of {', '.join(parts)}.", parts, kind="sum")
        task(f"{region}-marks", "writer", f"Turn the answer of {region}-sum from crowns into marks: multiply it by {rate} and divide by 7.", [f"{region}-sum"], kind="marks", rate=rate)
        task(f"{region}-line", "writer", f"Your answer is the sentence `{region} took N marks`, where N is the answer of {region}-marks.", [f"{region}-marks"], kind="line", region=region)
    if not trial:
        for a, b in (("north", "south"), ("east", "west")):
            task(f"{a}-{b}", "writer", f"Add up the answers of {a}-marks and {b}-marks.", [f"{a}-marks", f"{b}-marks"], kind="sum")
        task("all", "writer", "Add up the answers of north-south and east-west.", ["north-south", "east-west"], kind="sum")
        task("report", "writer", "Your answer is the sentence `everybody took N marks`, where N is the answer of all.", ["all"], kind="line", region="everybody")
    return tasks, shops


def takings(text, version):
    rows = [line.split(",") for line in text.splitlines()[1:]]
    return sum(int(r[3]) * int(r[4]) for r in rows if version == 1 or r[2] != "return")


def right(name, tasks, shops, version, answers):
    """The right answer, given the version of the agent and the answers that the task really had before it."""
    task = tasks[name]
    if task["kind"] == "count":
        return str(takings(shops[name], version))
    given = [answers.get(a) for a in task["after"]]
    if any(g is None or not re.fullmatch(r"\d+", g) for g in given):
        return None
    numbers = list(map(int, given))
    return {"sum": lambda: str(sum(numbers)), "marks": lambda: str(numbers[0] * task["rate"] // 7), "line": lambda: f"{task['region']} took {numbers[0]} marks"}[task["kind"]]()


def answer_of(text):
    found = re.findall(r"^\W*ANSWER:?\**\s*(.+?)[\s`*]*$", text or "", re.M)
    return found[-1].strip("`* ") if found else None


# ---------- the two arms. Each can set up, say what is ready, change the agent, and show what became of each task


class Folder:
    def __init__(self, place, tasks, shops, _):
        self.place, self.tasks, self.bare, self.own = place, tasks, place / "team.git", place / "ana"
        git(place, "init", "-q", "--bare", "-b", "main", str(self.bare))
        git(place, "clone", "-q", str(self.bare), str(self.own))
        git(self.own, "checkout", "-q", "-B", "main")
        files = {"GUIDE.md": (HERE / "folder-guide.md").read_text(), "log": "", ".gitattributes": "log merge=union\n", "results/.keep": "",
                 "TASKS.md": "# Tasks\n" + "".join(f"\n## {n}\n\nfor: {t['for']}\nafter: {', '.join(t['after']) or 'nothing'}\n\nstate: open\n\n{t['do']}\n" for n, t in tasks.items()),
                 **{f"agents/{a}.md": v[0] for a, v in AGENT.items()}, **{f"shops/{n}": t for n, t in shops.items()}}
        for name, text in files.items():
            (self.own / name).parent.mkdir(exist_ok=True)
            (self.own / name).write_text(text)
        self.send("the work")

    def send(self, message):
        git(self.own, "add", "-A"), git(self.own, "commit", "-q", "-m", message)
        while subprocess.run(["git", "push", "-q", "origin", "main"], cwd=self.own, env=git_env("ana"), capture_output=True).returncode:
            git(self.own, "pull", "-q", "--rebase")

    def states(self, commit="main"):
        found = subprocess.run(["git", "show", f"{commit}:TASKS.md"], cwd=self.bare, env=git_env("ana"), capture_output=True, text=True).stdout
        return {n: s.strip() for n, s in re.findall(r"^## (\S+)$.*?^state:(.*?)$", found, re.M | re.S)}

    def ready(self, agent):
        states, now, count = self.states(), time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), 0
        for name, task in self.tasks.items():
            state = states.get(name, "")
            over = re.search(r"until\s+(\d{4}-[\d-]+T[\d:]+Z)", state)
            count += task["for"] == agent and (state == "open" or bool(over and over.group(1) < now)) and all(states.get(a) == "done" for a in task["after"])
        return count

    def done(self):
        return {n for n, s in self.states().items() if s == "done"}

    def holders(self):
        return {m.group(1) for s in self.states().values() if (m := re.match(r"claimed by (\S+)", s))}

    def new_agent(self, agent):
        git(self.own, "pull", "-q", "--rebase")
        (self.own / f"agents/{agent}.md").write_text(AGENT[agent][1])
        self.send(f"a new version of {agent}")

    def session(self, instance, agent):
        clone = self.place / "clones" / instance
        clone.parent.mkdir(exist_ok=True)
        git(self.place, "clone", "-q", "--no-local", str(self.bare), str(clone))  # a plain local clone copies files, and breaks if another session pushes meanwhile
        return clone, "Your team shares the Git repository that you are in. Read GUIDE.md first, it says how you work together.", {"extra_env": {k: v for k, v in git_env(instance).items() if k.startswith("GIT")}, "write": [self.bare]}

    def outcome(self):
        """For each task: answer, session, versions of the agent, how often it was done. And the lines of the log."""
        out = lambda *a: git(self.bare, *a)
        history = [line.split("\t") for line in out("log", "--reverse", "--topo-order", "--format=%H\t%an\t%s", "main").splitlines()]
        versions = {a: out("log", "--reverse", "--format=%H", "main", "--", f"agents/{a}.md").split() for a in AGENT}
        found = {n: {"answer": None, "session": None, "in_force": None, "named": None, "done": 0} for n in self.tasks}
        before, claims = {n: "open" for n in self.tasks}, {}
        for commit, author, message in history:
            states = self.states(commit)
            for name, state in states.items():
                if name not in found or state == before[name]:
                    continue
                agent = self.tasks[name]["for"]
                if "claimed" in state:
                    seen = out("log", "-1", "--format=%H", commit, "--", f"agents/{agent}.md").strip()
                    claims[name] = versions[agent].index(seen) + 1 if seen in versions[agent] else None
                if state == "done":
                    named = re.search(r"\bat\W+([0-9a-f]{6,40})\b", message)
                    match = [i + 1 for i, v in enumerate(versions[agent]) if named and v.startswith(named.group(1))]
                    found[name].update(session=author, in_force=claims.get(name), named=match[0] if match else None)
                before[name] = state
        for name, one in found.items():
            path = f"results/{name}.md"
            shown = subprocess.run(["git", "show", f"main:{path}"], cwd=self.bare, env=git_env("ana"), capture_output=True, text=True)
            one["answer"] = answer_of(shown.stdout) if shown.returncode == 0 and before[name] == "done" else None
            one["done"] = len(set(out("log", "--format=%an", "main", "--", path).split()))
        return found, out("show", "main:log").splitlines()

    def close(self):
        pass


class Server:
    def __init__(self, place, tasks, shops, kind):
        self.place, self.tasks, self.key_of = place, tasks, {}
        self.server = api.server(kind, place / "server", api.free_port())
        self.keys = {a: self.server.key("team", f"agents/{a}", "work") for a in AGENT}
        boss = self.server.key("team", "people/ana", "approve")
        self.server.start()
        self.boss = self.server.client(boss, "ana-1")
        self.write("log", "")
        for agent, texts in AGENT.items():
            self.write(f"agents/{agent}", texts[0])
        for name, text in shops.items():
            self.write(f"shops/{name}", text)
        made = self.boss.assign([{"name": n, "title": n, "for": f"agents/{t['for']}", "after": t["after"], "inputs": [{"key": f"shops/{n}"}] if n in shops else [],
                                  "goal": f"{t['do']} The result is the document results/{n}."} for n, t in tasks.items()])
        if not made.ok:
            raise SystemExit(f"asking failed: {made.body}")
        self.key_of = dict(zip(tasks, made.body["tasks"]))

    def write(self, key, text):
        old = self.boss.get(key)
        made = self.boss.push(artifacts=[self.boss.words(key, text, old.body["version"] if old.ok else None)])
        if not made.ok or not self.boss.approve(key, made.body["written"][0]["version"]).ok:
            raise SystemExit(f"could not write {key}: {made.body}")

    def ready(self, agent):
        return self.server.client(self.keys[agent], "looks").inbox().body["ready_total"]

    def done(self):
        return {n for n, k in self.key_of.items() if self.boss.get(k).body["fact"]["value"]["_task"]["state"] == "done"}

    def holders(self):
        states = [self.boss.get(k).body["fact"]["value"]["_task"]["state"] for k in self.key_of.values()]
        return {s["claimed"]["instance"] for s in states if "claimed" in s}

    def new_agent(self, agent):
        self.write(f"agents/{agent}", AGENT[agent][1])

    def session(self, instance, agent):
        folder = self.place / "clones" / instance
        folder.mkdir(parents=True)
        mcp, env = self.server.for_agent(self.keys[agent], instance)
        return folder, "Your team works on a Factkeep server. You reach it with the tools of the MCP server `factkeep`.", {"mcp": mcp, "extra_env": env}

    def outcome(self):
        looked = check.Check(self.server.store("team"), self.server.files("team"))
        order = {a: looked.approved(f"agents/{a}") for a in AGENT}
        found = {}
        for name, key in self.key_of.items():
            rows, versions = looked.tasks[key], order[self.tasks[name]["for"]]
            state = check.value(rows[-1], "_task")
            ended = [r for r in rows if check.word(check.value(r, "_task")["state"]) == "done"]
            claims = [check.value(r, "_task")["state"]["claimed"] for r in rows if check.word(check.value(r, "_task")["state"]) == "claimed"]
            named = (claims[-1].get("agent") or {}).get("version") if claims else None
            texts = [looked.words(o["key"], o["version"]) for o in state.get("outputs", []) if o["key"] == f"results/{name}"]
            last = next((r.commit for r in reversed(rows) if check.word(check.value(r, "_task")["state"]) == "claimed"), 0)
            in_force = looked.approved(f"agents/{self.tasks[name]['for']}", last)
            found[name] = {"answer": answer_of(texts[-1]) if texts and ended else None, "session": ended[0].author.get("session") if ended else None, "done": len(ended),
                           "in_force": versions.index(in_force[-1]) + 1 if in_force else None, "named": versions.index(named) + 1 if named in versions else None}
        log = looked.history["log"]
        return found, (looked.words("log", log[-1].version) or "").splitlines()

    def close(self):
        self.server.kill()


def git_env(name):
    return {**{k: v for k, v in os.environ.items() if not k.startswith("GIT")}, "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1", "GIT_AUTHOR_NAME": name, "GIT_COMMITTER_NAME": name,
            "GIT_AUTHOR_EMAIL": f"{name}@example.com", "GIT_COMMITTER_EMAIL": f"{name}@example.com", "GIT_EDITOR": "true"}


def git(folder, *args):
    done = subprocess.run(["git", *args], cwd=folder, env=git_env("ana"), capture_output=True, text=True)
    if done.returncode:
        raise RuntimeError(f"git {args[0]}: {done.stderr[-300:]}")
    return done.stdout


# ---------- one run


class First:
    """The first test: the work of `world`, and a new version of `counter` after a third of the counts."""

    crowd, people = {"counter": 5, "writer": 5}, "ten"

    def __init__(self, seed, trial):
        self.tasks, self.shops = world(seed, trial)
        self.changed = None
        self.counts = [n for n, t in self.tasks.items() if t["kind"] == "count"]
        self.most = 60 if trial else 160

    def make(self, arm, place, kind):
        return {"folder": Folder, "server": Server}[arm](place, self.tasks, self.shops, kind)

    def step(self, team, done):
        if self.changed is None and len(done & set(self.counts)) >= max(1, len(self.counts) // 3):
            team.new_agent("counter")
            self.changed = len(done)

    def result(self, team):
        found, log = team.outcome()
        return {"changed_after": self.changed, "tasks": found, "log": log, **grade(self.tasks, self.shops, found, log)}


def run(arm, seed, out, model, trial=False, kind="real", claude=("claude",), extra_env=None, budget=0.6, timeout=420, limit=5400, test=First, purse=None):
    out = Path(out).resolve()
    out.mkdir(parents=True)
    place = Path(tempfile.mkdtemp(prefix=f"team-{arm}-")).resolve()
    plan = test(seed, trial)
    team = plan.make(arm, place, kind)
    rng, begun, lock, load = random.Random(f"kills {seed}"), time.monotonic(), threading.Lock(), os.getloadavg()
    # the sessions that are killed, by their number, and how long after their claim was seen from outside
    kills = {n: rng.uniform(1, 15) for n in rng.sample(range(1, 8 if trial else 25), 1 if trial else 4)}
    sessions, running, claimed, stopped = [], {a: set() for a in AGENT}, set(), []

    def work(number, agent):
        instance = f"{agent}-{number}"
        try:
            folder, words, more = team.session(instance, agent)
            own = place / "tmp" / instance  # in the second test all sessions of all runs shared one, and met each other's files
            own.mkdir(parents=True)
            env = {"TMPDIR": str(own), "CLAUDE_CODE_TMPDIR": str(own), **(more.pop("extra_env") or {}), **(extra_env or {})}
            prompt = f"You are {instance}, one of {plan.people} instances of two agents, `counter` and `writer`. You are a `{agent}`. {words}\n\nTake one task that is ready for you and claim it for {HELD} minutes, do it, hand it in, then stop. If none is ready, stop."

            def after_claim(over):
                while not over():
                    if instance in claimed:
                        time.sleep(kills[number])
                        return True
                    time.sleep(0.2)
                return False

            got = agents.start(list(claude), prompt, folder, place, SCHEMA, model, budget, timeout, out / f"{instance}.jsonl", extra_env=env, kill_when=after_claim if number in kills else None, **more)
        except Exception as error:  # a fault of the harness must be seen, and must not stop the others
            got = {"ended": f"the harness failed: {error}", "failed": True, "usd": 0, "tokens": 0, "calls": 0, "seconds": 0, "output": None, "tainted": ""}
        if purse:
            got["usd"] = purse.pay(f"{place.name} {instance}", got["usd"], out / f"{instance}.jsonl", got["ended"] == "killed")
            if got["failed"] and re.search(r"limit|429|overloaded|credit", got.get("says", "")):
                stopped.append(f"the account refused {instance}")
        with lock:
            sessions.append({"instance": instance, "killed": got["ended"] == "killed", **{k: got[k] for k in ("ended", "failed", "usd", "tokens", "calls", "seconds", "output", "tainted")}, "says": got.get("says", ""), "models": got.get("models")})
            running[agent].discard(instance)

    number, threads, most = 0, [], plan.most
    try:
        while time.monotonic() - begun < limit:
            done = team.done()
            if len(done) == len(plan.tasks) or (number >= most or stopped) and not any(running.values()):
                break
            plan.step(team, done)
            claimed |= team.holders()
            for agent in AGENT:
                ready = team.ready(agent)
                with lock:  # those who have started and hold nothing yet will take some of them
                    free = min(plan.crowd[agent] - len(running[agent]), ready - len(running[agent] - claimed))
                for _ in range(free if number < most else 0):
                    if stopped or purse and not purse.take(f"{place.name} {agent}-{number + 1}"):
                        stopped = stopped or ["one more session could pass the limit of the money"]
                        break
                    number += 1
                    running[agent].add(f"{agent}-{number}")
                    threads.append(threading.Thread(target=work, args=(number, agent)))
                    threads[-1].start()
                    time.sleep(0.5)
            time.sleep(1 if model else 0.2)
        [t.join() for t in threads]
        (out / "sessions.json").write_text(json.dumps({"place": place.name, "sessions": sessions}, indent=1))  # so that a fault of the grader loses no run
        items = plan.result(team)
    finally:
        team.close()
    result = {"arm": arm, "seed": seed, "trial": trial, "model": model, "server": kind if arm == "server" else None, "seconds": round(time.monotonic() - begun), "load": [round(x, 1) for x in (load[0], *os.getloadavg()[:2])], "sessions": sessions, **items, "usd": round(sum(s["usd"] for s in sessions), 4), "tokens": sum(s["tokens"] for s in sessions), "place": place.name, **({"stopped": stopped[0]} if stopped else {})}
    (out / "result.json").write_text(json.dumps(result, indent=1))
    return result


def grade(tasks, shops, found, log):
    answers = {n: f["answer"] for n, f in found.items()}
    good, bad = Counter(), []
    lines = Counter(line.strip() for line in log if line.strip())
    for name, one in found.items():
        # by the version in force at the claim, or by a newer one that the agent read after it
        wants = [right(name, tasks, shops, v, answers) for v in range(one["in_force"] or 1, 3)]
        ok = one["answer"] is not None and one["answer"] in wants
        good["answers"] += ok
        if one["answer"] is not None and not ok:
            old = tasks[name]["kind"] == "count" and one["in_force"] == 2 and one["answer"] == right(name, tasks, shops, 1, answers)
            bad.append(f"{name}: {'worked by the old version' if old else 'wrong answer'}")
        if one["done"] > 1:
            bad.append(f"{name}: done {one['done']} times")
        # the version must be the one whose rule the answer follows
        fits = one["named"] is not None and (tasks[name]["kind"] != "count" or one["answer"] == right(name, tasks, shops, one["named"], answers))
        good["origins"] += bool(one["session"] and fits and one["answer"] is not None)
        if tasks[name]["kind"] == "count":
            mine = sum(n for line, n in lines.items() if line.split()[0] == name)
            true = mine == 1 and lines[f"{name} {one['answer']}"] == 1
            good["lines"] += true
            if one["answer"] is not None and not true:
                bad.append(f"{name}: {'its line in the log is lost' if mine == 0 else 'its line in the log is there twice or wrong'}")
    of = {"answers": len(tasks), "lines": sum(t["kind"] == "count" for t in tasks.values()), "origins": len(tasks)}
    return {"right": {k: good[k] for k in of}, "of": of, "bad": sorted(bad)}


def show(r):
    parts = ", ".join(f"{k} {r['right'][k]}/{r['of'][k]}" for k in r["of"])
    killed = sum(s["killed"] for s in r["sessions"])
    nothing = sum(not s["killed"] and not (s["output"] or {}).get("handed_in") for s in r["sessions"])
    print(f"{r['arm']:<8}{r['seed']:<6}{parts}; bad {len(r['bad'])}; {len(r['sessions'])} sessions, {killed} killed, {nothing} handed in nothing; {r['tokens'] / 1e6:.2f} M tokens, {r['usd']:.2f} USD, {r['seconds'] / 60:.1f} min" + (", load {} at the start, {} at the end, {} over the last five minutes".format(*r["load"]) if "load" in r else ""))
    for text in r["bad"]:
        print("        " + text)
    for s in r["sessions"]:
        if s["tainted"] or s["ended"].startswith("the harness"):
            print(f"        {s['instance']}: {s['tainted'] or s['ended']}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parts = parser.add_subparsers(dest="what", required=True)
    one = parts.add_parser("run")
    one.add_argument("--arm", required=True, choices=("folder", "server"))
    one.add_argument("--seed", type=int, required=True)
    one.add_argument("--trial", action="store_true", help="12 tasks and one kill")
    one.add_argument("--model", required=True)
    one.add_argument("--out", required=True, help="a new folder")
    many = parts.add_parser("report")
    many.add_argument("folders", nargs="+")
    given = parser.parse_args()
    if given.what == "run":
        return show(run(given.arm, given.seed, given.out, given.model, given.trial))
    for folder in given.folders:
        show(json.loads((Path(folder) / "result.json").read_text()))


if __name__ == "__main__":
    main()
