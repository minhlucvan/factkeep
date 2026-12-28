#!/usr/bin/env python3
"""Plays `claude` for second.py, by the folder's guide or by the command `factkeep`. FAKE_FAULT makes it a bad worker:
`wrong` counts wrong, `row` leaves its row out, `total` leaves the total as it was, `stale` corrects nothing, `lost` throws away what others wrote,
`place` puts the first count of a shop in the wrong place, `leave` leaves one task three times after the claim,
`giveback` gives one task back three times."""

import json
import os
import re
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import fake_agent
import second
import team
from fake_agent import FAULT, SLOW, git

PLACE = Path.cwd().parent  # all sessions of a run have their folders here


def leaves(name):
    """Whether this session leaves its task, or gives it back: the first three that claim `east-1`."""
    if FAULT not in ("leave", "giveback") or name != "east-1":
        return False
    for n in range(3):
        try:
            (PLACE / f"left-{n}").touch(exist_ok=False)
            return True
        except FileExistsError:
            pass
    return False


def table(text, news):
    for shop, value in news.items():
        text = text if FAULT == "row" else re.sub(rf"^\| {shop} \|.*$", f"| {shop} | {value} |", text, flags=re.M)
    total = sum(int(v) for v in re.findall(r"^\| \w+-\d \| (\d+) \|$", text, re.M))
    return text if FAULT == "total" else re.sub(r"^\| total \|.*$", f"| total | {total} |", text, flags=re.M)


def work(name, do, read):
    """What the task makes, from the documents as they are now: the results, and a change for each shared document."""
    count = lambda shop: team.takings(read(f"shops/{shop}"), 2) + (FAULT == "wrong")
    def answer(n):
        try:
            return team.answer_of(read(f"results/{n}"))
        except (FileNotFoundError, StopIteration):  # somebody put it in the wrong place
            return None

    said = lambda text: f"ANSWER: {text}\n"
    if do.startswith("Count the takings"):
        number = count(name)
        return {name if FAULT == "place" else f"results/{name}": said(number)}, {"takings": lambda old: table(old, {name: number})}
    if do.startswith("Some lists"):
        news = {s: count(s) for s in second.SHOPS if s.startswith(name.split("-")[0]) and str(count(s)) != answer(s)} if FAULT != "stale" else {}
        return {f"results/{name}": said(", ".join(news) or "none"), **{f"results/{s}": said(n) for s, n in news.items()}}, {"takings": lambda old: table(old, news)} if news else {}
    if line := re.search(r"`(\w+) took N marks`, where N is the answer of ([\w-]+)\.", do):
        who, number = line.group(1), answer(line.group(2))
        return {f"results/{name}": said(f"{who} took {number} marks")}, {"summary": lambda old: re.sub(rf"^- {who}:.*$", f"- {who}: {number} marks", old, flags=re.M)} if who != "everybody" else {}
    if rate := re.search(r"answer of ([\w-]+) from .*multiply it by (\d+)", do):
        return {f"results/{name}": said(int(answer(rate.group(1))) * int(rate.group(2)) // 7)}, {}
    return {f"results/{name}": said(sum(int(answer(n)) for n in re.findall(r"\w+-(?:\d|marks|sum)", do.split(" The result is")[0])))}, {}


def folder(agent, me):
    got = fake_agent.folder_claim(agent, me)
    if not got:
        return ""
    name, found, mark = got
    if leaves(name):
        if FAULT == "giveback":
            mark("open"), git("commit", "-qam", f"give back {name}"), git("push", "-q")
        return ""
    time.sleep(SLOW)
    base = {k: Path(f"{k}.md").read_text() for k in ("takings", "summary")}
    at = git("log", "-1", "--format=%h", "--", f"agents/{agent}.md").stdout.strip()
    for _ in range(80):
        git("fetch", "-q"), git("reset", "-q", "--hard", "origin/main")
        if f"claimed by {me} " not in Path("TASKS.md").read_text():
            return ""
        made, shared = work(name, found[name][3], lambda k: Path(f"{k}.md").read_text())
        for key, text in {**made, **{k: change(base[k] if FAULT == "lost" else Path(f"{k}.md").read_text()) for k, change in shared.items()}}.items():
            Path(f"{key}.md").write_text(text)
        mark("done")
        git("add", "-A"), git("commit", "-qm", f"done {name} by agents/{agent}.md at {at}")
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
    if leaves(name):
        if FAULT == "giveback":
            run("give-up", "I cannot do it.", at=here)
        return ""
    made, shared = work(name, do, lambda k: next(p for p in (here / f"inputs/{k}.md", here / f"inputs/{k}") if p.exists()).read_text())
    for key, text in made.items():
        place = here / f"inputs/{key}.md"
        place = place if place.exists() else here / f"outputs/{key}{'' if name[-1] in '13s' else '.md'}"  # real agents leave `.md` out too, and then it is stored as a file
        place.parent.mkdir(parents=True, exist_ok=True)
        place.write_text(text)
    for key, change in shared.items():
        place = here / f"inputs/{key}.md"
        place.write_text(change(place.read_text()))
    for _ in range(80):
        done = run("push", "--done", at=here)
        if done.returncode == 0:
            return name
        newer = [p for p in here.glob("inputs/*.version-*.md")]
        if not newer:
            print(done.stderr, file=sys.stderr)
            return ""
        for key, change in shared.items():
            mine = sorted((p for p in newer if p.name.startswith(key)), key=lambda p: int(re.search(r"version-(\d+)", p.name).group(1)))
            if mine and FAULT != "lost":
                (here / f"inputs/{key}.md").write_text(change(mine[-1].read_text()))
        [p.unlink() for p in newer]
    return ""


if __name__ == "__main__":
    words = sys.stdin.read()
    me, agent = re.search(r"You are (\S+), one of", words).group(1), re.search(r"You are a `(\w+)`", words).group(1)
    left = Path(tempfile.gettempdir()) / "left-by-another-session"
    if left.exists():
        (PLACE / "met-another").touch()
    left.touch()
    name = command_line(agent, me) if "FACTKEEP_KEY" in os.environ else folder(agent, me)
    print(json.dumps({"type": "result", "subtype": "success", "is_error": False, "structured_output": {"task": name, "handed_in": bool(name), "note": ""}, "total_cost_usd": 0, "modelUsage": {}}))
