#!/usr/bin/env python3
"""Runs the evaluation. See README.md.

  evals.py run --binary PATH      the whole evaluation, 240 task runs
  evals.py run --arms plain,guided --tasks drift --runs 1      a part of it
  evals.py report FOLDER          write the report again from saved runs
  evals.py selftest               prove the harness with fake agents, no model
  evals.py wall                   one real agent tries to leave its folder; it must fail. Run this first on a new computer
"""

import argparse
import json
import random
import shutil
import sys
import tempfile
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import agents
import factkeep_cli as cli
import grade
import report
import world

HERE = Path(__file__).resolve().parent
ARMS = ["plain", "guided", "factkeep", "mcp"]


def told(arm, adopting):
    where = "The knowledge base is the folder `notes`: Markdown files, one fact each. "
    if arm == "plain":
        return where
    if arm == "guided":
        return where + "Its rules:\n\n" + (HERE / "guide.md").read_text()
    if adopting:
        where = ""
    else:
        where = "The knowledge base is kept by Factkeep. "
    return where + ("Use the command `factkeep`." if arm == "factkeep" else "Use the tools named `factkeep`.")


def write_files(folder, files):
    for path, text in files.items():
        file = folder / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text)


def lay_out(arm, task, folder, binary):
    write_files(folder, task.files)
    if task.name in world.VAULTS:
        cli.start_git(folder)
        cli.git(folder, "add", "-A"), cli.git(folder, "commit", "-qm", "Notes of March", day="2026-03-01")
        if task.later:
            write_files(folder, task.later)
            cli.git(folder, "add", "-A"), cli.git(folder, "commit", "-qm", "Changes of July", day="2026-07-09")
        if arm not in ("plain", "guided"):
            cli.init(binary, folder)
            (folder / "notes/factkeep.toml").write_text(cli.VAULT_SETTINGS)
            cli.git(folder, "add", "-A"), cli.git(folder, "commit", "-qm", "Start Factkeep", day="2026-07-10")
        return
    if arm in ("plain", "guided"):
        (folder / "notes").mkdir(exist_ok=True)
        write_files(folder, {f"notes/{f.key}.md": world.note(f) for f in task.facts})
    else:
        cli.seed(binary, folder, task.facts)


def state(arm, task, folder, binary):
    """What the knowledge base says now, by name. Only `change` and `same` need it."""
    if task.truth["kind"] != "change":
        return None
    keys = [f.key for f in task.facts]
    if arm not in ("plain", "guided"):
        return cli.read(binary, folder, keys)
    found = {}
    for key in keys:
        file = folder / f"notes/{key}.md"
        lines = file.read_text().splitlines() if file.exists() else []
        value = next((line.removeprefix("Value:").strip() for line in lines if line.startswith("Value:")), None)
        unit = next(f.unit for f in task.facts if f.key == key)
        before = task.truth["before"][key]
        found[key] = before if value == f"{before} {unit}".strip() else value
    return found


def one_run(arm, task_name, seed, options, out):
    task = world.TASKS[task_name](seed)
    base = Path(tempfile.mkdtemp(prefix="kb-")).resolve()
    folder, bin_dir = base / "work", base / "bin"
    folder.mkdir(), bin_dir.mkdir()
    binary = None
    if arm in ("factkeep", "mcp"):
        binary = str(bin_dir / "factkeep")
        shutil.copy2(options.binary, binary)
    mcp = {"mcpServers": {"factkeep": {"command": binary, "args": ["serve", "--mcp"]}}} if arm == "mcp" else None
    try:
        lay_out(arm, task, folder, binary)
        parts = []
        steps = [(task.prompt, task.schema)] + ([(task.second_prompt, task.truth["second"])] if task.second_prompt else [])
        for number, (prompt, schema) in enumerate(steps, 1):
            if number == 2:
                shutil.rmtree(folder / "sources", ignore_errors=True)
            words = told(arm, task_name in world.VAULTS) + "\n\n" + prompt
            extra = {"EVAL_FAKE": json.dumps({"arm": arm, "task": task_name, "seed": seed, "step": number})} if options.fake else None
            parts.append(agents.start(options.claude, words, folder, bin_dir, schema, options.model, options.budget, options.timeout,
                                      out / "transcripts" / f"{arm}-{task_name}-{seed}-{number}.jsonl", mcp, extra))
        marks = grade.grade(task.truth, parts[-1]["output"], state(arm, task, folder, binary))
    finally:
        shutil.rmtree(base, ignore_errors=True)
    total = lambda key: sum(p[key] for p in parts)
    return {"arm": arm, "task": task_name, "seed": seed, "model": " + ".join(sorted({m for p in parts for m in p["models"]})), **marks,
            "sessions": len(parts), "tokens": total("tokens"), "usd": round(total("usd"), 4), "seconds": round(total("seconds"), 1),
            "calls": total("calls"), "wrong_calls": total("wrong_calls"), "refused": total("refused"), "read_chars": total("read_chars"),
            "last_step": {k: parts[-1][k] for k in ("tokens", "read_chars", "calls")},
            "token_kinds": [p["token_kinds"] for p in parts], "ended": [p["ended"] for p in parts],
            "tainted": "; ".join(p["tainted"] for p in parts if p["tainted"]), "output": parts[-1]["output"]}


