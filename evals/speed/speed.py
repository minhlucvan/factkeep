#!/usr/bin/env python3
"""How fast is a build of Factkeep? Invented data, one computer, no packages. The rules are in README.md.

  speed.py run --bin target/release/factkeep            about a minute for each run
  speed.py run --bin ... --long --runs 1                started by hand
  speed.py compare --old PROGRAM --new PROGRAM          both in turns: slower, faster, or no difference shown
  speed.py show FILE...
"""

import argparse
import asyncio
import ctypes
import hashlib
import json
import multiprocessing
import os
import platform
import re
import sqlite3
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import routes
from routes import KEYS, now

HERE = Path(__file__).resolve().parent
SAME = "no difference shown"
READERS, PAUSE = 20, 0.5  # who reads the table while others save, and the seconds between two looks
AGENTS = 64  # requests of agents at the same time. A space works on 32
OTHERS = 0.75  # so many cores may other programs use on average, if a rule that is not used yet should call it quiet
SIZES = {
    "tiny": {"pages": [20], "crowds": [(20, 10, 5, 2)], "first": (20, 2), "agents": (20, 10), "versions": [3], "times": 5, "rest": 0.1},  # for selftest.py
    "short": {"pages": [1000, 5000], "crowds": [(1000, 100, 5, 6)], "first": (5000, 3), "agents": (5000, 15), "versions": [100], "times": 15, "rest": 1.5},
    "long": {"pages": [1000, 5000, 20_000, 100_000], "crowds": [(5000, w, s, 12) for w in (10, 100, 1000) for s in (5, 40)], "first": (20_000, 5), "agents": (20_000, 100), "versions": [100, 500], "times": 30, "rest": 1.5},
}


def at(values, part):
    ordered = sorted(values)
    return round(ordered[min(len(ordered) - 1, int(len(ordered) * part))], 1) if ordered else None


def spread(values):
    return {"n": len(values), "p50": at(values, 0.5), **({"p99": at(values, 0.99)} if len(values) >= 100 else {}), "max": at(values, 1)}


# ---------- the parts. Each starts servers of its own and gives numbers


def pages(program, size):
    """One person who waits for each answer. The store grows from one size to the next."""
    server, done, version, out = routes.Server(program), 0, 1, []
    try:
        for many in size["pages"]:
            begun = now()
            for start in range(done, many, 500):
                server.ask(*routes.saved([routes.page(i) for i in range(start, min(start + 500, many))]))
            filled, done = now() - begun, many
            server.stop()
            row = {"pages": many, "fill_s": round(filled, 1), "start_ms": round(server.start(), 1), "first_table_ms": round(server.ask(*routes.TABLE)[1], 1), "first_search_ms": round(server.ask(*routes.search("word17"))[1], 1)}
            # The stop above comes while the index is still being made. Now it is whole, as on a usual day.
            server.stop()
            server.start()
            row["restart_table_ms"] = round(server.ask(*routes.TABLE)[1], 1)
            row["restart_search_ms"] = round(server.ask(*routes.search("word17"))[1], 1)

            def save():
                nonlocal version
                took = server.ask(*routes.saved([routes.page(3, version)]))[1]
                version += 1
                return took

            def table(): return server.ask(*routes.TABLE)[1]
            def after_a_save(): return (save(), table())[1]
            asks = {"table": table, "search": lambda: server.ask(*routes.search("word17", "word99"))[1], "open": lambda: server.ask(*routes.opened(9))[1], "save": save, "table_after_save": after_a_save}
            out.append({**row, **{name: spread([ask() for _ in range(size["times"])]) for name, ask in asks.items()}, "memory_mb": server.memory()})
        return out
    finally:
        server.close()


def history(program, size):
    server, version, out = routes.Server(program), 1, []
    try:
        server.ask(*routes.saved([routes.page(i) for i in range(10)]))
        for many in size["versions"]:
            while version < many:
                server.ask(*routes.saved([routes.page(3, version)]))
                version += 1
            out.append({"versions": many, "open": spread([server.ask(*routes.opened(3))[1] for _ in range(size["times"])])})
        return out
    finally:
        server.close()


