#!/usr/bin/env python3
"""Proves speed.py against a small server with known times and planted faults. No Factkeep, about a minute. It writes no result."""

import json
import os
import random
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
FAKE, problems = HERE / "fake_server.py", 0


def say(good, words):
    global problems
    problems += not good
    print(f"{'ok  ' if good else 'FAIL'}  {words}", flush=True)


def speed(*args, fault="", late=""):
    """Runs the command, and gives what it wrote to --out."""
    with tempfile.TemporaryDirectory() as place:
        out = Path(place) / "result.json"
        env = {**os.environ, "SPEED_SIZE": "tiny", "SPEED_LATE": late}
        if fault:
            env["FAKE_FAULT"] = fault
        done = subprocess.run([sys.executable, str(HERE / "speed.py"), *args, "--commit", "fake", "--out", str(out)], capture_output=True, text=True, env=env)
        return json.loads(out.read_text()) if out.exists() else {"failed": (done.stdout + done.stderr)[-400:]}


def program(fault, place):
    """The fake server with a fault of its own, so that two of them can be compared."""
    path = Path(place) / (fault or "sound")
    path.write_text(f'#!/bin/sh\n[ "$2" = run ] || {{ case "$*" in *agents/*) echo fk_agent;; *) echo fk_fake;; esac; exit; }}\n{'FAKE_FAULT=' + fault if fault else ''} exec "{sys.executable}" "{FAKE}" "$@"\n')
    path.chmod(0o755)
    return str(path)


def part(record, name):
    try:
        return record["runs"][0][name]["result"]
    except (KeyError, IndexError, TypeError):
        return None


def measured(place):
    fake = program("", place)
    run = lambda only, **more: speed("run", "--bin", fake, "--runs", "1", "--only", only, **more)
    asks = {"sound": ("pages,crowd,first,agents,history,app", {}), "first": ("first", {"fault": "first"}), "lost": ("crowd", {"fault": "lost"}), "crowded": ("agents", {"fault": "crowded"}), "late": ("crowd", {"late": "0.05"})}
    with ThreadPoolExecutor(2) as pool:
        got = dict(zip(asks, pool.map(lambda a: run(a[0], **a[1]), asks.values())))
    sound = got["sound"]
    if "failed" in sound:
        return say(False, f"a sound server is measured: {sound['failed']}")
    table = part(sound, "pages")[0]["table"]["p50"]
    say(30 <= table < 45, f"a table that takes 30 ms is measured as {table} ms")
    crowd = part(sound, "crowd")[0]
    say(crowd["news_arrived"] == crowd["news_expected"] > 0 and not crowd["errors"], f"all news arrived: {crowd['news_arrived']} of {crowd['news_expected']}")
    say(part(sound, "app")["files"] == 3, "the app is a page, a script and a style")
    say(not any(w["slow"] for w in part(sound, "first").values()), "a sound server has no slow table")
    slow = {way: [at for at, _ in w["slow"]] for way, w in part(got["first"], "first").items()}
    say(len(slow["all_at_once"]) >= 15 and not slow["one_first"] and not slow["one_first_and_saves"], f"the first list is found as the cause: { {k: len(v) for k, v in slow.items()} } slow tables")
    lost = part(got["lost"], "crowd")[0]
    say(0 < lost["news_arrived"] < lost["news_expected"], f"lost news is seen: {lost['news_arrived']} of {lost['news_expected']}")
    free, behind = part(sound, "agents"), part(got["crowded"], "agents")
    say(bool(free and behind) and free["open"]["p50"] < 40 and free["save"]["p50"] < 40 and free["answers_to_agents"] > 20, f"a person with a place of their own does not wait for the agents: {free and (free['open']['p50'], free['save']['p50'], free['answers_to_agents'])}")
    say(bool(free and behind) and behind["open"]["p50"] > 100, f"a person who waits behind the agents is seen: {behind and behind['open']['p50']} ms")
    late = part(got["late"], "crowd")[0]
    say(late["about_us"] and not crowd["about_us"], f"a measuring program that is late itself is named: own lateness {late['own_late']['p99']} ms, and {crowd['own_late']['p99']} ms without the fault")


def compared():
    with tempfile.TemporaryDirectory() as place:
        sound, slow = program("", place), program("slow", place)
        compare = lambda old, new: speed("compare", "--old", old, "--new", new, "--only", "pages")
        words = lambda got: {k: v["words"] for k, v in got.get("compared", {}).items()} or got
        tables = lambda got: {v["words"] for k, v in got.get("compared", {}).items() if ".table." in k}
        with ThreadPoolExecutor(4) as pool:
            jobs = [pool.submit(compare, sound, slow), pool.submit(compare, slow, sound)] + [pool.submit(compare, sound, sound) for _ in range(20)]
            got = [j.result() for j in jobs]
    say(tables(got[0]) == {"slower"}, f"30% slower is found: {tables(got[0]) or got[0]}")
    say(tables(got[1]) == {"faster"}, f"and faster the other way round: {tables(got[1]) or got[1]}")
    wrong = [g for g in got[2:] if not tables(g) or tables(g) & {"slower", "faster"}]
    say(not wrong, f"two equal servers: {20 - len(wrong)} of 20 comparisons say that no table differs{': ' + str(words(wrong[0])) if wrong else ''}")


