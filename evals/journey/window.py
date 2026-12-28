"""One window of Claude Code in tmux: starts it, types into it, and reads its transcript."""

import json
import os
import re
import subprocess
import time
import uuid
from pathlib import Path

# US dollars for a million tokens: input, output, read from the cache, written to it for 5 minutes and for an hour.
# From https://platform.claude.com/docs/en/models/overview on 27 December 2026. For writes to the cache, from the costs that
# Claude Code wrote into 13 transcripts of the day before.
PRICES = {"claude-haiku-5-5": (0.10, 0.50, 0.010, 0.125, 0.20)}
QUIET = 6  # seconds without a word before a window counts as idle


def cost_of(model, usage):
    # A model without a price here must not look cheap, so it costs what the dearest one does.
    read_in, out, read, five, hour = PRICES.get(model, (10, 50, 1, 12.5, 20))
    made = usage.get("cache_creation") or {}
    hours = made.get("ephemeral_1h_input_tokens", 0)
    fives = usage.get("cache_creation_input_tokens", 0) - hours
    return (usage.get("input_tokens", 0) * read_in + usage.get("output_tokens", 0) * out
            + usage.get("cache_read_input_tokens", 0) * read + fives * five + hours * hour) / 1e6


def events(path):
    found = []
    for line in path.read_text(errors="replace").splitlines() if path.exists() else []:
        try:
            found.append(json.loads(line))
        except ValueError:
            pass  # the last line is still being written
    return found


def parts(event, kind):
    content = (event.get("message") or {}).get("content")
    return [part for part in content if part.get("type") == kind] if isinstance(content, list) else []


def text_of(part):
    body = part.get("content") or ""
    return body if isinstance(body, str) else "".join(one.get("text", "") for one in body)


class Window:
    def __init__(self, name, tmux, folder, command, env, claude_home):
        self.name, self.tmux, self.folder, self.claude_home = name, tmux, folder, claude_home
        self.session = str(uuid.uuid4())
        self.typed_at = 0.0
        self.path = None
        names = [f"{key}={value}" for key, value in env.items()]
        self.on(["new-session", "-d", "-s", name, "-x", "150", "-y", "50", "-c", str(folder),
                 "env", "-i", *names, *command, "--session-id", self.session])
        self.pid = int(self.on(["display-message", "-p", "-t", name, "#{pane_pid}"]).strip())

    def on(self, args, text=None):
        done = subprocess.run(["tmux", "-L", self.tmux, *args], capture_output=True, text=True, input=text)
        if done.returncode:
            raise RuntimeError(f"tmux {args[0]}: {done.stderr.strip()}")
        return done.stdout

    def shows(self):
        try:
            return self.on(["capture-pane", "-p", "-t", self.name])
        except RuntimeError:
            return ""

    def is_open(self):
        try:
            os.kill(self.pid, 0)
            return True
        except ProcessLookupError:
            return False

    def type(self, words):
        """Pastes, as a person does, and presses Enter."""
        self.on(["load-buffer", "-b", self.name, "-"], text=words)
        self.on(["paste-buffer", "-p", "-d", "-b", self.name, "-t", self.name])
        time.sleep(0.5)
        self.on(["send-keys", "-t", self.name, "Enter"])
        self.typed_at = time.time()

    def close(self):
        try:
            self.on(["kill-session", "-t", self.name])
        except RuntimeError:
            pass

    def transcripts(self):
        """Its own, and those of its helpers."""
        if self.path is None:
            self.path = next(iter(self.claude_home.glob(f"projects/*/{self.session}.jsonl")), None)
        if self.path is None:
            return []
        return [self.path, *sorted(self.path.with_suffix("").glob("subagents/*.jsonl"))]

    def cost(self):
        """The dollars so far, and those of each model."""
        by_model = {}
        for path in self.transcripts():
            last = {}  # one answer stands on several lines
            for event in events(path):
                if event.get("type") == "assistant" and event["message"].get("usage"):
                    last[event["message"]["id"]] = event["message"]
            for message in last.values():
                model = message.get("model", "?")
                if model != "<synthetic>":
                    by_model[model] = by_model.get(model, 0) + cost_of(model, message["usage"])
        return sum(by_model.values()), by_model

    def turn(self):
        """Whether it is the person's turn, and what the window said last."""
        own = events(self.transcripts()[0]) if self.transcripts() else []
        said, over, at = [], False, None
        for event in own:
            kind = event.get("type")
            if kind == "user" and not parts(event, "tool_result"):
                said, over = [], False
            elif kind == "queue-operation" and event.get("operation") == "enqueue":
                over = False
            elif kind == "assistant":
                said += [part["text"] for part in parts(event, "text")]
                over, at = event["message"].get("stop_reason") == "end_turn", event.get("uuid")
            elif kind == "user":
                over = False
        quiet = time.time() - max(self.transcripts()[0].stat().st_mtime, self.typed_at) if own else 0
        return over and quiet >= QUIET, "\n".join(said), at

    def runs(self):
        """The commands below this window."""
        table = subprocess.run(["ps", "-axo", "pid=,ppid=,command="], capture_output=True, text=True).stdout
        rows = [re.match(r"\s*(\d+)\s+(\d+)\s+(.*)", line).groups() for line in table.splitlines()]
        below, found = {str(self.pid)}, []
        while True:
            more = [row for row in rows if row[1] in below and row[0] not in below]
            if not more:
                return found
            below |= {row[0] for row in more}
            found += [row[2] for row in more]

    def waits(self):
        return any(re.search(r"factkeep (start next --wait|hook stop)\b", command) for command in self.runs())

    def asks_leave(self):
        """A question of Claude Code itself, which only a person may answer."""
        return re.search(r"Do you want to (proceed|make this edit|create|allow)|Do you trust|trust this folder|trust the files", self.shows())

    def unreachable(self):
        for event in events(self.transcripts()[0]) if self.transcripts() else []:
            if event.get("isApiErrorMessage"):
                return "".join(part["text"] for part in parts(event, "text"))[:200] or "an error without words"
        return None

    def foreign(self):
        """Instructions that it loaded from outside the folder."""
        inside = Path(self.folder).resolve()
        return sorted({file["path"] for path in self.transcripts() for event in events(path)
                       if (event.get("attachment") or {}).get("type") == "instructions"
                       for file in event["attachment"].get("files", [])
                       if not Path(file["path"]).resolve().is_relative_to(inside)})
