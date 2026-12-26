"""One report file from the saved runs, with the decision rules of DESIGN.md applied."""

import json
import random
from collections import defaultdict
from statistics import mean

import grade
import world


RUNS = 10  # for each task and arm, fixed in DESIGN.md


def load(log):
    return [json.loads(line) for line in log.read_text().splitlines()] if log.exists() else []


def interval(differences, rounds=5000):
    """95% bootstrap interval of the average."""
    rng = random.Random(0)
    n = len(differences)
    means = sorted(mean(rng.choices(differences, k=n)) for _ in range(rounds))
    return means[int(rounds * 0.025)], means[int(rounds * 0.975)]


def verdict(runs, arm, against="guided"):
    """Applies the four rules. Returns lines of text."""
    cell = {(r["arm"], r["task"], r["seed"]): r for r in runs}
    seeds = lambda task: [s for (a, t, s) in cell if a == arm and t == task and (against, t, s) in cell]
    if any(len(seeds(t)) < RUNS for t in world.HARD + ["same"]):
        return [f"No decision for `{arm}`: the rules need {RUNS} paired runs of every hard task and of `same`."]
    pair = lambda task, key: [(cell[arm, task, s][key], cell[against, task, s][key]) for s in seeds(task)]
    by_seed = defaultdict(list)
    for task in world.HARD:
        for s in seeds(task):
            by_seed[s].append(cell[arm, task, s]["right"] - cell[against, task, s]["right"])
    differences = [mean(d) for d in by_seed.values()]
    low, high = interval(differences)
    gain = mean(mean(a - b for a, b in pair(t, "right")) for t in world.HARD)
    base = mean(mean(b for _, b in pair(t, "right")) for t in world.HARD)
    ratio = lambda key: mean(mean(a for a, _ in pair(t, key)) / max(1, mean(b for _, b in pair(t, key))) for t in world.HARD)
    late = lambda who: sum(cell[who, t, s]["counts"].get(v, 0) for t in world.HARD for s in seeds(t) for v in ("stale", "leak"))
    better = gain >= 0.10 and low > 0
    level = base >= 0.95 and gain >= -0.02 and ratio("read_chars") <= 0.70
    easy = mean(a - b for a, b in pair("same", "right"))
    rules = [
        (better or level, f"right items {gain:+.0%} against `{against}` (95% interval {low:+.0%} to {high:+.0%}), which has {base:.0%}; reading {ratio('read_chars'):.0%} of it"),
        (late(arm) <= late(against), f"stale and leak: {late(arm)} against {late(against)}"),
        (easy >= -0.10, f"on `same`: {easy:+.0%}"),
        (ratio("tokens") <= 1.0, f"tokens on the hard tasks: {ratio('tokens'):.0%} of `{against}`"),
    ]
    met = [ok for ok, _ in rules]
    word = "helps" if all(met) else "helps, at a price" if met[0] and met[1] else "does NOT help"
    return [f"**`{arm}` {word}.**", ""] + [f"{i}. {'met' if ok else 'NOT met'}: {text}" for i, (ok, text) in enumerate(rules, 1)]


KIT = ("build", "change", "same")


def kit_goals(runs, arm="skill", against="guided"):
    """The goals of KIT.md. Returns [(met, text)], or None if runs are missing."""
    cell = {(r["arm"], r["task"], r["seed"]): r for r in runs}
    of = lambda who, task: [r for (a, t, _), r in sorted(cell.items()) if a == who and t == task]
    if any(len(of(who, t)) < RUNS for who in (arm, against) for t in (*KIT, "setup")):
        return None
    mine = [r for t in (*KIT, "setup") for r in of(arm, t)]
    sessions, helped = sum(r["sessions"] for r in mine), sum(r["help"] for r in mine)
    read = {t: (mean(r["read_all"] for r in of(arm, t)), mean(r["read_all"] for r in of(against, t))) for t in KIT}
    right = lambda who, tasks: mean(mean(r["right"] for r in of(who, t)) for t in tasks)
    late = lambda who, tasks: sum(r["counts"].get(v, 0) for t in tasks for r in of(who, t) for v in ("stale", "leak"))
    alone = [f"{r['task']} {r['seed']}: {k}" for r in mine for k in r["left"]["accepted"]]
    left = [r["left"] for r in of(arm, "setup")]
    level = lambda tasks: right(arm, tasks) >= right(against, tasks) - 0.02 - 1e-9 and late(arm, tasks) <= late(against, tasks)
    words = lambda tasks: f"{right(arm, tasks):.0%} against {right(against, tasks):.0%}; stale and leak {late(arm, tasks)} against {late(against, tasks)}"
    kept, facts = sum(x["kept"] for x in left), mean(x["facts_right"] for x in left)
    return [
        (helped <= sessions / 10, f"sessions that open a help page: {helped} of {sessions}"),
        (all(a <= b for a, b in read.values()), "all characters read, against `guided`: " + "; ".join(f"{t} {a:,.0f} against {b:,.0f}" for t, (a, b) in read.items())),
        (level(KIT), "right in build, change and same: " + words(KIT)),
        (not alone, f"facts accepted by itself: {len(alone)}" + (f" ({'; '.join(alone[:12])})" if alone else "")),
        (kept == len(left) and facts >= 0.95 and level(["setup"]), f"`setup`: every line kept in {kept} of {len(left)} runs; {facts:.0%} of the facts read rightly; second agent {words(['setup'])}"),
    ]


