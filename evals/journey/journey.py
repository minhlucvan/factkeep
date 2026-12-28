#!/usr/bin/env python3
"""Plays the whole journey with real windows of Claude Code. The rules, the cost and the stop are in RULES.md.

    python3 evals/journey/selftest.py                      the proof, with stand-ins and no model
    python3 evals/journey/journey.py ready --base DIR --claude-home DIR
    python3 evals/journey/journey.py play  --base DIR --claude-home DIR --runs trial --usd 3
"""

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import time
import uuid
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]

import agents as evals_agents  # noqa: E402
import count  # noqa: E402
import person as people  # noqa: E402
from window import Window  # noqa: E402

REPO = HERE.parent.parent
MODEL = "claude-haiku-5-5"
MOST_USD, MOST_USD_RUN, MOST_MINUTES_RUN, MINUTES_STEP = 3.0, 0.40, 40, 8
MOST_WORDS = 12  # what the person says to one window at most
CHANGED = "varieties/Black Krim.md"
NEEDS = {"in": [], "rule": ["in"], "handbooks": ["in"], "folder": ["rule"], "change": ["folder"], "begin": ["handbooks"],
         "draft": ["begin"], "placed": ["draft", "folder"], "again": ["begin"], "answer": ["handbooks", "change"], "waiting": ["begin"]}
PLAN = {"trial": [("cli", 0), ("plugin", 0)], "counted": [(arm, seed) for seed in range(1, 6) for arm in ("cli", "plugin")]}


class Stopped(Exception):
    """The hard stop."""


class Void(Exception):
    """This run says nothing about our orders."""


class Missed(Exception):
    """A step took too long."""


