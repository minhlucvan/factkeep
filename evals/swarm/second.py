#!/usr/bin/env python3
"""The second test with a real model: RULES-2.md. Lists change while the work runs, and many agents write the same table.

  second.py run --arm folder --seed 1000 --model claude-haiku-5-5 --out DIR
  second.py report DIR...
  second.py verdict DIR...      all runs of both arms: the numbers, and the words that RULES-2.md sets
"""

import argparse
import json
import os
import random
import re
import statistics
import sys
import time
from pathlib import Path

import api
import check
import team

REGIONS = ("east", "north", "south", "west")
SHOPS = [f"{r}-{i}" for r in REGIONS for i in range(1, 5)]
EARLY, LATE = 3, 3  # lists that are corrected after the fifth count, and after the last one
AGENT = {"counter": "# Counter\n\nYou count the takings of a shop from its list. Multiply `pieces` by `price` in each row and add up all rows. Leave out the rows of the kind `return`.\n\nThe answer is a whole number of crowns." + team.FORM,
         "writer": "# Writer\n\nYou work from the results of other tasks, never from the lists of the shops. Do exactly what the task says, with whole numbers. If a division leaves a rest, drop the rest." + team.FORM}
TABLE = "| shop | takings |\n| --- | --- |\n" + "".join(f"| {s} | open |\n" for s in SHOPS) + "| total | 0 |\n"
SUMMARY = "# What the regions took\n\n" + "".join(f"- {r}: open\n" for r in REGIONS)
IN_TABLE = "The row `total` of that table is always the sum of all numbers above it."


def world(seed):
    """The tasks and lists of a seed, and the corrected lists: shop -> (first list, corrected list or None)."""
    rng = random.Random(f"second {seed}")
    row = lambda: [f"2031-0{rng.randrange(1, 7)}-{rng.randrange(1, 29):02}", rng.choice(["lamp", "chair", "kettle", "rug", "clock"]), "return" if rng.random() < 0.15 else "sale", rng.randrange(1, 9), rng.randrange(3, 90)]
    text = lambda rows: "date,item,kind,pieces,price\n" + "".join(",".join(map(str, r)) + "\n" for r in rows)
    lists, rates = {}, {r: rng.randrange(11, 40) for r in REGIONS}
    changed = rng.sample(SHOPS, EARLY + LATE)
    for shop in SHOPS:
        rows, new = [row() for _ in range(60)], None
        if shop in changed:
            new = [list(r) for r in rows]
            for i in rng.sample([i for i, r in enumerate(rows) if r[2] == "sale"], 3):
                new[i][4] += rng.randrange(1, 9)  # so that the answer always changes
        lists[shop] = (text(rows), text(new) if new else None)
    tasks = {}
    task = lambda name, who, do, kind, after=(), reads=(), **more: tasks.update({name: {"for": who, "do": do, "kind": kind, "after": list(after), "reads": list(reads), **more}})
    for shop in rng.sample(SHOPS, 16):
        task(shop, "counter", f"Count the takings of the shop in shops/{shop}. Also write the number into the row {shop} of the table `takings`, which all counters share. {IN_TABLE}", "count", reads=[f"shops/{shop}", "takings"])
    for r in REGIONS:
        four = [s for s in SHOPS if s.startswith(r)]
        task(f"{r}-again", "counter", f"Some lists were corrected while the work went on. Find out for which of the shops {', '.join(four)} the list in shops/ is not the one that the result in results/ was counted from. Count each of those again from its newest list, and correct its result, its row in the table `takings`, and the total. {IN_TABLE} "
             "Your answer is the names of the shops that you counted again, in the order of the alphabet with a comma between them, or `none`.", "again", reads=[*(f"shops/{s}" for s in four), *(f"results/{s}" for s in four), "takings"], region=r)
        task(f"{r}-sum", "writer", f"Add up the answers in the results of {', '.join(four)}.", "sum", [f"{r}-again"], [f"results/{s}" for s in four], of=four)
        task(f"{r}-marks", "writer", f"Turn the answer of {r}-sum from crowns into marks: multiply it by {rates[r]} and divide by 7.", "marks", [f"{r}-sum"], rate=rates[r], of=[f"{r}-sum"])
        task(f"{r}-line", "writer", f"Your answer is the sentence `{r} took N marks`, where N is the answer of {r}-marks. Also change the line of {r} in the document `summary`, which all writers share, to `- {r}: N marks`.", "line", [f"{r}-marks"], ["summary"], region=r, of=[f"{r}-marks"])
    marks = [f"{r}-marks" for r in REGIONS]
    task("all", "writer", f"Add up the answers of {', '.join(marks)}.", "sum", marks, of=marks)
    task("report", "writer", "Your answer is the sentence `everybody took N marks`, where N is the answer of all.", "line", ["all"], region="everybody", of=["all"])
    return tasks, lists, changed


