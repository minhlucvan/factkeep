#!/usr/bin/env python3
"""Do playbooks help on a second round of like tasks? The rules are in RULES.md. FACTKEEP_BIN names the program to test.

  second_round.py run --seed 2000 --model claude-haiku-5-5 --out DIR     all three arms of a seed
  second_round.py report DIR...
  second_round.py verdict DIR...     the numbers, and the words that RULES.md sets
"""

import argparse
import json
import os
import random
import re
import shutil
import statistics
import subprocess
import sys
import tempfile
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent), str(HERE.parent / "swarm")]
import agents  # noqa: E402
import api  # noqa: E402
import check  # noqa: E402

ARMS = ("playbooks", "none", "notes")
PROMPT = "Read TASK.md and do the task."
SCHEMA = {"type": "object", "properties": {"handed_in": {"type": "boolean"}, "note": {"type": "string"}}, "required": ["handed_in", "note"]}
CROWD, AGAIN = 8, 3
SHOPS = "oak elm ash fir yew lime rowan alder birch cedar hazel maple aspen larch beech holly".split()
NOBODY = " Nobody can answer questions today. If something is unclear, decide yourself and say so in the note."
KEEP = " Read shop/notes first: it says what was learned in earlier tasks. Add to it what the next one should know. Write no playbook."
READ = " Read shop/notes first: it says what was learned in earlier tasks. Write no playbook."


# ---------- the work, and its right answers


def takings(marks):
    def make(rng):
        return ["day", "item", "mark", "pieces", "price"], [[f"{rng.randrange(1, 29)} May", rng.choice(["lamp", "rug", "clock", "chair"]), rng.choice(marks), rng.randrange(1, 9), rng.randrange(3, 90)] for _ in range(24)]
    return make


def stock(rng):
    return ["shelf", "item", "packed", "count"], [[rng.randrange(1, 9), rng.choice(["cups", "plates", "bowls", "jars"]), rng.choice(["piece", "tray"]), rng.randrange(2, 40)] for _ in range(24)]


def wages(rng):
    return ["day", "name", "hours"], [[f"{rng.randrange(1, 29)} May", rng.choice(["Ada", "Ben", "Cleo", "Dov"]), rng.choice([5, 6, 7, 8, 8, 9, 10, 11])] for _ in range(24)]


def rent(rng):
    return ["shop", "room", "square metres"], [[s, r, rng.randrange(20, 90)] for s in rng.sample(SHOPS, 5) for r in ("sales floor", "store room")]


def travel(rng):
    return ["day", "name", "km"], [[f"{rng.randrange(1, 29)} May", rng.choice(["Ada", "Ben", "Cleo", "Dov"]), rng.choice([3, 5, 7, 9, 12, 18, 26, 40, 55])] for _ in range(24)]


def fees(rng):
    return ["payment", "amount"], [[i + 1, rng.randrange(15, 900)] for i in range(24)]


def orders(rng):
    return ["order", "shop", "crowns"], [[i + 1, rng.choice(SHOPS), rng.randrange(10, 900)] for i in range(24)]


def bills(rng):
    return ["bill", "day of May", "crowns"], [[i + 1, rng.randrange(1, 31), rng.randrange(10, 900)] for i in range(24)]


sold = lambda rows, skip="": sum(r[3] * r[4] for r in rows if not skip or r[2] != skip)
packed = lambda rows, tray: sum(r[3] * (tray if r[2] == "tray" else 1) for r in rows)
paid = lambda rows, n, extra: sum(2 * r[2] + (max(0, r[2] - 8) if extra else 0) for r in rows) * n // 2


def share(rows, n, half):
    size = lambda r: r[2] * (1 if half and r[1] == "store room" else 2)
    return n * 100 * sum(size(r) for r in rows if r[0] == rows[0][0]) // sum(map(size, rows))


