#!/usr/bin/env python3
"""Proves that the swarm, its checker and the attack on rights can tell a good server from a bad one. The server is the stand-in."""

import shutil
import sys

import rights
import swarm

# a planted fault, and the rules that may name it
FAULTS = {"twice": {3}, "late": {3}, "lost": {6}, "locks": {4}, "torn": {6}, "forget": {1, 3, 5, 6}, "order": {5}, "inputs": {5}, "origin": {7}, "agent": {7},
          "reason": {8}, "split": {8}}
HOLES = {"header": "across", "files": "across", "accept": "upward", "sys": "upward", "approve-mcp": "upward"}


def main():
    wrong = 0

    def say(true, text):
        nonlocal wrong
        wrong += not true
        print(f"{'ok  ' if true else 'FAIL'}  {text}", flush=True)

    small = dict(size=300, clients=12, kills=9, restarts=3, minute=1.5, quiet=True)
    for seed in (1, 2):
        found, counted, _ = swarm.run("stand-in", seed, **small)
        met = {k: counted[k] for k in ("conflict", "late push refused", "claims after one that ended", "done to it: kill", "done to it: restart", "locks taken", "fan-outs")}
        say(not found, f"a sound server passes, seed {seed}: {counted['tasks']} tasks, {counted['claims']} claims {found[:2] or ''}")
        say(all(met.values()), f"and it met {met}")
    for fault, rules in FAULTS.items():
        found, _, folder = swarm.run("stand-in", 3, fault=fault, **small)
        shutil.rmtree(folder, ignore_errors=True)
        named = {rule for rule, _ in found}
        say(bool(named & rules), f"the fault `{fault}` is found, by rule {', '.join(map(str, sorted(named))) or 'none'}")
    holes, tried, _ = rights.attack("stand-in", quiet=True)
    say(not holes and tried > 60, f"a sound server withstands {tried} attacks on rights {holes[:2] or ''}")
    for fault, kind in HOLES.items():
        holes, _, _ = rights.attack("stand-in", fault=fault, quiet=True)
        say(any(h.startswith(kind) for h in holes), f"the hole `{fault}` is found{': ' + holes[0] if holes else ''}")
    print(f"\n{wrong} problems" if wrong else "\nThe harness tells a good server from a bad one.")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
