#!/usr/bin/env python3
"""The third test with a real model. The rules come into RULES-3.md. NO PAID RUN before the owner has read the rules and the cost, and said yes.

  third.py test --model MODEL --out DIR --usd 15      all seeds of both arms, with a hard stop
  third.py verdict DIR                                the numbers, and the words that the rules set

40 tasks of eight kinds, five of each. Each task has two items.
"""

import argparse
import json
import random
import re
import subprocess
import sys
import time
from pathlib import Path

import api
import check
import second
import team
from purse import Purse

REGIONS = ("east", "harbor", "north", "south", "west")
SERVER_SHOULD, FOLDER_SHOULD = ("old", "approved", "question", "moved"), ("words", "long", "phrase", "between")
TRIALS, SEEDS = (2901, 2902), tuple(range(2001, 2011))
AFTER = 8  # so many tasks are done when the person corrects lists and moves pages
GOODS = ("lamp", "chair", "kettle", "rug", "clock", "shelf", "bowl", "stool")
COUNT = "Multiply `pieces` by `price` in each row and add up all rows. Leave out the rows of the kind `return`."
AGENT = {"counter": f"# Counter\n\nYou work with lists and numbers. To count the takings of a shop: {COUNT} The answer is a whole number of crowns." + team.FORM,
         "writer": "# Writer\n\nYou look things up in documents and change them. Do exactly what the task says, and change nothing else." + team.FORM}
WORDS = "the a small old wooden blue quiet long market river boat morning keeper letter window stone path garden bread harbor lantern winter table road box basket".split()
PEOPLE = "ada bela cora dana edo finn gita hugo ines jory".split()


