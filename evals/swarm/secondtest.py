#!/usr/bin/env python3
"""Proves the harness of the second test with fake workers and planted faults. It needs FACTKEEP_BIN, because the stand-in has no command line.

  secondtest.py [FAULT ...]     all faults, or only these"""

import json
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import second
import team

FAULTS = {"": set(), "wrong": {"counts", "rows"}, "row": {"rows"}, "total": {"total"}, "stale": {"counts", "again"}, "lost": {"rows"}, "place": {"again"}, "leave": set(), "giveback": set()}


def words():
    """The verdict, from made-up runs."""
    run = lambda right, bad=0, tokens=100: {"right": {"x": right}, "of": {"x": 100}, "bad": ["b"] * bad, "tokens": tokens}
    pair = lambda folder, server: second.verdict({(a, s): r for s in range(10) for a, r in (("folder", folder), ("server", server))})
    cases = [("a loss", pair(run(90), run(80)), "worse"), ("more bad items", pair(run(90), run(90, 1)), "worse"), ("a gain", pair(run(80), run(90)), "better"), ("a gain with more bad items", pair(run(80), run(95, 1)), "worse"),
             ("the same and cheaper", pair(run(90), run(90, tokens=60)), "as well"), ("the same", pair(run(90), run(90)), "did not show"), ("a small gain", pair(run(90), run(93)), "did not show")]
    return [(name, got["words"], word) for name, got, word in cases if word not in got["words"]] + ([] if pair(run(99), run(99))["easy"] and not pair(run(90), run(99))["easy"] else ["easy"])


def judged(arm, fault):
    """Runs the work once with this fault, and gives 1 if the harness judges it wrong."""
    wanted, person = FAULTS[fault], ["east-1"] if fault in ("leave", "giveback") and arm == "server" else []
    r = team.run(arm, 1000, Path(tempfile.mkdtemp()) / "out", "", claude=(sys.executable, str(team.HERE / "fake_second.py")), extra_env={"FAKE_FAULT": fault, "FAKE_SLOW": "3" if fault == "lost" else "0.3"}, limit=600 if fault == "leave" else 240, test=second.Second)
    short = {k for k in r["of"] if r["right"][k] < r["of"][k]}
    met = (Path(tempfile.gettempdir()) / r["place"] / "clones/met-another").exists()
    good = (short == wanted if not wanted else wanted <= short and len(r["bad"]) > 0) and r["answered"] == person and not met
    good = good and (fault != "" or r["true_report"] and len(r["corrected"]) == 6)
    print(f"{'ok  ' if good else 'FAIL'}  {arm}, {'sound work' if not fault else 'fault `' + fault + '`'}: {json.dumps(r['right'])} of {sum(r['of'].values())}, bad {len(r['bad'])}, killed {sum(s['killed'] for s in r['sessions'])}, answered {r['answered']}, {r['seconds']} s{', and a session met the files of another' if met else ''}"
          + ("" if good else "\n      " + "\n      ".join(r["bad"][:6])), flush=True)
    return not good


def main():
    wrong = words()
    print("FAIL " + str(wrong) if wrong else "ok    the verdict has the right words for seven made-up results", flush=True)
    problems = len(wrong)
    asked = sys.argv[1:] or list(FAULTS)
    with ThreadPoolExecutor(4) as pool:
        problems += sum(pool.map(lambda one: judged(*one), [(arm, fault) for fault in asked for arm in ("folder", "server")]))
    print(f"\n{problems} problems" if problems else "\nThe harness of the second test tells good work from bad.")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
