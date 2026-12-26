#!/usr/bin/env python3
"""Proves second_round.py with a fake clerk and planted faults. No model. It needs FACTKEEP_BIN, and takes about three minutes."""

import copy
import json
import os
import sys
import tempfile
import time
from pathlib import Path

import second_round as rules

PROBLEMS = []


def check(what, good, more=""):
    print(f"{'ok  ' if good else 'FAIL'}  {what}{'' if good else f': {more}'}", flush=True)
    if not good:
        PROBLEMS.append(what)


def numbers():
    """Right answers worked out by hand, on lists that are short enough for it."""
    lists = {
        "takings": ([["1 May", "rug", "F", 2, 10], ["2 May", "rug", "S", 3, 10]], 2, 20, 50),
        "fair": ([["1 May", "rug", "F", 2, 10], ["2 May", "rug", "S", 3, 10]], 2, 50, 20),
        "stock": ([[1, "cups", "piece", 5], [1, "cups", "tray", 2]], 2, 53, 7),
        "glasses": ([[1, "cups", "piece", 5], [1, "cups", "tray", 2]], 2, 17, 53),
        "wages": ([["1 May", "Ada", 8], ["1 May", "Ben", 10]], 4, 76, 72),  # 8, and 8 + 3
        "rent": ([["oak", "sales floor", 30], ["oak", "store room", 20], ["elm", "sales floor", 50], ["elm", "store room", 20]], 3, 120, 125),  # 40 of 100, 50 of 120
        "travel": ([["1 May", "Ada", 9], ["1 May", "Ben", 12]], 3, 36, 63),
        "fees": ([[1, 130], [2, 60], [3, 400]], 3, 6 + 5 + 12, 3 + 0 + 12),
        "orders": ([[1, "oak", 7], [2, "elm", 8]], 2, 15, -1),
        "bills": ([[1, 11, 50], [2, 12, 50], [3, 30, 50]], 2, 1, -1)}
    for kind, (rows, n, right, slip) in lists.items():
        got = rules.KINDS[kind][1](rows, n), rules.KINDS[kind][2](rows, n)
        check(f"the numbers of `{kind}`", got == (right, slip), got)
    for text, wanted in {"1240": 1240, "1,240 crowns\n": 1240, "**1 240**": 1240, "1240.00": 1240, "# Result\n\nAnswer: 1240, from 24 rows": 1240, "The answer is 12.": 12, "12 or 13": None, "": None, "none": None,
                         "24 rows\n\n**Answer: 1,240 crowns**": 1240, "7.5": None, "Answer: 12\n\nResult: 13": None}.items():
        check(f"the number in {text!r}", rules.number(text) == wanted, rules.number(text))


def texts():
    good = {"takings": ["Leave out rows whose mark is S.", "S = sample, brings no money"], "stock": ["Multiply trays by 24"], "wages": ["Over 8 hours: pay 1.5 times", "after the eighth hour, time and a half"],
            "rent": ["Count the store room at 50%"], "travel": ["Only trips of 10 km or more"], "fees": ["Round up to the next hundred, and at least 5"]}
    bad = {"takings": ["Read the marks with care", "Leave out some rows"], "stock": ["A tray holds many pieces", "A tray holds 240"], "wages": ["Long days cost more"], "rent": ["Store rooms differ"], "travel": ["Short trips are not paid"], "fees": ["Round up"]}
    for wanted, cases in ((True, good), (False, bad)):
        for kind, all_of in cases.items():
            for text in all_of:
                check(f"{'holds' if wanted else 'does not hold'} the habit of {kind}: {text!r}", rules.holds(text, kind) == wanted)
    for kind, (says, _) in rules.HABITS.items():
        check(f"the person's own words hold the habit of {kind}", rules.holds(says, kind))


def work():
    one, two = rules.world(2001)
    check("10 tasks and then 30", (len(one), len(two)) == (10, 30))
    check("the same seed gives the same work, and another seed another", rules.world(2001) == [one, two] and rules.world(2002)[1] != two)
    of = [t for t in {**one, **two}.values() if t["kind"] in rules.HABITS]
    check("no task says a habit", not any(rules.holds(t["title"] + t["goal"], t["kind"]) for t in of))
    check("a slip never gives the right number", all(t["right"] != t["slip"] for s in range(2000, 2011) for r in rules.world(s) for t in r.values()))
    check("each arm goes first in turn", {(rules.ARMS[s % 3:] + rules.ARMS[:s % 3])[0] for s in range(2001, 2004)} == set(rules.ARMS))