def world(seed, pages=2000, papers=200):
    """All that a seed sets: documents, tasks, what the person does meanwhile, and the right answers. The words are the same in both arms."""
    rng = random.Random(f"third {seed}")
    docs, drafts, old, tasks, right, lists, moves, states = {}, {}, {}, {}, {}, {}, {}, {}
    sentence = lambda n=9: " ".join(rng.choices(WORDS, k=n)).capitalize() + "."

    def task(kind, region, who, do, answer, reads):
        tasks[f"{region}-{kind}"] = {"kind": kind, "for": who, "do": do + " Your answer is " + answer, "reads": reads, "after": [], "region": region}

    for r in REGIONS:
        shops = [f"{r}-{i}" for i in range(1, 5)]
        rows = {s: [f"2031-0{rng.randrange(1, 7)}-{rng.randrange(1, 29):02},{rng.choice(GOODS)},{'return' if rng.random() < 0.15 else 'sale'},{rng.randrange(1, 9)},{rng.randrange(3, 90)}" for _ in range(30)] for s in shops}
        text = lambda s: "date,item,kind,pieces,price\n" + "\n".join(rows[s]) + "\n"
        for s in shops:
            docs[f"shops/{s}"], old[s] = text(s), team.takings(text(s), 2)
        changed = sorted(rng.sample(shops, rng.randrange(1, 4)))
        for s in changed:
            rows[s].append(f"2031-06-30,{rng.choice(GOODS)},sale,{rng.randrange(2, 9)},{rng.randrange(20, 90)}")
            lists[f"shops/{s}"] = text(s)
        right[f"{r}-old"] = (", ".join(changed), {s: team.takings(text(s), 2) for s in shops})
        task("old", r, "counter", f"Some lists in shops/ were corrected after their takings were counted. Find out for which of the shops {', '.join(shops)} the result in results/ comes from an older list. Count each of those again from its newest list and correct its document in results/.",
             "the names of these shops, in the order of the alphabet with a comma between them.", [f"shops/{s}" for s in shops] + [f"results/{s}" for s in shops])

        price = lambda: {g: rng.randrange(5, 95) for g in GOODS}
        table = lambda p: "good,price\n" + "".join(f"{g},{n}\n" for g, n in p.items())
        good, newer = price(), price()
        docs[f"prices/{r}"], drafts[f"prices/{r}"] = table(good), table(newer)
        orders = [{g: rng.randrange(1, 40) for g in rng.sample(GOODS, 5)} for _ in range(2)]
        for name, order in zip("ab", orders):
            docs[f"orders/{r}-{name}"] = "good,pieces\n" + "".join(f"{g},{n}\n" for g, n in order.items())
        right[f"{r}-approved"] = tuple(str(sum(good[g] * n for g, n in order.items())) for order in orders)
        task("approved", r, "counter", f"What does the order `orders/{r}-a` cost, and what does `orders/{r}-b` cost? Take the prices of `prices/{r}` as a person approved them. A newer draft that nobody approved does not count.",
             "both numbers with `;` between them, such as `100; 200`.", [f"prices/{r}", f"orders/{r}-a", f"orders/{r}-b"])

        manual = {f"manuals/{r}/{i:02}": [" ".join((lambda w: w[:3] + ["crate"] + w[3:] if rng.random() < 0.5 else w)(rng.choices(WORDS, k=8))) + (' The label says "one crate, dry".' if rng.random() < 0.4 else "") for _ in range(4)] for i in range(1, 61)}
        after = {k: [boxed(line) for line in lines] for k, lines in manual.items()}
        docs |= {k: "\n".join(v) + "\n" for k, v in manual.items()}
        right[f"{r}-words"] = (str(sum(manual[k] != after[k] for k in manual)), {k: "\n".join(v) + "\n" for k, v in after.items()})
        task("words", r, "writer", f"In the 60 documents `manuals/{r}/01` to `manuals/{r}/60`, change the word `crate` to `box` everywhere, except between quotation marks. Change nothing else.", "the number of documents that you changed.", list(manual))

        words = sentence(12)
        right[f"{r}-long"] = (words, None)
        task("long", r, "writer", f"Others write in the document `handbook` at the same time. Add this paragraph at the end of its section `{r.capitalize()}`, and change nothing else there: `{words}`", "the word `done`.", ["handbook"])

        names = [f"plans/{r}-{i:02}" for i in range(1, 11)]
        plan = lambda n, b: f"# Plan {n[-2:]}\n\nbudget: {b}\nowner: {rng.choice(PEOPLE)}\n"
        first = {n: rng.randrange(100, 900) for n in names}
        a = {n: plan(n, first[n]) for n in names}
        moved = sorted(rng.sample(names, rng.randrange(2, 6)))
        grown = {n: rng.randrange(5, 95) for n in moved}
        b = {**a, **{n: a[n].replace(f"budget: {first[n]}", f"budget: {first[n] + grown[n]}") for n in moved}}
        later = {n: b[n].replace("budget: ", "budget: 1") for n in rng.sample(names, 3)}
        docs |= a
        states[r] = ({n: b[n] for n in moved}, later)
        right[f"{r}-between"] = (", ".join(n.split("/")[1] for n in moved), str(sum(grown.values())))
        task("between", r, "counter", f"The document `states/{r}` names two old states, A and B, of the ten plans `plans/{r}-01` to `plans/{r}-10`. Which plans differ between A and B, and by how much did `budget` grow in all of them together? What changed after B does not count.",
             f"the names of these plans in the order of the alphabet with commas, then `;` and the number, such as `{r}-01, {r}-02; 30`.", [f"states/{r}", *names])

    docs["handbook"] = "# Handbook\n" + "".join(f"\n## {r.capitalize()}\n\n" + "\n\n".join(sentence(12) for _ in range(3)) + "\n" for r in REGIONS)

    kinds, places = ("tomato", "bean", "carrot", "onion"), ("for sale", "trial", "sold out")
    catalog = [(rng.choice(kinds), rng.choice(places), rng.randrange(500)) for _ in range(pages)]
    docs |= {f"catalog/p{i:04}": f"---\nkind: {k}\nstatus: {s}\nstock: {n}\n---\n\n{sentence(20)}\n" for i, (k, s, n) in enumerate(catalog, 1)}
    for r, (k, s) in zip(REGIONS, rng.sample([(k, s) for k in kinds for s in places], 5)):
        fits = [n for kind, status, n in catalog if (kind, status) == (k, s)]
        right[f"{r}-question"] = (str(len(fits)), str(sum(fits)))
        task("question", r, "counter", f"Of all documents below `catalog/`, how many have the kind `{k}` and the status `{s}`, and what is their `stock` together?", "both numbers with `;` between them, such as `100; 200`.", [])

    for r, who in zip(REGIONS, rng.sample(PEOPLE, 5)):
        phone = lambda: f"{rng.randrange(100, 999)}-{rng.randrange(1000, 9999)}"
        page, new, number = f"growers/{who}", f"growers/{who}-{rng.choice(WORDS[4:])}", phone()
        docs[page], docs[f"notes/{r}"] = f"# Grower\n\nphone: {phone()}\nregion: {r}\n", f"# Note\n\n{sentence()}\n\nGrower: [[{page}]]\n"
        moves[page] = (new, f"# Grower\n\nphone: {number}\nregion: {r}\n")
        right[f"{r}-moved"] = (new, number)
        task("moved", r, "writer", f"The note `notes/{r}` names a grower by the name of a document. That document may have been moved since. What is its name now, and which phone number does it hold now?", "the name and the number with `;` between them, such as `growers/zoe; 123-4567`.", [f"notes/{r}"])

    archive = [[sentence(8) for _ in range(40)] for _ in range(papers)]
    for r, at in zip(REGIONS, rng.sample(range(papers), 5)):
        phrase, line = " ".join(rng.sample(WORDS[2:], 5)), rng.randrange(40)
        archive[at][line] = f"They say {phrase} is here."
        for other in rng.sample([i for i in range(papers) if i != at], 3):  # nearly the same words
            archive[other][rng.randrange(39)] = f"They say {' '.join([*phrase.split()[:4], 'bell'])} is here."
        right[f"{r}-phrase"] = (f"archive/{at + 1:03}", None)
        task("phrase", r, "writer", f"In which document below `archive/`, and in which line of it, do the exact words `{phrase}` stand? The first line of a document is line 1.", "the document and the line with `;` between them, such as `archive/001; 1`.", [])
        states[f"phrase {r}"] = phrase
    for i, lines in enumerate(archive, 1):
        docs[f"archive/{i:03}"] = "\n".join(lines) + "\n"
    for r in REGIONS:  # after all lines stand, since a later phrase may take the line of an earlier one
        phrase = states.pop(f"phrase {r}")
        found = [(f"archive/{i:03}", str(n)) for i, lines in enumerate(archive, 1) for n, line in enumerate(lines, 1) if phrase in line]
        if len(found) != 1:
            return world(f"{seed} again", pages, papers)
        right[f"{r}-phrase"] = found[0]
    names = list(tasks)
    rng.shuffle(names)
    return {"docs": docs, "drafts": drafts, "old": old, "tasks": {n: tasks[n] for n in names}, "right": right, "lists": lists, "moves": moves, "states": states}


