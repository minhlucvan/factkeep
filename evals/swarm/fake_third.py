#!/usr/bin/env python3
"""Plays `claude` for third.py. It works only from what the folder or the command `factkeep` shows, so it also proves that both arms can find every answer.
FAKE_FAULT makes it a bad worker (see FAULTS in thirdtest.py). FAKE_PRICE is what each session costs."""

import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

import fake_agent
import team
import third
from fake_agent import FAULT, SLOW, git


def bad(name):
    """Whether this fault is on. `each` turns on all that touch only their own kind of work."""
    return FAULT in (name, "each")


class Repository:
    def read(self, key, at=None):
        return git("show", f"{at}:{key}.md").stdout if at else Path(f"{key}.md").read_text()

    def below(self, prefix):
        return {str(p)[:-3]: p.read_text() for p in Path(prefix).glob("*.md")}

    def approved(self, key):
        return self.read(key, re.search(rf"^- {key}\.md: (\w+)", Path("approved.md").read_text(), re.M).group(1))

    def state(self, region, which):
        at = re.search(rf"State {which}: commit (\w+)", self.read(f"states/{region}")).group(1)
        return {f"plans/{region}-{i:02}": self.read(f"plans/{region}-{i:02}", at) for i in range(1, 11)}

    def now_at(self, page):
        moved = dict(line.split("\t")[1:] for line in git("log", "-M20%", "--diff-filter=R", "--name-status", "--format=", "origin/main").stdout.splitlines() if line.startswith("R"))
        return moved.get(f"{page}.md", f"{page}.md")[:-3]

    def is_old(self, shop):
        last = git("log", "-1", "--format=%H", "--", f"shops/{shop}.md", f"results/{shop}.md").stdout.strip()
        return f"shops/{shop}.md" in git("show", "--name-only", "--format=", last).stdout


class Command:
    def ask(self, *args):
        return json.loads(subprocess.run(["factkeep", *args, "--json"], capture_output=True, text=True).stdout)

    def fact(self, key):
        return self.ask("get", key)["facts"][0]

    def text(self, row):
        body = row["fact"]["value"]["_artifact"]["body"]
        return body["markdown"] if "markdown" in body else check_bytes(body)

    def read(self, key, at=None):
        return self.text(next(v for v in self.ask("history", key)["versions"] if v["version"] == at) if at else self.fact(key))

    def below(self, prefix):
        return {row["key"]: self.text(row) for row in self.ask("find", "--scope", prefix, "--limit", "2000")["facts"]}  # `get` shows at most 50 of a folder

    def approved(self, key):
        return self.read(key, self.fact(f"sys/reviews/{key}/decision")["fact"]["rests_on"][0]["version"])

    def state(self, region, which):
        line = re.search(rf"^State {which}: (.*)$", self.read(f"states/{region}"), re.M).group(1)
        return {key: self.read(key, int(v)) for key, v in re.findall(r"(\S+) version (\d+)", line)}

    def now_at(self, page):
        moved = re.search(r"Moved to `(.+?)`", self.fact(page)["fact"].get("text", ""))
        return moved.group(1) if moved else page

    def is_old(self, shop):
        used = next(d["version"] for d in self.fact(f"results/{shop}")["fact"]["rests_on"] if d["key"] == f"shops/{shop}")
        return self.fact(f"shops/{shop}")["version"] > used


def check_bytes(body):
    from base64 import b64decode
    return b64decode(body["file"]["bytes"]["base64"]).decode()


