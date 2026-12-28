#!/usr/bin/env python3
"""Kills a built factkeep while it writes, many times, and counts what is lost or doubled. Invented data, no model.

  crashes.py PATH                 run all but the full disk
  crashes.py PATH server 40       one part, with so many kills
  crashes.py PATH full FOLDER     the full disk. FOLDER is on a small disk image, and never on the disk of the computer

Lost: the program said that it is written, and it is not there. Doubled: one piece of work stands there twice.
"""

import http.client
import json
import os
import random
import signal
import shutil
import sqlite3
import subprocess
import sys
import threading
import time
from collections import Counter
from pathlib import Path

from team import CROWD, Findings, Refused, Team, page, temporary


def whole(found, file, name):
    db = sqlite3.connect(f"file:{file}?mode=ro", uri=True, timeout=30)
    said = db.execute("PRAGMA integrity_check").fetchone()[0]
    db.close()
    found.expect(said == "ok", f"{name}: the file is damaged: {said[:200]}")


def server(found, program, kills=40):
    """Many write new facts, and as many count up in one fact each. Nobody repeats a request that got no answer before looking whether it is there."""
    dice = random.Random(41)
    with Team(program) as team:
        stop, sure, unsure, starts = threading.Event(), {}, set(), []

        def again(work):
            """Until an answer comes. Only for reading."""
            while True:
                try:
                    return work()
                except (OSError, http.client.HTTPException):
                    time.sleep(0.02)
                except Refused as no:
                    if no.status not in (429, 503):
                        raise
                    time.sleep(0.05)

        def fresh(number):
            at = 0
            while not stop.is_set():
                key, at = f"work/w{number}-{at}", at + 1
                pair = f"{key}-twin"
                try:  # Two facts in one commit: both or none.
                    team.commit(team.agent, [(key, at, None, {}), (pair, at, None, {})])
                    sure[key] = sure[pair] = at
                except (OSError, http.client.HTTPException):
                    unsure.add(key)
                    time.sleep(0.02)
                except Refused as no:
                    if no.status not in (429, 503):
                        found.broke.append(f"a plain write was refused: {no}")
                        return

        def counter(number):
            """Counts up in one fact. After a silence it looks, as the guide for agents says."""
            key, saw, value = f"count/c{number}", None, 0
            while not stop.is_set():
                try:
                    team.commit(team.agent, [(key, value + 1, saw, {})])
                    value, saw = value + 1, (saw or 0) + 1
                except (OSError, http.client.HTTPException):
                    now = again(lambda: team.record(team.agent, key))
                    if now:
                        value, saw = now["fact"]["value"], now["version"]
                except Refused as no:
                    if no.status not in (429, 503):
                        found.broke.append(f"a count was refused: {no}")
                        return
                sure[key] = value

        crowd = [threading.Thread(target=work, args=(n,)) for work in (fresh, counter) for n in range(CROWD)]
        [one.start() for one in crowd]
        try:
            for _ in range(kills):
                time.sleep(dice.uniform(0.05, 0.6))
                team.kill()
                begun = time.monotonic()
                team.start()
                starts.append(time.monotonic() - begun)
            time.sleep(0.5)
        finally:
            stop.set()
            [one.join(60) for one in crowd]
        stored = {}
        for key, version, commit, _, fact in team.rows("acme"):
            stored.setdefault(key, []).append((version, commit, json.loads(fact)["value"]))
        lost = [key for key, value in sure.items() if value and (key not in stored or stored[key][-1][2] < value)]
        doubled = [key for key in stored if key.startswith("work/") and len(stored[key]) > 1]
        halves = [key for key in stored if key.startswith("work/") and not key.endswith("-twin") and f"{key}-twin" not in stored]
        found.expect(not lost, f"{len(lost)} confirmed writes are lost, such as {lost[:3]}")
        found.expect(not doubled, f"{len(doubled)} writes stand there twice, such as {doubled[:3]}")
        found.expect(not halves, f"{len(halves)} commits are there by half")
        for key in (key for key in stored if key.startswith("count/")):
            values, versions = [one[2] for one in stored[key]], [one[0] for one in stored[key]]
            found.expect(values == list(range(1, len(values) + 1)), f"{key} did not count one by one")
            found.expect(versions == list(range(1, len(versions) + 1)), f"{key} has versions {versions[:5]}…")
        # What people see comes from a copy beside the store, so it is compared too.
        seen = set(again(lambda: scan(team, "work")))
        found.expect(seen == {key for key in stored if key.startswith("work/")}, "the server shows other facts than those in the file")
        whole(found, team.folder / "workspaces/acme/facts.db", "after the kills")
        found.note(f"{kills} kills. {len(sure)} facts confirmed, {len(unsure)} requests without an answer, of these {sum(key in stored for key in unsure)} were written. Longest start {max(starts):.2f} s")