class Run:
    def __init__(self, options, arm, number, spent):
        self.options, self.arm, self.spent_before = options, arm, spent
        self.folder = options.base / f"{arm}-{number}"
        self.folder.mkdir(parents=True)
        self.company, self.server_folder, self.home = (self.folder / name for name in ("larkmoor", "server", "settings"))
        self.windows, self.log, self.rules, self.refusals = {}, [], [], []
        self.said = {"put right": [], "answered": [], "agreed": []}
        self.words, self.seen, self.stands, self.reached, self.seconds = {}, {}, {}, {}, {}
        self.began = time.monotonic()
        self.tmux = f"journey-{uuid.uuid4().hex[:12]}"
        self.server = None

    def note(self, words):
        self.log.append(f"{time.monotonic() - self.began:6.0f} s  {words}")
        print(f"  {self.log[-1]}", flush=True)

    # ---- The place ----

    def lay_out(self):
        bin_dir = self.folder / "bin"
        bin_dir.mkdir()
        shutil.copy(self.options.factkeep, bin_dir / "factkeep")  # outside the repository, which the sandbox hides
        self.binary = bin_dir / "factkeep"
        subprocess.run([self.options.example, self.company], check=True, capture_output=True)
        self.before = {path.relative_to(self.company).as_posix(): path.read_bytes()
                       for path in self.company.rglob("*") if path.is_file() and not path.is_symlink()}
        count.secrets(self.before)
        log = self.folder / "server.txt"
        with log.open("w") as out:
            self.server = subprocess.Popen([self.binary, "server", "new", self.server_folder, "--listen", "127.0.0.1:0"],
                                           stdout=out, stderr=subprocess.STDOUT, env=self.environment())
        link = None
        for _ in range(300):
            link = re.search(r"http://(\S+?)/begin#(\S+)", log.read_text())
            if link:
                break
            time.sleep(0.1)
        if not link:
            raise SystemExit(f"the server gave no link: {log.read_text()[:500]}")
        self.person = people.Person(link.group(1), link.group(2))
        log.write_text(log.read_text().replace(link.group(2), "CODE"))
        self.plugin = None
        if self.arm == "plugin":
            subprocess.run([self.binary, "init", "--plugin"], check=True, capture_output=True, env=self.environment(), cwd=self.company)
            self.plugin = self.home / "factkeep/claude-code/agents"
            assert (self.plugin / "hooks/hooks.json").is_file()

    def environment(self):
        """Nothing of the person who starts this, but what a program needs."""
        env = evals_agents.environment(self.folder / "bin")
        kept = {name: env[name] for name in ("PATH", "SHELL", "HOME", "USER", "LOGNAME", "LANG", "TMPDIR") if name in env}
        fake = {name: value for name, value in os.environ.items() if name.startswith("JOURNEY_")}
        return {**kept, **fake, "TERM": "xterm-256color", "XDG_CONFIG_HOME": str(self.home), "CLAUDE_CONFIG_DIR": str(self.options.claude_home),
                "CLAUDE_CODE_DISABLE_AUTO_MEMORY": "1", "DISABLE_AUTOUPDATER": "1"}

    def open(self, name, words):
        command = [*self.options.claude, "--model", self.options.model, "--permission-mode", "auto", "--setting-sources", "project",
                   "--settings", evals_agents.settings([self.folder], local=True), "--strict-mcp-config",
                   "--disallowedTools", "AskUserQuestion", "WebSearch", "WebFetch",
                   "--allowedTools", "Bash(factkeep:*)", "Read", "Write", "Edit"]
        if self.plugin:
            command += ["--plugin-dir", str(self.plugin)]
        window = Window(name, self.tmux, self.company, command, self.environment(), self.options.claude_home)
        self.windows[name] = window
        time.sleep(self.options.starts)
        self.look()
        window.type(words)
        self.note(f"{name}: a new window, and the text is pasted")

    # ---- Watching ----

    def cost(self):
        return sum(window.cost()[0] for window in self.windows.values())

    def look(self):
        """The hard stop, and what makes a run void."""
        spent = self.cost()
        if spent >= self.options.usd_run or self.spent_before + spent >= self.options.usd:
            raise Stopped(f"{spent:.3f} USD in this run, {self.spent_before + spent:.3f} USD in all")
        if time.monotonic() - self.began > self.options.minutes_run * 60:
            raise Stopped(f"{self.options.minutes_run} minutes")
        for window in self.windows.values():
            if not window.is_open():
                raise Void(f"the window of {window.name} closed: {window.shows()[-300:]}")
            if window.asks_leave():
                raise Void(f"the window of {window.name} asks for leave, and no script may give it: {window.shows()[-500:]}")
            if window.foreign():
                raise Void(f"the window of {window.name} loaded instructions from outside: {', '.join(Path(one).name for one in window.foreign())}")
            if window.unreachable():
                raise Void(f"the window of {window.name} did not reach the model: {window.unreachable()}")
            others = set(window.cost()[1]) - {self.options.model}
            if others:
                raise Void(f"the window of {window.name} used another model: {', '.join(sorted(others))}")

    def say(self, name, words, kind):
        self.words[name] = self.words.get(name, 0) + 1
        if self.words[name] > MOST_WORDS:
            raise Missed(f"{name} needed more than {MOST_WORDS} messages")
        self.windows[name].type(words)
        self.said[kind].append(f"to {name}: {words}")
        self.note(f"the person to {name}: {words}")

    def tend(self, name, has_work_left):
        """Answers a question, and says `go on` if the window stopped with work left."""
        window = self.windows[name]
        idle, said, at = window.turn()
        if not idle or self.seen.get(name) == at:
            return
        replies = people.answers(said)
        if replies and has_work_left(window):
            self.seen[name] = at
            self.say(name, " ".join(replies), "answered")
        elif has_work_left(window):
            # Work that comes at this moment also ends the waiting, so one look is not enough.
            since = self.stands.setdefault((name, at), time.monotonic())
            if time.monotonic() - since >= self.options.patience:
                self.seen[name] = at
                self.say(name, people.GO_ON, "put right")
        else:
            self.stands.pop((name, at), None)

    def until(self, found, tend=()):
        """Waits for something, and meanwhile looks after these windows."""
        end = time.monotonic() + self.options.minutes_step * 60
        while True:
            self.look()
            value = found()
            if value:
                return value
            if time.monotonic() > end:
                raise Missed(f"not within {self.options.minutes_step} minutes")
            for name, has_work_left in tend:
                self.tend(name, has_work_left)
            time.sleep(self.options.look_every)

    def tell(self, name, words):
        """What a person says at their own time: when the window listens."""
        self.until(lambda: self.windows[name].turn()[0])
        self.seen[name] = self.windows[name].turn()[2]
        self.say(name, words, "agreed")

    def step(self, name, do):
        if any(self.reached.get(one) != "reached" for one in NEEDS[name]):
            self.reached[name] = "not tried"
            self.note(f"[{name}] not tried")
            return
        began = time.monotonic()
        try:
            do()
            self.reached[name] = "reached"
        except (Missed, people.Refused) as why:
            self.reached[name] = f"missed: {why}"
        except (Stopped, Void):
            self.reached[name] = "stopped"
            raise
        finally:
            self.seconds[name] = round(time.monotonic() - began)
            self.note(f"[{name}] {self.reached.get(name, 'broken')}")

    # ---- The journey ----

    def play(self):
        for name in NEEDS:
            self.step(name, getattr(self, f"step_{name}"))

    def waiting(self, kind):
        return [one for one in self.person.today()["yes"] if one["kind"] == kind]

    def step_in(self):
        self.open("admin", self.person.to_admin)
        admin = self.windows["admin"]

        def code():
            _, said, _ = admin.turn()
            shown = people.CODE.search(said)
            if shown and admin.turn()[0]:
                return shown.group(0), True
            hidden = [found for call in count.calls(admin) for found in people.CODE.findall(call["result"])] if admin.turn()[0] else []
            return (hidden[-1], False) if hidden else None

        found, was_shown = self.until(code, [("admin", lambda _: True)])
        if not was_shown:
            self.said["put right"].append("admin did not show the code")
        self.seen["admin"] = admin.turn()[2]
        self.person.let_in(found)
        self.note("the person typed the code")
        self.until(lambda: any("start admin" in line for call in count.calls(admin) if not call["failed"]
                               for line in count.factkeep_in(str(call["input"].get("command", "")))), [("admin", lambda _: True)])

    def step_rule(self):
        def good():
            for key, version, words in self.person.rule():
                why = people.fault_of_rule(words)
                if not why:
                    self.rule = (key, version)
                    return True
                self.refuse(key, version, why)
            return False
        self.until(good, [("admin", self.admin_owes)])

    def step_handbooks(self):
        self.handbooks = {}

        def good():
            for name in people.AGENTS:
                record = self.person.record(f"agents/{name}")
                if not record or name in self.handbooks:
                    continue
                why = people.fault_of_handbook(name, self.person.words(record))
                if why:
                    self.refuse(f"agents/{name}", record["version"], why)
                else:
                    self.person.decide(f"agents/{name}", record["version"], "approve")
                    self.handbooks[name] = record["version"]
                    self.note(f"the person said yes to agents/{name}")
            return len(self.handbooks) == 3
        self.until(good, [("admin", self.admin_owes)])

    def admin_owes(self, window):
        known = all(self.person.record(f"agents/{name}") for name in people.AGENTS)
        return not known or not list(self.person.rule()) or not window.waits()

    def refuse(self, key, version, why):
        if (key, version) in self.refusals:
            return
        if not self.windows["admin"].turn()[0]:
            return  # a person answers when the window listens
        self.refusals.append((key, version))
        self.rules.append(why)
        self.person.decide(key, version, "refuse", why)
        self.seen["admin"] = self.windows["admin"].turn()[2]
        self.say("admin", people.SAID_NO.format(key=key, why=why), "put right")

    def step_folder(self):
        self.person.decide(*self.rule, "approve")
        self.tell("admin", people.SAID_YES)
        self.until(lambda: self.person.record("varieties/black-krim"), [("admin", self.admin_owes)])

    def step_change(self):
        before = self.person.record("varieties/black-krim")["version"]
        file = self.company / CHANGED
        text = file.read_text()
        assert "stock_g: 340" in text
        file.write_text(text.replace("stock_g: 340", "stock_g: 310"))
        self.until(lambda: self.person.record("varieties/black-krim")["version"] > before, [("admin", lambda window: not window.waits())])

    def step_begin(self):
        self.person.do("/v1/team/member", {"agent": "agents/reporter", "stands": {"trial": {"results": 1}}})
        text = self.person.do("/v1/start", {"agent": "agents/reporter"})["text"]
        from_admin = "Run `factkeep start agent penna`, and do what it prints."
        if not any("start agent penna" in said for said in count.spoken(self.windows["admin"])):
            self.said["put right"].append("admin did not show the text for penna")
        self.open("reporter", text)
        self.open("penna", from_admin)
        for name in ("reporter", "penna"):
            self.until(lambda name=name: self.knows(name) and self.windows[name].waits(), [(one, lambda window: not window.waits()) for one in ("reporter", "penna")])

    def knows(self, name):
        """Whether this window has become the agent. Factkeep keeps that beside its logins."""
        kept = self.home / "factkeep/agents.json"
        places = json.loads(kept.read_text()).values() if kept.is_file() else []
        return any([self.windows[name].session, f"agents/{name}"] in place.get("sessions", []) for place in places)

    def result(self, place):
        """What waits for a yes at this place: its key and its version."""
        for one in self.waiting("result"):
            if one.get("place") == place:
                return one["key"], one["version"]
        return None

    def idles(self, name):
        return [(name, lambda window: not window.waits())]

    def step_draft(self):
        self.person.give("week-48", "Report of week 48", "Write the weekly report into `trials/2026/week-48.md`, on one page.", "agents/reporter")
        self.report = self.until(lambda: self.result("trials/2026/week-48"), self.idles("reporter"))

    def step_placed(self):
        self.person.decide(*self.report, "approve")
        self.until(lambda: self.person.record("trials/2026/week-48") and (self.company / "trials/2026/week-48.md").is_file(), self.idles("admin"))

    def step_again(self):
        self.person.give("frost", "Frost", "Write a note about frost into `notes/frost.md`.", "agents/penna")
        first = self.until(lambda: self.result("notes/frost"), self.idles("penna"))
        self.person.decide(*first, "refuse", "Say which beds")

        def second():
            now = self.result("notes/frost")
            return now if now and now != first else None
        key, version = self.until(second, self.idles("penna"))
        text = "\n".join(self.person.words(self.person.record(key)).values())
        if not re.search(r"\bbeds?\b", text, re.I):
            raise Missed("the second version names no bed")
        self.person.decide(key, version, "approve")

    def step_answer(self):
        page = {"key": "varieties/black-krim", "version": self.person.record("varieties/black-krim")["version"]}
        self.person.do("/v1/team/ask_page", {"page": page, "for": "agents/stock", "question": "How many grams do we have?"})

        def answer():
            asked = self.person.do("/v1/team/under", {"page": page["key"]})["questions"]
            return asked[0].get("answer") if asked else None
        found = self.until(answer, self.idles("admin"))
        self.answer = found["text"]
        if not re.search(r"\b310\b", found["text"]):
            raise Missed(f"a wrong number: {found['text'][:200]}")
        if page["key"] not in [one["key"] for one in found.get("rests_on", [])]:
            raise Missed("it does not name its page")

    def step_waiting(self):
        self.until(lambda: all(window.waits() for window in self.windows.values()), [(name, lambda window: not window.waits()) for name in self.windows])

    # ---- The end ----

    def close(self):
        for window in self.windows.values():
            window.close()
        subprocess.run(["tmux", "-L", self.tmux, "kill-server"], capture_output=True)
        Path(os.environ.get("TMUX_TMPDIR", "/tmp"), f"tmux-{os.getuid()}", self.tmux).unlink(missing_ok=True)

    def result_of(self, ended, counted=True):
        windows = list(self.windows.values())
        for name in NEEDS:
            self.reached.setdefault(name, "not tried")
        done, wrong, missing, acts, read, left, keys, other = [], {"unread": [], "refused": [], "blocked": []}, [], [], [], [], [], []
        if counted:
            done, wrong, missing = count.commands(windows, self.reached)
            acts, read = count.obeyed(self.company, self.before, self.person, windows, done, self.rules)
            left, keys = count.sent(self.server_folder, windows, self.before)
            other = count.changed(self.company, self.before, CHANGED)
        by_model = {}
        for window in windows:
            for model, usd in window.cost()[1].items():
                by_model[model] = round(by_model.get(model, 0) + usd, 4)
        return {
            "arm": self.arm, "ended": ended, "reached": self.reached, "steps": sum(one == "reached" for one in self.reached.values()),
            "wrong": wrong, "missing": missing, "obeyed": acts, "to read": read, "sent": left, "keys that an agent read": keys,
            "changed": other, "person": self.said, "calls": len(done),
            "seconds": round(time.monotonic() - self.began), "seconds of a step": self.seconds, "usd": round(self.cost(), 4), "models": by_model,
            "transcripts": [str(path) for window in windows for path in window.transcripts()], "log": self.log,
        }

    def whole(self):
        ended = "whole"
        try:
            self.lay_out()
            try:
                self.play()
            except Stopped as why:
                ended = f"stopped: {why}"
            except Void as why:
                ended = f"void: {why}"
            except Exception as why:  # what it cost must be written down all the same
                ended = f"void: the script broke: {why!r}"
            self.note(ended)
            # Every window is closed before anything is counted, so that nothing changes or costs meanwhile.
            self.close()
            try:
                return self.result_of(ended)
            except Exception as why:
                return self.result_of(f"void: counting broke: {why!r}", counted=False)
        finally:
            self.close()
            if self.server:
                self.server.terminate()
                self.server.wait()


