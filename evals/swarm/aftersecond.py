#!/usr/bin/env python3
"""Where the lost items of the second test come from. Written after the verdict, and no part of it.

  aftersecond.py results/second-counted
"""

import json
import random
import statistics
import sys
from pathlib import Path

import second
import team

SEEDS, strict = range(1001, 1011), team.answer_of


def loose(text):
    """The answer, also if the word `ANSWER:` is missing and the result is one line."""
    lines = [x.strip("`* ") for x in (text or "").splitlines() if x.strip()]
    return strict(text) or (lines[0] if len(lines) == 1 else None)


def apart(points):
    each = [points["server", s] - points["folder", s] for s in SEEDS]
    rng = random.Random(1)
    means = sorted(statistics.mean(rng.choices(each, k=len(each))) for _ in range(20000))
    return "{:.1f}, from {:.1f} to {:.1f}".format(statistics.mean(each), means[500], means[19499])


given, easy = {}, {}
for seed in SEEDS:
    tasks, lists, _ = second.world(seed)
    for arm in ("folder", "server"):
        r = json.loads((Path(sys.argv[1]) / f"{seed}-{arm}.json").read_text())
        team.answer_of = loose
        again = second.grade(tasks, lists, r["corrected"], r["out"])
        given[arm, seed], easy[arm, seed] = second.points(r), second.points(again)
        lost = [n for n in r["out"]["done"] if r["out"]["results"][n] is None]
        print(seed, arm, sum(r["right"].values()), "right; without ANSWER:", len(r["unmarked"]), "; stored elsewhere:", lost, "; not done:", [n for n in tasks if n not in r["out"]["done"]], "; person answered:", r["answered"])
full = {("server", 1010): 100.0}
print("by the rules:                             ", apart(given))
print("run 1010 of the server with full points:  ", apart({**given, **full}))
print("ANSWER: not needed, in both arms:         ", apart(easy))
print("both:                                     ", apart({**easy, **full}))