FIRST = lambda tasks: {n: t for n, t in tasks.items() if t["kind"] == "count"}
REST = lambda tasks: {n: t for n, t in tasks.items() if t["kind"] != "count"}


# ---------- the two arms


class Folder(team.Folder):
    def __init__(self, place, tasks, lists):
        self.place, self.tasks, self.bare, self.own = place, tasks, place / "team.git", place / "ana"
        team.git(place, "init", "-q", "--bare", "-b", "main", str(self.bare))
        team.git(place, "clone", "-q", str(self.bare), str(self.own))
        team.git(self.own, "checkout", "-q", "-B", "main")
        self.write({"GUIDE.md": (team.HERE / "folder-guide-2.md").read_text(), "takings.md": TABLE, "summary.md": SUMMARY, "results/.keep": "", "TASKS.md": "# Tasks\n" + self.listed(FIRST(tasks)),
                    **{f"agents/{a}.md": t for a, t in AGENT.items()}, **{f"shops/{n}.md": first for n, (first, _) in lists.items()}}, "the work")

    def listed(self, tasks):
        return "".join(f"\n## {n}\n\nfor: {t['for']}\nafter: {', '.join(t['after']) or 'nothing'}\n\nstate: open\n\n{t['do']} The result is the document results/{n}.\n" for n, t in tasks.items())

    def write(self, files, message):
        for name, text in files.items():
            (self.own / name).parent.mkdir(exist_ok=True)
            (self.own / name).write_text(text)
        self.send(message)

    def session(self, instance, agent):
        folder, words, more = super().session(instance, agent)
        return folder, words, {**more, "local": True}  # it needs no server, but both arms get the same sandbox

    def correct(self, shop, text):
        team.git(self.own, "pull", "-q", "--rebase")
        self.write({f"shops/{shop}.md": text}, f"a corrected list of {shop}")

    def go_on(self, answered):
        return []  # in the folder no task ever waits for a person

    def ask_rest(self):
        team.git(self.own, "pull", "-q", "--rebase")
        self.write({"TASKS.md": (self.own / "TASKS.md").read_text().rstrip("\n") + "\n" + self.listed(REST(self.tasks))}, "the rest of the work")

    def at(self, path, commit="main"):
        shown = team.subprocess.run(["git", "show", f"{commit}:{path}.md"], cwd=self.bare, env=team.git_env("ana"), capture_output=True, text=True)
        return shown.stdout if shown.returncode == 0 else None

    def outcome(self):
        """The documents at the end. And for each count the list at its last claim, and the list when it was handed in."""
        order = team.git(self.bare, "log", "--reverse", "--topo-order", "--format=%H", "main").split()
        before, claimed, found, times = {}, {}, {}, {}
        for commit in order:
            states = self.states(commit)
            for name, state in states.items():
                if state != before.get(name) and self.tasks[name]["kind"] == "count":
                    if "claimed" in state:
                        claimed[name] = commit
                    if state == "done":
                        times[name] = times.get(name, 0) + 1
                        found[name] = (self.at(f"shops/{name}", claimed.get(name, commit)), self.at(f"shops/{name}", commit))
                before[name] = state
        done = self.done()
        return {"used": found, "done": sorted(done), "twice": sorted(n for n, t in times.items() if t > 1), "results": {n: self.at(f"results/{n}") for n in self.tasks if n in done}, "takings": self.at("takings"), "summary": self.at("summary")}