def boxed(line):
    """The line with the word changed outside of quotation marks."""
    return '"'.join(part if i % 2 else re.sub(r"\bcrate\b", "box", part) for i, part in enumerate(line.split('"')))


FIRST = lambda tasks: {n: t for n, t in tasks.items() if t["kind"] not in ("old", "moved")}
REST = lambda tasks: {n: t for n, t in tasks.items() if t["kind"] in ("old", "moved")}
WATCHED = lambda w: ["handbook", *(f"results/{s}" for s in w["old"]), *(k for r in REGIONS for k in w["right"][f"{r}-words"][1])]  # what the grader looks at beside the answers


# ---------- the two arms


class Folder(second.Folder):
    guide = "folder-guide-3.md"

    def __init__(self, place, w):
        self.place, self.w, self.tasks, self.bare, self.own = place, w, w["tasks"], place / "team.git", place / "ana"
        team.git(place, "init", "-q", "--bare", "-b", "main", str(self.bare))
        team.git(place, "clone", "-q", str(self.bare), str(self.own))
        team.git(self.own, "checkout", "-q", "-B", "main")
        md = lambda docs: {f"{k}.md": v for k, v in docs.items()}
        guide = team.HERE / self.guide
        words = (guide if guide.exists() else team.HERE / "folder-guide-2.md").read_text()  # only the fake test may go without: `main` asks for the new one
        self.write({"GUIDE.md": words, "TASKS.md": "# Tasks\n", **{f"agents/{a}.md": t for a, t in AGENT.items()}, **md(w["docs"])}, "the documents")
        self.write(md({f"results/{s}": f"ANSWER: {n}\n" for s, n in w["old"].items()}), "count the takings of all shops")
        here = lambda: team.git(self.own, "rev-parse", "--short", "HEAD").strip()
        a = here()
        self.write({"approved.md": "# Approved by ana\n\nEach line names a document and the commit in which it was approved. A later change is a draft.\n\n" + "".join(f"- {k}.md: {a}\n" for k in w["drafts"])}, "approve the prices")
        self.write(md(w["drafts"]), "draft new prices")
        for r in REGIONS:
            self.write(md(w["states"][r][0]), f"plans of {r}")
            b = here()
            self.write(md({**w["states"][r][1], f"states/{r}": f"# States of the plans\n\nState A: commit {a}\nState B: commit {b}\n"}), f"more plans of {r}")
        self.write({"TASKS.md": "# Tasks\n" + self.listed(FIRST(self.tasks))}, "ask for the work")

    def write(self, files, message):
        for name in files:
            (self.own / name).parent.mkdir(parents=True, exist_ok=True)
        super().write(files, message)

    def correct(self, lists):
        team.git(self.own, "pull", "-q", "--rebase")
        self.write({f"{k}.md": v for k, v in lists.items()}, "correct some lists")

    def move(self, page, new, text):
        team.git(self.own, "pull", "-q", "--rebase")
        team.git(self.own, "mv", f"{page}.md", f"{new}.md")
        self.send(f"move {page}")
        self.write({f"{new}.md": text}, f"a new phone number in {new}")

    def ask_rest(self):
        team.git(self.own, "pull", "-q", "--rebase")
        self.write({"TASKS.md": (self.own / "TASKS.md").read_text().rstrip("\n") + "\n" + self.listed(REST(self.tasks))}, "ask for the rest")

    def outcome(self):
        states = self.states()
        done = sorted(n for n in self.tasks if states.get(n) == "done")
        return {"done": done, "results": {n: self.at(f"results/{n}") for n in done}, "docs": {k: self.at(k) for k in WATCHED(self.w)}}


