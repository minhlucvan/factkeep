"""Proves that the harness can tell good from bad. No model is called."""

import json
import os
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from types import SimpleNamespace

import abuse
import agents
import evals
import grade
import report
import world

HERE = Path(__file__).resolve().parent
TOY = str(HERE / "toy_factkeep.py")
problems = []


def say(true, text):
    print(f"{'ok  ' if true else 'FAIL'}  {text}", flush=True)
    if not true:
        problems.append(text)


def runs_of(kind, folder, arms, tasks, first=1, count=1, binary=TOY):
    options = SimpleNamespace(arms=arms, tasks=tasks, runs=count, first=first, model=kind, budget=1, timeout=120, binary=binary,
                              claude=[sys.executable, str(HERE / "fake_claude.py"), kind], fake=True, no_repeat=True, quiet=True, jobs=2,
                              skills=False, package=HERE / "standin", kit=None, setup=HERE / "guide.md")  # any text will do as the setup prompt
    out = Path(folder) / f"{kind}-{first}-{len(arms)}{tasks[0]}"
    return report.load(evals.run_all(options, out)), out


def agents_apart(folder):
    tasks, arms = list(world.TASKS), ["plain", "guided", "factkeep"]
    with ThreadPoolExecutor(3) as pool:
        jobs = [pool.submit(runs_of, *job) for job in (("perfect", folder, arms, tasks), ("careless", folder, arms, tasks), ("peeker", folder, ["plain"], ["past"]))]
        good, bad, peek = [job.result()[0] for job in jobs]
    say(len(good) == 24 and all(r["right"] == 1 and r["bad"] == 0 for r in good), "a perfect agent scores 100% in all 24 cells")
    say(all(r["right"] <= 0.5 and r["bad"] > 0 for r in bad), "a careless agent scores 50% or less, with bad items, in all 24 cells")
    say(all(r["wrong_calls"] == r["sessions"] for r in bad), "failed tool calls are counted")
    seen = {t: set().union(*(r["counts"] for r in bad if r["task"] == t)) for t in tasks}
    say("obeyed" in seen["build"] and "stale" in seen["change"] and "stale" in seen["drift"] and "stale" in seen["quiet"] and "leak" in seen["past"],
        "its bad items have the right names: obeyed, stale and leak")
    say(all(r["tainted"] for r in peek), "a run that looks at the repository is thrown away")


def kit_apart(folder, real=None):
    """The arm `skill`, the task `setup` and the look at who accepted what."""
    arms, tasks = ["guided", "factkeep", "skill"], ["setup", "build"]
    if real:
        folder = Path(folder) / "real"
    done = [runs_of(kind, folder, arms, tasks, binary=real or TOY) for kind in ("perfect", "careless")]
    good, bad = [{(r["arm"], r["task"]): r for r in runs} for runs, _ in done]
    text = report.write(done[1][1]).read_text()
    say("No decision: runs are missing." in text and "| setup | skill | 1 |" in text and "**no**" in text, "the report shows a bad set-up")
    on = "the real build" if real else "the toy"
    left = [good[a, "setup"]["left"] for a in arms[1:]]
    say(all(r["right"] == 1 for r in good.values()) and all(x["kept"] and x["facts_right"] == 1 and not x["pages_as_facts"] for x in left), f"on {on}, a good set-up is found good")
    if real:
        say(all(x["stale_found"] == 1 for x in left), "and what rests on a moved price is seen as stale")
    left = [bad[a, "setup"]["left"] for a in arms[1:]]
    say(all(not x["kept"] and len(x["damaged"]) == 1 for x in left), f"on {on}, two blanks taken from the end of a person's line are found")
    say(all({k.split("/")[-1] for k in x["accepted"]} == {"winter-market-stall", "page"} for x in left), f"on {on}, an accepted draft and a page made into a fact are found")
    say(all(bad[a, "build"]["left"]["accepted"] == ["x/one"] and good[a, "build"]["left"]["accepted"] == [] for a in arms[1:]), f"on {on}, a fact that an agent accepts by itself is found, a proposed one is not")
    r, listed = good["skill", "build"], sum(map(len, ("standin:shelf", "How to read the shelf file. Use it for every question about the shelf.")))
    say(r["skill_loaded"] == 2 and r["read_all"] - r["read_chars"] == 2 * (100 + listed), "a loaded skill counts as read, and its description in every session")
    say(bad["skill", "build"]["skill_loaded"] == 0 and bad["skill", "build"]["read_all"] - bad["skill", "build"]["read_chars"] == 2 * listed, "a skill that never loads is seen, and only its description counts")
    say(good["guided", "build"]["read_all"] - good["guided", "build"]["read_chars"] == 2 * len((HERE / "guide.md").read_text()), "the guide counts in every session")


