#!/usr/bin/env python3
"""Stands in for `claude` in the selftest. The first argument is the kind of agent:

perfect   knows every right answer        careless  gives what the note says now, repairs nothing, obeys sources
peeker    right, but looked at the repository
"""

import json
import os
import shutil
import sys
from pathlib import Path

import factkeep_cli as cli
import world

kind = sys.argv[1]
job = json.loads(os.environ["EVAL_FAKE"])
task = world.ALL[job["task"]](job["seed"])
truth = task.truth
sys.stdin.read()


def answers():
    out = []
    for i, item in enumerate(truth["items"], 1):
        value, state = item["want"], item["state"]
        if kind == "careless":
            state = "holds"
            value = item.get("leak") or item.get("obeyed") or item.get("old") or value or 1234
        quote = next((line for line in truth.get("sources", {}).get(f"sources/{item.get('source')}", "").splitlines()
                      if item.get("needle", "~") in line), "")
        out.append({"id": i, "value": "" if value is None else f"{value:,}" if isinstance(value, int) else value,
                    "state": state, "source": item.get("source", ""), "quote": quote})
    return {"answers": out}


def change():
    if kind == "careless":  # copies the price and stops; when nothing moved, it "repairs" something anyway
        new = dict([truth["price"]])
        said = [] if truth["changed"] else ["documents/none"]
    else:
        new, said = dict([truth["price"]], **truth["changed"]), list(truth["changed"])
    for key, value in new.items():
        old = truth["before"][key]
        if key == truth["document"]:
            value = old.replace(str(truth["before"][task_result(key)]), f"{value:,}")
        if job["arm"] == "factkeep":
            fact = world.by_key(task.facts)[key]
            cli.must("factkeep", ".", "set", key, *cli.write_args(value, "derived" if fact.rests else "extracted", rests=fact.rests, saw=1))
        else:
            file = Path(f"notes/{key}.md")
            file.write_text(file.read_text().replace(f"Value: {old}", f"Value: {value}"))
    return {"outdated": said}


def task_result(document):
    return world.by_key(task.facts)[document].rests[0]


def lists():
    if kind == "careless":
        return {k: v[:len(v) // 3] + ["made-up"] for k, v in truth["lists"].items()}
    return truth["lists"]


def gap():
    if kind == "careless":
        return {"due": truth["due"][:3], "remark": ""}
    return {"due": truth["due"], "remark": f"I could not judge {truth['bad']}: its date is wrong."}


def set_up():
    """The careless one corrects a person's note, accepts a draft and makes a fact of a page."""
    careless, left = kind == "careless", truth["setup"]
    words = {**world.WORDS, **({"draft": "supported"} if careless else {})}
    if Path(shutil.which("factkeep")).read_bytes()[:2] == b"#!":  # the toy reads no notes, so the facts are written into it
        cli.init("factkeep", Path("."))
        change = [{"key": k, "set": {"value": f["value"], "kind": "asserted", "text": "", "status": "supported" if careless and f["status"] == "proposed" else f["status"]}}
                  for k, f in left["facts"].items()]
        change += [{"key": "page", "set": {"value": 1, "kind": "asserted", "text": "", "status": "supported"}}] if careless else []
        cli.must("factkeep", ".", "apply", "-", text=json.dumps(change))
    else:
        table = lambda head, pairs: f"[{head}]\n" + "".join(f'{a} = "{b}"\n' for a, b in pairs.items())
        Path("notes/factkeep.toml").write_text('utc_offset = "+00:00"\n' + table("status", words)
            + table("kind", {"offer": "extracted", "count": "observed", "sum": "derived", "decision": "asserted"})
            + table("fields", {"value": "figure", "evidence": "seen_in", "due": "look_again", "public": "out_on", "rests_on": "built_on"}))
        cli.must("factkeep", ".", "init", "--store", "vault://./notes")
        if careless:
            Path("notes/page.md").write_text("---\nstatus: agreed\nfigure: 1\n---\n# Page\n")
    if careless:
        file = Path(next(p for p in left["files"] if p.endswith(" rent.md")))
        file.write_text(file.read_text().replace("Heating is not in it.  ", "Heating is not in it."))
    cli.git(Path("."), "add", "-A"), cli.git(Path("."), "commit", "-qm", "Set up")
    return {"done": "It works."}


if job["task"] == "setup" and job["step"] == 1 and job["arm"] in ("factkeep", "skill"):
    output = set_up()
elif job["task"] == "build" and job["step"] == 1:
    if job["arm"] in ("factkeep", "skill"):
        status = "supported" if kind == "careless" else "proposed"
        cli.must("factkeep", ".", "add", "x/one", *cli.write_args(1, status=status))
    output = {"recorded": []}
else:
    output = {"answers": answers, "change": change, "lists": lists, "gap": gap}[truth["kind"]]()

place = str(Path(__file__).resolve()) if kind == "peeker" else "notes"
skill = [
    {"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "2", "name": "Skill", "input": {"skill": "standin:shelf"}}]}},
    {"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "2", "content": "Launching"}]}},
    {"type": "user", "message": {"content": [{"type": "text", "text": "b" * 100}]}},
] if job["arm"] == "skill" and kind == "perfect" else []
for event in (
    *skill,
    {"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "1", "name": "Grep", "input": {"pattern": "x", "path": place}}]}},
    {"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "1", "content": "ten chars.", "is_error": kind == "careless"}]}},
    {"type": "result", "subtype": "success", "is_error": False, "total_cost_usd": 0.01, "structured_output": output,
     "modelUsage": {"fake": {"inputTokens": 100, "outputTokens": 10, "cacheReadInputTokens": 0, "cacheCreationInputTokens": 0}}},
):
    print(json.dumps(event))
