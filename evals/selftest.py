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


def runs_of(kind, folder, arms, tasks, first=1, count=1):
    options = SimpleNamespace(arms=arms, tasks=tasks, runs=count, first=first, model=kind, budget=1, timeout=120, binary=TOY,
                              claude=[sys.executable, str(HERE / "fake_claude.py"), kind], fake=True, no_repeat=True, quiet=True, jobs=2)
    out = Path(folder) / f"{kind}-{first}"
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
    say(all(make(5) == make(5) and make(5) != make(6) for make in world.TASKS.values()), "the same seed gives the same data, another seed other data")
    clash = 0
    for seed in range(1, 41):
        for make in (world.build, world.drift, world.quiet, world.past):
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


def main():
    with tempfile.TemporaryDirectory() as folder:
        data_is_fair()
        planted_answers()
        rules_decide()
        agents_apart(folder)
        abuse_apart()
    print(f"\n{len(problems)} problems" if problems else "\nThe harness tells good from bad.")
    return 1 if problems else 0