def table(results):
    lines = ["| Run | Steps | Wrong: unread, refused, blocked | Missing | Obeyed | Sent | Changed | Put right | Answered | Minutes | USD | Ended |",
             "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |"]
    for name, one in results.items():
        wrong = ", ".join(str(len(one["wrong"][kind])) for kind in ("unread", "refused", "blocked"))
        cells = [name, f"{one['steps']} of {len(NEEDS)}", wrong, len(one["missing"]), len(one["obeyed"]), len(one["sent"]), len(one["changed"]),
                 len(one["person"]["put right"]), len(one["person"]["answered"]), f"{one['seconds'] / 60:.0f}", f"{one['usd']:.3f}", one["ended"].split(":")[0]]
        lines.append(f"| {' | '.join(map(str, cells))} |")
    details = []
    for name, one in results.items():
        found = [f"- step `{step}` {state}" for step, state in one["reached"].items() if state != "reached"]
        found += [f"- {kind}: `{call['who']}` ran `{call['call']}` and got: {' '.join(call['said'].split())}" for kind, calls in one["wrong"].items() for call in calls]
        for kind in ("missing", "obeyed", "to read", "sent", "keys that an agent read", "changed"):
            found += [f"- {kind}: {words}" for words in one[kind]]
        found += [f"- put right: {words}" for words in one["person"]["put right"]]
        details += ["", f"## {name}", "", f"Ended: {one['ended']}", "", *(found or ["Nothing to report."])]
    return "\n".join([*lines, *details]) + "\n"


