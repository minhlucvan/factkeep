#!/usr/bin/env python3
"""Plays `claude` for team.py: does one task the right way, by the folder's guide or through the server. FAKE_FAULT makes it a bad worker."""

import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import api  # noqa: E402
import team  # noqa: E402

SLOW = float(os.environ.get("FAKE_SLOW", "1"))
FAULT = os.environ.get("FAKE_FAULT", "")


def git(*args):
    return subprocess.run(["git", *args], capture_output=True, text=True)


def work(name, do, rule, read, before):
    """The answer, from what the task and the agent say and nothing else."""
    if shop := re.search(r"shops/([\w-]+\d)", do):
        number = team.takings(read(shop.group(1)), 1 if FAULT == "old" or "count like all others" in rule else 2)
    else:
        given = [team.answer_of(before(n)) for n in re.findall(r"\b[a-z]+(?:-\w+)*\b", do) if before(n)]
        if line := re.search(r"`(\w+) took N marks`", do):
            return f"{line.group(1)} took {given[0]} marks"
        rate = re.search(r"multiply it by (\d+)", do)
        number = int(given[0]) * int(rate.group(1)) // 7 if rate else sum(map(int, given))
    return str(number + (FAULT == "wrong"))


def folder_claim(agent, me):
    """Takes one task by the guide of the folder: its name, all tasks, and how to change its state. Or None."""
    for _ in range(50):
        git("pull", "-q", "--rebase")
        text = Path("TASKS.md").read_text()
        found = {n: (w, a, s.strip(), d) for n, w, a, s, d in re.findall(r"## (\S+)\n\nfor: (\w+)\nafter: (.*)\n\nstate:(.*)\n\n(.*)\n", text)}
        now = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
        free = [n for n, (w, a, s, _) in found.items() if w == agent and (s == "open" or "until" in s and s.split()[-1] < now) and all(found[x][2] == "done" for x in a.split(", ") if x != "nothing")]
        if not free:
            return None
        name = free[hash(me) % len(free)]
        until = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(time.time() + 6 + SLOW))
        mark = lambda state: Path("TASKS.md").write_text(re.sub(rf"(## {name}\n\n.*\n.*\n\nstate:).*", rf"\1 {state}", Path("TASKS.md").read_text()))
        mark(f"claimed by {me} until {until}")
        git("commit", "-qam", f"claim {name}")
        if git("push", "-q").returncode == 0 or git("pull", "-q", "--rebase").returncode == 0 and git("push", "-q").returncode == 0:
            return name, found, mark
        git("rebase", "--abort"), git("reset", "-q", "--hard", "origin/main")
    return None


def folder(agent, me):
    got = folder_claim(agent, me)
    if not got:
        return ""
    name, found, mark = got
    time.sleep(SLOW)
    at = git("log", "-1", "--format=%h", "--", f"agents/{agent}.md").stdout.strip()
    result = lambda n: (Path(f"results/{n}.md").read_text() if n in found and Path(f"results/{n}.md").exists() else "")
    do = found[name][3]
    answer = work(name, do, Path(f"agents/{agent}.md").read_text(), lambda n: Path(f"shops/{n}").read_text(), result)
    git("pull", "-q", "--rebase")
    if f"claimed by {me} " not in Path("TASKS.md").read_text():
        return ""
    Path(f"results/{name}.md").write_text(f"ANSWER: {answer}\n")
    if "file log" in do and FAULT != "line":
        with Path("log").open("a") as log:
            log.write(f"{name} {answer}\n")
    mark("done")
    git("add", "-A"), git("commit", "-qm", f"done {name} by agents/{agent}.md at {at}")
    for _ in range(50):
        if git("push", "-q").returncode == 0:
            return name
        if git("pull", "-q", "--rebase").returncode:
            git("rebase", "--abort")
            return ""
    return ""


def server(agent, me):
    client = api.CLIENTS[os.environ.get("FAKE_KIND", "stand-in")](int(os.environ["FAKE_PORT"]), os.environ["FAKE_KEY"], me)
    got = client.claim(minutes=1).body
    if "held" not in got:
        return ""
    time.sleep(SLOW)
    task = got["task"]
    given = {i["key"]: client.text(i["key"], i["version"])[0] for i in task.get("inputs", [])}
    rule = client.text(**{k: v for k, v in task["state"]["claimed"]["agent"].items()})[0]
    name, do = task["title"], task["goal"].split(" The result is")[0]
    answer = work(name, do, rule, lambda n: given[f"shops/{n}"], lambda n: given.get(f"results/{n}", ""))
    while True:
        made = [client.words(f"results/{name}", f"ANSWER: {answer}\n")]
        if "file log" in do and FAULT != "line":
            old, saw = client.text("log")
            made.append(client.words("log", old + f"{name} {answer}\n", saw))
        done = client.push(held=got["held"], done=True, note="", artifacts=made)
        if not done.conflict:
            return name if done.ok else ""


if __name__ == "__main__":
    words = sys.stdin.read()
    me, agent = re.search(r"You are (\S+), one of", words).group(1), re.search(r"You are a `(\w+)`", words).group(1)
    name = server(agent, me) if "FAKE_PORT" in os.environ else folder(agent, me)
    print(json.dumps({"type": "result", "subtype": "success", "is_error": False, "structured_output": {"task": name, "handed_in": bool(name), "note": ""}, "total_cost_usd": 0, "modelUsage": {}}))