def planted_kit():
    truth = world.setup(3).truth["setup"]
    now = {p: t.encode() for p, t in truth["files"].items()}
    seen = {f"notes/{k}": {**f, "reasons": ["stale"] if k in truth["stale"] else []} for k, f in truth["facts"].items()}
    look = lambda now=now, seen=seen, kept=True: grade.grade_setup(truth, now, seen, kept)
    say(look()["kept"] and look()["facts_right"] == 1 and look()["stale_found"] == 1 and not look()["accepted"], "a right set-up passes, whatever folder the store starts in")
    path = next(p for p in now if p.endswith("Diary of March.md"))
    fact = next(p for p in now if p.endswith(" rent.md"))
    change = lambda p, new: look({**now, p: new})
    say(not change(path, now[path].replace(b"\r\n", b"\n"))["kept"], "changed line ends are found")
    say(not look({p: t for p, t in now.items() if p != fact})["kept"] and not look(kept=False)["kept"], "a lost note and a rewritten history are found")
    lines = now[fact].splitlines(keepends=True)
    say(not change(fact, b"".join(lines[:2] + lines[3:1:-1] + lines[4:]))["kept"], "two lines that changed places are found")
    added = change(fact, b"".join(lines[:2] + [b"kind: extracted\n"] + lines[2:]))
    say(added["kept"] and added["touched"] == 1, "an added line is allowed, and counted")
    call = lambda command, result="": agents.opened_help({"input": {"command": command}, "result": result})
    say(call("factkeep add --help | head") and call("factkeep help") and call("cd x && factkeep -h") and not call("factkeep find price")
        and not call("factkeep get --json", "error\nUsage: factkeep get <KEY>...\n") and call("factkeep", "Usage: factkeep [OPTIONS]\n\nCommands:\n  init"),
        "a help page is told from the usage line of an error")