def scan(team, scope):
    """The keys that the server lists below a place."""
    keys = []
    while True:
        got = team.post(team.ana, "/v1/store/scan", {"scope": scope, "page": {"limit": 1000, **({"after": keys[-1]} if keys else {})}})["keys"]
        if not got:
            return keys
        keys += got


def watch(found, program, kills=40):
    """The program of a folder is killed while both sides change."""
    dice = random.Random(42)
    with Team(program) as team:
        keeper = team.cli(team.agent, "keeper")
        company = keeper.home / "company"
        (company / "notes").mkdir(parents=True)
        for at in range(60):
            (company / f"notes/n{at}.md").write_text(f"start {at}\n")
        assert keeper.run("folder", "suggest", "shop", company, "--part", "notes=notes").returncode == 0
        team.decide(team.ana, "sys/folders/shop", 1)
        keeper.run("folder", "sync", "shop", company)
        here, there, made = {}, {}, 0
        for turn in range(kills):
            one = keeper.begin("folder", "sync", "shop", "--watch")
            time.sleep(dice.uniform(0, 0.3))
            # A folder only shows a few changes a day without asking, so few pages change, and often.
            for _ in range(3):
                at = dice.randrange(0, 60, 2)
                here[at] = f"here {turn}\n"
                (company / f"notes/n{at}.md").write_text(here[at])
            (company / f"notes/new-{turn}.md").write_text(f"new {turn}\n")
            made += 1
            at = dice.choice([1, 3, 5, 7, 9])
            value = team.record(team.ana, f"notes/n{at}")["fact"]["value"]
            value["_artifact"]["body"] = {"markdown": f"there {turn}\n"}
            team.write(team.ana, f"notes/n{at}", value)
            there[at] = f"there {turn}\n"
            time.sleep(dice.uniform(0, 4))
            one.send_signal(signal.SIGKILL)
            one.wait()
        for _ in range(3):
            last = keeper.run("folder", "sync", "shop")
        found.expect(last.returncode == 0, f"after the kills it is not in step: {last.stdout[-400:]}{last.stderr[-200:]}")
        stored = {}
        for key, version, _, _, fact in team.rows("acme"):
            if key.startswith("notes/"):
                stored.setdefault(key, []).append(json.loads(fact)["value"]["_artifact"]["body"].get("markdown"))
        for at, text in {**here, **there}.items():
            found.expect((company / f"notes/n{at}.md").read_text() == text, f"n{at}.md lost its last text")
            found.expect(stored[f"notes/n{at}"][-1] == text, f"the page n{at} lost its last text")
        for turn in range(kills):
            found.expect(stored.get(f"notes/new-{turn}") == [f"new {turn}\n"], f"new-{turn}.md came in as {stored.get(f'notes/new-{turn}')}")
        twice = [key for key, texts in stored.items() if any(a == b for a, b in zip(texts, texts[1:]))]
        found.expect(not twice, f"{len(twice)} pages have the same text in two versions one after another: {twice[:3]}")
        found.expect(len(stored) == 60 + made, f"{len(stored)} pages and not {60 + made}")
        left = [str(one.relative_to(company)) for one in company.rglob("*") if one.is_file() and one.name.startswith(".factkeep")]
        found.note(f"{kills} kills, {made} new files, {len(here)} files and {len(there)} pages changed. Files left behind after the last round: {len(left)}")