def app(program, size):
    server = routes.Server(program)
    try:
        cookie = server.sign_in()
        got = [server.app(cookie) for _ in range(size["times"])]
        return {"files": got[0][1], "kb": got[0][2] // 1024, "load": spread([took for took, _, _ in got])}
    finally:
        server.close()


class Line:
    """One connection that stays open, for a person among many."""

    def __init__(self, port, key, name):
        self.port, self.key, self.name, self.reader = port, key, name, None

    async def ask(self, method, path, body):
        if self.reader is None:
            self.reader, self.writer = await asyncio.open_connection("127.0.0.1", self.port, limit=2**24)
        data = json.dumps(body).encode() if body is not None else b""
        self.writer.write(f"{method} {path} HTTP/1.1\r\nHost: speed\r\nAuthorization: Bearer {self.key}\r\nX-Factkeep-Instance: {self.name}\r\nContent-Type: application/json\r\nContent-Length: {len(data)}\r\n\r\n".encode() + data)
        await self.writer.drain()
        head = (await self.reader.readuntil(b"\r\n\r\n")).decode().lower()
        got = await self.reader.readexactly(int(re.search(r"content-length: *(\d+)", head)[1]))
        if "connection: close" in head:
            self.writer.close()
            self.reader = None
        return int(head.split()[1]), got


async def own_lateness(found):
    """How late this program is with its own work. What it notes too late looks like a slow server."""
    fault = float(os.environ.get("SPEED_LATE") or 0)  # selftest.py makes us late on purpose
    while True:
        begun = now()
        await asyncio.sleep(0.01)
        time.sleep(fault)
        found.append((now() - begun - 0.01) * 1000)


def watch(port, keys, numbers, since, ready, stop, results):
    """A process of its own with some of the watchers. It notes when each of them hears of a new version."""

    async def one(i, heard, errors):
        line, after = Line(port, keys[i % KEYS], f"watcher-{i}"), since
        while True:
            code, data = await line.ask("POST", routes.NEWS, routes.news(after, 20))
            moment = now()
            if code != 200:
                errors.append(f"a watcher got {code}")
                await asyncio.sleep(0.5)
                continue
            got = json.loads(data)
            after = got["upto"]
            heard += [(new["key"], new["version"], moment) for new in got["changed"]]

    async def main():
        heard, errors, late = [], [], []
        tasks = [asyncio.create_task(one(i, heard, errors)) for i in numbers] + [asyncio.create_task(own_lateness(late))]
        await asyncio.sleep(1)
        ready.set()
        while not stop.is_set():
            await asyncio.sleep(0.05)
        errors += [f"a watcher ended: {task.exception()!r}"[:100] for task in tasks if task.done()]
        [task.cancel() for task in tasks]
        results.put((heard, errors, late))

    asyncio.run(main())


async def busy(server, saves, seconds, one_first):
    """Saves come at fixed moments, spread over the second. A time counts from the moment it was due, so that no wait is hidden."""
    due, saved, tables, errors, late = {}, [], [], [], []
    lateness = asyncio.create_task(own_lateness(late))
    if one_first:
        await Line(server.port, server.keys[0], "first").ask(*routes.TABLE)
    begun = now() + 0.2

    async def save(i):
        line, version = Line(server.port, server.keys[i % KEYS], f"saver-{i}"), 1
        for turn in range(seconds):
            moment = begun + turn + i / saves
            await asyncio.sleep(max(0, moment - now()))
            code, _ = await line.ask(*routes.saved([routes.page(i, version)]))
            if code == 200:
                version += 1
                due[routes.key(i), version] = moment
                saved.append((now() - moment) * 1000)
            else:
                errors.append(f"a save got {code}")

    async def read(i):
        line = Line(server.port, server.keys[(i + 7) % KEYS], f"reader-{i}")
        for turn in range(int(seconds / PAUSE)):
            moment = begun + turn * PAUSE  # all 20 at once, so that only the way differs
            await asyncio.sleep(max(0, moment - now()))
            code, _ = await line.ask(*routes.TABLE)
            if code == 200:
                tables.append((round(moment - begun, 2), round((now() - moment) * 1000, 1)))
            else:
                errors.append(f"a table got {code}")

    await asyncio.gather(*map(save, range(saves)), *map(read, range(READERS)))
    await asyncio.sleep(1)  # for the last news
    lateness.cancel()
    return due, saved, tables, errors, late


def together(program, many, watching, saves, seconds, one_first=True):
    """Many people at once: some watch, some save, and 20 look at the same table twice a second."""
    server, workers, stop = routes.Server(program), [], multiprocessing.Event()
    try:
        for start in range(0, many, 500):
            server.ask(*routes.saved([routes.page(i) for i in range(start, min(start + 500, many))]))
        server.stop()
        server.start()
        since, results, count = server.newest(), multiprocessing.Queue(), min(4, -(-watching // 50))
        for n in range(count):
            ready = multiprocessing.Event()
            workers.append((multiprocessing.Process(target=watch, args=(server.port, server.keys, range(n, watching, count), since, ready, stop, results), daemon=True), ready))
            workers[-1][0].start()
        if not all(ready.wait(60) for _, ready in workers):
            raise SystemExit("the watchers did not start")
        used = server.processor()
        due, saved, tables, errors, late = asyncio.run(busy(server, saves, seconds, one_first))
        used, memory = server.processor() - used, server.memory()
        stop.set()
        news = []
        for _ in workers:
            heard, wrong, theirs = results.get(timeout=60)
            errors, late = errors + wrong, late + theirs
            news += [(moment - due[key, version]) * 1000 for key, version, moment in heard if (key, version) in due]
        took = [ms for _, ms in tables]
        numbers = {"news": spread(news), "save": spread(saved), "table": spread(took)}
        own = {"p50": at(late, 0.5), "p99": at(late, 0.99)}
        about_us = [f"{name}.{q}" for name, values in numbers.items() for q in own if values.get(q) and own[q] > max(5, values[q] / 10)]
        slow = sorted(t for t in tables if t[1] > max(100, 5 * statistics.median(took)))
        return {"pages": many, "watching": watching, "saves_a_second": saves, "seconds": seconds, **numbers, "news_expected": len(due) * watching, "news_arrived": len(news), "slow": slow, "own_late": own, "about_us": about_us,
                "errors": sorted(set(errors)), "memory_mb": memory, "processor_ms": round(used)}
    finally:
        stop.set()
        for worker, _ in workers:
            worker.join(5)
            worker.kill()
        server.close()


def crowd(program, size):
    return [together(program, *one) for one in size["crowds"]]


def first(program, size):
    """Why are a few tables slow? Three ways that differ in one thing each. `slow` lists the second and the milliseconds."""
    many, seconds = size["first"]
    return {"all_at_once": together(program, many, 0, 0, seconds, one_first=False), "one_first": together(program, many, 0, 0, seconds), "one_first_and_saves": together(program, many, 0, 5, seconds)}


def press(port, keys, ready, stop, results):
    """A process with the agents. Each asks again as soon as it has an answer, so they take every place that the server gives them."""
    async def main():
        answers, others = [0], []

        async def one(i):
            line = Line(port, keys[i % len(keys)], f"agent-{i}")
            while not stop.is_set():
                code, _ = await line.ask(*routes.search("word17", "word99"), None)
                answers[0] += code == 200
                if code != 200:  # a refusal says when to come back, and these agents come sooner
                    others.append(code)
                    await asyncio.sleep(0.05)
                if answers[0] >= AGENTS:
                    ready.set()

        await asyncio.gather(*map(one, range(AGENTS)))
        results.put((answers[0], len(others), sorted(set(others))))
    asyncio.run(main())


def agents(program, size):
    """The agents hold every place that they can get, while one person opens and saves a page, one after the other."""
    many, times = size["agents"]
    server, stop, ready, results = routes.Server(program), multiprocessing.Event(), multiprocessing.Event(), multiprocessing.Queue()
    worker = None
    try:
        for start in range(0, many, 500):
            server.ask(*routes.saved([routes.page(i) for i in range(start, min(start + 500, many))]))
        server.stop()
        keys = [server.new_key(f"agents/a{i}", "work") for i in range(4)]
        server.start()
        server.ask(*routes.search("word17", "word99"))
        worker = multiprocessing.Process(target=press, args=(server.port, keys, ready, stop, results), daemon=True)
        worker.start()
        if not ready.wait(60):
            raise SystemExit("the agents did not start")
        begun, opened, saved = now(), [], []
        for turn in range(times):
            opened.append(server.ask(*routes.opened(9))[1])
            saved.append(server.ask(*routes.saved([routes.page(3, turn + 1)]))[1])
            time.sleep(0.05)
        took = now() - begun
        stop.set()
        answers, refused, codes = results.get(timeout=60)
        return {"agents": AGENTS, "pages": many, "open": spread(opened), "save": spread(saved), "seconds": round(took, 1), "answers_to_agents": answers, "refused_to_agents": refused, "codes": codes}
    finally:
        stop.set()
        if worker:
            worker.join(5)
            worker.kill()
        server.close()


PARTS = {"pages": pages, "crowd": crowd, "first": first, "agents": agents, "history": history, "app": app}


# ---------- how busy the computer is


def ruler():
    """The same small work each time, for the processor and for the disk. It is shown and judges nothing: an idle processor slows its clock, so the ruler was slow after our own part, and it missed a build in the middle."""
    begun, data = now(), b""
    for _ in range(150_000):
        data = hashlib.sha256(data).digest()
    processor = now() - begun
    with tempfile.TemporaryDirectory() as place:
        store = sqlite3.connect(f"{place}/ruler.db", isolation_level=None)
        store.execute("PRAGMA synchronous = FULL")
        store.execute("CREATE TABLE lines (line)")
        begun = now()
        for i in range(50):
            store.execute("INSERT INTO lines VALUES (?)", (i,))
        disk = now() - begun
        store.close()
    return {"processor_ms": round(processor * 1000, 1), "disk_ms": round(disk * 1000, 1), "load": round(os.getloadavg()[0], 1)}


def worked():
    """Seconds of processor time since the computer started, of all programs together, also of those that have ended."""
    if sys.platform == "darwin":
        system, ticks, count = ctypes.CDLL(None), (ctypes.c_uint32 * 4)(), ctypes.c_uint32(4)
        if system.host_statistics(system.mach_host_self(), 3, ticks, ctypes.byref(count)):  # 3: user, system, idle, nice
            raise SystemExit("macOS does not say how busy the processor is")
        return [ticks[0], ticks[1], ticks[3]]
    user, nice, kernel, _, _, irq, soft, *_ = map(int, Path("/proc/stat").read_text().split("\n")[0].split()[1:])
    return [user, nice, kernel + irq + soft]


def others(work):
    """Does this work, and gives its result, its seconds, and how many cores we and all others used meanwhile. A server and watchers that have ended count as ours."""
    begun, ours, everybody = now(), sum(os.times()[:4]), worked()
    result = work()
    ours, took = sum(os.times()[:4]) - ours, now() - begun
    everybody = sum((after - early) % 2**32 for early, after in zip(everybody, worked())) / os.sysconf("SC_CLK_TCK")  # macOS counts in 32 bits, and begins again
    return result, took, round(ours / took, 2), round(max(0, everybody - ours) / took, 2)


def measured(name, program, size):
    """One part. Just before it we do nothing for a moment and count what others use then. Both counts are shown, and nothing is judged with them: see README.md."""
    before = ruler()
    _, _, _, rest = others(lambda: time.sleep(size["rest"]))
    result, took, ours, during = others(lambda: PARTS[name](program, size))
    return {"took_s": round(took, 1), "rulers": [before, ruler()], "ours": ours, "others_at_rest": rest, "others": during, "result": result}


def busy_computer(one):
    """A rule that is NOT used yet: others worked before the part, or much more during it. selftest.py tries it, and says when it can be used."""
    return one["others_at_rest"] > OTHERS or one["others"] - one["others_at_rest"] > OTHERS


# ---------- two builds


def numbers(name, result):
    """What is compared: times, memory and size. Never the slowest hundredth, which jumps too much."""
    rows = result if isinstance(result, list) else [result]
    label = {"pages": "pages", "crowd": "watching", "agents": "agents", "history": "versions"}.get(name)
    found = {}
    for row in rows:
        begins = f"{name}[{row[label]}{', ' + str(row['saves_a_second']) + ' saves' if name == 'crowd' else ''}]" if label else name
        for field, value in row.items():
            if isinstance(value, dict) and value.get("p50") is not None and field != "own_late":
                found[f"{begins}.{field}.p50"] = value["p50"]
            elif field in ("start_ms", "first_table_ms", "first_search_ms", "restart_table_ms", "restart_search_ms", "memory_mb", "processor_ms", "kb"):
                found[f"{begins}.{field}"] = value
    return found


def judge(pairs):
    """`pairs`: (old, new). A difference needs 10%, 2 (ms, MB or KB), and the same direction in every pair."""
    middle = statistics.median(new / old for old, new in pairs) if all(old for old, _ in pairs) else 1
    if abs(statistics.median(new - old for old, new in pairs)) < 2 or 0.9 < middle < 1.1:
        return SAME
    if all(new > old for old, new in pairs) and middle > 1:
        return "slower"
    return "faster" if all(new < old for old, new in pairs) and middle < 1 else SAME


def pairs_of(name, old, new, size, wanted=5):
    """Runs both in turns, first one and then the other."""
    return [{which: measured(name, old if which == "old" else new, size) for which in (("old", "new") if turn % 2 == 0 else ("new", "old"))} for turn in range(wanted)]


def compare(old, new, names, size, say):
    compared, runs = {}, {}
    for name in names:
        good = runs[name] = pairs_of(name, old, new, size)
        values = lambda pairs: {key: [(numbers(name, p["old"]["result"])[key], numbers(name, p["new"]["result"])[key]) for p in pairs] for key in numbers(name, pairs[0]["old"]["result"])}
        once = values(good)
        words = {key: judge(pairs) for key, pairs in once.items()}
        if any(word != SAME for word in words.values()):  # with so many numbers, chance alone makes one look different now and then
            again = pairs_of(name, old, new, size)
            runs[name] = good + again
            twice = values(again)
            words = {key: word if word == SAME or judge(twice[key]) == word else SAME for key, word in words.items()}
        for key, pairs in once.items():
            ratios = [new / old if old else 1 for old, new in pairs]
            compared[key] = {"words": words[key], "old": statistics.median(o for o, _ in pairs), "new": statistics.median(n for _, n in pairs), "could_see": f"{100 * max(0.1, 1 - min(ratios), max(ratios) - 1):.0f}%"}
            say(f"{key}: {words[key]}, {compared[key]['old']} and {compared[key]['new']}")
        say(f"{name}: others used {used([one for pair in runs[name] for one in pair.values()])}")
    return compared, runs


def used(ones):
    rest, during = ([one[k] for one in ones] for k in ("others_at_rest", "others"))
    return f"{min(rest)} to {max(rest)} cores just before, and {min(during)} to {max(during)} during it"


# ---------- the command


def head():
    done = subprocess.run(["git", "describe", "--always", "--dirty=-changed", "--exclude=*"], cwd=HERE, capture_output=True, text=True)
    return done.stdout.strip() or "unknown"


def place(commit):
    return HERE / "results" / f"{time.strftime('%Y-%m-%d-%H%M')}-{commit}.json"


def fingerprint(program):
    return hashlib.sha256(Path(program).read_bytes()).hexdigest()


def show(record):
    if record["what"] == "compare":
        print(f"{record['old_commit']} and then {record['commit']}")
        for key, one in record["compared"].items():
            print(f"  {key:<48}{one['words']:<24}" + (f"{one['old']:>9} {one['new']:>9}   could see {one['could_see']}" if "old" in one else ""))
        return
    print(f"commit {record['commit']}, {record['size']}, {len(record['runs'])} runs, {record['system']}, {record['cores']} cores\n  the middle run, and from the lowest to the highest")
    found, marks = {}, []
    for n, run in enumerate(record["runs"], 1):
        for name, one in run.items():
            if "others" in one:
                marks.append(f"run {n}, {name}: others used " + (f"{one['others_at_rest']} cores just before, and " if "others_at_rest" in one else "") + f"{one['others']} during it. We used {one['ours']}")
            if name == "first":
                marks += [f"run {n}, first, {way}: {len(got['slow'])} slow tables of {got['table']['n']}, at second {sorted({s for s, _ in got['slow']})}, the usual one {got['table']['p50']} ms, the slowest {got['table']['max']} ms" for way, got in one["result"].items()]
                continue
            if name == "agents":
                marks.append(f"run {n}, agents: {one['result']['answers_to_agents']} answers and {one['result']['refused_to_agents']} refusals {one['result']['codes']} in {one['result']['seconds']} s. The slowest open took {one['result']['open']['max']} ms, the slowest save {one['result']['save']['max']} ms")
            marks += [f"run {n}, {name}: {got['about_us']} are about this program and not about the server" for got in (one["result"] if name == "crowd" else []) if got["about_us"]]
            marks += [f"run {n}, {name}: {got['news_arrived']} of {got['news_expected']} news, {got['errors']}" for got in (one["result"] if name == "crowd" else []) if got["errors"] or got["news_arrived"] != got["news_expected"]]
            for key, value in numbers(name, one["result"]).items():
                found.setdefault(key, []).append(value)
    for key, values in found.items():
        print(f"  {key:<48}{statistics.median(values):>9}   {min(values)} to {max(values)}")
    print("\n".join(f"  {mark}" for mark in marks))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="what", required=True)
    one, two = commands.add_parser("run"), commands.add_parser("compare")
    one.add_argument("--bin", required=True, help="a release build")
    one.add_argument("--runs", type=int, default=3)
    two.add_argument("--old", required=True)
    two.add_argument("--new", required=True)
    two.add_argument("--old-commit", default="the old build")
    for part in (one, two):
        part.add_argument("--long", action="store_true")
        part.add_argument("--only", help=f"some of {','.join(PARTS)}")
        part.add_argument("--commit", default=head(), help="of the new build, if it is not the one checked out here")
        part.add_argument("--out", help="a file, instead of one in results/")
    commands.add_parser("show").add_argument("files", nargs="+")
    commands.add_parser("where", help="where the next result would be kept")
    given = parser.parse_args()
    if given.what == "where":
        return print(place(head()))
    if given.what == "show":
        return [show(json.loads(Path(f).read_text())) for f in given.files] and None
    kind = os.environ.get("SPEED_SIZE") or ("long" if given.long else "short")
    names = given.only.split(",") if given.only else [n for n in PARTS if given.what == "run" or n != "first"]
    if unknown := set(names) - set(PARTS):
        raise SystemExit(f"no such part: {', '.join(unknown)}. There are {', '.join(PARTS)}")
    out = Path(given.out).resolve() if given.out else place(given.commit)
    out.parent.mkdir(parents=True, exist_ok=True)
    if subprocess.run(["git", "check-ignore", "-q", str(out)], cwd=out.parent, capture_output=True).returncode == 0:
        raise SystemExit("Git would ignore this result, and then only this computer has it: use another place, or change .gitignore")
    record = {"format": 2, "what": given.what, "size": kind, "commit": given.commit, "at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), "system": f"{platform.system()} {platform.release()} {platform.machine()}", "cores": os.cpu_count(), "python": platform.python_version()}
    say = lambda words: print(words, file=sys.stderr, flush=True)
    if given.what == "compare":
        record |= {"old_commit": given.old_commit, "programs": {"old": fingerprint(given.old), "new": fingerprint(given.new)}}
        record["compared"], record["runs"] = compare(given.old, given.new, names, SIZES[kind], say)
    else:
        record |= {"program": fingerprint(given.bin), "runs": []}
        for n in range(1, given.runs + 1):
            run = {}
            for name in names:
                run[name] = measured(name, given.bin, SIZES[kind])
                say(f"run {n}, {name}: {run[name]['took_s']} s")
            record["runs"].append(run)
    out.write_text(json.dumps(record, indent=1) + "\n")
    show(record)
    print(f"kept in {out}")


if __name__ == "__main__":
    main()