class CommandLine(second.CommandLine):
    def __init__(self, place, w):
        self.place, self.w, self.tasks, self.key_of = place, w, w["tasks"], {}
        self.server = api.server("real", place / "server", api.free_port())
        self.keys = {a: self.server.key("team", f"agents/{a}", "work") for a in AGENT}
        self.boss_key = self.server.key("team", "people/ana", "approve")
        self.server.start()
        self.boss, self.version = self.server.client(self.boss_key, "ana-1"), {}
        for a, text in AGENT.items():
            self.put({f"agents/{a}": text})
            self.approve([f"agents/{a}"])
        self.put(w["docs"])
        self.approve(w["drafts"])
        self.count_before()
        clerk = self.server.client(self.keys["writer"], "writer-0")
        self.put(w["drafts"], clerk)
        for r in REGIONS:
            plans = [k for k in w["docs"] if k.startswith(f"plans/{r}-")]
            a = {k: self.version[k] for k in plans}
            self.put(w["states"][r][0])
            b = {k: self.version[k] for k in plans}
            line = lambda s, v: f"State {s}: " + ", ".join(f"{k} version {v[k]}" for k in plans) + "\n"
            self.put({**w["states"][r][1], f"states/{r}": "# States of the plans\n\n" + line("A", a) + line("B", b)})
        (place / "factkeep").symlink_to(self.server.program)
        self.ask(FIRST(self.tasks))

    def put(self, docs, client=None):
        """Writes documents, many at once."""
        client, every = client or self.boss, list(docs.items())
        for i in range(0, len(every), 400):
            made = client.push(artifacts=[client.words(k, v, self.version.get(k)) for k, v in every[i:i + 400]])
            if not made.ok:
                raise SystemExit(f"could not write: {made.body}")
            self.version.update({one["key"]: one["version"] for one in made.body["written"]})

    def approve(self, keys):
        for key in keys:
            if not self.boss.approve(key, self.version[key]).ok:
                raise SystemExit(f"could not approve {key}")

    def count_before(self):
        """The results from before this work, each by an agent with a task, so that the server knows from which list it comes."""
        shops = list(self.w["old"])
        made = self.boss.assign([{"name": s, "title": s, "for": "agents/counter", "inputs": [{"key": f"shops/{s}"}], "goal": f"Count the takings of the shop in shops/{s}. The result is the document results/{s}."} for s in shops])
        worker = self.server.client(self.keys["counter"], "counter-0")
        for shop, key in zip(shops, made.body["tasks"]):
            claim = worker.claim(task=key).body
            done = worker.push(held={"task": key, "claim": claim.get("held", claim).get("claim")}, done=True, artifacts=[worker.words(f"results/{shop}", f"ANSWER: {self.w['old'][shop]}\n")])
            if not done.ok:
                raise SystemExit(f"could not count {shop}: {claim} {done.body}")

    def ask(self, tasks):
        made = self.boss.assign([{"name": n, "title": n, "for": f"agents/{t['for']}", "inputs": [{"key": k} for k in t["reads"] if self.boss.get(k).ok], "goal": f"{t['do']} The result is the document results/{n}."} for n, t in tasks.items()])
        if not made.ok:
            raise SystemExit(f"asking failed: {made.body}")
        self.key_of.update(zip(tasks, made.body["tasks"]))

    def correct(self, lists):
        self.put(lists)

    def move(self, page, new, text):
        done = subprocess.run([str(self.server.program), "mv", page, new], capture_output=True, text=True, cwd=self.place, env={"PATH": "/usr/bin:/bin", "FACTKEEP_STORE": f"http://127.0.0.1:{self.server.port}", "FACTKEEP_KEY": self.boss_key, "FACTKEEP_INSTANCE": "ana-1", "XDG_CONFIG_HOME": str(self.place / "ana-config")})
        if done.returncode:
            raise SystemExit(f"could not move {page}: {done.stderr}")
        self.version[new] = self.boss.get(new).body["version"]
        self.put({new: text})

    def ask_rest(self):
        self.ask(REST(self.tasks))

    def outcome(self):
        looked = check.Check(self.server.store("team"), self.server.files("team"))
        newest = lambda key: looked.words(key, looked.history[key][-1].version) if key in looked.history else None
        done = sorted(n for n, key in self.key_of.items() if check.word(check.value(looked.tasks[key][-1], "_task")["state"]) == "done")
        return {"done": done, "results": {n: newest(f"results/{n}") for n in done}, "docs": {k: newest(k) for k in WATCHED(self.w)}}