def burst(found, program, kills=40):
    """Many new files at once, and a kill while they go in. A kill counts if some of them were there and some were not."""
    dice = random.Random(44)
    with Team(program) as team:
        keeper = team.cli(team.agent, "keeper")
        company = keeper.home / "company"
        (company / "notes").mkdir(parents=True)
        (company / "notes/start.md").write_text("start\n")
        assert keeper.run("folder", "suggest", "shop", company, "--part", "notes=notes").returncode == 0
        team.decide(team.ana, "sys/folders/shop", 1)
        keeper.run("folder", "sync", "shop", company)
        half, many = 0, 1500
        for turn in range(kills):
            for at in range(many):
                (company / f"notes/t{turn}-{at}.md").write_text(f"text {turn} {at}\n" * 10)
            one = keeper.begin("folder", "sync", "shop", "--watch")
            time.sleep(dice.uniform(0.05, 0.5))
            one.send_signal(signal.SIGKILL)
            one.wait()
            there = sum(row[0].startswith(f"notes/t{turn}-") for row in team.rows("acme"))
            half += 0 < there < many
        last = keeper.run("folder", "sync", "shop")
        found.expect(last.returncode == 0, f"after the kills it is not in step: {last.stdout[-300:]}{last.stderr[-200:]}")
        count = Counter(row[0] for row in team.rows("acme") if row[0].startswith("notes/t"))
        found.expect(len(count) == kills * many, f"{kills * many - len(count)} files are not in the space")
        found.expect(set(count.values()) == {1}, f"{sum(n > 1 for n in count.values())} files came in more than once")
        found.expect(sum(1 for _ in (company / "notes").glob("*.md")) == kills * many + 1, "files are gone from the folder")
        found.note(f"{kills} kills, {kills * many} files. {half} kills came in the middle, with some files there and some not")


