"""Starts one fresh headless agent in a folder of its own and measures what it did."""

import json
import os
import re
import shutil
import signal
import subprocess
import sys
import threading
import time
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
TOOLS = ["Read", "Grep", "Glob", "Edit", "Write", "Bash"]


def main_checkout():
    """The repository itself, also when this runs in a worktree of it."""
    text = str(REPO)
    return Path(text.split("/.claude/worktrees/")[0])


def settings(write=(), local=False):
    home = Path.home()
    hidden = [REPO, main_checkout(), home / "Documents", home / "Desktop", home / "Downloads"]
    return json.dumps({"sandbox": {
        "enabled": True, "failIfUnavailable": True, "autoAllowBashIfSandboxed": True, "allowUnsandboxedCommands": False,
        "filesystem": {"denyRead": sorted({str(p) for p in hidden}), **({"allowWrite": [str(p) for p in write]} if write else {})}, "network": {"allowedDomains": [], **({"allowLocalBinding": True} if local else {})}}})  # `local`: commands may reach servers on this computer, and nothing else


class Package:
    """What a team installs in Claude Code: a folder with skills and perhaps an MCP server."""

    def __init__(self, folder):
        self.folder = Path(folder)
        about = json.loads((self.folder / ".claude-plugin/plugin.json").read_text())
        self.name = about["name"]
        self.listed = {}  # name of a skill -> the characters that every session sees of it
        for file in sorted(self.folder.glob("skills/*/SKILL.md")):
            head = file.read_text().split("---\n")[1]
            said = re.search(r"(?ms)^description:[ ]*[|>]?-?\s*(.*?)(?=^\w[\w-]*:|\Z)", head)
            self.listed[f"{self.name}:{file.parent.name}"] = len(said.group(1).strip()) if said else 0
        beside = self.folder / ".mcp.json"
        servers = about.get("mcpServers") or (json.loads(beside.read_text()) if beside.exists() else {})
        if isinstance(servers, str):
            servers = json.loads((self.folder / servers).read_text())
        servers = servers.get("mcpServers", servers)
        self.servers = json.loads(json.dumps(servers).replace("${CLAUDE_PLUGIN_ROOT}", str(self.folder)))
        if not self.listed:
            raise SystemExit(f"{folder} has no skills/NAME/SKILL.md")

    @property
    def always(self):
        return sum(len(name) + count for name, count in self.listed.items())


def command(claude, model, schema, budget, mcp=None, skills=False, package=None, write=(), local=False):
    args = [shutil.which(claude[0]) or claude[0], *claude[1:], "-p", "--model", model, "--effort", "medium", "--output-format", "stream-json", "--verbose",
            "--restricted", "--no-session-persistence", "--no-chrome",
            "--permission-mode", "dontAsk", "--max-budget-usd", str(budget), "--settings", settings(write, local),
            "--json-schema", json.dumps(schema)]
    allowed = TOOLS + (["Skill"] if skills else [])
    args += ["--tools", ",".join(allowed)] + ([] if skills else ["--disable-slash-commands"])
    args.append("--strict-mcp-config")  # never drop this: it keeps the servers of the person who runs this away from the agents
    if package:
        args += ["--plugin-dir", str(package.folder)]
        if package.servers:  # strict refuses the servers of a package, so the same ones are named here
            args += ["--mcp-config", json.dumps({"mcpServers": package.servers})]
            allowed += [f"mcp__{server}" for server in package.servers]
    if mcp:
        args += ["--mcp-config", json.dumps(mcp)]
        allowed.append("mcp__factkeep")
    elif not skills:
        args.append("--safe-mode")
    return args + ["--allowedTools", ",".join(allowed)]


def modern_bash():
    """macOS has bash 3.2, in which Claude Code refuses some commands."""
    for path in ("/opt/homebrew/bin/bash", "/usr/local/bin/bash", "/usr/bin/bash", "/bin/bash"):
        if Path(path).exists():
            major = subprocess.run([path, "-c", "echo ${BASH_VERSINFO[0]}"], capture_output=True, text=True).stdout.strip()
            if major.isdigit() and int(major) >= 5:
                return path
    raise SystemExit("Agents need bash 5 or later. On macOS: brew install bash")


def environment(bin_dir, extra=None):
    """Without the variables of a session that may have started us, and without anyone's own shell set-up.

    With zsh, the agent's shell loads ~/.zshrc, and an alias for `ls` there once hid all notes from an agent."""
    env = {k: v for k, v in os.environ.items() if not k.startswith("CLAUDE")}
    env["PATH"] = os.pathsep.join([str(bin_dir), str(Path(sys.executable).parent), "/usr/bin", "/bin", "/usr/sbin", "/sbin"])
    env["SHELL"] = modern_bash()
    env["CLAUDE_CODE_DISABLE_AUTO_MEMORY"] = "1"
    return {**env, **(extra or {})}