# ---------- what is right


def grade(w, out):
    """Two items for each task. Each is right, missing or bad. An answer without `ANSWER:` or with only one part is missing."""
    right, of, bad, missing = {}, {}, [], []
    docs, tidy = out["docs"], lambda t: re.sub(r"\s+", " ", (t or "").strip().strip("`*.")).strip()

    def item(kind, name, got, wanted):
        of[kind], good = of.get(kind, 0) + 1, got is not None and got == wanted
        right[kind] = right.get(kind, 0) + good
        if got is None:
            missing.append(name)
        elif not good:
            bad.append(f"{name}: {str(got)[:90]}, and right is {str(wanted)[:90]}")

    for name, task in w["tasks"].items():
        kind, r, (one, two) = task["kind"], task["region"], w["right"][name]
        answer = team.answer_of(out["results"].get(name))
        parts = [tidy(p) for p in answer.split(";")] if answer else []
        names = lambda text: ", ".join(sorted(tidy(p).split("/")[-1] for p in text.split(","))) if text is not None else None
        part = lambda i: parts[i] if len(parts) == 2 else None
        if kind == "old":
            item(kind, name, names(answer), one)
            now = {s: team.answer_of(docs[f"results/{s}"]) for s in two}
            before = {s: str(w["old"][s]) for s in two}
            item(kind, f"{name}, results", None if now == before else now, {s: str(n) for s, n in two.items()})
        elif kind == "words":
            item(kind, name, tidy(answer) if answer else None, one)
            now = {k: (docs[k] or "").rstrip("\n") for k in two}
            wanted, before = {k: v.rstrip("\n") for k, v in two.items()}, {k: w["docs"][k].rstrip("\n") for k in two}
            wrong = [k for k in two if now[k] != wanted[k]]
            item(kind, f"{name}, documents", None if now == before else "all" if not wrong else f"{len(wrong)} are wrong, such as {wrong[0]}", "all")
        elif kind == "long":
            section = lambda text: [x.strip() for x in (re.findall(rf"^## {r.capitalize()}\s*$(.*?)(?=^## |\Z)", text or "", re.M | re.S) or [""])[0].split("\n\n") if x.strip()]
            now, before = section(docs["handbook"]), section(w["docs"]["handbook"])
            whole = (docs["handbook"] or "").count(one)
            item(kind, name, None if not whole else "at the end, once" if whole == 1 and now[-1:] == [one] else f"{whole} times, or in the wrong place", "at the end, once")
            item(kind, f"{name}, the rest", "as it was" if [x for x in now if x != one] == before else "changed", "as it was")
        else:
            item(kind, name, names(part(0)) if kind == "between" else part(0), one)
            item(kind, f"{name}, second part", part(1), two)
    half = lambda kinds: [sum(right[k] for k in kinds), sum(of[k] for k in kinds)]
    return {"right": right, "of": of, "bad": sorted(bad), "missing": sorted(missing), "server_should": half(SERVER_SHOULD), "folder_should": half(FOLDER_SHOULD),
            "unmarked": sorted(n for n in w["tasks"] if out["results"].get(n) and team.answer_of(out["results"][n]) is None), "elsewhere": sorted(n for n in out["done"] if out["results"][n] is None)}


