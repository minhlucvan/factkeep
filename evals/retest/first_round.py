#!/usr/bin/env python3
"""How long 5,000 notes of about 2 KB take: into an empty space, and from there to a second computer. docs/limits.md says half a minute to two minutes for the second.

  first_round.py PATH [NOTES]
"""

import sys
import time

from team import Team


def main(program, notes=5000):
    with Team(program) as team:
        one, two = team.cli(team.agent, "one"), team.cli(team.agent, "two")
        company = one.home / "company"
        (company / "notes").mkdir(parents=True)
        for at in range(notes):
            (company / f"notes/n{at}.md").write_text(f"# Note {at}\n\n" + f"Line {at} of an invented note.\n" * 65)
        assert one.run("folder", "suggest", "shop", company, "--part", "notes=notes").returncode == 0
        team.decide(team.ana, "sys/folders/shop", 1)
        (two.home / "company").mkdir()
        for name, who in (("sent to an empty space", one), ("to a second computer", two)):
            begun = time.monotonic()
            done = who.run("folder", "sync", "shop", who.home / "company", patience=900)
            print(f"{notes} notes, {name}: {time.monotonic() - begun:.1f} s, exit {done.returncode}, {done.stdout.strip().splitlines()[-1:]}")
        begun = time.monotonic()
        one.run("folder", "sync", "shop", patience=900)
        print(f"a round in which nothing changed: {time.monotonic() - begun:.1f} s")
        there = sum(1 for _ in (two.home / "company").rglob("*.md"))
        print(f"files on the second computer: {there}")
        return 0 if there == notes else 1


if __name__ == "__main__":
    if len(sys.argv) not in (2, 3):
        raise SystemExit(__doc__)
    sys.exit(main(sys.argv[1], *map(int, sys.argv[2:])))