def tainted(calls, folder):
    """Did a tool call name the repository or the home folder?"""
    for call in calls:
        text = json.dumps(call["input"]).replace(str(folder), "")
        text = re.sub(r"(?<![\s\"'=:(;>])~/", "", text)  # `!~/` in awk is no folder
        for place in (str(main_checkout()), str(Path.home()), "~/", "$HOME"):
            if place in text:
                return f"{call['tool']} named {'the repository' if place == str(main_checkout()) else 'the home folder'}"
        if call["tool"] == "Bash" and "command not found: factkeep" in call.get("result", ""):
            return "the agent could not find factkeep"
    return ""


def refused(call):
    """Claude Code itself did not run it. That says nothing about the product or the agent."""
    text = call.get("result", "")
    return "has been denied because Claude Code" in text or "Claude Code did not run this command" in text


def opened_help(call):
    """A whole help page, not the short usage line of an error."""
    asked = re.search(r"\bfactkeep\b[^|;&\n]*(\s--help|\s-h\b|\shelp\b)", str(call["input"].get("command", "")))
    return bool(asked or re.search(r"Usage: factkeep.*^(Options|Commands):", call.get("result", ""), re.S | re.M))


def measure(events, folder, package=None):
    calls, result, entered, begun = {}, {}, "", {}
    for event in events:
        message = event.get("message")
        content = message.get("content") if isinstance(message, dict) else None
        if event.get("type") == "system" and event.get("subtype") == "init":
            begun = event
        if event.get("type") == "user" and isinstance(content, str):
            entered += content
        for part in content if isinstance(content, list) else []:
            if event.get("type") == "user" and part.get("type") == "text":
                entered += part["text"]  # the body of a skill comes in like this, beside the result of the call
            if part.get("type") == "tool_use" and part["name"] != "StructuredOutput":
                calls[part["id"]] = {"tool": part["name"], "input": part["input"]}
            if part.get("type") == "tool_result" and part.get("tool_use_id") in calls:
                body = part.get("content") or ""
                text = body if isinstance(body, str) else "".join(p.get("text", "") for p in body)
                calls[part["tool_use_id"]].update(result=text, error=bool(part.get("is_error")))
        if event.get("type") == "result":
            result = event
    models = (result.get("modelUsage") or {}).values()
    kinds = {"input": "inputTokens", "output": "outputTokens", "cache_read": "cacheReadInputTokens", "cache_write": "cacheCreationInputTokens"}
    tokens = {k: sum(m.get(v, 0) for m in models) for k, v in kinds.items()}
    done = list(calls.values())
    names = set(package.listed) if package else set()
    loaded = any((c["tool"] == "Skill" and c["input"].get("skill") in names | {n.split(":")[1] for n in names} and not c.get("error"))
                 or (package and re.search(r"skills/[\w-]+/SKILL\.md", json.dumps(c["input"])) and not c.get("error")) for c in done)
    return {
        "output": result.get("structured_output"),
        "models": sorted(result.get("modelUsage") or {}),
        "ended": result.get("subtype", "no result"),
        "failed": bool(result.get("is_error", True)),
        "says": str(result.get("result", ""))[:300],
        "tokens": sum(tokens.values()), "token_kinds": tokens,
        "usd": result.get("total_cost_usd", 0),
        "calls": len(done),
        "wrong_calls": sum(c.get("error", False) and not refused(c) for c in done),
        "refused": sum(refused(c) for c in done),
        "read_chars": sum(len(c.get("result", "")) for c in done),
        "entered_chars": len(entered), "listed_chars": package.always if package else 0,
        "help": any(opened_help(c) for c in done), "skill_loaded": loaded,
        "installed": not package or (names <= set(begun.get("skills", []))),
        "servers": {s["name"]: s["status"] for s in begun.get("mcp_servers", [])},
        "tainted": tainted(done, folder),
    }


def start(claude, prompt, folder, bin_dir, schema, model, budget, timeout, transcript, mcp=None, extra_env=None, skills=False, package=None, write=(), kill_when=None, local=False):
    """`kill_when` waits, and ends when the session must be killed (True) or is over (False)."""
    begun = time.monotonic()
    process = subprocess.Popen(command(claude, model, schema, budget, mcp, skills, package, write, local), cwd=folder, text=True, env=environment(bin_dir, extra_env),
                               stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=True)
    shot = []

    def watch():
        if kill_when(lambda: process.poll() is not None) and process.poll() is None:
            shot.append(True)
            os.killpg(process.pid, signal.SIGKILL)

    if kill_when:
        threading.Thread(target=watch, daemon=True).start()
    try:
        out, err = process.communicate(prompt, timeout=timeout)
        late = False
    except subprocess.TimeoutExpired:
        os.killpg(process.pid, signal.SIGKILL)  # with the commands that it started
        out, err = process.communicate()
        late = True
    events = []
    for line in out.splitlines():
        try:
            events.append(json.loads(line))
        except ValueError:
            pass  # a line cut off when the time ran out
    transcript.write_text(out + ("\n" + json.dumps({"stderr": err}) if err else ""))
    found = measure([e for e in events if isinstance(e, dict)], folder, package)
    found["seconds"] = round(time.monotonic() - begun, 1)
    if late:
        found["ended"] = "time ran out"
    if shot:
        found["ended"] = "killed"
    return found