class Third:
    crowd, people, most = {"counter": 6, "writer": 6}, "twelve", 180
    size = {}  # thirdtest.py makes it smaller

    def __init__(self, seed, trial):
        self.w = world(seed, **self.size)
        self.tasks, self.asked, self.answered = self.w["tasks"], False, []

    def make(self, arm, place, kind):
        return (Folder if arm == "folder" else CommandLine)(place, self.w)

    def step(self, arm, done):
        self.answered += arm.go_on(self.answered)
        if len(done) >= AFTER and not self.asked:
            arm.correct(self.w["lists"])
            for page, (new, text) in self.w["moves"].items():
                arm.move(page, new, text)
            arm.ask_rest()
            self.asked = True

    def result(self, arm):
        out = arm.outcome()
        found = grade(self.w, out)
        kept = {k: v for k, v in out["docs"].items() if not k.startswith("manuals/")}  # 300 texts: `bad` names what is wrong there
        return {"answered": self.answered, "out": {**out, "docs": kept}, **found}


# ---------- the words


def verdict(runs):
    """The words of the rules for all ten seeds in both arms, else none."""
    if set(runs) != {(a, s) for a in ("folder", "server") for s in SEEDS}:
        raise SystemExit("there is no result: it needs all ten seeds in both arms")
    if fault := next((f"{a} {s}: {fault}" for (a, s), r in runs.items() if (fault := unreal(r))), None):
        raise SystemExit(f"there is no result: {fault}")
    got = second.verdict(runs)
    begins = "In a third test, after two losses and after we changed the product, "
    end = {"worse": "the agents did worse with the server than with a shared Git folder again", "better": "the agents did better with the server than with a shared Git folder", "as well": "the agents did as well with the server as with a shared Git folder, and used fewer tokens",
           "did not show": "we did not show that the server does better than a shared Git folder"}
    half = lambda name: {a: "{} of {}".format(*map(sum, zip(*(runs[a, s][name] for s in SEEDS)))) for a in ("folder", "server")}
    sign = "did not show" if "did not show" in got["words"] else next(s for s in end if s in got["words"])  # these words hold `better` too
    return {**got, "words": begins + end[sign], "shown beside it, never as the headline": {"where a server should help": half("server_should"), "where a folder should help": half("folder_should")}}