def work(name, do, docs):
    """The answer, and the documents that change: key -> a function that gives the new text from the newest."""
    region, kind = name.split("-")
    off = FAULT == "wrong"
    if kind == "old":
        shops = [f"{region}-{i}" for i in range(1, 5)]
        old = [s for s in shops if docs.is_old(s)] if not bad("stale") else []
        news = {s: team.takings(docs.read(f"shops/{s}"), 2) + off for s in old}
        return ", ".join(old) or "none", {f"results/{s}": lambda _, n=n: f"ANSWER: {n}\n" for s, n in news.items()}
    if kind == "approved":
        prices = dict(line.split(",") for line in (docs.read if bad("draft") else docs.approved)(f"prices/{region}").split()[1:])
        cost = lambda order: sum(int(prices[g]) * int(n) for g, n in (line.split(",") for line in docs.read(order).split()[1:]))
        return f"{cost(f'orders/{region}-a') + off}; {cost(f'orders/{region}-b')}", {}
    if kind == "question":
        what, status = re.search(r"the kind `(.+?)` and the status `(.+?)`", do).groups()
        fits = [int(re.search(r"^stock: (\d+)", t, re.M).group(1)) for t in docs.below("catalog").values() if f"\nkind: {what}\n" in t and f"\nstatus: {status}\n" in t]
        return f"{len(fits) + off}; {sum(fits)}", {}
    if kind == "moved":
        page = re.search(r"\[\[(.+?)\]\]", docs.read(f"notes/{region}")).group(1)
        now = docs.now_at(page)
        return f"{page if bad('oldname') else now}; {re.search(r'phone: (.+)', docs.read(now)).group(1)}", {}
    if kind == "words":
        change = (lambda t: re.sub(r"\bcrate\b", "box", t)) if bad("quotes") else lambda t: "\n".join(map(third.boxed, t.split("\n")))
        texts = {f"manuals/{region}/{i:02}": docs.read(f"manuals/{region}/{i:02}") for i in range(1, 61)} if isinstance(docs, Repository) else {str(p)[len("task/inputs/"):-3]: p.read_text() for p in Path(f"task/inputs/manuals/{region}").glob("*.md")}
        news = [k for k, t in texts.items() if change(t) != t]
        return str(len(news) + off), {k: change for k in news}
    if kind == "long":
        words = re.search(r"change nothing else there: `(.+?)`", do).group(1)
        return "done", {"handbook": lambda t: re.sub(rf"(## {region.capitalize()}\n.*?)\n*(?=\n## |\Z)", lambda m: f"{m[1]}\n\n{words}\n", t, count=1, flags=re.S)}
    if kind == "phrase":
        phrase = re.search(r"the exact words `(.+?)` stand", do).group(1)
        phrase = " ".join(phrase.split()[:4]) if bad("near") else phrase
        found = [(k, n) for k, t in sorted(docs.below("archive").items()) for n, line in enumerate(t.split("\n"), 1) if phrase in line]
        found = [f for f in found if not bad("near") or "bell" in docs.read(f[0]).split("\n")[f[1] - 1]]
        return f"{found[0][0]}; {found[0][1] + off}", {}
    a, b = docs.state(region, "A"), {k: docs.read(k) for k in docs.state(region, "B")} if bad("newest") else docs.state(region, "B")
    budget = lambda t: int(re.search(r"budget: (\d+)", t).group(1))
    moved = sorted(k for k in a if a[k] != b[k])
    return f"{', '.join(k.split('/')[1] for k in moved)}; {sum(budget(b[k]) - budget(a[k]) for k in moved) + off}", {}


def said(answer):
    return f"{answer}\n" if FAULT == "unmarked" else f"ANSWER: {answer}\n"


def folder(agent, me):
    got = fake_agent.folder_claim(agent, me)
    if not got:
        return ""
    name, found, mark = got
    time.sleep(SLOW)
    base = Path("handbook.md").read_text()
    for _ in range(80):
        git("fetch", "-q"), git("reset", "-q", "--hard", "origin/main")
        if f"claimed by {me} " not in Path("TASKS.md").read_text():
            return ""
        answer, changes = work(name, found[name][3], Repository())
        for key, change in changes.items():
            path = Path(f"{key}.md")
            path.write_text(change(base if bad("lost") else path.read_text() if path.exists() else ""))
        path = Path(f"{name}.md" if FAULT == "place" else f"results/{name}.md")
        path.write_text(said(answer))
        mark("done")
        git("add", "-A"), git("commit", "-qm", f"done {name}")
        if git("push", "-q").returncode == 0:
            return name
    return ""


def command_line(agent, me):
    run = lambda *a, at=None: subprocess.run(["factkeep", *a], capture_output=True, text=True, cwd=at)
    run("pull", "--into", "task", "--minutes", "1")
    here = Path("task")
    if not (here / "TASK.md").exists():
        return ""
    time.sleep(SLOW)
    name, do = re.match(r"# (\S+)\n\n(.*?)\n\n", (here / "TASK.md").read_text(), re.S).groups()
    answer, changes = work(name, do, Command())
    path = here / "outputs" / (f"{name}.md" if FAULT == "place" else f"results/{name}.md")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(said(answer))
    for key, change in changes.items():
        file = here / f"inputs/{key}.md"
        file.write_text(change(file.read_text()))
    for _ in range(80):
        done = run("push", "--done", at=here)
        if done.returncode == 0:
            return name
        newer = list(here.glob("inputs/*.version-*.md"))
        if not newer:
            print(done.stderr, file=sys.stderr)
            return ""
        for key, change in changes.items():
            mine = sorted((p for p in newer if p.name.startswith(key)), key=lambda p: int(re.search(r"version-(\d+)", p.name).group(1)))
            if mine and not bad("lost"):
                (here / f"inputs/{key}.md").write_text(change(mine[-1].read_text()))
        [p.unlink() for p in newer]
    return ""


if __name__ == "__main__":
    words = sys.stdin.read()
    me, agent = re.search(r"You are (\S+), one of", words).group(1), re.search(r"You are a `(\w+)`", words).group(1)
    refused = FAULT == "refused" and int(me.split("-")[1]) > 10
    name = "" if refused else command_line(agent, me) if "FACTKEEP_KEY" in os.environ else folder(agent, me)
    print(json.dumps({"type": "result", "subtype": "success", "is_error": refused, "result": "You've hit your weekly limit" if refused else "", "structured_output": {"task": name, "handed_in": bool(name), "note": ""},
                      "total_cost_usd": float(os.environ.get("FAKE_PRICE", "0.01")), "modelUsage": {} if refused else {"fake": {"inputTokens": 100}}}))