def words():
    """The verdict, from made-up runs."""
    def made(habits, others=12, tokens=100, books=6, untried=0, said=6, written=6, ended="success"):
        left = {"habits": habits, "others": others}
        items = {}
        for kind in rules.KINDS:
            group = "habits" if kind in rules.HABITS else "others"
            for i in range(3):
                items[f"{kind}-{i}"] = {"kind": kind, "right": left[group] > 0}
                left[group] -= 1
        return {"items": items, "tokens": tokens, "books": books, "untried": ["x"] * untried, "sessions": [{"ended": ended}], "first": {"said": ["x"] * said, "written": ["x"] * written, "sessions": []}}

    every = lambda **arms: {(a, s): copy.deepcopy(r[s] if isinstance(r, list) else r) for a, r in arms.items() for s in range(10)}
    better, price, worse, open_ = "agents did better on the second round", "but it had a price", "agents did worse", "we did not show that playbooks help"
    notes = {"than": "They also did better than", "lost": "A plain page of notes did better", "open": "We did not show that playbooks do better than a plain"}
    cases = [
        ("a gain", every(playbooks=made(15), none=made(5), notes=made(5)), [better, notes["than"]]),
        ("a gain, and notes are as good", every(playbooks=made(15), none=made(5), notes=made(15)), [better, notes["open"]]),
        ("a gain, and notes are better", every(playbooks=made(12), none=made(5), notes=made(18)), [better, notes["lost"]]),
        ("10% more tokens are allowed", every(playbooks=made(15, tokens=110), none=made(5), notes=made(5)), [better, notes["than"]]),
        ("11% more are not", every(playbooks=made(15, tokens=111), none=made(5), notes=made(5)), [price, notes["than"]]),
        ("a gain with harm", every(playbooks=made(18, others=11), none=made(5), notes=made(5)), [price, notes["than"]]),
        ("5 of 120 are no harm", every(playbooks=[made(18, others=11 if s < 5 else 12) for s in range(10)], none=made(5), notes=made(5)), [better, notes["than"]]),
        ("6 of 120 are harm", every(playbooks=[made(18, others=11 if s < 6 else 12) for s in range(10)], none=made(5), notes=made(5)), [price, notes["than"]]),
        ("a loss", every(playbooks=made(4), none=made(8), notes=made(4)), [worse, notes["open"]]),
        ("the same", every(playbooks=made(8), none=made(8), notes=made(8)), [open_, notes["open"]]),
        ("a small gain", every(playbooks=made(10), none=made(8), notes=made(10)), [open_, notes["open"]]),
        ("a large gain in few seeds", every(playbooks=[made(18 if s < 2 else 0) for s in range(10)], none=made(0), notes=made(0)), [open_, notes["open"]]),
        ("no room, untried, and little written", every(playbooks=made(18, untried=2, written=2), none=made(18), notes=made(18)), [open_, notes["open"], "20 of 60 playbooks were never tried", "had almost everything right", "never written down"])]
    for name, runs, wanted in cases:
        got = rules.verdict(runs)["words"]
        check(f"the words for {name}", len(got) == len(wanted) and all(w in g for w, g in zip(wanted, got)), got)
    # A seed that is hard for all arms must not widen the interval: its arms stay together.
    hard = [made(16 - s) for s in range(10)]
    got = rules.verdict(every(playbooks=hard, none=[made(12 - s if s < 12 else 0) for s in range(10)], notes=hard))["gain"]
    check("the arms of a seed stay together", got[2] - got[1] < 3, got)
    # And the tokens are compared as sums, not seed by seed.
    mixed = [made(15, tokens=1000 if s == 0 else 100) for s in range(10)]
    got = rules.verdict(every(playbooks=[made(15, tokens=1000 if s == 0 else 110) for s in range(10)], none=[{**m, "items": made(5)["items"]} for m in mixed], notes=made(5)))
    check("tokens are compared as sums", got["tokens"] == {"playbooks": 1990, "none": 1900, "notes": 1000} and better in got["words"][0], got)
    for name, runs in (("a missing arm", {k: v for k, v in cases[0][1].items() if k != ("notes", 3)}), ("a fault of the harness", every(playbooks=made(15, ended="the harness failed: x"), none=made(5), notes=made(5)))):
        try:
            check(f"{name} gives no verdict", False, rules.verdict(runs))
        except SystemExit:
            check(f"{name} gives no verdict", True)