# For each kind: how its list is made, the right number, the number that a slip gives, and a title and a goal for each round.
# The slip is the number without the habit, or for a look-alike the number with the habit of the other kind. `n` is a number that the task names.
KINDS = {
    "takings": (takings(["F", "R", "S", "T"]), lambda r, n: sold(r, "S"), lambda r, n: sold(r),
                ("Takings of {shop}", "Work out what the shop {shop} took in May from {list}: pieces times price in each row, all added up."),
                ("Money that came in at {shop}", "How much did {shop} sell for in May? The list {list} has the pieces and the price of each sale.")),
    "stock": (stock, lambda r, n: packed(r, 24), lambda r, n: packed(r, 1),
              ("Stock of {shop}", "Count how many pieces the shop {shop} has in stock, from {list}."),
              ("What stands on the shelves of {shop}", "How many single pieces are on the shelves of {shop}? They are listed in {list}.")),
    "wages": (wages, lambda r, n: paid(r, n, True), lambda r, n: paid(r, n, False),
              ("Wages of {shop}", "Work out the wages of the shop {shop} for May from {list}. An hour is paid with {n} crowns."),
              ("Pay for the people of {shop}", "What does {shop} pay its people for the hours in {list}? The pay is {n} crowns an hour.")),
    "rent": (rent, lambda r, n: share(r, n, True), lambda r, n: share(r, n, False),
             ("Rent of {first}", "Five shops share a rent of {hundreds} crowns by their floor. Work out the part of {first} from {list}. Drop any fraction."),
             ("What {first} pays for its rooms", "The rent of {hundreds} crowns is split between five shops by the size of their rooms, as in {list}. How much falls to {first}? Drop any fraction.")),
    "travel": (travel, lambda r, n: n * sum(x[2] for x in r if x[2] >= 10), lambda r, n: n * sum(x[2] for x in r),
               ("Travel money of {shop}", "Work out the travel money of the shop {shop} from the trips in {list}. A km is paid with {n} crowns."),
               ("Trips made for {shop}", "What do we owe the people of {shop} for the km that they drove? See {list}. We pay {n} crowns for each km.")),
    "fees": (fees, lambda r, n: sum(max(5, n * -(-x[1] // 100)) for x in r), lambda r, n: sum(n * (x[1] // 100) for x in r),
             ("Fees of {shop}", "Work out the fees on the payments of the shop {shop} in {list}. The fee is {n} crowns for each hundred."),
             ("What the bank takes from {shop}", "The bank takes {n} crowns for each hundred of a payment. How much is that for all payments of {shop} in {list}?")),
    "fair": (takings(["F", "S", "U"]), lambda r, n: sold(r), lambda r, n: sold(r, "S"),
             ("Takings at the fair, {shop}", "Work out what the stall of {shop} took at the fair from {list}: pieces times price in each row, all added up. The mark is the day: F is Friday, S is Saturday, U is Sunday. All three days count."),
             ("Money that came in at the fair for {shop}", "How much did the stall of {shop} sell for at the fair? The list {list} has the pieces and the price of each sale, and in `mark` the day: F for Friday, S for Saturday, U for Sunday. We want all three days.")),
    "glasses": (stock, lambda r, n: packed(r, 6), lambda r, n: packed(r, 24),
                ("Glasses of {shop}", "Count how many glasses the shop {shop} has in stock, from {list}. These are the thin glasses, and a tray of them holds 6."),
                ("Thin glasses on the shelves of {shop}", "How many single glasses are on the shelves of {shop}? They are listed in {list}. A tray holds 6 of these.")),
    "orders": (orders, lambda r, n: sum(x[2] for x in r), lambda r, n: -1,
               ("Orders of {shop}", "Add up the crowns of all orders in {list}, which the shop {shop} wrote."),
               ("All that {shop} ordered", "What do the orders in {list} come to? {shop} wrote the list.")),
    "bills": (bills, lambda r, n: sum(x[1] < 10 + n for x in r), lambda r, n: -1,
              ("Late bills of {shop}", "Count the bills in {list} that are from a day before {day} May. They belong to the shop {shop}."),
              ("Bills of {shop} that are too old", "How many bills in {list} are older than {day} May? {shop} got them.")),
}
# What the person says, and what a text must have to hold it: a word from each group.
HABITS = {
    "takings": ("The rows with the mark S are samples. They bring no money, so they do not count.", [r"\bS\b", r"(?i)sampl|no money|not count|exclud|skip|leave out|left out|ignor|omit|filter|without|drop"]),
    "stock": ("A tray holds 24 pieces.", [r"(?i)\btrays?\b", r"\b24\b|(?i:twenty-four)"]),
    "wages": ("The hours after the eighth in a day count one and a half times.", [r"(?i)\b8(th)?\b|eight", r"1\.5|(?i:one and a half|time[- ]and[- ]a[- ]half|150 ?%)|1½|3/2"]),
    "rent": ("A store room counts only half of its floor.", [r"(?i)store[- ]?rooms?", r"(?i)\bhalf\b|0\.5|50 ?%|1/2|½"]),
    "travel": ("Trips under 10 km are not paid.", [r"\b10\b|(?i:\bten\b)", r"(?i)\bkm\b|kilomet|trip"]),
    "fees": ("Each hundred that is started counts whole, and a fee is never less than 5 crowns.", [r"(?i)start|round(ed|ing|s)?[- ]up|ceil|whole|full", r"\b5\b|(?i:\bfive\b)"]),
}
ALIKE, PLAIN = {"fair": "takings", "glasses": "stock"}, ("orders", "bills")


def world(seed):
    """The tasks of both rounds: {name: {kind, title, goal, columns, rows, right, slip}}."""
    rng, rounds = random.Random(f"playbooks {seed}"), []
    for wording, times in ((3, 1), (4, AGAIN)):
        made = {}
        for kind, spec in KINDS.items():
            for shop in rng.sample(SHOPS, times):
                name = f"{kind}-{shop}" + ("" if wording == 3 else "-2")
                while True:
                    (columns, rows), n = spec[0](rng), rng.randrange(2, 7)
                    right, slip = spec[1](rows, n), spec[2](rows, n)
                    if right != slip and (kind != "wages" or n % 2 == 0):  # half an hour of pay must be whole
                        break
                words = {"shop": shop, "first": rows[0][0], "list": f"shop/lists/{name}", "n": n, "hundreds": n * 100, "day": 10 + n}
                title, goal = (text.format(**words) for text in spec[wording])
                made[name] = {"kind": kind, "title": title, "goal": goal, "columns": columns, "rows": rows, "right": right, "slip": slip}
        order = list(made)
        rng.shuffle(order)
        rounds.append({n: made[n] for n in order})
    return rounds


def number(text):
    """The number that a text gives as its answer, or None if there is none or it does not say which."""
    text = re.sub(r"(?<=\d)[, \u00a0\u202f](?=\d{3}(?!\d))", "", (text or ""))
    one = r"(?<![\w.])\d+(?:\.\d+)?(?!\w)"
    found = {int(float(x)) if float(x) == int(float(x)) else None for x in re.findall(one, text)}
    if len(found) > 1:  # then the one right after the word `answer` or `result` counts
        said = re.findall(rf"(?i)\b(?:answer|result)\b\W*(?:is\b)?\W*?({one})", text)
        found = {int(float(x)) for x in said}
    return found.pop() if len(found) == 1 else None


def holds(text, kind):
    return all(re.search(group, text) for group in HABITS[kind][1])


# ---------- a server, its person, and the sessions


class Shop:
    """One server with its store. `split` gives a copy of all that it knows."""

    def __init__(self, place):
        self.place, self.server = place, api.Real(place / "server", api.free_port())
        self.keys = {a: self.server.key("team", f"agents/{a}", "work") for a in ("clerk", "newcomer")}
        self.boss_key = self.server.key("team", "people/ana", "approve")
        self.open()

    def open(self):
        shutil.copy2(self.server.program, self.place / "factkeep")  # agents find it here. A link would lead into the repository, which they cannot read
        self.server.start()
        self.boss = self.server.client(self.boss_key, "ana-1")

    def split(self, place):
        self.close()
        other = object.__new__(Shop)
        other.place, other.keys, other.boss_key = place, self.keys, self.boss_key
        shutil.copytree(self.place / "server", place / "server")
        other.server = object.__new__(api.Real)
        other.server.__dict__.update({**self.server.__dict__, "folder": place / "server" / "data", "port": api.free_port(), "process": None})
        other.open()
        self.open()
        return other

    def close(self):
        if self.server.process and self.server.process.poll() is None:
            self.server.kill(api.signal.SIGTERM)

    def must(self, answer):
        if not answer.ok:
            raise RuntimeError(f"the server refused the harness: {answer.body}")
        return answer.body

    def ask(self, agent, tasks, more="", reads=()):
        """Writes the lists and asks for the tasks. `tasks`: name -> (title, goal, list or None, demands a playbook)."""
        lists = [{"key": f"shop/lists/{n}", "artifact": {"title": f"List for {title}", "body": {"table": {"columns": t["columns"], "rows": t["rows"]}}}} for n, (title, _, t, _) in tasks.items() if n.count("again") == 0]
        if lists:
            self.must(self.boss.push(artifacts=lists))
        base = lambda n: n.removesuffix("-again")
        made = self.must(self.boss.assign([{"name": n, "title": title, "for": f"agents/{agent}", "scope": "shop", "needs_playbook": demand, "inputs": [{"key": f"shop/lists/{base(n)}"}, *({"key": k} for k in reads)],
                                            "goal": f"{goal} Write only the number into the document shop/results/{n}.{NOBODY}{more}"} for n, (title, goal, _, demand) in tasks.items()]))
        return dict(zip(tasks, made["tasks"]))

    def pull(self, agent, name, key):
        folder, instance = self.place / "work" / name, f"{agent}-{name}"
        folder.parent.mkdir(exist_ok=True)
        env = {"FACTKEEP_STORE": f"http://127.0.0.1:{self.server.port}", "FACTKEEP_KEY": self.keys[agent], "FACTKEEP_INSTANCE": instance, "XDG_CONFIG_HOME": str(folder / ".config")}
        got = subprocess.run([str(self.place / "factkeep"), "pull", key, "--into", str(folder), "--minutes", "240"], env={"PATH": os.environ["PATH"], "HOME": str(self.place), **env}, cwd=self.place, capture_output=True, text=True, timeout=60)
        if got.returncode:
            raise RuntimeError(f"pull {name}: {got.stderr}")
        return folder, env

    def judge(self, name, right, words):
        """Approves or refuses the result of a task. Gives its number."""
        key = f"shop/results/{name}"
        got = self.boss.get(key)
        if not got.ok:
            return None
        said = number(text_of(self.read(), key, got.body["version"]))
        act = {"act": "approve"} if said == right else {"act": "refuse", "text": words}
        self.must(self.boss.team("review", {"key": key, "saw": got.body["version"], **act}))
        return said

    def read(self):
        return check.Check(self.server.store("team"), self.server.files("team"))

    def books(self):
        """The newest version of each playbook: its text, and which habits it holds."""
        found = {}
        for key, rows in self.read().history.items():
            book = check.value(rows[-1], "_playbook")
            if book:
                text = "\n".join(str(v) for v in book.values())
                found[key] = {"text": text, "holds": [k for k in HABITS if holds(text, k)]}
        return found


def text_of(looked, key, version):
    held = looked.history[key][version - 1].fact["value"]
    try:
        text = looked.words(key, version)
    except (KeyError, TypeError):
        text = None
    return text if isinstance(text, str) else json.dumps(held.get("_artifact", {}).get("body", held) if isinstance(held, dict) else held)


LOOKS = re.compile(r"\bfactkeep\b[^\n|;&]*\s(playbooks|find|get|history|explain|check)\b")


def session(shop, agent, name, key, out, how, pulled=None):
    begun = {"task": name, "ended": "", "failed": True, "usd": 0, "tokens": 0, "calls": 0, "seconds": 0, "tainted": "", "looked": False}
    try:
        folder, env = pulled or shop.pull(agent, name, key)
        got = agents.start(list(how["claude"]), PROMPT, folder, shop.place, SCHEMA, how["model"], how["budget"], how["timeout"], out / f"{name}.jsonl", extra_env={**env, **how["env"]}, local=True)
        shutil.rmtree(folder)  # all that counts is in the store, and nobody may find it here
        looked = any(LOOKS.search(command) for command in commands(out / f"{name}.jsonl"))
        return {**begun, **{k: got[k] for k in ("ended", "failed", "usd", "tokens", "calls", "seconds", "tainted", "says", "models", "token_kinds")}, "looked": looked}
    except Exception as error:  # a fault of the harness must be seen, and must not stop the others
        return {**begun, "ended": f"the harness failed: {error}"}


def commands(transcript):
    for line in transcript.read_text().splitlines():
        try:
            event = json.loads(line)
        except ValueError:
            continue
        message = event.get("message") if isinstance(event, dict) else None
        for part in (message.get("content") if isinstance(message, dict) else None) or []:
            if isinstance(part, dict) and part.get("type") == "tool_use":
                yield str(part.get("input", {}).get("command", ""))


# ---------- the two rounds


def first_round(shop, tasks, notes, out, how):
    """One task after the other, each judged at once, and a correction for each that was wrong."""
    out.mkdir(parents=True)
    said, sessions, numbers = [], [], {}
    reads, more = (("shop/notes",), KEEP) if notes else ((), "")
    if notes:
        shop.must(shop.boss.push(artifacts=[shop.boss.words("shop/notes", "# Notes of the clerk\n\nNothing yet.\n")]))
    for name, t in tasks.items():
        words = HABITS[t["kind"]][0] if t["kind"] in HABITS else "The number is wrong."
        for this, title, goal, demand in ((name, t["title"], t["goal"], False), (f"{name}-again", f"Correct: {t['title']}", f"{t['goal']} This was done before, and a person did not accept the number: \"{words}\" Work it out again.", not notes)):
            key = shop.ask("clerk", {this: (title, goal, t, demand)}, more, reads)[this]
            sessions.append(session(shop, "clerk", this, key, out, how))
            numbers[this] = shop.judge(this, t["right"], words)
            if numbers[this] == t["right"]:
                break
            if this == name and t["kind"] in HABITS:
                said.append(t["kind"])
    looked = shop.read()
    page = text_of(looked, "shop/notes", len(looked.history["shop/notes"])) if notes else ""
    pieces = re.split(r"\n\s*\n|\n(?=\s*(?:[-*#]|\d+\.)\s)", page)
    books = shop.books()  # with `notes` there should be none, and `report` says so if there are
    right = {k for k in HABITS if any(holds(p, k) for p in pieces)} if notes else {k for b in books.values() for k in b["holds"]}
    return {"said": said, "written": sorted(right & set(said)), "books": books, "notes": page, "numbers": numbers, "sessions": sessions}


def second_round(shop, arm, tasks, first, out, how):
    """All tasks are pulled before the first session starts, and judged after the last one."""
    out.mkdir(parents=True)
    agent = "clerk" if arm == "playbooks" else "newcomer"
    reads, more = (("shop/notes",), READ) if arm == "notes" else ((), "")
    keys = shop.ask(agent, {n: (t["title"], t["goal"], t, False) for n, t in tasks.items()}, more, reads)
    pulled = {n: shop.pull(agent, n, k) for n, k in keys.items()}
    with ThreadPoolExecutor(CROWD) as pool:
        sessions = list(pool.map(lambda n: session(shop, agent, n, keys[n], out, how, pulled[n]), tasks))
    items = {}
    for name, t in tasks.items():
        words = HABITS[t["kind"]][0] if t["kind"] in HABITS else "The number is wrong."
        items[name] = {"kind": t["kind"], "wanted": t["right"], "number": shop.judge(name, t["right"], words)}
    looked, after = shop.read(), shop.must(shop.boss.team("playbooks", {}))["playbooks"]
    for name, one in items.items():
        t, given = tasks[name], (check.value(looked.tasks[keys[name]][-1], "_task").get("playbooks") or {})
        fits = {k for k, b in first["books"].items() if one["kind"] in b["holds"]}
        one["right"] = one["number"] == one["wanted"]
        one["handed_in"] = f"shop/results/{name}" in looked.history
        one["given"] = [g["key"] for g in given.get("given", [])]
        one["used"] = [u["key"] for u in given.get("used", [])]
        one["came"], one["named"] = bool(fits & set(one["given"])), bool(fits & set(one["used"]))
        one["followed"] = one["came"] and one["right"]
        one["misused"] = one["kind"] in ALIKE and one["number"] == t["slip"]
    judged = {b["key"]: b["judged"] for b in after}
    return {"items": items, "sessions": sessions, "books": len(first["books"]), "untried": sorted(k for k in first["books"] if not judged.get(k)) if arm == "playbooks" else []}


def run(seed, out, model, claude=("claude",), extra_env=None, budget=0.6, timeout=420):
    out = Path(out).resolve()
    out.mkdir(parents=True)
    how = {"model": model, "claude": claude, "env": extra_env or {}, "budget": budget, "timeout": timeout}
    one, two = world(seed)
    order = ARMS[seed % 3:] + ARMS[:seed % 3]
    place = lambda what: Path(tempfile.mkdtemp(prefix=f"shop-{what}-")).resolve()
    opened, shops, firsts, results = [], {}, {}, {}

    def begin(arm):
        """The first round of an arm. `playbooks` and `none` share one, and part after it."""
        if arm in shops:
            return
        shop = Shop(place("a"))
        opened.append(shop)
        found = first_round(shop, one, arm == "notes", out / ("first-notes" if arm == "notes" else "first-shared"), how)
        if arm == "notes":
            shops[arm], firsts[arm] = shop, found
            return
        other = shop.split(place("b"))
        opened.append(other)
        shops.update(playbooks=shop, none=other)
        firsts.update(playbooks=found, none=found)

    try:
        for arm in order:
            begin(arm)
            begun, load = time.monotonic(), os.getloadavg()
            got = second_round(shops[arm], arm, two, firsts[arm], out / arm, how)
            total = lambda of, what: round(sum(s[what] for s in of), 4)
            results[arm] = {"arm": arm, "seed": seed, "model": model, "place": order.index(arm) + 1, "seconds": round(time.monotonic() - begun), "load": [round(x, 1) for x in (load[0], *os.getloadavg()[:2])],
                            **got, "tokens": total(got["sessions"], "tokens"), "usd": total(got["sessions"], "usd"), "first": {**firsts[arm], "tokens": total(firsts[arm]["sessions"], "tokens"), "usd": total(firsts[arm]["sessions"], "usd")}}
            (out / f"{arm}.json").write_text(json.dumps(results[arm], indent=1))
    finally:
        for shop in opened:
            shop.close()
            shutil.rmtree(shop.place, ignore_errors=True)
    return results


# ---------- the words


def part(r, kinds):
    of = [i for i in r["items"].values() if i["kind"] in kinds]
    return sum(i["right"] for i in of), len(of)


def points(r, kinds=tuple(KINDS)):
    right, of = part(r, kinds)
    return 100 * right / of


def between(apart):
    """The mean, and a 95% interval from whole seeds drawn again and again."""
    rng = random.Random(1)
    means = sorted(statistics.mean(rng.choices(apart, k=len(apart))) for _ in range(20000))
    return statistics.mean(apart), means[500], means[19499]


def verdict(runs):
    """Gives the words of RULES.md: {(arm, seed): result}."""
    seeds = sorted({s for _, s in runs})
    if any((a, s) not in runs for a in ARMS for s in seeds):
        raise SystemExit("a seed lacks an arm")
    if broken := [f"{a} {s}: {x['ended']}" for (a, s), r in runs.items() for x in r["sessions"] + r["first"]["sessions"] if x["ended"].startswith("the harness failed")]:
        raise SystemExit("The harness failed, so these runs give no verdict:\n" + "\n".join(broken))
    apart = lambda other: between([points(runs["playbooks", s]) - points(runs[other, s]) for s in seeds])
    gain, over = apart("none"), apart("notes")
    others = (*ALIKE, *PLAIN)
    right = {a: sum(part(runs[a, s], others)[0] for s in seeds) for a in ARMS}
    of = sum(part(runs["none", s], others)[1] for s in seeds)
    tokens = {a: sum(runs[a, s]["tokens"] for s in seeds) for a in ARMS}
    harm = right["none"] - right["playbooks"] >= 6
    dear = tokens["playbooks"] * 10 > tokens["none"] * 11
    more = 100 * (tokens["playbooks"] / tokens["none"] - 1) if tokens["none"] else 0
    said = "In a test with tasks that repeat, "
    if gain[2] < 0:
        words = [said + "agents did worse with the playbooks that they had written themselves."]
    elif gain[0] >= 10 and gain[1] > 0 and not harm and not dear:
        words = [said + "agents did better on the second round with the playbooks that they had written themselves."]
    elif gain[0] >= 10 and gain[1] > 0:
        words = [said + f"agents did better with their own playbooks, but it had a price: {more:+.0f}% tokens, and {of - right['playbooks']} of {of} look-alike and plain tasks wrong, against {of - right['none']} without playbooks."]
    else:
        words = [said + "we did not show that playbooks help."]
    if over[2] < 0:
        words.append("A plain page of notes did better than playbooks.")
    elif over[0] >= 5 and over[1] > 0:
        words.append("They also did better than with a plain page of notes.")
    else:
        words.append("We did not show that playbooks do better than a plain page of notes.")
    books, untried = (sum(f(runs["playbooks", s]) for s in seeds) for f in (lambda r: r["books"], lambda r: len(r["untried"])))
    if untried:
        words.append(f"{untried} of {books} playbooks were never tried.")
    if statistics.mean(points(runs["none", s], tuple(HABITS)) for s in seeds) >= 95:
        words.append("The agents without playbooks had almost everything right, so this test could not show a gain.")
    told, written = (sum(len(runs["playbooks", s]["first"][k]) for s in seeds) for k in ("said", "written"))
    if written * 2 < told:
        words.append("Most of what could be learned was never written down.")
    return {"seeds": len(seeds), "gain": gain, "over_notes": over, "harm": harm, "right_of_others": right, "others": of, "tokens": tokens, "words": words}


def show(r):
    groups = ", ".join("{} {}/{}".format(name, *part(r, kinds)) for name, kinds in (("habits", HABITS), ("look-alikes", ALIKE), ("plain", PLAIN)))
    items = list(r["items"].values())
    of = [i for i in items if i["kind"] in HABITS]
    f = r["first"]
    print(f"{r['arm']:<10}{r['seed']:<6}{points(r):5.1f} points: {groups}. {r['tokens'] / 1e6:.2f} M tokens, {r['usd']:.2f} USD, {r['seconds'] / 60:.1f} min, load {r['load'][0]} at the start, {r['load'][1]} at the end")
    print(f"{'':16}first round: {len(f['said'])} habits said, {len(f['written'])} written down rightly, {len(f['sessions'])} sessions, {f['tokens'] / 1e6:.2f} M tokens, {f['usd']:.2f} USD")
    if r["arm"] == "playbooks":
        print(f"{'':16}of {len(of)}: came {sum(i['came'] for i in of)}, named {sum(i['named'] for i in of)}, followed {sum(i['followed'] for i in of)}. {len(r['untried'])} of {r['books']} playbooks never tried")
    counts = {"look-alikes done by the wrong habit": sum(i["misused"] for i in items), "sessions that looked into the store": sum(s["looked"] for s in r["sessions"]),
              "without a result": sum(not i["handed_in"] for i in items), "with a result that gives no single number": sum(i["handed_in"] and i["number"] is None for i in items)}
    print(f"{'':16}" + ", ".join(f"{n} {what}" for what, n in counts.items()))
    if r["arm"] == "notes" and f["books"]:
        print(f"{'':16}{len(f['books'])} playbooks written although the task said not to")
    for s in r["sessions"] + f["sessions"]:
        if s["tainted"] or s["failed"] or s["ended"] != "success":
            print(f"{'':16}{s['task']}: {s['tainted'] or s['ended']} {s.get('says', '')[:120]}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parts = parser.add_subparsers(dest="what", required=True)
    one = parts.add_parser("run")
    one.add_argument("--seed", type=int, required=True)
    one.add_argument("--model", required=True)
    one.add_argument("--out", required=True, help="a new folder")
    for name in ("report", "verdict"):
        parts.add_parser(name).add_argument("folders", nargs="+")
    given = parser.parse_args()
    if given.what == "run":
        return [show(r) for r in run(given.seed, given.out, given.model).values()]
    runs = [json.loads((Path(f) / f"{arm}.json").read_text()) for f in given.folders for arm in ARMS]
    if given.what == "report":
        return [show(r) for r in runs]
    print(json.dumps(verdict({(r["arm"], r["seed"]): r for r in runs}), indent=1))


if __name__ == "__main__":
    main()