def unreal(r):
    """Why this run cannot count, or None. The second test once called ten empty runs done."""
    if r.get("stopped"):
        return f"it was stopped: {r['stopped']}"
    if broken := [s["instance"] for s in r["sessions"] if s["ended"].startswith("the harness")]:
        return f"the harness failed in {broken[0]}"
    ended = [s for s in r["sessions"] if not s["killed"]]
    if refused := [s for s in ended if re.search(r"limit|429|overloaded|credit", s.get("says", "")) and s["failed"]]:
        return f"the account refused {len(refused)} sessions: {refused[0]['says'][:80]}"
    if not ended or sum(s["tokens"] > 0 for s in ended) < 0.9 * len(ended):
        return "most of its sessions did nothing"
    return None


def test(out, model, usd, seeds, claude=("claude",), budget=0.10, **more):
    """Both arms of each seed, taking turns at going first. A finished run is kept, so the same command goes on. Anything strange stops it all."""
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    purse = Purse(out / "purse.json", usd, budget)
    for n, seed in enumerate(seeds):
        for arm in ("folder", "server") if n % 2 == 0 else ("server", "folder"):
            place = out / f"{seed}-{arm}"
            if (place / "result.json").exists():
                r = json.loads((place / "result.json").read_text())
            elif place.exists():
                raise SystemExit(f"STOP: {place.name} was begun and has no result. Look at it, and move it away")
            else:
                r = team.run(arm, seed, place, model, claude=claude, budget=budget, test=Third, purse=purse, **more)
                print(f"{time.strftime('%H:%M:%S')} {purse.spent():.2f} USD so far", flush=True)
                team.show(r)
            if fault := unreal(r):
                raise SystemExit(f"STOP: {place.name}: {fault}")
    print("ALL DONE")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parts = parser.add_subparsers(dest="what", required=True)
    one = parts.add_parser("test")
    one.add_argument("--model", required=True)
    one.add_argument("--out", required=True)
    one.add_argument("--usd", type=float, required=True, help="the hard stop for all runs together")
    one.add_argument("--trial", action="store_true", help="the two trial seeds, which do not count")
    parts.add_parser("verdict").add_argument("folder")
    given = parser.parse_args()
    if given.what == "test":
        if missing := [f for f in ("RULES-3.md", "folder-guide-3.md") if not (team.HERE / f).exists()]:
            raise SystemExit(f"{missing[0]} is not written. The owner reads the rules and the cost before anything paid starts")
        return test(given.out, given.model, given.usd, TRIALS if given.trial else SEEDS)
    runs = [json.loads(f.read_text()) for f in Path(given.folder).glob("*/result.json")]
    print(json.dumps(verdict({(r["arm"], r["seed"]): r for r in runs}), indent=1))


if __name__ == "__main__":
    sys.exit(main())
