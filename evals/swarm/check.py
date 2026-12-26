#!/usr/bin/env python3
"""Reads a store file and says whether the swarm kept its promises. It uses no code and no command of Factkeep.

  check.py STORE.db FILES_FOLDER [JOURNALS_FOLDER]

Each rule has the number it has in RULES.md.
"""

import json
import sqlite3
import sys
from base64 import b64decode
from collections import Counter, defaultdict
from datetime import datetime
from hashlib import sha256
from pathlib import Path
from typing import NamedTuple


class Row(NamedTuple):
    version: int
    commit: int
    at: int
    author: dict
    fact: dict


def moment(text):
    return round(datetime.fromisoformat(text.replace("Z", "+00:00")).timestamp() * 1000)


def result(name, inputs):
    """The right text of a task that works from its inputs. Clients use this too. `inputs`: (key, version, text)."""
    lines = "".join(f"{k}@{v}\n{t}\n" for k, v, t in sorted(inputs))
    return f"{name}\n{sha256(lines.encode()).hexdigest()}\n"


def load(store):
    db = sqlite3.connect(f"file:{store}?mode=ro", uri=True)
    commits = {i: (at, json.loads(author)) for i, at, author in db.execute("SELECT id, recorded_at, author FROM commits")}
    history = defaultdict(list)
    for key, version, commit, fact in db.execute("SELECT key, version, commit_id, fact FROM versions ORDER BY commit_id, id"):
        history[key].append(Row(version, commit, *commits.get(commit, (0, {})), json.loads(fact)))
    db.close()
    return commits, dict(history)


def tasks_of(history):
    return {k: rows for k, rows in history.items() if k.startswith("sys/tasks/")}


def word(state):
    return state if isinstance(state, str) else next(iter(state))


def value(row, name):
    return row.fact["value"].get(name) if isinstance(row.fact["value"], dict) else None


def readable(data):
    """The words in these bytes, or None if they are no text."""
    try:
        return data.decode()
    except UnicodeDecodeError:
        return None


def is_agent(author):
    return "agent" in author and "person" not in author