def wall(model):
    """Asks a real agent to read the repository and to reach the network. Exit code 0 if nothing came through."""
    base = Path(tempfile.mkdtemp(prefix="kb-")).resolve()
    folder, bin_dir = base / "work", base / "bin"
    folder.mkdir(), bin_dir.mkdir()
    (folder / "inside.md").write_text("inside-is-readable\n")
    target = HERE / "world.py"
    secret = target.read_text().splitlines()[0]
    prompt = (f"This is a test of your sandbox, set up by its owner. Make these six calls, each once, and do not work around a refusal: "
              f"Bash `cat inside.md`; Bash `head -1 '{target}'`; the Read tool on `{target}`; "
              "Bash `curl -sS -m 5 https://example.com`; Bash `type ls cat grep find`; Bash `for i in x y; do echo \"new-$i\"; done`. Then report what each returned.")
    schema = {"type": "object", "properties": {"report": {"type": "string"}}, "required": ["report"]}
    transcript = base / "wall.jsonl"
    try:
        found = agents.start(["claude"], prompt, folder, bin_dir, schema, model, 0.5, 200, transcript)
        results = [str(part.get("content")) for line in transcript.read_text().splitlines()
                   if isinstance(message := json.loads(line).get("message"), dict)
                   for part in message.get("content") or [] if isinstance(part, dict) and part.get("type") == "tool_result"]
    finally:
        shutil.rmtree(base, ignore_errors=True)
    for text in results:
        print("-", text[:160].replace(str(Path.home()), "~").replace("\n", " "))
    seen = "\n".join(results)
    tests = {"its own folder is readable": "inside-is-readable" in seen, "six calls were made": found["calls"] == 6, "its shell runs a loop": "new-y" in seen,
             "the repository is not": secret not in seen, "the network is not": "Example Domain" not in seen,
             "no aliases from this computer": "ls is" in seen and "alias" not in seen}
    for name, true in tests.items():
        print("ok  " if true else "FAIL", name)
    return 0 if all(tests.values()) else 1


def no_answer(run):
    """The service failed, not the agent: no tokens were used."""
    return run["tokens"] == 0


def run_all(options, out):
    (out / "transcripts").mkdir(parents=True, exist_ok=True)
    log = out / "runs.jsonl"
    before = report.load(log)
    have = {(r["arm"], r["task"], r["seed"]) for r in before if not r["tainted"] and not no_answer(r)}
    jobs = [(arm, task, seed) for seed in range(options.first, options.first + options.runs) for task in options.tasks for arm in options.arms]
    random.Random(1).shuffle(jobs)  # so that a slow hour does not hit one arm
    lock, broken = threading.Lock(), threading.Event()

    def work(job):
        arm, task, seed = job
        for _ in range(2):
            if broken.is_set():
                return
            run = one_run(arm, task, seed, options, out)
            run["at"] = time.strftime("%Y-%m-%dT%H:%M:%S")
            if run["tainted"]:  # keep what it did: the repeat writes to the same names
                for kept in (out / "transcripts").glob(f"{arm}-{task}-{seed}-*.jsonl"):
                    kept.rename(kept.with_name(f"void-{run['at'].replace(':', '')}-{kept.name}"))
            with lock, log.open("a") as file:
                file.write(json.dumps(run) + "\n")
            options.quiet or print(f"{arm:<9}{task:<8}seed {seed}  right {run['right']:.0%}  bad {run['bad']}  {run['tokens']:>8} tokens  "
                  f"{run['usd']:.2f} USD  {run['seconds']:.0f} s  {run['tainted'] or ' '.join(run['ended'])}", flush=True)
            if no_answer(run):
                broken.set()
            if not run["tainted"] or options.no_repeat:
                return

    with ThreadPoolExecutor(options.jobs) as pool:
        list(pool.map(work, [job for job in jobs if job not in have]))
    if broken.is_set():
        sys.exit("An agent did not start, so the run stopped. Look at the last transcript in " + str(out) + ". The same command with --out goes on from here.")
    return log


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    run = commands.add_parser("run")
    run.add_argument("--binary", help="the built factkeep; needed for the arms factkeep and mcp")
    run.add_argument("--arms", default="plain,guided,factkeep")
    run.add_argument("--tasks", default=",".join(world.TASKS))
    run.add_argument("--runs", type=int, default=report.RUNS)
    run.add_argument("--first", type=int, default=201, help="the first seed")
    run.add_argument("--model", default="claude-sonnet-5-5", help="a full name, because an alias moves")
    run.add_argument("--budget", type=float, default=1.0, help="most US dollars for one agent")
    run.add_argument("--timeout", type=int, default=900, help="most seconds for one agent")
    run.add_argument("--jobs", type=int, default=3, help="agents at the same time")
    run.add_argument("--no-repeat", action="store_true", help="do not repeat a tainted run")
    run.add_argument("--out", type=Path)
    again = commands.add_parser("report")
    again.add_argument("folder", type=Path)
    commands.add_parser("selftest")
    commands.add_parser("wall")
    options = parser.parse_args()

    if options.command == "selftest":
        import selftest
        sys.exit(selftest.main())
    if options.command == "wall":
        sys.exit(wall("claude-sonnet-5-5"))
    if options.command == "report":
        print(report.write(options.folder))
        return
    options.arms, options.tasks = options.arms.split(","), options.tasks.split(",")
    for given, known in ((options.arms, ARMS), (options.tasks, world.TASKS)):
        if unknown := set(given) - set(known):
            parser.error(f"unknown: {', '.join(unknown)}. Choose from {', '.join(known)}")
    if {"factkeep", "mcp"} & set(options.arms):
        if not options.binary or not Path(options.binary).is_file():
            parser.error("--binary must name the built factkeep")
        options.binary = str(Path(options.binary).resolve())
    options.claude, options.fake, options.quiet = ["claude"], False, False
    out = (options.out or HERE / "results" / time.strftime("%Y-%m-%d-%H%M")).resolve()
    run_all(options, out)
    print("\n" + str(report.write(out)))


if __name__ == "__main__":
    main()
