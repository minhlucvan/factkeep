"""Starts one fresh headless agent in a folder of its own and measures what it did."""

import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
TOOLS = ["Read", "Grep", "Glob", "Edit", "Write", "Bash"]


def main_checkout():
    """The repository itself, also when this runs in a worktree of it."""
    text = str(REPO)
    return Path(text.split("/.claude/worktrees/")[0])


def settings():
    home = Path.home()
    hidden = [REPO, main_checkout(), home / "Documents", home / "Desktop", home / "Downloads"]
    return json.dumps({"sandbox": {
        "enabled": True, "failIfUnavailable": True, "autoAllowBashIfSandboxed": True, "allowUnsandboxedCommands": False,
        "filesystem": {"denyRead": sorted({str(p) for p in hidden})}, "network": {"allowedDomains": []}}})


def command(claude, model, schema, budget, mcp=None):
    args = [shutil.which(claude[0]) or claude[0], *claude[1:], "-p", "--model", model, "--effort", "medium", "--output-format", "stream-json", "--verbose",
            "--restricted", "--strict-mcp-config", "--disable-slash-commands", "--no-session-persistence", "--no-chrome",
            "--permission-mode", "dontAsk", "--max-budget-usd", str(budget), "--settings", settings(),
            "--json-schema", json.dumps(schema), "--tools", ",".join(TOOLS)]
    allowed = TOOLS[:]
    if mcp:
        args += ["--mcp-config", json.dumps(mcp)]
        allowed.append("mcp__factkeep")
    else:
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


def measure(events, folder):
    calls, result = {}, {}
    for event in events:
        message = event.get("message")
        content = message.get("content") if isinstance(message, dict) else None
        for part in content if isinstance(content, list) else []:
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
        "tainted": tainted(done, folder),
    }


def start(claude, prompt, folder, bin_dir, schema, model, budget, timeout, transcript, mcp=None, extra_env=None):
    begun = time.monotonic()
    process = subprocess.Popen(command(claude, model, schema, budget, mcp), cwd=folder, text=True, env=environment(bin_dir, extra_env),
                               stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    try:
        out, err = process.communicate(prompt, timeout=timeout)
        late = False
    except subprocess.TimeoutExpired:
        process.kill()
        out, err = process.communicate()
        late = True
    events = []
    for line in out.splitlines():
        try:
            events.append(json.loads(line))
        except ValueError:
            pass  # a line cut off when the time ran out
    transcript.write_text(out + ("\n" + json.dumps({"stderr": err}) if err else ""))
    found = measure([e for e in events if isinstance(e, dict)], folder)
    found["seconds"] = round(time.monotonic() - begun, 1)
    if late:
        found["ended"] = "time ran out"
    return found