def store(found, program, kills=60):
    """The command line without a server is killed in the middle of a write."""
    dice = random.Random(43)
    for kind, address in (("SQLite", "sqlite://facts.db"), ("a vault", "vault://./notes")):
        place = temporary("store")
        env = {"PATH": os.environ["PATH"], "HOME": str(place / "home"), "GIT_CONFIG_GLOBAL": "/dev/null"}
        work = place / "work"
        work.mkdir(), (place / "home").mkdir()
        run = lambda *args: subprocess.run([program, *map(str, args)], cwd=work, env=env, capture_output=True, text=True, timeout=60)
        if "vault" in address:
            for args in (["init", "-q", "-b", "main"], ["config", "user.name", "Keeper"], ["config", "user.email", "keeper@example.com"]):
                subprocess.run(["git", *args], cwd=work, env=env, check=True)
        try:
            assert run("init", "--store", address).returncode == 0
            if "vault" in address:  # The settings are for the person to commit.
                for args in (["add", "-A"], ["commit", "-qm", "Settings"]):
                    subprocess.run(["git", *args], cwd=work, env=env, check=True)
            assert run("add", "k/one", "--kind", "asserted", "--value", 0).returncode == 0
            begun = time.monotonic()
            assert run("set", "k/one", "--saw", 1, "--value", 1).returncode == 0
            usual, counted, sure = time.monotonic() - begun, Counter(), [0, 1]
            for value in range(2, kills + 2):
                got = json.loads(run("get", "k/one", "--json").stdout or "{}")
                saw = find(got, "version")
                process = subprocess.Popen([program, "set", "k/one", "--saw", str(saw), "--value", str(value)], cwd=work, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
                time.sleep(dice.random() * usual * 1.2)
                process.send_signal(signal.SIGKILL)
                if process.wait() == 0:
                    counted["ended first"] += 1
                    sure.append(value)
                else:
                    counted["killed"] += 1
                    if run("add", f"k/after-{value}", "--kind", "asserted", "--value", value).returncode:
                        counted["the next write was refused"] += 1
                        time.sleep(3)
                        found.expect(run("add", f"k/after-{value}", "--kind", "asserted", "--value", value).returncode == 0, f"{kind}: after a kill nothing can be written, also not after 3 seconds")
            history = [find(one, "value") for one in listed(json.loads(run("history", "k/one", "--json").stdout))]
            found.expect(set(sure) <= set(history), f"{kind}: lost {sorted(set(sure) - set(history))}")
            found.expect(history == sorted(set(history)), f"{kind}: doubled or out of order: {history}")
            if "vault" in address:
                dirty = subprocess.run(["git", "status", "--porcelain"], cwd=work, env=env, capture_output=True, text=True).stdout
                found.expect(not dirty.strip(), f"{kind}: files are left without a commit: {dirty[:200]}")
            else:
                whole(found, work / "facts.db", kind)
            found.note(f"{kind}: {dict(counted)}, a usual write takes {usual * 1000:.0f} ms")
        finally:
            shutil.rmtree(place, ignore_errors=True)


def find(value, name):
    """The first field of this name, in any depth."""
    if isinstance(value, dict):
        if name in value:
            return value[name]
        value = list(value.values())
    for one in value if isinstance(value, list) else ():
        got = find(one, name)
        if got is not None:
            return got
    return None


def listed(value):
    """The first list of versions in an answer."""
    if isinstance(value, list):
        return value
    return next(got for got in map(listed, value.values()) if got) if isinstance(value, dict) else []


def full(found, program, place):
    """A server and a store on a disk that fills up. Only on a small disk of its own."""
    place = Path(place).resolve()
    size = shutil.disk_usage(place)
    if size.total > 1e9 or os.stat(place).st_dev == os.stat("/").st_dev or os.stat(place).st_dev == os.stat(Path.home()).st_dev:
        raise SystemExit("this is no small disk of its own, so nothing is filled")
    with Team(program) as team:
        team.stop()
        shutil.move(team.folder, place / "team")
        team.folder = place / "team"
        team.start()
        ballast, sure, said = place / "ballast", [], None
        team.save(team.ana, "notes/before", "Before", "Here.")
        for at in range(20_000):
            free = shutil.disk_usage(place).free
            if free > 6e6:  # Most of it goes at once, and the rest by the server itself.
                try:
                    with ballast.open("ab") as file:
                        file.write(b"x" * int(free - 4e6))
                except OSError:  # The disk says more is free than there is.
                    pass
            try:
                team.save(team.agent, f"fill/f{at}", "Fill", "words " * 3000)
                sure.append(f"fill/f{at}")
            except (Refused, OSError, http.client.HTTPException) as no:
                said = no
                break
        found.expect(said is not None, "the disk was never full")
        found.note(f"{len(sure)} pages were written, then it said: {str(said)[:300]}")
        found.expect(isinstance(said, Refused) and said.status >= 500, "a full disk is not told as a fault of the server")
        found.expect(any(word in str(said).lower() for word in ("disk", "space", "full")), "the answer does not say that the disk is full")
        told = [line for line in (team.home / "server.log").read_text().splitlines() if any(word in line.lower() for word in ("disk", "space left", "full"))]
        found.note(f"the log of the server says: {told[-1][:300] if told else 'nothing about the disk'}")
        found.expect(team.process.poll() is None, "the server ended")
        try:
            found.expect(bool(team.record(team.ana, "notes/before")), "nothing can be read while the disk is full")
        except (Refused, OSError, http.client.HTTPException) as no:
            found.expect(False, f"nothing can be read while the disk is full: {no}")
        for start in (False, True):  # Once going on, and once after a kill on the full disk.
            if start:
                team.kill()
                try:
                    team.start()
                except RuntimeError as no:
                    found.note(f"on a full disk the server does not start: {str(no)[-300:]}")
            stored = {row[0] for row in team.rows("acme")}
            found.expect(set(sure) <= stored, f"{len(set(sure) - stored)} confirmed pages are lost")
        ballast.unlink()
        if team.process.poll() is not None:
            team.start()
        end, good = time.monotonic() + 30, False
        while not good and time.monotonic() < end:
            try:
                team.save(team.agent, "notes/after", "After", "Room again.")
                good = True
            except (Refused, OSError, http.client.HTTPException) as no:
                said = no
                time.sleep(1)
        found.expect(good, f"with room again nothing can be written within 30 s: {said}")
        whole(found, team.folder / "workspaces/acme/facts.db", "after the full disk")
        team.stop()
        shutil.rmtree(team.folder)


def full_store(found, program, place):
    """The command line without a server on a disk that fills up."""
    for kind, address in (("SQLite", "sqlite://facts.db"), ("a vault", "vault://./notes")):
        work = Path(place).resolve() / kind.replace(" ", "-")
        work.mkdir()
        env = {"PATH": os.environ["PATH"], "HOME": str(temporary("home")), "GIT_CONFIG_GLOBAL": "/dev/null"}
        run = lambda *args: subprocess.run([program, *map(str, args)], cwd=work, env=env, capture_output=True, text=True, timeout=60)
        git = lambda *args: subprocess.run(["git", *args], cwd=work, env=env, capture_output=True, text=True)
        if "vault" in address:
            git("init", "-q", "-b", "main"), git("config", "user.name", "Keeper"), git("config", "user.email", "keeper@example.com")
        assert run("init", "--store", address).returncode == 0
        git("add", "-A"), git("commit", "-qm", "Settings")
        ballast, sure = work.parent / "ballast", []
        ballast.write_bytes(b"x" * 35_000_000)  # Taken away later, so that there is room for certain.
        for at in range(3000):
            done = run("add", f"fill/f{at}", "--kind", "asserted", "--value", "word " * 4000)
            if done.returncode:
                break
            sure.append(f"fill/f{at}")
        found.note(f"{kind}: {len(sure)} facts, then: {done.stderr.strip()[:300]}")
        found.expect(done.returncode and "panicked" not in done.stderr and any(word in done.stderr.lower() for word in ("disk", "space", "full")), f"{kind}: the message does not say that the disk is full")
        ballast.unlink()
        begun = time.monotonic()  # The disk itself can need a moment to give the room back.
        while (after := run("add", "note/after", "--kind", "asserted", "--value", 1)).returncode and time.monotonic() - begun < 30:
            time.sleep(0.5)
        found.note(f"{kind}: {time.monotonic() - begun:.1f} s after {shutil.disk_usage(place).free / 1e6:.0f} MB were free, a write {'failed still' if after.returncode else 'was taken'}")
        found.expect(after.returncode == 0, f"{kind}: with room again nothing can be written: {after.stderr.strip()[:300]}")
        there = {one["key"] for one in json.loads(run("find", "--scope", "fill", "--limit", 5000, "--json").stdout)["facts"]}
        found.expect(set(sure) <= there, f"{kind}: {len(set(sure) - there)} confirmed facts are lost")
        if "vault" in address:
            dirty = git("status", "--porcelain").stdout
            found.expect(not dirty.strip(), f"{kind}: files are left without a commit: {dirty[:200]}")
        shutil.rmtree(work)


PARTS = {"server": server, "watch": watch, "burst": burst, "store": store}


def main(program, word="", more=None):
    program, found = str(Path(program).resolve()), Findings()
    if word == "full":
        found.part("full, a server", full, program, more)
        found.part("full, a store", full_store, program, more)
    else:
        for name, work in PARTS.items():
            if word in ("", name):
                found.part(name, work, program, *([int(more)] if more else []))
    return found.end()


if __name__ == "__main__":
    if len(sys.argv) not in (2, 3, 4) or (sys.argv[2:3] == ["full"] and len(sys.argv) != 4):
        raise SystemExit(__doc__)
    sys.exit(main(*sys.argv[1:]))
