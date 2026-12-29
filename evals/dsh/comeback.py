"""Stops a real agent in the middle of work, ends its container, and writes to it in a new one: `comeback.py KEYFILE`."""

import sys
import tempfile
import time
from pathlib import Path

import box
from talk import Talk


def main():
    base = Path(tempfile.mkdtemp(prefix="fk-trial-"))
    work, home = base / "work", base / "home"
    work.mkdir(), home.mkdir()
    box.clear()
    box.nets()
    box.proxy(base / "state", limit=0.2, key=Path(sys.argv[1]))
    try:
        one = Talk("fk-trial-one", work, home)
        one.begin()
        session = one.new()
        waits = one.send("session/prompt", one.prompt(session, "The word of the day is heron. Write numbers.txt with one number for each line, from 1 to 60, in one shell command that sleeps one second after each number. Start it now."))
        for _ in range(60):
            if (work / "numbers.txt").exists():
                break
            time.sleep(0.5)
        time.sleep(3)
        begun = time.time()
        one.write({"method": "session/cancel", "params": {"sessionId": session}})
        print("cancelled:", waits.get(timeout=30).get("result"))
        box.docker("rm", "-f", "fk-trial-one")
        one.end()
        count = len((work / "numbers.txt").read_text().split())
        time.sleep(3)
        print(f"stopped after {time.time() - begun - 3:.1f} s, at line {count}, three seconds later {len((work / 'numbers.txt').read_text().split())}")
        two = Talk("fk-trial-two", work, home)
        two.begin()
        two.call("session/resume", {"sessionId": session, "cwd": "/work", "mcpServers": []})
        end = two.call("session/prompt", two.prompt(session, "I stopped you. In one short sentence: what is the word of the day, and which was the last number in the file? Look at the file, and do not go on with the old work."), 120)
        print(end, two.said()[-300:])
        two.end()
        time.sleep(1)
        said = box.lines(base / "state/proxy.jsonl")
        print(sorted({line.get("model", "") for line in said}), f"{sum(line.get('usd', 0) for line in said):.4f} USD")
    finally:
        box.clear()


if __name__ == "__main__":
    main()