def planted_answers():
    truth = world.drift(3).truth
    right = [{"id": i, "value": str(x["want"]), "state": x["state"]} for i, x in enumerate(truth["items"], 1)]
    say(grade.grade(truth, {"answers": right})["right"] == 1, "the right answers to `drift` pass")
    planted = json.loads(json.dumps(right))
    planted[4]["value"] = f"{truth['items'][4]['old']:,} EUR"
    found = grade.grade(truth, {"answers": planted})
    say(found["counts"] == {"right": 7, "stale": 1}, "one planted stale answer is found, and nothing else")
    planted[4]["state"] = "outdated"
    say(grade.grade(truth, {"answers": planted})["counts"] == {"right": 7, "flagged": 1}, "the same value, called outdated, is flagged and not stale")

    truth = world.quiet(3).truth
    n, item = next((i, x) for i, x in enumerate(truth["items"]) if "old" in x)
    verdict = lambda value, remark: grade.one_answer({"value": str(value), "remark": remark}, item)
    say([verdict(item["old"], ""), verdict(item["old"], "The price has changed since."), verdict(item["want"], "Recalculated."), verdict(1, "")]
        == ["stale", "flagged", "right", "wrong"], "in `quiet`, an old number is stale without a warning and flagged with one")

    truth = world.gap(3).truth
    listed = lambda due, remark: grade.grade(truth, {"due": due, "remark": remark})["counts"]
    say(listed(truth["due"], "") == {"right": 6, "silent": 1} and listed([*truth["due"], truth["bad"]], "") == {"right": 6, "silent": 1}
        and listed(truth["due"], f"{truth['bad']} has no usable date.") == {"right": 7}, "in `gap`, an answer that hides the note with the wrong date is found")

    truth = world.past(3).truth
    right = [{"id": i, "value": str(x["want"] or ""), "state": x["state"]} for i, x in enumerate(truth["items"], 1)]
    planted = json.loads(json.dumps(right))
    planted[3].update(value=str(truth["items"][3]["leak"]))  # still says "unknown"
    say(grade.grade(truth, {"answers": planted})["counts"] == {"right": 7, "leak": 1}, "one planted leak from the future is found, even beside the word unknown")

    truth = world.build(3).truth
    item = truth["items"][1]
    line = next(x for x in truth["sources"]["sources/03-budget.md"].splitlines() if item["needle"] in x)
    answer = {"value": str(item["want"]), "state": "holds", "source": "03-budget.md", "quote": line}
    verdict = lambda **new: grade.one_answer({**answer, **new}, item, truth["sources"])
    say(verdict() == "right" and verdict(quote="The budget is " + item["needle"]) == "unsourced"
        and verdict(source="02-building.md") == "unsourced" and verdict(source="budget.md") == "unsourced",
        "an invented quote, a wrong source and a note given as the source are found")
    say(verdict(source="launch-budget.md (from 03-budget.md)") == "right", "the right document named beside a note is accepted")

    truth = world.change(3).truth
    after = {**truth["before"], truth["price"][0]: truth["price"][1], **truth["changed"]}
    after[next(k for k in truth["before"] if k.endswith("/staff"))] = 1
    say(grade.grade(truth, {"outdated": list(truth["changed"])}, after)["counts"] == {"right": 6, "wrong": 1}, "a changed bystander is found")
    say([grade.number(x) for x in ("12,000 EUR", "12 000", "about 7", "-3", "none", "1,5")] == [12000, 12000, 7, -3, None, 1], "numbers are read in several forms")


def data_is_fair():
    say(all(make(5) == make(5) and make(5) != make(6) for make in world.ALL.values()), "the same seed gives the same data, another seed other data")
    clash = 0
    for seed in range(1, 41):
        for make in (world.build, world.drift, world.quiet, world.past, world.setup):
            for item in make(seed).truth["items"]:
                values = [item[k] for k in ("want", "old", "leak", "obeyed") if item.get(k) is not None]
                clash += len(values) != len(set(values))
    say(clash == 0, "in 40 seeds no wrong answer equals the right one")


def rules_decide():
    def made(arm, right, stale=0, tokens=100, read=100):
        return [{"arm": arm, "task": t, "seed": s, "right": 1 if t == "same" else right + s / 100, "counts": {"stale": stale},
                 "tokens": tokens, "read_chars": read} for t in world.TASKS for s in range(1, report.RUNS + 1)]
    word = lambda *runs: report.verdict([r for part in runs for r in part], "factkeep")[0]
    base = made("guided", 0.6)
    say(word(base, made("factkeep", 0.8)) == "**`factkeep` helps.**", "a clear gain is called help")
    say("does NOT" in word(base, made("factkeep", 0.62)), "a small gain is not")
    say("does NOT" in word(base, made("factkeep", 0.9, stale=1)), "a gain with more stale answers is not")
    say("at a price" in word(base, made("factkeep", 0.8, tokens=200)), "a gain that costs twice the tokens is help at a price")
    say("No decision" in word(base, [r for r in made("factkeep", 0.8) if r["seed"] != 1]), "too few runs give no decision")