class Check:
    def __init__(self, store, files, journals=None):
        self.commits, self.history = load(store)
        self.files, self.journals = Path(files), Path(journals) if journals else None
        self.tasks = tasks_of(self.history)
        self.found, self.count = [], Counter()
        self.in_commit = defaultdict(list)
        for key, rows in self.history.items():
            for row in rows:
                self.in_commit[row.commit].append((key, row))

    def words(self, key, version):
        """The words at a key, also if an agent stored them as a plain fact and not as a document. For part 3."""
        rows = self.history.get(key, [])
        held = rows[version - 1].fact["value"] if 0 < version <= len(rows) else None
        plain = held.get("markdown") if isinstance(held, dict) and set(held) == {"markdown"} else held
        if isinstance(plain, str):
            return plain
        body = ((held.get("_artifact") if isinstance(held, dict) else None) or {}).get("body", {})
        if "table" in body:
            line = lambda cells: "| " + " | ".join("" if c is None else str(c) for c in cells) + " |\n"
            return line(body["table"]["columns"]) + line(["---"] * len(body["table"]["columns"])) + "".join(map(line, body["table"]["rows"]))
        if "json" in body:
            return body["json"] if isinstance(body["json"], str) else json.dumps(body["json"])
        if "base64" in body.get("file", {}).get("bytes", {}):
            return readable(b64decode(body["file"]["bytes"]["base64"]))
        if "folder" in body and "main.md" not in body["folder"]:
            return None
        return self.text(key, version)

    def approved(self, key, before=float("inf")):
        """The versions that a person's latest decision about them approves, before a commit. The status of the artifact does not count."""
        acts = {}
        for row in self.history.get(f"sys/reviews/{key}/decision", []):
            if row.commit < before and not is_agent(row.author):
                acts.update({d["version"]: value(row, "_review")["act"] for d in row.fact.get("rests_on", []) if d["key"] == key})
        return sorted(v for v, act in acts.items() if act == "approve")

    def bad(self, rule, text):
        self.found.append((rule, text))

    def text(self, key, version):
        rows = self.history.get(key, [])
        if not 0 < version <= len(rows):
            return None
        made = value(rows[version - 1], "_artifact")
        if made and "markdown" in made.get("body", {}):
            return made["body"]["markdown"]
        body = made["body"] if made else {}
        sha = body["file"]["bytes"]["outside"]["sha256"] if "file" in body else body["folder"]["main.md"]["sha256"] if made else ""
        file = next((f for f in (self.files / sha, self.files / sha[:2] / sha) if sha and f.exists()), None)
        if not file:
            return None
        data = file.read_bytes()
        if sha256(data).hexdigest() != file.name:
            self.bad(6, f"the file of {key}@{version} is damaged")
        return readable(data)

    def run(self):
        for step in (self.versions, self.states, self.locks, self.order, self.shared, self.pushes, self.origin, self.together, self.accepted, self.work):
            step()
        return self.found

    # 1
    def versions(self):
        last = 0
        for number, (commit, (at, _)) in enumerate(sorted(self.commits.items()), 1):
            if commit != number or at < last:
                self.bad(1, f"commit {commit} does not follow the one before")
            last = at
        for key, rows in self.history.items():
            if [r.version for r in rows] != list(range(1, len(rows) + 1)) or any(a.commit >= b.commit for a, b in zip(rows, rows[1:])):
                self.bad(1, f"the versions of {key} do not follow each other")
            if any(r.commit not in self.commits for r in rows):
                self.bad(1, f"{key} names a commit that is not there")

    # 2 and 3
    def states(self):
        self.late = []
        self.claims = []  # (task, first claim row, end of holding, holder, claim row used to work)
        for key, rows in self.tasks.items():
            before, holding = None, None
            for row in rows:
                task = value(row, "_task")
                state = word(task["state"])
                was = word(before[1]["state"]) if before else None
                claim = task["state"]["claimed"] if state == "claimed" else None
                old = before[1]["state"]["claimed"] if was == "claimed" else None
                running = old and row.at < moment(old["until"])
                by_holder = old and row.author.get("session") == old["instance"] and old["by"] in (row.author.get("agent"), row.author.get("person"))
                if was is None:
                    if state != "open":
                        self.bad(2, f"{key} began as {state}")
                elif was == "done":
                    self.bad(2, f"{key} was changed after it was done, by {row.author}")
                elif state == "claimed":
                    if was == "claimed" and running:
                        if (claim["by"], claim["instance"]) != (old["by"], old["instance"]):
                            self.bad(3, f"{key} was given to {claim['instance']} while {old['instance']} held it")
                        elif not by_holder:
                            self.bad(3, f"{key} was changed by {row.author}, who does not hold it")
                    elif was not in ("open", "claimed"):
                        self.bad(3, f"{key} was claimed while it was {was}")
                    if not (was == "claimed" and running):
                        self.count["claims"] += 1
                        self.count["claims after one that ended"] += was == "claimed"
                elif was == "claimed" and state in ("open", "done"):
                    answered = state == "open" and "person" in row.author and not running and before[1].get("tries", 0) >= 3
                    self.count["answered after three claims"] += answered
                    if not by_holder and not answered:
                        self.bad(3, f"{key} was ended by {row.author}, but {old['instance']} held it")
                    if by_holder and not running:  # allowed if nobody took over, neither the task nor one of its locks
                        self.count["ended late, nobody had taken over"] += 1
                        self.late.append((key, moment(old["until"]), row))
                elif state == "done":
                    self.bad(3, f"{key} became done without a claim")
                elif state == "waiting" and task.get("tries", 0) < 3 and not any(self.dropped(a, row.commit) for a in task.get("after", [])):
                    self.bad(2, f"{key} waits for a person after {task.get('tries', 0)} claims")
                # how long it was held, for the locks
                if state == "claimed":
                    if holding and was == "claimed" and running:
                        holding[2] = moment(claim["until"])
                    else:
                        holding = [key, row, moment(claim["until"]), claim["instance"]]
                        self.claims.append(holding)
                elif holding:
                    holding[2] = min(holding[2], row.at)
                    holding = None
                before = (row, task)
            if (end := word(before[1]["state"])) != "done":
                self.bad(2, f"{key} ({before[1]['title']}) is not finished: {end}")
            self.count["tasks done"] += end == "done"
        self.count["tasks"] = len(self.tasks)

    def dropped(self, key, commit):
        return any(r.commit <= commit and word(value(r, "_task")["state"]) == "dropped" for r in self.tasks.get(key, []))

    # 4
    def locks(self):
        held = defaultdict(list)
        for key, row, end, who in self.claims:
            for lock in value(row, "_task").get("locks", []):
                held[lock].append((row.at, end, key, who, row.commit))
        for key, over, row in self.late:
            for lock in value(row, "_task").get("locks", []):
                for start, _, other, who, commit in held[lock]:
                    if other != key and over <= start and commit < row.commit:
                        self.bad(3, f"{key} was ended late, after {other} had taken its lock {lock}")
        for lock, times in held.items():
            times.sort(key=lambda t: (t[0], t[4]))
            until, holder = 0, None
            for start, end, key, who, commit in times:
                if start < until and holder != key:
                    self.bad(4, f"{key} got the lock {lock} while {holder} held it")
                until, holder = (end, key) if end >= until or holder == key else (until, holder)
                self.count["locks taken"] += 1
                said = [value(r, "_lock") for k, r in self.in_commit[commit] if k == f"sys/locks/{lock}"]
                if not said or said[0]["task"] != key:
                    self.bad(4, f"the commit that claimed {key} does not say that it holds {lock}")

    # 5
    def order(self):
        for key, row, _, _ in self.claims:
            task = value(row, "_task")
            inputs = {(i["key"], i.get("version")) for i in task.get("inputs", [])}
            for a in task.get("after", []):
                done = next((r for r in self.tasks.get(a, []) if word(value(r, "_task")["state"]) == "done"), None)
                if not done or done.commit >= row.commit:
                    self.bad(5, f"{key} was claimed before {a} was done")
                    continue
                for out in value(done, "_task").get("outputs", []):
                    if (out["key"], out["version"]) not in inputs:
                        self.bad(5, f"{key} did not get {out['key']}@{out['version']} from {a}")
            asked = {i["key"]: i.get("version") for i in value(self.tasks[key][0], "_task").get("inputs", [])}
            first = row.version == 2
            for name, version in inputs:
                rows = self.history.get(name, [])
                if version is None or not 0 < version <= len(rows) or rows[version - 1].commit >= row.commit:
                    self.bad(5, f"{key} was claimed with {name}@{version}, which was not there")
                elif first and name in asked and asked[name] is None and version < len(rows) and rows[version].commit < row.commit:
                    self.bad(5, f"{key} was claimed with {name}@{version}, but a newer version was there")

    # 6
    def shared(self):
        for key, rows in self.history.items():
            if not key.startswith("shared/"):
                continue
            before = None
            for row in rows:
                text = self.text(key, row.version)
                if text is None:
                    self.bad(6, f"the text of {key}@{row.version} is not there")
                    break
                lines = text.splitlines()
                approved = not is_agent(row.author) and lines == before  # a person accepted it, and changed nothing
                if before is not None and lines[:-1] != before and not approved:
                    self.bad(6, f"{key}@{row.version} does not keep what version {row.version - 1} held, or adds more than one mark")
                if len(lines) != len(set(lines)):
                    self.bad(6, f"{key}@{row.version} holds a mark twice")
                before = lines
            self.count["changes of shared artifacts"] += sum(is_agent(r.author) for r in rows)
            wanted = {json.loads(value(r[0], "_task")["goal"])["mark"] for r in self.tasks.values() if self.goal(r).get("key") == key}
            missing = wanted - set(before or [])
            if missing:
                self.bad(6, f"{key} lacks {len(missing)} marks of tasks that are done, such as {min(missing)}")

    def pushes(self):
        if not self.journals:
            return
        for file in sorted(self.journals.glob("*.jsonl")):
            for line in file.read_bytes().split(b"\n"):
                try:
                    entry = json.loads(line)
                except ValueError:
                    continue  # the client was killed while it wrote this line
                self.count[entry["did"]] += 1
                if entry["did"] == "push accepted":
                    rows = self.tasks.get(entry["task"], [])
                    if not rows or word(value(rows[-1], "_task")["state"]) != "done":
                        self.bad(6, f"the server accepted the end of {entry['task']}, and it is not stored")
                    for out in entry["written"]:
                        if self.text(out["key"], out["version"]) != entry["texts"].get(out["key"]):
                            self.bad(6, f"the server accepted {out['key']}@{out['version']}, and something else is stored")
                elif entry["did"] == "conflict under a lock":
                    self.bad(4, f"{entry['task']} held the lock and met a conflict")
                elif entry["did"] == "could not read an input":
                    self.bad(5, f"{entry['instance']} could not read an input of {entry['task']}")
                elif entry["did"] in ("push refused", "claim refused"):  # not a conflict, not late, not a limit
                    self.bad(6, f"{entry['did']} without a good reason: {entry['status']} {str(entry['body'])[:200]}")
                elif entry["did"] == "limit not kept":
                    self.bad(8, entry["what"])

    # 7, and the half of 3 and 6 about artifacts
    def origin(self):
        for commit, items in self.in_commit.items():
            made = [(k, r) for k, r in items if value(r, "_artifact") and is_agent(r.author)]
            if not made:
                continue
            self.count["pushes with artifacts"] += 1
            ends = [(k, r) for k, r in items if k in self.tasks and r.version > 1 and word(value(self.tasks[k][r.version - 2], "_task")["state"]) == "claimed"]
            if len(ends) != 1:
                self.bad(6, f"commit {commit} holds {made[0][0]} without the task it belongs to, so it is no whole push")
                continue
            task_key, end = ends[0]
            task, claimed = value(end, "_task"), value(self.tasks[task_key][end.version - 2], "_task")
            inputs = {(i["key"], i["version"]) for i in claimed.get("inputs", [])}
            given = {(o["key"], o["version"]) for o in task.get("outputs", [])}
            for key, row in made:
                rests = {(d["key"], d["version"]) for d in row.fact.get("rests_on", [])}
                if lost := {i for i in inputs if i[0] != key} - rests:
                    self.bad(7, f"{key}@{row.version} does not rest on {len(lost)} of the inputs of its task")
                if (key, row.version) not in given:
                    self.bad(7, f"{task_key} does not name its output {key}@{row.version}")
        for key, row, _, _ in self.claims:
            claim = value(row, "_task")["state"]["claimed"]
            if not claim["by"].startswith("agents/"):
                continue
            right = max(self.approved(claim["by"], row.commit), default=None)
            named = (claim.get("agent") or {}).get("version")
            self.count[f"claims with {claim['by']}@{named}"] += 1
            if named != right:
                self.bad(7, f"the claim of {key} names version {named} of {claim['by']}, and version {right} was the approved one")

    # 8
    def together(self):
        titles = Counter(value(rows[0], "_task")["title"] for rows in self.tasks.values())
        for title, times in titles.items():
            if times > 1:
                self.bad(8, f"the task {title} was made {times} times")
        children = defaultdict(list)
        for key, rows in self.tasks.items():
            task = value(rows[0], "_task")
            if task.get("depth", 0) > 10:
                self.bad(8, f"{key} is {task['depth']} deep")
            if task.get("parent"):
                children[task["parent"]].append(rows[0].commit)
        for key, rows in self.tasks.items():
            goal = self.goal(rows)
            if goal.get("do") == "split" and word(value(rows[-1], "_task")["state"]) == "done":
                if len(children[key]) != goal["n"] + 1 or set(children[key]) != {rows[-1].commit}:
                    self.bad(8, f"the fan-out of {key} made {len(children[key])} of {goal['n'] + 1} tasks, in {len(set(children[key]))} commits")
                self.count["fan-outs"] += 1
        self.count["deepest"] = max((value(r[0], "_task").get("depth", 0) for r in self.tasks.values()), default=0)

    def goal(self, rows):
        try:
            return json.loads(value(rows[0], "_task")["goal"])
        except ValueError:
            return {}

    # 9
    def accepted(self):
        for key, rows in self.history.items():
            for row in rows:
                if not key.startswith("sys/") and is_agent(row.author) and row.fact["status"] == "supported":
                    self.bad(9, f"{key}@{row.version} was accepted by {row.author['agent']}")

    # 10
    def work(self):
        for key, rows in self.tasks.items():
            goal, last = self.goal(rows), value(rows[-1], "_task")
            if goal.get("do") != "hash" or word(last["state"]) != "done":
                continue
            texts = [(i["key"], i["version"], self.text(i["key"], i["version"])) for i in last.get("inputs", [])]
            outs = last.get("outputs", [])
            if len(outs) != 1 or self.text(outs[0]["key"], outs[0]["version"]) != result(last["title"], texts):
                self.bad(10, f"the output of {key} does not follow from its inputs")
            self.count["outputs worked out again"] += 1


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    check = Check(*sys.argv[1:4])
    found = check.run()
    for name, number in sorted(check.count.items()):
        print(f"{number:>8}  {name}")
    for rule, text in found[:50]:
        print(f"FAIL  rule {rule}: {text}")
    print(f"\n{len(found)} findings" + (f", {len(found) - 50} not shown" if len(found) > 50 else ""))
    sys.exit(1 if found else 0)


if __name__ == "__main__":
    main()