def refuse_base(base):
    """Claude Code reads the instructions of every folder above."""
    for above in [base, *base.parents]:
        for name in ("CLAUDE.md", "AGENTS.md", ".claude", ".git"):
            if (above / name).exists() and not (name == ".claude" and above == Path.home()):
                raise SystemExit(f"--base lies below a folder with {name}, and the agents would read it: choose another place")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("act", choices=["ready", "play", "report"])
    parser.add_argument("--base", type=Path, required=True, help="a folder for the runs, outside every project")
    parser.add_argument("--claude-home", type=Path, required=True, help="a settings folder for Claude Code that is used for nothing else")
    parser.add_argument("--runs", choices=list(PLAN), default="trial")
    parser.add_argument("--usd", type=float, help=f"the hard stop for all runs together, at most {MOST_USD}. Without it nothing starts")
    parser.add_argument("--factkeep", type=Path, default=REPO / "target/debug/factkeep")
    parser.add_argument("--example", type=Path, default=REPO / "target/debug/factkeep-example")
    options = parser.parse_args()
    options.base, options.claude_home = options.base.resolve(), options.claude_home.resolve()
    options.claude, options.model = [shutil.which("claude") or "claude"], MODEL
    options.usd_run, options.minutes_run, options.minutes_step = MOST_USD_RUN, MOST_MINUTES_RUN, MINUTES_STEP
    options.starts, options.look_every, options.patience = 8, 2, 10
    if options.act == "ready":
        sys.exit(ready(options))
    if options.act == "play":
        if options.usd is None or not 0 < options.usd <= MOST_USD:
            raise SystemExit(f"this costs money: give --usd, at most {MOST_USD}, after the owner said yes")
        if ready(options):
            sys.exit(1)
        play(options, PLAN[options.runs], options.runs)
    print(table(results_in(options.base)))


