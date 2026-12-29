"""Tries what the plan needs of the protocol, with the stand-in for the model. Prints one line for each."""

import json
import sys
import tempfile
import time
from pathlib import Path

import box
from talk import Talk

found = []


def tell(name, good, seen=""):
    found.append(bool(good))
    print(f"{'yes' if good else 'NO '}  {name}: {' '.join(str(seen).split())[:260]}", flush=True)


def main():
    box.nets()
    base = Path(tempfile.mkdtemp(prefix="fk-trial-"))
    work, home = base / "work", base / "home"
    work.mkdir(), home.mkdir()
    (work / "AGENTS.md").write_text("# Who you are\n\nYou are the agent of the invented shop. The word is teapot-7.\n")
    skill = work / ".agents/skills/count-tea/SKILL.md"
    skill.parent.mkdir(parents=True)
    skill.write_text("---\nname: count-tea\ndescription: How the shop counts its tea.\n---\nCount in packs.\n")
    box.docker("rm", "-f", "fk-trial-model", check=False)
    box.docker("run", "-d", "--name", "fk-trial-model", "--label", "fk-trial", "--network", box.OPEN, "-v", f"{box.HERE / 'standin.py'}:/s.py:ro", box.IMAGE, "python3", "/s.py")
    box.proxy(base / "state", limit=5.0, model="http://fk-trial-model:9000")

    begun = time.time()
    one = Talk("fk-trial-one", work, home)
    has = one.begin()
    tell("it starts in the container", True, f"{time.time() - begun:.1f} s, {has['agentCapabilities']}")
    begin = one.call("session/new", {"cwd": "/work", "mcpServers": []})
    session = begin["sessionId"]
    tell("a session", session, [o["currentValue"] for o in begin.get("configOptions", [])])
    end = one.call("session/prompt", one.prompt(session, "RUN: echo made > made.txt && id -u && pwd\nRUN: cat made.txt"), 90)
    tell("a task with two commands, and nobody is asked", end["stopReason"] == "end_turn" and (work / "made.txt").exists() and not one.asked, f"{end} {one.said()} {one.kinds()}")
    tools = [p["update"] for _, p in one.updates if p["update"].get("sessionUpdate") in ("tool_call", "tool_call_update")]
    tell("the live work is told", len(tools) >= 4, json.dumps(tools[:2]))
    stats = box.docker("stats", "--no-stream", "--format", "{{.MemUsage}} pids {{.PIDs}}", "fk-trial-one").stdout.strip()
    tell("memory while it waits", True, stats)

    begun = time.time()
    waits = one.send("session/prompt", one.prompt(session, "RUN: setsid sleep 500 & sleep 400; echo late"))
    time.sleep(3)
    try:
        two = one.call("session/prompt", one.prompt(session, "SAY: second"), 8)
        tell("a second prompt during work", False, f"was taken: {two}")
    except Exception as error:
        tell("a second prompt during work is refused, so it must wait with us", True, error or type(error).__name__)
    pressed = time.time()
    one.write({"method": "session/cancel", "params": {"sessionId": session}})
    ended = waits.get(timeout=60)
    left = box.docker("exec", "fk-trial-one", "sh", "-c", "ps -eo args | grep -E '^sleep' || true").stdout.split("\n")
    tell("cancel ends the turn", ended.get("result", {}).get("stopReason") == "cancelled", f"{time.time() - pressed:.1f} s, {ended}")
    tell("cancel ends the command too", not any("400" in x for x in left), left)
    tell("cancel ends what the command left behind", not any("500" in x for x in left), left)
    since = time.time()
    end = one.call("session/prompt", one.prompt(session, "SAY: after the stop"), 60)
    tell("it goes on after a cancel", "after the stop" in one.said(since), end)

    box.docker("kill", "fk-trial-one")
    one.end()
    two = Talk("fk-trial-two", work, home)
    two.begin()
    listed = two.call("session/list", {"cwd": "/work"})
    two.call("session/resume", {"sessionId": session, "cwd": "/work", "mcpServers": []})
    two.call("session/prompt", two.prompt(session, "SAY: back"), 60)
    asked = [json.loads(line) for line in box.docker("exec", "fk-trial-model", "cat", "/tmp/asked.jsonl").stdout.splitlines()]
    last = json.dumps(next(a["asked"] for a in reversed(asked) if "SAY: back" in json.dumps(a["asked"])))
    tell("the session comes back after a kill, with the talk before", "made.txt" in last and "after the stop" in last, f"{len(listed['sessions'])} listed")
    first = json.dumps(asked[0]["asked"])
    tell("AGENTS.md reaches the model", "teapot-7" in last or "teapot-7" in first)
    tell("a skill is known", "count-tea" in last or "count-tea" in first)
    names = sorted({t.get("name", "") for a in asked for t in a["asked"].get("tools", [])})
    tell("the tools", len(names) > 8, ", ".join(names))
    outs = [a["asked"].get("max_tokens") for a in asked]
    tell("the size of a first call", True, f"{len(first)} bytes, max_tokens {outs[:3]}, model {asked[0]['asked'].get('model')}")
    try:
        two.call("session/new", {"cwd": "/work", "mcpServers": [{"type": "http", "name": "factkeep", "url": "http://proxy:8080/mcp", "headers": []}]}, 40)
        tell("an MCP server that is away", True, "the session began all the same")
    except Exception as error:
        tell("an MCP server that is away stops the session", True, error)
    code = two.end()
    tell("it ends when the line is closed", code == 0, code)
    said = box.lines(base / "state/proxy.jsonl")
    tell("what it tried to reach", True, {(l.get("refused") or l.get("host") or l.get("path")): l.get("why", "") for l in said})
    print(f"{sum(found)} of {len(found)}; files in {base}")


if __name__ == "__main__":
    try:
        main()
    finally:
        if "--keep" not in sys.argv:
            box.clear()
