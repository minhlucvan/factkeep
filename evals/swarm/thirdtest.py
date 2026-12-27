#!/usr/bin/env python3
"""Proves the harness of the third test without a model. It needs FACTKEEP_BIN.

  thirdtest.py [FAULT ...]     sound work and all faults, or only these. `money` is the hard stop
"""

import json
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import purse
import team
import third

KINDS = set(third.SERVER_SHOULD + third.FOLDER_SHOULD)
FAKE = (sys.executable, str(team.HERE / "fake_third.py"))
# what each fault must cost, and whether the lost items are wrong or missing
OWN = {"stale": "old", "draft": "approved", "oldname": "moved", "quotes": "words", "lost": "long", "near": "phrase", "newest": "between"}  # each touches one kind, so `each` turns all on in one run
FAULTS = {"": (set(), ""), "each": (set(OWN.values()), ""), "wrong": (KINDS - {"long", "moved"}, "bad"), "unmarked": (KINDS - {"long"}, "missing"), "place": (KINDS - {"long"}, "missing"), **{f: ({k}, "") for f, k in OWN.items()}}


class Small(third.Third):
    size = {"pages": 200, "papers": 20}


def judged(arm, fault):
    wanted, how = FAULTS[fault]
    r = team.run(arm, 2901, Path(tempfile.mkdtemp()) / "out", "", claude=FAKE, extra_env={"FAKE_FAULT": fault, "FAKE_SLOW": "2" if fault in ("lost", "each") else "0.2"}, limit=240, test=Small if fault else third.Third)
    short = {k for k in r["of"] if r["right"][k] < r["of"][k]}
    good = short == wanted and len(r["out"]["done"]) == 40 and third.unreal(r) is None and all(n == 10 for n in r["of"].values())
    good = good and (not how or len(r[how]) > 0 and not r["missing" if how == "bad" else "bad"])
    print(f"{'ok  ' if good else 'FAIL'}  {arm}, {'sound work' if not fault else 'fault `' + fault + '`'}: {sum(r['right'].values())} of 80, short in {sorted(short) or 'nothing'}, {len(r['bad'])} bad, {len(r['missing'])} missing, {r['seconds']} s"
          + ("" if good else "\n      " + "\n      ".join([f"done {len(r['out']['done'])}", str(third.unreal(r)), *r["bad"][:5], *r["missing"][:5]])), flush=True)
    return not good


def stops(price, usd, fault, want):
    """The runner itself: it must stop, say why, and never have spent more than the limit."""
    out = Path(tempfile.mkdtemp()) / "test"
    try:
        third.test(out, "", usd, (2901,), claude=FAKE, extra_env={"FAKE_FAULT": fault, "FAKE_PRICE": str(price), "FAKE_SLOW": "0.2"}, limit=240)
        said = "it did not stop"
    except SystemExit as stop:
        said = str(stop)
    spent = json.loads((out / "purse.json").read_text())["done"]
    good = want in said and spent <= usd + 1e-9
    print(f"{'ok  ' if good else 'FAIL'}  {'the money ends' if not fault else 'the account refuses'}: {said[:110]}. Spent {spent:.2f} of {usd}", flush=True)
    return not good


def rules():
    """The purse and the verdict, with made-up numbers."""
    place, wrong = Path(tempfile.mkdtemp()), []
    one = purse.Purse(place / "a", 0.35, 0.10)
    took = [one.take(str(i)) for i in range(4)]
    if took != [True, True, True, False]:
        wrong.append(f"four sessions of 0.10 with 0.35: {took}")
    one.pay("0", 0.01, place / "none", False)
    if not one.take("4"):
        wrong.append("a cheap session must make room for another")
    after = purse.Purse(place / "a", 0.35, 0.10)
    if abs(after.spent() - 0.31) > 1e-9:
        wrong.append(f"after a crash the open sessions count whole: {after.spent()}")
    (place / "t.jsonl").write_text(json.dumps({"type": "assistant", "message": {"id": "1", "model": "claude-haiku-5-5", "usage": {"input_tokens": 100_000, "output_tokens": 20_000}}}) + "\n")
    if abs(purse.seen_cost(place / "t.jsonl") - 0.02) > 1e-9:
        wrong.append(f"the price of a killed session: {purse.seen_cost(place / 't.jsonl')}")
    session = {"instance": "a", "killed": False, "ended": "success", "failed": False, "tokens": 5, "says": ""}
    run = lambda right, tokens=100, bad=0, **more: {"right": {"x": right}, "of": {"x": 100}, "bad": ["b"] * bad, "tokens": tokens, "sessions": [session], "server_should": [1, 2], "folder_should": [1, 2], **more}
    runs = lambda folder, server: {(a, s): r for s in third.SEEDS for a, r in (("folder", folder), ("server", server))}
    for name, got, words in (("a loss", runs(run(90), run(80)), "did worse"), ("a gain", runs(run(80), run(90)), "did better"), ("the same and cheaper", runs(run(90), run(90, 60)), "as well"), ("the same", runs(run(90), run(90)), "did not show")):
        if words not in (said := third.verdict(got)["words"]) or not said.startswith("In a third test, after two losses"):
            wrong.append(f"{name}: {said}")
    whole = runs(run(90), run(99))
    refused = {**session, "failed": True, "says": "You've hit your weekly limit"}
    for name, broken in (("nine seeds", {k: v for k, v in whole.items() if k[1] != 2010}), ("a stopped run", {**whole, ("server", 2003): run(99, stopped="the money")}), ("refused sessions", {**whole, ("folder", 2004): run(99, sessions=[session, refused])}),
                         ("empty sessions", {**whole, ("folder", 2004): run(99, sessions=[{**session, "tokens": 0}])}), ("a harness that failed", {**whole, ("folder", 2004): run(99, sessions=[{**session, "ended": "the harness failed: x"}])})):
        try:
            wrong.append(f"{name} gave words: {third.verdict(broken)['words']}")
        except SystemExit:
            pass
    a, b = third.world(2001), third.world(2001)
    if a != b or any(len([t for t in third.world(s)["tasks"].values() if t["kind"] == k]) != 5 for s in third.SEEDS for k in KINDS):
        wrong.append("a seed must always give the same 40 tasks, five of each kind")
    print("ok    the purse, the words of the verdict and the seeds" if not wrong else "FAIL  " + "\n      ".join(wrong), flush=True)
    return len(wrong)


def main():
    asked, jobs = sys.argv[1:], []
    jobs += [lambda a=arm, f=fault: judged(a, f) for fault in FAULTS if (fault or "sound") in (asked or ("sound", "each", "wrong", "unmarked", "place")) for arm in ("folder", "server")]
    jobs += [lambda: stops(0.05, 0.60, "", "money"), lambda: stops(0.01, 15, "refused", "refused")] if not asked or "money" in asked else []
    with ThreadPoolExecutor(4) as pool:
        problems = rules() + sum(pool.map(lambda job: job(), jobs))
    print(f"\n{problems} problems" if problems else "\nThe harness of the third test tells good work from bad, and stops in time.")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