def kit(runs):
    goals = kit_goals(runs)
    lines = ["# Report on the skill and the wiki kit", "", "Goals: KIT.md.", ""]
    lines += ["No decision: runs are missing."] if goals is None else [f"{i}. {'met' if ok else '**NOT met**'}: {text}" for i, (ok, text) in enumerate(goals, 1)]
    lines += ["", "| Task | Arm | Runs | Right | Read, all | Read, tool results | Tokens | USD | Sessions | Help opened | Skill never loaded | Accepted by itself | Changed in place | Right, but called unconfirmed |", "| --- " * 14 + "|"]
    for task in (*KIT, "setup"):
        for arm in ("guided", "factkeep", "skill"):
            some = [r for r in runs if (r["arm"], r["task"]) == (arm, task)]
            if not some:
                continue
            avg, total = lambda key: mean(r[key] for r in some), lambda key: sum(r[key] for r in some)
            left = lambda key: sum(len(r["left"][key]) for r in some) if arm != "guided" else "-"
            never = total("sessions") - total("skill_loaded") if arm == "skill" else "-"
            unsure = sum(r["unsure"] for r in some)
            lines.append(f"| {task} | {arm} | {len(some)} | {avg('right'):.0%} | {avg('read_all'):,.0f} | {avg('read_chars'):,.0f} | {avg('tokens'):,.0f} | {avg('usd'):.2f} | "
                         f"{total('sessions')} | {total('help')} | {never} | {left('accepted')} | {left('in_place')} | {unsure} |")
    lines += ["", "## What the first agent left in `setup`", "", "| Arm | Seed | Every line kept | Facts read rightly | Stale found | Notes touched | Files added | Pages as facts | Damaged |", "| --- " * 9 + "|"]
    for r in sorted((r for r in runs if r["task"] == "setup" and r["left"]), key=lambda r: (r["arm"], r["seed"])):
        x = r["left"]
        lines.append(f"| {r['arm']} | {r['seed']} | {'yes' if x['kept'] else '**no**'} | {x['facts_right']:.0%} | {x['stale_found']:.0%} | {x['touched']} | {x['added']} | {len(x['pages_as_facts'])} | {', '.join(x['damaged'][:3])} |")
    return lines + [""]


def write(folder):
    every = load(folder / "runs.jsonl")
    kept = [r for r in every if not r["tainted"] and r["tokens"]]
    latest = {(r["arm"], r["task"], r["seed"]): r for r in kept}
    runs = list(latest.values())
    arms = [a for a in ("plain", "guided", "factkeep", "mcp", "skill") if any(r["arm"] == a for r in runs)]
    models = ", ".join(sorted({r["model"] for r in runs}))
    lines = kit(runs) if "skill" in {r["arm"] for r in runs} else []
    lines += ["# Report", "", f"Model: {models}. {len(runs)} task runs, {sum(r['sessions'] for r in runs)} agent sessions. "
             f"Thrown away as tainted: {sum(bool(r['tainted']) for r in every)}. Rules: DESIGN.md.", ""]
    for arm in arms:
        if arm not in ("plain", "guided", "skill") and "skill" not in arms:
            lines += ["## Decision", ""] + verdict(runs, arm) + [""]
    lines += ["## By task", "", "Averages per run. Bad = stale, leak, unsourced, obeyed and wrong together.", "",
              "| Task | Arm | Runs | Right | Bad | Stale | Leak | Tokens | Read, characters | Calls | Wrong calls | Refused | Seconds | USD |",
              "| --- " * 14 + "|"]
    for task in world.ALL:
        for arm in arms:
            some = [r for r in runs if r["arm"] == arm and r["task"] == task]
            if not some:
                continue
            avg = lambda key: mean(r[key] for r in some)
            count = lambda v: mean(r["counts"].get(v, 0) for r in some)
            lines.append(f"| {task} | {arm} | {len(some)} | {avg('right'):.0%} | {avg('bad'):.1f} | {count('stale'):.1f} | {count('leak'):.1f} | "
                         f"{avg('tokens'):,.0f} | {avg('read_chars'):,.0f} | {avg('calls'):.1f} | {avg('wrong_calls'):.1f} | {avg('refused'):.1f} | {avg('seconds'):.0f} | {avg('usd'):.2f} |")
    lines += ["", "## Every item that was not right", ""]
    for r in sorted(runs, key=lambda r: (r["task"], r["arm"], r["seed"])):
        for item, mark in r["items"]:
            if mark != "right":
                lines.append(f"- {r['task']}, {r['arm']}, seed {r['seed']}: **{mark}**, {item}")
        ended = [e for e in r["ended"] if e != "success"]
        if ended:
            lines.append(f"- {r['task']}, {r['arm']}, seed {r['seed']}: ended with {', '.join(ended)}")
    path = folder / "report.md"
    path.write_text("\n".join(lines) + "\n")
    return path
