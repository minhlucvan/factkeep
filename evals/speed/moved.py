#!/usr/bin/env python3
"""What do moves cost? Two spaces with the same pages at the same addresses. In one of them, some came there by a move.

  moved.py --bin target/release/factkeep [--pages 5000] [--moves 1000]
  moved.py --bin target/release/factkeep --folders 10,1000,10000    what it costs to move one folder

Both servers are asked in turns, so what else the computer does hits both. The rules for "slower" are those of speed.py.
"""

import argparse
import json

import routes
import speed

PAIRS, TIMES = 5, 15
SEARCH = routes.search("word17", "word99")


def commit(server, writes, expected):
    got, _ = server.ask("POST", "/v1/store/commit", {"writes": writes, "expected": expected})
    return json.loads(got)


def fill(server, pages, moves):
    """The first `moves` pages are written at another address and go to their own. Gives the milliseconds of one commit
    that moves 100."""
    def saved(i):
        page = routes.page(i)
        return {**page, "key": page["key"].replace("/", "/old/")} if i < moves else page
    for start in range(0, pages, 500):
        server.ask(*routes.saved([saved(i) for i in range(start, min(start + 500, pages))]))
    took = []
    for start in range(0, moves, 100):
        some = [saved(i)["key"] for i in range(start, min(start + 100, moves))]
        got, _ = server.ask("POST", "/v1/store/get", {"keys": some})
        writes, expected = [], []
        for old, record in zip(some, json.loads(got)["records"]):
            new = old.replace("/old/", "/")
            writes.append({"key": new, "from": old, "fact": record["fact"]})
            expected += [{"key": old, "version": record["version"]}, {"key": new, "version": None}]
        begun = routes.now()
        commit(server, writes, expected)
        took.append((routes.now() - begun) * 1000)
    return took


def asks(server, versions, moves):
    def save(i):
        def ask():
            versions[i] = versions.get(i, 1)
            took = server.ask(*routes.saved([routes.page(i, versions[i])]))[1]
            versions[i] += 1
            return took
        return ask
    near, far = min(9, moves - 1), moves + 9
    def table(): return server.ask(*routes.TABLE)[1]
    def after(): return (save(3)(), table())[1]
    return {
        "open one that moved": lambda: server.ask(*routes.opened(near))[1],
        "open another": lambda: server.ask(*routes.opened(far))[1],
        "table": table,
        "search": lambda: server.ask(*SEARCH)[1],
        "save one that moved": save(3),
        "save another": save(far),
        "table after a save": after,
    }


def restart(server):
    server.stop()
    return {"start": server.start(), "first table": server.ask(*routes.TABLE)[1]}


def folder(program, pages):
    """One folder goes to another name, there and back three times. Every page with nothing said about it is one entry."""
    server = routes.Server(program)
    try:
        names = [f"far/p{i}" for i in range(pages)]
        for start in range(0, pages, 500):
            some = []
            for i in range(start, min(start + 500, pages)):
                some.append({**routes.page(i), "key": names[i]})
            server.ask(*routes.saved(some))
        facts = []
        for start in range(0, pages, 500):
            got, _ = server.ask("POST", "/v1/store/get", {"keys": names[start:start + 500]})
            facts += json.loads(got)["records"]
        def listed(place):
            begun = routes.now()
            got, _ = server.ask("GET", f"/v1/pages?in={place}")
            return json.loads(got), (routes.now() - begun) * 1000
        listed("far")
        took, first, second, entries = [], [], [], []
        here, there = "far", "near"
        for _ in range(6):
            writes, expected = [], []
            for name, record in zip(names, facts):
                old, new = name.replace("far/", here + "/"), name.replace("far/", there + "/")
                writes.append({"key": new, "from": old, "fact": record["fact"]})
                expected += [{"key": old, "version": record["version"]}, {"key": new, "version": None}]
            begun = routes.now()
            # A server takes 1,000 names in one commit, so a larger folder goes in parts.
            parts = [commit(server, writes[i:i + 500], expected[2 * i:2 * i + 1000]) for i in range(0, pages, 500)]
            took.append((routes.now() - begun) * 1000)
            entries.append(sum(len(part["versions"]) for part in parts))
            found, ms = listed(there)
            first.append(ms)
            second.append(listed(there)[1])
            assert there + "/p0" in json.dumps(found), "the list has not followed"
            assert here + "/p0" not in json.dumps(listed(here)[0]), "the list still has the old address"
            here, there = there, here
        ms = {"move": took, "first list after it": first, "the same list again": second}
        return {"pages": pages, "entries": entries[0], "commits": -(-pages // 500), "memory_mb": server.memory(), **{f"{name}, ms": speed.spread(values) for name, values in ms.items()}}
    finally:
        server.close()


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("--bin", required=True)
    ask.add_argument("--pages", type=int, default=5000)
    ask.add_argument("--moves", type=int, default=1000)
    ask.add_argument("--folders", help="sizes of a folder, with commas")
    how = ask.parse_args()
    if how.folders:
        return print(json.dumps([folder(how.bin, int(size)) for size in how.folders.split(",")], indent=1))
    plain, moved = routes.Server(how.bin), routes.Server(how.bin)
    try:
        fill(plain, how.pages, 0)
        took = fill(moved, how.pages, how.moves)
        pairs = {}
        versions = ({}, {})
        for turn in range(PAIRS):
            sides = [(0, plain), (1, moved)][:: 1 if turn % 2 else -1]
            for side, server in sides:
                for name, ms in restart(server).items():
                    pairs.setdefault(name, [[], []])[side].append(ms)
            for name in asks(plain, {}, how.moves):
                values = [[], []]
                for _ in range(TIMES):
                    for side, server in sides:
                        values[side].append(asks(server, versions[side], how.moves)[name]())
                for side in (0, 1):
                    pairs.setdefault(name, [[], []])[side].append(speed.at(values[side], 0.5))
        print(json.dumps({
            "pages": how.pages, "moves": how.moves,
            "move of 100 pages in one commit, ms": speed.spread(took),
            "memory_mb": {"without": plain.memory(), "with": moved.memory()},
            "ms, the middle of each round": {name: {"without": [round(v, 1) for v in a], "with": [round(v, 1) for v in b]} for name, (a, b) in pairs.items()},
        }, indent=1))
    finally:
        plain.close()
        moved.close()


if __name__ == "__main__":
    main()
