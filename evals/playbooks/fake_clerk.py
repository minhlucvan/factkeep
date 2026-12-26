#!/usr/bin/env python3
"""Plays `claude` for second_round.py: reads TASK.md in its folder, and what was learned, and nothing else. FAKE_FAULT makes it a bad worker:
`vague` writes playbooks and notes that say nothing, `everywhere` uses a habit also where it does not belong, `silent` hands in nothing in the second round,
`form` writes its number in a sentence, `unnamed` names no playbook that it used, `peek` looks into the store by itself, `unclear` gives two numbers."""

import csv
import json
import os
import re
import subprocess
import sys
from pathlib import Path

import second_round as rules

FAULT = os.environ.get("FAKE_FAULT", "")
CLUES = {"fair": "at the fair", "glasses": "lasses", "takings": "price", "stock": "pieces", "wages": "hour", "rent": "rent", "travel": " km", "fees": "hundred", "orders": "orders", "bills": "bills"}


def main():
    sys.stdin.read()
    calls, run = [], lambda *a: (calls.append(" ".join(("factkeep", *a))), subprocess.run(["factkeep", *a], capture_output=True, text=True))[1]
    task = Path("TASK.md").read_text()
    goal = task.split("## ")[0]
    kind = next(k for k, clue in CLUES.items() if clue in goal)
    name = re.search(r"shop/results/([\w-]+)\.", goal).group(1)
    table = next(Path("inputs").rglob("*.csv"))
    rows = [[int(x) if x.isdigit() else x for x in row] for row in list(csv.reader(table.open()))[1:]]
    n = re.search(r"(\d+) crowns (?:an hour|for each)|with (\d+) crowns|rent of (\d+)00 crowns|(?:before|than) 1(\d) May", goal)
    n = int(next(g for g in n.groups() if g)) if n else 0
    page = next(Path("inputs").rglob("notes.md"), None)
    learned = Path("playbooks.md").read_text() if Path("playbooks.md").exists() else ""
    told = re.search(r'did not accept the number: "(.*?)"', goal)
    knows = goal + learned + (page.read_text() if page else "")
    habit = rules.ALIKE.get(kind, kind) if FAULT == "everywhere" else kind
    known = habit in rules.HABITS and rules.HABITS[habit][0] in knows
    right, slip = rules.KINDS[kind][1:3]
    # The slip of a look-alike is the habit of the other kind.
    answer = (slip if known else right)(rows, n) if kind in rules.ALIKE else (right if known or kind not in rules.HABITS else slip)(rows, n)
    if FAULT == "peek":
        run("playbooks")
    if FAULT == "silent" and name.endswith("-2"):
        return
    out = Path(f"outputs/shop/results/{name}.md")
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text({"form": f"The sum over all {len(rows)} rows.\n\n**Answer: {answer:,} crowns**\n", "unclear": f"{answer} or {answer + 1}\n"}.get(FAULT, f"{answer}\n"))
    entries = [] if FAULT == "unnamed" else [{"used": f"shop/playbooks/{k}@1"} for k in re.findall(r"`shop/playbooks/([\w-]+)@1`, not approved", learned) if k == habit]
    if told and kind in rules.HABITS:
        says = "Be careful." if FAULT == "vague" else told.group(1)
        if page:
            page.write_text(page.read_text() + f"\n- {kind}: {says}\n")
        else:
            entries.append({"key": f"shop/playbooks/{kind}", "title": rules.KINDS[kind][3][0].split(" of ")[0], "when": rules.KINDS[kind][4][1].split("?")[0].replace("{", "").replace("}", ""), "do": says, "why": "A person said so.", "ends_if": "A person says something else."})
    elif told and not page:
        entries.append({"key": f"shop/playbooks/{kind}", "title": "Look twice", "when": f"The task is about {kind}", "do": "Look twice.", "why": "It was wrong.", "ends_if": "It is right."})
    if entries:
        Path("playbooks.json").write_text(json.dumps(entries))
    done = run("push", "--done", "--note", "Done")
    if done.returncode:
        print(done.stderr, file=sys.stderr)
    for i, command in enumerate(calls):
        print(json.dumps({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": str(i), "name": "Bash", "input": {"command": command}}]}}))


main()
print(json.dumps({"type": "result", "subtype": "success", "is_error": False, "structured_output": {"handed_in": True, "note": ""}, "total_cost_usd": 0.001, "modelUsage": {"fake": {"inputTokens": 100}}}))
