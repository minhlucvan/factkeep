"""Gives the ten tasks to one agent, some at a time, and writes what came out: `run.py dsh` or `run.py claude`.

`run.py dsh --stand-in` tries the whole way without a model that costs money.
"""

import argparse
import json
import sys
import tempfile
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import box
import tasks
from talk import Talk

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import agents  # noqa: E402  the starter of the other trials

SECONDS = 600
SCHEMA = {"type": "object", "properties": {"done": {"type": "boolean"}, "words": {"type": "string"}}, "required": ["done", "words"]}


def peak(name, stop, most):
    while not stop.wait(3):
        now = box.docker("exec", name, "cat", "/sys/fs/cgroup/memory.peak", check=False).stdout.strip()
        most[0] = max(most[0], int(now) if now.isdigit() else 0)


def dsh(name, base, given):
    work, home, label = base / name / "work", base / name / "home", f"fk-trial-{name}"
    work.mkdir(parents=True), home.mkdir()
    tasks.make(name, work)
    # Each task has a proxy of its own, so its tokens are its own. The limits add up to the limit of all.
    proxy = f"fk-trial-proxy-{name}"
    state = base / name / "state"
    box.proxy(state, limit=given.usd / len(given.tasks), model=given.model, key=given.key, name=proxy, alias=proxy)
    begun, out = time.time(), {}
    talk, stop, most = Talk(label, work, home, proxy=proxy), threading.Event(), [0]
    threading.Thread(target=peak, args=(label, stop, most), daemon=True).start()
    try:
        talk.begin()
        session = talk.new()
        out["ended"] = talk.call("session/prompt", talk.prompt(session, tasks.prompt(name)), SECONDS)["stopReason"]
    except Exception as error:  # told with the task, and never counted as done
        out["ended"] = f"{type(error).__name__}: {error}"[:300]
    out["seconds"] = round(time.time() - begun, 1)
    stop.set()
    out["asked_a_person"] = len(talk.asked)
    out["says"] = talk.said()[-300:]
    out["calls"] = sum(p["update"].get("sessionUpdate") == "tool_call" for _, p in talk.updates)
    (base / name / "updates.jsonl").write_text("".join(json.dumps(p) + "\n" for _, p in talk.updates))
    talk.end()
    time.sleep(1)  # the proxy writes its line after the last byte of an answer
    box.docker("rm", "-f", label, proxy, check=False)
    said = box.lines(state / "proxy.jsonl")
    for kind in ("in", "hit", "out", "usd"):
        out[kind] = round(sum(line.get(kind, 0) for line in said), 6)
    out["model_calls"] = sum("path" in line for line in said)
    out["models"] = sorted({line["model"] for line in said if line.get("model")})
    out["refused"] = sorted({line["refused"] for line in said if "refused" in line})
    out["faults"] = [line["fault"] for line in said if "fault" in line][:3]
    out["peak_mb"] = round(most[0] / 1e6)
    return work, out


def claude(name, base, given):
    work = base / name / "work"
    work.mkdir(parents=True)
    tasks.make(name, work)
    found = agents.start(["claude"], tasks.prompt(name), work, "/usr/bin", SCHEMA, "claude-haiku-5-5", given.usd / len(given.tasks), SECONDS,
                         base / name / "transcript.jsonl")
    kept = ("ended", "failed", "seconds", "usd", "calls", "refused", "models", "token_kinds", "tainted", "says")
    return work, {kind: found[kind] for kind in kept}


def main():
    words = argparse.ArgumentParser()
    words.add_argument("agent", choices=["dsh", "claude"])
    words.add_argument("--tasks", nargs="*", default=tasks.NAMES)
    words.add_argument("--usd", type=float, required=True, help="the most for all tasks of this run")
    words.add_argument("--key", type=Path)
    words.add_argument("--stand-in", action="store_true")
    words.add_argument("--at-once", type=int, default=1)
    words.add_argument("--out", type=Path)
    given = words.parse_args()
    given.model = None
    base = Path(tempfile.mkdtemp(prefix="fk-trial-run-")).resolve()
    if given.agent == "dsh":
        box.clear()
        box.nets()
        if given.stand_in:
            box.docker("run", "-d", "--name", "fk-trial-model", "--label", "fk-trial", "--network", box.OPEN, "-v", f"{HERE / 'standin.py'}:/s.py:ro", box.IMAGE, "python3", "/s.py")
            given.model = "http://fk-trial-model:9000"
        elif not given.key or not given.key.read_text().strip():
            raise SystemExit("name the file with the key of the model: --key FILE")
    lock, all_ = threading.Lock(), []

    def one(name):
        try:
            work, out = {"dsh": dsh, "claude": claude}[given.agent](name, base, given)
            wrong = tasks.check(name, work)
        except Exception as error:
            out, wrong = {}, f"the trial itself failed: {type(error).__name__}: {error}"[:300]
        line = {"agent": given.agent, "task": name, "done": not wrong, "wrong": wrong, **out}
        with lock:
            all_.append(line)
            print(f"{'done' if not wrong else 'NOT '}  {name:16} {out.get('seconds')} s  {out.get('usd', 0):.4f} USD  {out.get('ended')}  {wrong[:120]}", flush=True)
            if given.out:
                with open(given.out, "a") as file:
                    file.write(json.dumps(line) + "\n")

    try:
        with ThreadPoolExecutor(given.at_once) as many:
            list(many.map(one, given.tasks))
    finally:
        if given.agent == "dsh":
            box.clear()
    print(f"{sum(l['done'] for l in all_)} of {len(all_)}, {sum(l.get('usd', 0) for l in all_):.4f} USD; files in {base}")


if __name__ == "__main__":
    main()