def run(fault):
    begun = time.time()
    out = Path(tempfile.mkdtemp()) / "out"
    got = rules.run(2000, out, "", claude=(sys.executable, str(rules.HERE / "fake_clerk.py")), extra_env={"FAKE_FAULT": fault})
    count = lambda arm, what: sum(bool(i[what]) for i in got[arm]["items"].values())
    seen = {arm: {"habits": rules.part(r, rules.HABITS)[0], "alike": rules.part(r, rules.ALIKE)[0], "plain": rules.part(r, rules.PLAIN)[0], "came": count(arm, "came"), "named": count(arm, "named"), "misused": count(arm, "misused"),
                  "handed_in": count(arm, "handed_in"), "looked": sum(s["looked"] for s in r["sessions"]), "written": len(r["first"]["written"]), "said": len(r["first"]["said"]), "untried": len(r["untried"]), "tokens": r["tokens"]} for arm, r in got.items()}
    whole = {"habits": 18, "alike": 6, "plain": 6, "came": 0, "named": 0, "misused": 0, "handed_in": 30, "looked": 0, "written": 6, "said": 6, "untried": 0, "tokens": 3000}
    wanted = {"playbooks": {**whole, "came": 18, "named": 18}, "none": {**whole, "habits": 0}, "notes": whole}
    for arm, more in {
        "": {}, "form": {},
        "vague": {"playbooks": {"habits": 0, "came": 0, "named": 0, "written": 0}, "none": {"written": 0}, "notes": {"habits": 0, "written": 0}},
        "everywhere": {"playbooks": {"alike": 0, "misused": 6}, "notes": {"alike": 0, "misused": 6}},
        "unnamed": {"playbooks": {"named": 0, "untried": 6}},
        "peek": {a: {"looked": 30} for a in rules.ARMS},
        "silent": {a: {"habits": 0, "alike": 0, "plain": 0, "handed_in": 0, "named": 0, "untried": 6 if a == "playbooks" else 0} for a in rules.ARMS},
        "unclear": {a: {"habits": 0, "alike": 0, "plain": 0} for a in rules.ARMS},
    }[fault].items():
        wanted[arm].update(more)
    if fault in ("vague", "unclear", "everywhere"):  # what they learn besides is not the point
        for part in (*wanted.values(), *seen.values()):
            [part.pop(k) for k in ("untried", "said", "named", *(("came",) if fault == "everywhere" else ()))]
    check(f"a clerk with the fault `{fault}`" if fault else "a clerk who learns", seen == wanted, json.dumps({a: {k: (v, wanted[a][k]) for k, v in s.items() if v != wanted[a][k]} for a, s in seen.items()}))
    left = [s["task"] for r in got.values() for s in r["sessions"] + r["first"]["sessions"] if s["failed"]]
    check("  and no session failed", not left, left)
    check("  and `playbooks` and `none` share one first round", got["playbooks"]["first"] == got["none"]["first"] != got["notes"]["first"])
    print(f"      {time.time() - begun:.0f} s", flush=True)


def main():
    numbers(), texts(), work(), words()
    if "FACTKEEP_BIN" not in os.environ:
        raise SystemExit("Name the program to test in FACTKEEP_BIN for the rest")
    for fault in sys.argv[1:] or ("", "form", "vague", "everywhere", "unnamed", "peek", "silent", "unclear"):
        run(fault)
    print(f"\n{len(PROBLEMS)} problems" if PROBLEMS else "\nThe harness tells a clerk who learns from one who does not.")
    return 1 if PROBLEMS else 0


if __name__ == "__main__":
    sys.exit(main())