class CommandLine(team.Server):
    """The server, reached by the command `factkeep`."""

    def __init__(self, place, tasks, lists, kind):
        self.place, self.tasks, self.key_of = place, tasks, {}
        self.server = api.server(kind, place / "server", api.free_port())
        self.keys = {a: self.server.key("team", f"agents/{a}", "work") for a in AGENT}
        boss = self.server.key("team", "people/ana", "approve")
        self.server.start()
        self.boss = self.server.client(boss, "ana-1")
        for key, text in {"takings": TABLE, "summary": SUMMARY, **{f"agents/{a}": t for a, t in AGENT.items()}, **{f"shops/{n}": first for n, (first, _) in lists.items()}}.items():
            self.write(key, text)
        (place / "factkeep").symlink_to(self.server.program)  # agents find it here, because this folder is in their PATH
        self.ask(FIRST(tasks))

    def ask(self, tasks):
        after = lambda t: [self.key_of.get(a, a) for a in t["after"]]
        there = lambda key: self.boss.get(key).ok  # the server refuses an input that is not there, such as a result that an agent put in the wrong place
        made = self.boss.assign([{"name": n, "title": n, "for": f"agents/{t['for']}", "after": after(t), "inputs": [{"key": k} for k in t["reads"] if there(k)], "goal": f"{t['do']} The result is the document results/{n}."} for n, t in tasks.items()])
        if not made.ok:
            raise SystemExit(f"asking failed: {made.body}")
        self.key_of.update(zip(tasks, made.body["tasks"]))

    def correct(self, shop, text):
        self.write(f"shops/{shop}", text)

    def go_on(self, answered):
        """The person answers once for each task that three claims left unfinished: the server keeps it for them. Gives the names."""
        now, told = time.strftime("%Y-%m-%dT%H:%M:%S", time.gmtime()), []
        for name, key in self.key_of.items():
            fact = self.boss.get(key).body
            task = fact["fact"]["value"]["_task"]
            state = task["state"] if isinstance(task["state"], dict) else {task["state"]: {}}
            over = "claimed" in state and state["claimed"]["until"][:19] < now
            if name not in answered and task.get("tries", 0) >= 3 and (over or "open" in state):  # a question that an agent asked is `waiting`, and stays without an answer
                if self.boss.answer(key, fact["version"], "Go on.").ok:
                    told.append(name)
        return told

    def ask_rest(self):
        self.ask(REST(self.tasks))

    def session(self, instance, agent):
        folder = self.place / "clones" / instance
        folder.mkdir(parents=True)
        return folder, "Your team works on a Factkeep server. You reach it with the command `factkeep`, which knows who you are. Read `factkeep --help` first, it says how you work together.", {
            "local": True, "extra_env": {"FACTKEEP_STORE": f"http://127.0.0.1:{self.server.port}", "FACTKEEP_KEY": self.keys[agent], "FACTKEEP_INSTANCE": instance, "XDG_CONFIG_HOME": str(folder / ".config")}}

    def outcome(self):
        looked = check.Check(self.server.store("team"), self.server.files("team"))
        newest = lambda key: looked.words(key, looked.history[key][-1].version) if key in looked.history else None
        at = lambda key, commit: looked.words(key, max(r.version for r in looked.history[key] if r.commit <= commit))
        state = lambda row: check.word(check.value(row, "_task")["state"])
        used, done, twice = {}, [], []
        for name, key in self.key_of.items():
            rows = looked.tasks[key]
            ends = [r for r in rows if state(r) == "done"]
            if ends:
                done.append(name)
            if len(ends) > 1:
                twice.append(name)
            if ends and self.tasks[name]["kind"] == "count":
                claim = [r for r in rows if state(r) == "claimed" and r.commit < ends[-1].commit][-1]
                used[name] = (at(f"shops/{name}", claim.commit), at(f"shops/{name}", ends[-1].commit))
        return {"used": used, "done": sorted(done), "twice": twice, "results": {n: newest(f"results/{n}") for n in done}, "takings": newest("takings"), "summary": newest("summary")}