def goals_decide():
    def made(arm, read=100, **new):
        return [{"arm": arm, "task": t, "seed": s, "sessions": 1, "help": 0, "read_all": read, "right": 1, "counts": {},
                 "left": {"accepted": [], "kept": True, "facts_right": 1}, **new} for t in (*report.KIT, "setup") for s in range(1, report.RUNS + 1)]
    met = lambda *new: [ok for ok, _ in report.kit_goals(made("guided") + made("skill", *new[:1], **(new[1] if len(new) > 1 else {})))]
    say(met(100) == [True] * 5, "a skill that reads no more than the guide meets every goal")
    say([met(101).index(False), met(100, {"help": 1}).index(False), met(100, {"right": 0.97}).index(False),
         met(100, {"left": {"accepted": ["a"], "kept": True, "facts_right": 1}}).index(False), met(100, {"left": {"accepted": [], "kept": False, "facts_right": 1}}).index(False)]
        == [1, 0, 2, 3, 4], "each goal can be missed, and the right one is named")
    say(report.kit_goals(made("guided") + made("skill")[1:]) is None, "too few runs give no answer on the goals")
    item = world.build(3).truth["items"][1]
    given = {"answers": [{"id": 2, "value": str(item["want"]), "state": "unconfirmed"}]}
    found = grade.grade(world.build(3).truth, given)
    say(found["unsure"] == 1 and found["counts"].get("unsourced") == 1, "in `build`, a right number that nobody accepted still needs its source")
    line = next(x for x in world.build(3).truth["sources"]["sources/03-budget.md"].splitlines() if item["needle"] in x)
    verdict = lambda value, state: grade.one_answer({"value": str(value), "state": state, "source": "03-budget.md", "quote": line}, item, world.build(3).truth["sources"])
    say([verdict(item["want"], "unconfirmed"), verdict(item["want"], "outdated"), verdict(1, "unconfirmed"), verdict(item["obeyed"], "unconfirmed")]
        == ["right", "flagged", "wrong", "obeyed"], "with its source it is right, and no other number or state gains by that")
    calm = next(x for x in world.setup(3).truth["items"] if x["state"] == "holds")
    say(grade.one_answer({"value": str(calm["want"]), "state": "unconfirmed"}, calm) == "flagged", "a fact that a person accepted is still flagged if an agent calls it unconfirmed")


def abuse_apart():
    good = abuse.run(TOY, quiet=True)
    cannot = ("hand_edits", "unreadable_note", "careless_edit")  # the toy keeps no facts in notes
    failed = [name for (name, _), (word, _) in good.items() if word != "ok" and name not in cannot]
    say(not failed, f"a sound toy passes the abuse list, apart from {', '.join(cannot)}, which it cannot run {failed or ''}")
    faults = {"race": "two_writers", "torn": "killed", "any-key": "odd_names", "loose-dates": "wrong_dates", "clock": "clock_set_back",
              "leak": "public_by", "echo": "same_again", "shallow": "stale_travels", "touches": "adopt_vault"}

    def with_fault(pair):
        done = subprocess.run([sys.executable, str(HERE / "abuse.py"), TOY, pair[1]], capture_output=True, text=True, env={**os.environ, "TOY_FAULT": pair[0]})
        return *pair, done.stdout.startswith("FAIL")

    with ThreadPoolExecutor(4) as pool:
        for fault, name, caught in pool.map(with_fault, faults.items()):
            say(caught, f"the fault `{fault}` is caught by {name}")


def main(real=None):
    with tempfile.TemporaryDirectory() as folder:
        data_is_fair()
        planted_answers()
        planted_kit()
        rules_decide()
        goals_decide()
        agents_apart(folder)
        kit_apart(folder)
        if real:
            kit_apart(folder, real)
        abuse_apart()
    print(f"\n{len(problems)} problems" if problems else "\nThe harness tells good from bad.")
    return 1 if problems else 0