def judged():
    """The rule itself, with made-up numbers."""
    try:
        import speed as s
    except ImportError as error:
        return say(False, f"the rule of the comparison: {error}")
    rng, noise = random.Random(1), 0.08
    pairs = lambda size, change: [(size * rng.gauss(1, noise), size * change * rng.gauss(1, noise)) for _ in range(5)]

    def twice(size, change):
        once, again = s.judge(pairs(size, change)), s.judge(pairs(size, change))
        return once if once == again else s.SAME

    false = sum(twice(50, 1) != s.SAME for _ in range(25_000))
    say(false <= 25, f"noise of 8%: {false} of 25,000 equal numbers are called different")
    found = sum(twice(50, 1.5) == "slower" for _ in range(1000))
    say(found >= 950, f"noise of 8%: a number that is 50% slower is found in {found} of 1,000")
    say(s.judge([(1.0, 1.8)] * 5) == s.SAME, "a difference below 2 ms is not named")


def counted():
    """What others use is counted. And a rule for a busy computer is tried, which speed.py does not use before both lines of it are true on a quiet computer."""
    import speed as s
    size = {**s.SIZES["short"], "crowds": [(200, 50, 5, 3)]}
    spin = "import sys, time\nend = time.time() + 2\nwhile time.time() < end: pass\nopen(sys.argv[1], 'a').write(f'{time.process_time()}\\n')"

    def foreign():
        subprocess.run(["/bin/sh", "-c", " ".join(['"$0" -c "$1" "$2" &'] * 3), sys.executable, spin, str(said)])  # the shell ends at once, so these are no children of ours

    with tempfile.TemporaryDirectory() as place:
        said = Path(place) / "said"  # what the programs themselves say they used. That holds on a full computer too
        spent = lambda took: sum(map(float, said.read_text().split())) / took
        _, took, ours, _ = s.others(lambda: subprocess.run([sys.executable, "-c", spin, str(said)]))
        say(0.9 * spent(took) < ours < 1.5 * spent(took), f"a program that we start counts as ours: {ours} cores, and it says {spent(took):.2f}")
        said.unlink()

        def wait():
            foreign()
            while not said.exists() or len(said.read_text().split()) < 3:
                time.sleep(0.05)
        _, took, ours, theirs = s.others(wait)
        say(theirs > 0.9 * spent(took) and ours < 0.2, f"three programs that are not ours count as others: {theirs} cores, and they say {spent(took):.2f}. Ours: {ours}")
        quiet = s.measured("crowd", str(FAKE), size)
        foreign()
        loud = s.measured("crowd", str(FAKE), size)
    seen = lambda one: f"{one['others_at_rest']} cores of others at rest, {one['others']} during it"
    works = not s.busy_computer(quiet) and s.busy_computer(loud)
    print(f"{'ok  ' if works else 'OPEN'}  the rule for a busy computer: only our own load: {seen(quiet)}. With three other programs: {seen(loud)}{'' if works else '. It is not used'}", flush=True)


def kept():
    """A result that Git ignores is refused."""
    with tempfile.TemporaryDirectory() as place:
        subprocess.run(["git", "init", "-q", place], check=True)
        (Path(place) / ".gitignore").write_text("results/\n")
        (Path(place) / "results").mkdir()
        done = subprocess.run([sys.executable, str(HERE / "speed.py"), "run", "--bin", str(FAKE), "--commit", "fake", "--runs", "1", "--only", "app", "--out", f"{place}/results/a.json"], capture_output=True, text=True, env={**os.environ, "SPEED_SIZE": "tiny"})
        say(done.returncode != 0 and "ignore" in done.stderr and not list(Path(place).glob("results/*")), f"a result that Git ignores is refused: {done.stderr.strip()[-120:]}")
    default = subprocess.run([sys.executable, str(HERE / "speed.py"), "where"], capture_output=True, text=True).stdout.strip()
    say(bool(default) and subprocess.run(["git", "check-ignore", "-q", default], cwd=HERE).returncode == 1, "the usual place for results is kept by Git")


if __name__ == "__main__":
    judged()
    counted()
    kept()
    with tempfile.TemporaryDirectory() as folder:
        measured(folder)
    compared()
    print(f"\n{problems} problems" if problems else "\nspeed.py tells a slow server from a fast one, and noise from both.")
    sys.exit(1 if problems else 0)