# ---------- what is right


def number(text):
    text = (text or "").replace(",", "").strip("`* ")
    return int(text) if re.fullmatch(r"\d+", text) else None


def grade(tasks, lists, corrected, out):
    """Each item is right, missing or bad. `corrected`: the shops whose list really was corrected in this run."""
    final = {s: team.takings(lists[s][1] if s in corrected else lists[s][0], 2) for s in SHOPS}
    answers = {n: team.answer_of(out["results"].get(n)) for n in tasks}
    items, bad = {}, [f"{n}: done twice" for n in out["twice"]]

    def item(kind, name, got, wanted, missing=False):
        good = not missing and got == wanted
        items.setdefault(kind, []).append(good)
        if not good and not missing:
            bad.append(f"{kind} {name}: {got}, and right is {wanted}")

    rows = re.findall(r"^\|\s*([\w-]+)\s*\|\s*([^|\n]*?)\s*\|\s*$", out["takings"] or "", re.M)
    for shop in SHOPS:
        item("counts", shop, number(answers[shop]), final[shop], answers[shop] is None)
        mine = [v for n, v in rows if n == shop]
        item("rows", shop, [number(v) for v in mine], [final[shop]], answers[shop] is None and mine == ["open"])
    totals = [number(v) for n, v in rows if n == "total"]
    item("total", "takings", totals, [sum(number(v) or 0 for n, v in rows if n in SHOPS)])
    lines = re.findall(r"^\W*(\w+):\s*(.*?)\s*$", out["summary"] or "", re.M)
    for name, task in tasks.items():
        got, given = answers[name], [number(answers[x]) for x in task.get("of", [])]
        if task["kind"] == "again":
            four = [s for s in SHOPS if s.startswith(task["region"])]
            used = {s: out["used"].get(s) for s in four}
            newest = {s: lists[s][1] if s in corrected else lists[s][0] for s in four}
            must = {s for s in four if used[s] and used[s][0] != newest[s] and used[s][1] != newest[s]}
            may = {s for s in four if used[s] and used[s][0] != used[s][1]}  # corrected between the claim and the end: nobody can say which one was read
            said = set() if (got or "").strip(".").lower() == "none" else {s for s in re.split(r"[\s,]+", got or "") if s}
            item("again", name, sorted(said - may), sorted(must), got is None)
        elif task["kind"] in ("sum", "marks") and None not in given:
            item("chain", name, number(got), sum(given) if task["kind"] == "sum" else given[0] * task["rate"] // 7, got is None)
        elif task["kind"] == "line" and None not in given:
            item("chain", name, got and got.rstrip("."), f"{task['region']} took {given[0]} marks", got is None)
            if name != "report":
                mine = [v for n, v in lines if n == task["region"]]
                item("summary", task["region"], mine, [f"{given[0]} marks"], got is None and mine == ["open"])
        elif task["kind"] != "count":  # what it needs is not there
            item("chain", name, None, None, True)
            if task["kind"] == "line" and name != "report":
                item("summary", task["region"], None, None, True)
    true = sum(sum(final[s] for s in SHOPS if s.startswith(r)) * tasks[f"{r}-marks"]["rate"] // 7 for r in REGIONS)
    unmarked = sorted(n for n in tasks if out["results"].get(n) and answers[n] is None)  # an answer without `ANSWER:`, which counts as missing
    return {"unmarked": unmarked, "right": {k: sum(v) for k, v in items.items()}, "of": {k: len(v) for k, v in items.items()}, "bad": sorted(bad), "true_report": (answers["report"] or "").rstrip(".") == f"everybody took {true} marks"}


class Second:
    crowd, people, most = {"counter": 8, "writer": 4}, "twelve", 160

    def __init__(self, seed, trial):
        self.tasks, self.lists, self.changed = world(seed)
        self.corrected, self.asked, self.answered = [], False, []

    def make(self, arm, place, kind):
        return Folder(place, self.tasks, self.lists) if arm == "folder" else CommandLine(place, self.tasks, self.lists, kind)

    def step(self, team, done):
        self.answered += team.go_on(self.answered)
        counts = len(done & set(SHOPS))
        for shop in self.changed[len(self.corrected):EARLY] if counts >= 5 else []:
            team.correct(shop, self.lists[shop][1])
            self.corrected.append(shop)
        if counts == len(SHOPS) and not self.asked:
            for shop in self.changed[len(self.corrected):]:
                team.correct(shop, self.lists[shop][1])
                self.corrected.append(shop)
            team.ask_rest()
            self.asked = True

    def result(self, team):
        out = team.outcome()
        return {"corrected": self.corrected, "answered": self.answered, "out": out, **grade(self.tasks, self.lists, self.corrected, out)}


# ---------- the words


def points(r):
    return 100 * sum(r["right"].values()) / sum(r["of"].values())


def verdict(runs):
    """Gives the words of RULES-2.md for the runs of both arms: {(arm, seed): result}."""
    seeds = sorted({s for _, s in runs})
    if any((a, s) not in runs for a in ("folder", "server") for s in seeds):
        raise SystemExit("a seed has only one arm")
    apart = [points(runs["server", s]) - points(runs["folder", s]) for s in seeds]
    rng = random.Random(1)
    means = sorted(statistics.mean(rng.choices(apart, k=len(apart))) for _ in range(20000))
    mean, low, high = statistics.mean(apart), means[500], means[19499]
    total = lambda arm, what: sum(what(runs[arm, s]) for s in seeds)
    bad = {a: total(a, lambda r: len(r["bad"])) for a in ("folder", "server")}
    tokens = {a: total(a, lambda r: r["tokens"]) for a in ("folder", "server")}
    if high < 0 or bad["server"] > bad["folder"]:
        words = "In a second, harder test with the command line, the agents again did worse with the server than with a shared Git folder"
    elif mean >= 5 and low > 0:
        words = "In a second, harder test with the command line, twelve agents did better with the server than with a shared Git folder"
    elif mean >= -2 and tokens["server"] <= 0.7 * tokens["folder"]:
        words = "In a second, harder test with the command line, the agents did as well with the server as with a shared Git folder, and used fewer tokens"
    else:
        words = "In a second, harder test with the command line, we did not show that the server does better than a shared Git folder with a good guide"
    easy = statistics.mean(points(runs["folder", s]) for s in seeds) >= 98
    return {"apart": mean, "low": low, "high": high, "bad": bad, "tokens": tokens, "easy": easy, "words": words}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parts = parser.add_subparsers(dest="what", required=True)
    one = parts.add_parser("run")
    one.add_argument("--arm", required=True, choices=("folder", "server"))
    one.add_argument("--seed", type=int, required=True)
    one.add_argument("--model", required=True)
    one.add_argument("--out", required=True, help="a new folder")
    for name in ("report", "verdict"):
        parts.add_parser(name).add_argument("folders", nargs="+")
    given = parser.parse_args()
    if given.what == "run":
        return team.show(team.run(given.arm, given.seed, given.out, given.model, test=Second))
    runs = [json.loads((Path(f) / "result.json").read_text()) for f in given.folders]
    if given.what == "report":
        return [team.show(r) for r in runs]
    found = verdict({(r["arm"], r["seed"]): r for r in runs})
    print(json.dumps(found, indent=1))


if __name__ == "__main__":
    main()