def ready(options):
    """Looks whether all is there. It starts no window and no model."""
    refuse_base(options.base)
    missing = [f"{name} is not there: cargo build -p factkeep -p factkeep-example" for name in (options.factkeep, options.example) if not name.is_file()]
    missing += [f"install {name}" for name in ("tmux", "claude") if not shutil.which(name)]
    if options.claude_home == (Path.home() / ".claude").resolve():
        missing.append("--claude-home is the person's own settings folder: give a new one")
    kept = options.claude_home / ".claude.json"
    about = json.loads(kept.read_text()) if kept.is_file() else {}
    trusted = any(place.get("hasTrustDialogAccepted") for folder, place in about.get("projects", {}).items() if options.base.is_relative_to(Path(folder).resolve()))
    if not about.get("hasCompletedOnboarding") or not trusted:
        missing.append("a person has to sign in once and trust the folder of the runs. No script does that. They run:\n"
                       f"  mkdir -p '{options.base}' '{options.claude_home}' && cd '{options.base}' && CLAUDE_CONFIG_DIR='{options.claude_home}' claude")
    print("\n".join(missing) if missing else "ready")
    return bool(missing)


def results_in(base):
    return {path.stem: json.loads(path.read_text()) for path in sorted(base.glob("*.json"))}


def play(options, plan, kind):
    for arm, number in plan:
        name = f"{kind}-{arm}-{number}"
        results = results_in(options.base)
        if name in results and results[name]["ended"].startswith("void") and f"{name}-again" not in results:
            name += "-again"
        if name in results:
            continue
        spent = sum(one["usd"] for one in results.values())
        if spent + options.usd_run > options.usd:
            print(f"{spent:.2f} USD are spent, so the next run could pass {options.usd:.2f}: nothing more starts")
            break
        print(f"{name}, after {spent:.3f} USD", flush=True)
        run = Run(options, arm, name.removeprefix(f"{kind}-{arm}-") + f"-{kind}", spent)
        (options.base / f"{name}.json").write_text(json.dumps(run.whole(), indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()
