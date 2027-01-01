"""Shared test helpers with a fake SSH backend and real local git repositories.

Every test uses a fresh temporary directory and a fake HOME: no network, no
real remote machine, no real ~/.ssh or ~/.config. The fake ``ssh`` executes
transport scripts locally with the test environment, maps GitHub git transport
to a local bare repository, answers the reachability probe, and simulates
``ssh -T git@github.com``. ``ssh -G`` is delegated to the real local ssh so
alias conflict detection is exercised for real.
"""

from __future__ import annotations

import atexit
import io
import json
import os
import shutil
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from typing import Any, Dict, List, Optional, Sequence, Tuple

TESTS_DIR = Path(__file__).resolve().parent
REMOTE_DIR = TESTS_DIR.parent
REPO_ROOT = REMOTE_DIR.parents[1]

sys.dont_write_bytecode = True


def _clean_bytecode_caches() -> None:
    for cache in REMOTE_DIR.rglob("__pycache__"):
        if cache.is_dir():
            shutil.rmtree(cache, ignore_errors=True)
    for compiled in REMOTE_DIR.rglob("*.pyc"):
        if compiled.is_file():
            try:
                compiled.unlink()
            except OSError:
                pass


_clean_bytecode_caches()
atexit.register(_clean_bytecode_caches)

if str(REMOTE_DIR) not in sys.path:
    sys.path.insert(0, str(REMOTE_DIR))

from factkeep_remote import cli  # noqa: E402

FAKE_SSH_SCRIPT = r'''#!/usr/bin/env python3
import json, os, subprocess, sys

args = sys.argv[1:]
log_path = os.environ.get("FAKE_SSH_LOG")
if log_path:
    try:
        with open(log_path, "a", encoding="utf-8") as stream:
            stream.write(json.dumps({"tool": "ssh", "argv": args}) + "\n")
    except OSError:
        pass

def finish(rc=0):
    sys.exit(rc)

real_ssh = os.environ.get("FAKE_REAL_SSH", "")
if "-G" in args:
    if not real_ssh:
        print("ssh -G unavailable in fake backend", file=sys.stderr)
        finish(1)
    # OpenSSH resolves ~ from the passwd entry, not $HOME. Emulate the test HOME by
    # anchoring the managed Include in a temporary config that real ssh can parse.
    import tempfile
    home = os.environ.get("HOME", "")
    config = os.environ.get("FAKE_SSH_G_CONFIG", os.path.join(home, ".ssh", "config"))
    text = ""
    if config and os.path.exists(config):
        try:
            with open(config, encoding="utf-8") as stream:
                text = stream.read()
        except OSError:
            text = ""
    if home:
        text = text.replace("~/", home.rstrip("/") + "/")
    handle, temp_config = tempfile.mkstemp(prefix="fk-ssh-g-", suffix=".conf")
    with os.fdopen(handle, "w", encoding="utf-8") as stream:
        stream.write(text)
    try:
        proc = subprocess.run([real_ssh, "-F", temp_config, "-G", args[args.index("-G") + 1]], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        sys.stdout.buffer.write(proc.stdout)
        sys.stderr.buffer.write(proc.stderr)
        finish(proc.returncode)
    finally:
        try:
            os.unlink(temp_config)
        except OSError:
            pass

# GitHub identity probe: ssh ... -T git@github.com
if "-T" in args and any("git@github.com" in a for a in args):
    login = os.environ.get("FAKE_GITHUB_LOGIN", "owner")
    print("Hi %s! You've successfully authenticated, but GitHub does not provide shell access." % login)
    finish(1)

# git smart transport: map any repository path to FAKE_GIT_REMOTE.
command = args[-1] if args else ""
if "git-receive-pack" in command or "git-upload-pack" in command:
    local = os.environ.get("FAKE_GIT_REMOTE", "")
    if not local:
        print("fake ssh: FAKE_GIT_REMOTE is not set", file=sys.stderr)
        finish(1)
    service = "receive-pack" if "git-receive-pack" in command else "upload-pack"
    os.execvp("git", ["git", service, local])
    finish(1)

# Reachability probe: ssh -o ... <address> true
if args and args[-1] == "true":
    reachable = os.environ.get("FAKE_REACHABLE")
    address = args[-2] if len(args) >= 2 else ""
    if reachable is None or reachable == "":
        finish(0)
    if reachable == "none":
        finish(1)
    finish(0 if address in [part for part in reachable.split(",") if part] else 1)

# Transport: ssh ... <address> bash -s  -> execute the script locally.
if len(args) >= 2 and args[-2:] == ["bash", "-s"]:
    reachable = os.environ.get("FAKE_REACHABLE")
    address = args[-3] if len(args) >= 3 else ""
    if reachable == "none":
        print("ssh: connect to host %s: Connection refused" % address, file=sys.stderr)
        finish(255)
    if reachable and address not in [part for part in reachable.split(",") if part]:
        print("ssh: connect to host %s: Connection refused" % address, file=sys.stderr)
        finish(255)
    os.execvp("bash", ["bash", "-s"])

# Interactive attach fallback: run the command locally (tmux fake is on PATH).
if "tmux" in args:
    os.execvp("tmux", ["tmux"] + args[args.index("tmux") + 1:])

print("fake ssh: unsupported invocation: %r" % (args,), file=sys.stderr)
finish(1)
'''

FAKE_SSH_AGENT_SCRIPT = r'''#!/usr/bin/env python3
import json, os, sys
args = sys.argv[1:]
log_path = os.environ.get("FAKE_SSH_LOG")
if log_path:
    try:
        with open(log_path, "a", encoding="utf-8") as stream:
            stream.write(json.dumps({"tool": "ssh-agent", "argv": args}) + "\n")
    except OSError:
        pass
if "-s" in args:
    print("SSH_AUTH_SOCK=/tmp/fake-agent.sock; export SSH_AUTH_SOCK;")
    print("SSH_AGENT_PID=1; export SSH_AGENT_PID;")
    print("echo Agent pid 1;")
sys.exit(0)
'''

FAKE_SSH_ADD_SCRIPT = r'''#!/usr/bin/env python3
import json, os, sys
args = sys.argv[1:]
log_path = os.environ.get("FAKE_SSH_LOG")
if log_path:
    try:
        with open(log_path, "a", encoding="utf-8") as stream:
            stream.write(json.dumps({"tool": "ssh-add", "argv": args}) + "\n")
    except OSError:
        pass
sys.exit(0)
'''

FAKE_TMUX_SCRIPT = r'''#!/usr/bin/env python3
import json, os, sys, time, uuid

args = sys.argv[1:]
log_path = os.environ.get("FAKE_TMUX_LOG")
if log_path:
    try:
        with open(log_path, "a", encoding="utf-8") as stream:
            stream.write(json.dumps(args) + "\n")
    except OSError:
        pass
state_dir = os.environ.get("FAKE_TMUX_STATE", "")
if not state_dir:
    sys.exit(1)
os.makedirs(state_dir, exist_ok=True)

def session_path(name):
    return os.path.join(state_dir, name + ".json")

def load_sessions():
    out = []
    for entry in sorted(os.listdir(state_dir)):
        if entry.endswith(".json"):
            try:
                with open(os.path.join(state_dir, entry), encoding="utf-8") as stream:
                    out.append(json.load(stream))
            except Exception:
                pass
    return out

def flag(name, default=None):
    if name in args:
        index = args.index(name)
        if index + 1 < len(args):
            return args[index + 1]
    return default

cmd = args[0] if args else ""
if cmd == "-V":
    print("tmux 3.4")
    sys.exit(0)
if cmd == "has-session":
    name = flag("-t")
    sys.exit(0 if name and os.path.exists(session_path(name)) else 1)
if cmd == "new-session":
    name = flag("-s")
    if name and os.path.exists(session_path(name)):
        print("duplicate session: %s" % name, file=sys.stderr)
        sys.exit(1)
    record = {"name": name, "created": int(time.time()), "attached": 0, "argv": args, "id": str(uuid.uuid4())}
    with open(session_path(name), "w", encoding="utf-8") as stream:
        json.dump(record, stream)
    sys.exit(0)
if cmd == "list-sessions":
    sessions = load_sessions()
    fmt = flag("-F", "#{session_name}")
    for item in sessions:
        line = fmt
        line = line.replace("#{session_name}", item.get("name", ""))
        line = line.replace("#{session_created}", str(item.get("created", 0)))
        line = line.replace("#{session_attached}", str(item.get("attached", 0)))
        line = line.replace("#{session_windows}", "1")
        print(line)
    sys.exit(0)
if cmd == "kill-session":
    name = flag("-t")
    target = (name[1:] if name and name.startswith("=") else name) or ""
    target = target.split(":")[0] if target else ""
    path = session_path(target)
    if target and os.path.exists(path):
        os.unlink(path)
        sys.exit(0)
    sys.exit(1)
if cmd == "attach":
    sys.exit(0)
sys.exit(0)
'''


def write_file(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def write_executable(path: Path, text: str) -> None:
    write_file(path, text)
    path.chmod(path.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)


def run_git(repo: Path, args: Sequence[str], check: bool = True, env: Optional[Dict[str, str]] = None) -> subprocess.CompletedProcess:
    proc = subprocess.run(["git", "-C", str(repo), *args], stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env)
    if check and proc.returncode != 0:
        raise AssertionError(
            "git %s failed: %s %s" % (" ".join(args), proc.stderr.decode("utf-8", "replace"), proc.stdout.decode("utf-8", "replace"))
        )
    return proc


def git_text(repo: Path, args: Sequence[str]) -> str:
    return run_git(repo, args).stdout.decode("utf-8", "replace").strip()


def init_repo(path: Path, files: Optional[Dict[str, str]] = None, branch: str = "main", origin: Optional[str] = None, bare: bool = False) -> Path:
    path.mkdir(parents=True, exist_ok=True)
    if bare:
        run_git(path, ["init", "-q", "--bare", "-b", branch])
        return path
    run_git(path, ["init", "-q", "-b", branch])
    run_git(path, ["config", "user.name", "Owner Name"])
    run_git(path, ["config", "user.email", "owner@example.invalid"])
    for relative, text in dict(files or {}).items():
        write_file(path / relative, text)
    run_git(path, ["add", "-A"])
    run_git(path, ["commit", "-q", "-m", "initial"])
    if origin:
        run_git(path, ["remote", "add", "origin", origin])
    return path


def commit_file(repo: Path, relative: str, text: str, message: str = "change") -> str:
    write_file(repo / relative, text)
    run_git(repo, ["add", relative])
    run_git(repo, ["commit", "-q", "-m", message])
    return git_text(repo, ["rev-parse", "HEAD"])


def make_fake_tool(directory: Path, name: str, body: str) -> Path:
    directory.mkdir(parents=True, exist_ok=True)
    path = directory / name
    write_executable(path, "#!/bin/sh\n" + body + "\n")
    return path


def system_path() -> str:
    return os.environ.get("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")


class RemoteTestCase(unittest.TestCase):
    maxDiff = None

    def setUp(self) -> None:
        self.tmp = Path(tempfile.mkdtemp(prefix="fk-remote-")).resolve()
        self.addCleanup(shutil.rmtree, self.tmp, ignore_errors=True)
        self.home = self.tmp / "home"
        (self.home / ".ssh").mkdir(parents=True)
        self.repo = self.tmp / "local repo"
        self.repo.mkdir()
        self.bin = self.tmp / "bin"
        self.bin.mkdir()
        self.ssh_log = self.tmp / "ssh.log"
        self.tmux_log = self.tmp / "tmux.log"
        self.tmux_state = self.tmp / "tmux-state"
        self.tmux_state.mkdir()
        self.env: Dict[str, str] = {}
        for key, value in os.environ.items():
            if key.startswith("FACTKEEP_REMOTE_"):
                continue
            self.env[key] = value
        # Keep the environment deterministic and away from the real user's home/agent.
        self.env["HOME"] = str(self.home)
        self.env["TMPDIR"] = str(self.tmp)
        self.env["PATH"] = str(self.bin) + os.pathsep + system_path()
        self.env["FAKE_SSH_LOG"] = str(self.ssh_log)
        self.env["FAKE_TMUX_LOG"] = str(self.tmux_log)
        self.env["FAKE_TMUX_STATE"] = str(self.tmux_state)
        self.env["FAKE_REAL_SSH"] = shutil.which("ssh") or ""
        self.env["FAKE_SSH_G_CONFIG"] = str(self.home / ".ssh" / "config")
        self.env["FAKE_GITHUB_LOGIN"] = "owner"
        self.env["FAKE_REACHABLE"] = ""
        self.env["GIT_TERMINAL_PROMPT"] = "0"
        self.env["GIT_CONFIG_NOSYSTEM"] = "1"
        self.env["GIT_CONFIG_GLOBAL"] = "/dev/null"
        self.env["GIT_AUTHOR_NAME"] = "Owner Name"
        self.env["GIT_AUTHOR_EMAIL"] = "owner@example.invalid"
        self.env["GIT_COMMITTER_NAME"] = "Owner Name"
        self.env["GIT_COMMITTER_EMAIL"] = "owner@example.invalid"
        write_executable(self.bin / "ssh", FAKE_SSH_SCRIPT)
        write_executable(self.bin / "ssh-agent", FAKE_SSH_AGENT_SCRIPT)
        write_executable(self.bin / "ssh-add", FAKE_SSH_ADD_SCRIPT)
        write_executable(self.bin / "tmux", FAKE_TMUX_SCRIPT)
        self.env["PATH"] = str(self.bin) + os.pathsep + system_path()
        self.cwd = self.tmp

    # --- configuration helpers -------------------------------------------------
    def write_env(self, text: str) -> Path:
        path = self.repo / ".env"
        write_file(path, text)
        return path

    def standard_env(self, *, machines: Optional[str] = None, default: str = "build-1", extra: str = "") -> Path:
        text = (
            "FACTKEEP_REMOTE_MACHINES=%s\n"
            "FACTKEEP_REMOTE_DEFAULT=%s\n"
            "FACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n"
            "FACTKEEP_REMOTE_DISK_FAIL_GIB=0\n"
            "FACTKEEP_REMOTE_DISK_WARN_GIB=0\n"
            "%s"
            % (machines or "build-1=owner@build-1.example.invalid", default, extra)
        )
        return self.write_env(text)

    def make_local_repo(self, origin: Optional[str] = None, files: Optional[Dict[str, str]] = None) -> Path:
        content = {".gitignore": ".env\n", "README.md": "# demo\n"}
        if files:
            content.update(files)
        init_repo(self.repo, files=content, origin=origin or "git@github.com:owner/factkeep.git")
        return self.repo

    def add_fake_tools(self, *, node: bool = True, pnpm: bool = True) -> Path:
        """Fake node/npm/pnpm/rg/claude/dsh in the fake bin dir for deterministic probes."""
        tools = self.bin
        node_dir = self.tmp / "fake-node"
        node_dir.mkdir(exist_ok=True)
        make_fake_tool(
            node_dir,
            "node",
            'if [ "$1" = "--version" ]; then echo v24.24.0; else echo "$@"; fi',
        )
        make_fake_tool(
            node_dir,
            "npm",
            'if [ "$1" = "--version" ]; then echo 10.9.0; exit 0; fi\n'
            'prefix=""\n'
            'prev=""\n'
            'for a in "$@"; do if [ "$prev" = "--prefix" ]; then prefix="$a"; fi; prev="$a"; done\n'
            'if [ -n "$prefix" ]; then dest="$prefix/bin"; else dest="$(dirname "$0")"; fi\n'
            'mkdir -p "$dest" || exit 1\n'
            'printf "#!/bin/sh\\necho 12.28.0\\n" > "$dest/pnpm" || exit 1\n'
            'chmod +x "$dest/pnpm" || exit 0\n'
            'exit 0',
        )
        if pnpm:
            make_fake_tool(node_dir, "pnpm", 'echo 12.28.0')
            # Also put a pnpm on the PATH so command -v finds it in the Node 24 dir.
            make_fake_tool(tools, "node", 'if [ "$1" = "--version" ]; then echo v24.24.0; else echo "$@"; fi')
            make_fake_tool(tools, "pnpm", 'echo 12.28.0')
        make_fake_tool(tools, "rg", 'echo "ripgrep 14.1.0 (fake)"')
        make_fake_tool(tools, "claude", 'echo "2.1.318 (Claude Code fake)"')
        make_fake_tool(tools, "dsh", 'echo "0.4.0-rc.2 (DSH fake)"')
        make_fake_tool(tools, "cargo", 'echo "cargo 1.99.0 (fake)"')
        make_fake_tool(tools, "rustc", 'echo "rustc 1.99.0 (fake)"')
        make_fake_tool(tools, "rustup", 'echo "rustup 1.28.0 (fake)"')
        make_fake_tool(tools, "curl", 'echo "curl 8.0.0 (fake)"')
        make_fake_tool(tools, "id", 'if [ "$1" = "-un" ]; then echo owner; else exec /usr/bin/id "$@"; fi')
        return node_dir

    def remove_tool(self, name: str, *, in_node_dir: bool = False) -> None:
        path = (self.tmp / "fake-node" if in_node_dir else self.bin) / name
        if path.exists():
            path.unlink()

    def use_minimal_path(self) -> None:
        self.env["PATH"] = str(self.bin) + os.pathsep + "/usr/bin:/bin:/usr/sbin:/sbin"

    def set_reachable(self, value: str) -> None:
        self.env["FAKE_REACHABLE"] = value

    def set_git_remote(self, path: Path) -> None:
        self.env["FAKE_GIT_REMOTE"] = str(path)

    # --- CLI runners ------------------------------------------------------------
    def run_cli(self, argv: Sequence[str], *, repo_root: Optional[Path] = None, cwd: Optional[Path] = None) -> Tuple[int, str, str]:
        out = io.StringIO()
        err = io.StringIO()
        code = cli.main(
            list(argv),
            repo_root=repo_root or self.repo,
            env=self.env,
            cwd=cwd or self.cwd,
            stdout=out,
            stderr=err,
        )
        return code, out.getvalue(), err.getvalue()

    def run_cli_json(self, argv: Sequence[str], *, repo_root: Optional[Path] = None, cwd: Optional[Path] = None) -> Tuple[int, Dict[str, Any], str]:
        args = list(argv)
        if "--json" not in args:
            args = ["--json", *args]
        code, out, err = self.run_cli(args, repo_root=repo_root, cwd=cwd)
        try:
            data = json.loads(out)
        except Exception as exc:
            raise AssertionError("stdout was not one JSON document (%s):\n%s\nstderr:\n%s" % (exc, out, err))
        return code, data, err

    def run_subprocess(self, argv: Sequence[str], *, cwd: Optional[Path] = None, env: Optional[Dict[str, str]] = None) -> subprocess.CompletedProcess:
        proc = subprocess.run(
            [sys.executable, "-B", str(REMOTE_DIR / "remote.py"), *argv],
            cwd=str(cwd or self.cwd),
            env=env or self.env,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        return proc

    # --- log readers ------------------------------------------------------------
    def read_ssh_log(self) -> List[Dict[str, Any]]:
        if not self.ssh_log.exists():
            return []
        entries = []
        for line in self.ssh_log.read_text(encoding="utf-8").splitlines():
            if line.strip():
                entries.append(json.loads(line))
        return entries

    def ssh_invocations(self) -> List[List[str]]:
        return [entry["argv"] for entry in self.read_ssh_log() if entry.get("tool") == "ssh"]

    def tool_invocations(self, tool: str) -> List[List[str]]:
        return [entry["argv"] for entry in self.read_ssh_log() if entry.get("tool") == tool]

    def tmux_invocations(self) -> List[List[str]]:
        if not self.tmux_log.exists():
            return []
        return [json.loads(line) for line in self.tmux_log.read_text(encoding="utf-8").splitlines() if line.strip()]

    # --- fixtures ---------------------------------------------------------------
    def remote_git_dir(self, relative: str = "Projects/factkeep.git") -> Path:
        return self.home / relative

    def make_remote_bare(self, *, origin: str = "git@github.com:owner/factkeep.git", relative: str = "Projects/factkeep.git", with_main: bool = True) -> Path:
        bare = self.remote_git_dir(relative)
        init_repo(bare, bare=True)
        if origin:
            run_git(bare, ["remote", "add", "origin", origin])
        run_git(bare, ["config", "remote.origin.fetch", "+refs/heads/*:refs/remotes/origin/*"])
        if with_main:
            seed = self.tmp / ("seed-" + relative.replace("/", "-"))
            init_repo(seed, files={"README.md": "# remote seed\n"})
            run_git(seed, ["remote", "add", "origin", str(bare)])
            run_git(seed, ["push", "-q", "origin", "HEAD:refs/heads/main"])
            run_git(bare, ["fetch", "-q", str(seed), "refs/heads/main:refs/remotes/origin/main"])
        return bare

    def configure_remote_repo(
        self,
        bare: Path,
        *,
        machine: str = "build-1",
        login: str = "owner",
        base: str = "main",
        sync_mode: str = "github",
        auth_mode: str = "id_gh",
        worktree_root: str = "~/Projects/factkeep-wt",
    ) -> None:
        for key, value in (
            ("user.name", "Owner Name"),
            ("user.email", "owner@example.invalid"),
            ("factkeep.remoteId", machine),
            ("factkeep.githubLogin", login),
            ("factkeep.baseBranch", base),
            ("factkeep.syncMode", sync_mode),
            ("factkeep.authMode", auth_mode),
            ("factkeep.worktreeRoot", worktree_root),
        ):
            run_git(bare, ["config", key, value])
        run_git(bare, ["config", "remote.origin.fetch", "+refs/heads/*:refs/remotes/origin/*"])

    def add_remote_worktree(self, bare: Path, task: str, *, machine: str = "build-1", branch: Optional[str] = None, from_ref: str = "origin/main", write: bool = True) -> Path:
        branch = branch or "rd/%s/%s" % (machine, task)
        wt_root = self.home / "Projects/factkeep-wt"
        wt_root.mkdir(parents=True, exist_ok=True)
        wt = wt_root / task
        run_git(bare, ["worktree", "add", "--no-track", "-b", branch, str(wt), from_ref])
        if write:
            write_file(wt / ("task-%s.txt" % task), "work\n")
        return wt

    def make_bootstrapped_here(self, *, task: str = "fix-123", auth_mode: str = "id_gh", sync_mode: str = "github") -> Tuple[Path, Path]:
        """Create a bare repo plus a linked task worktree and return (bare, worktree)."""
        bare = self.make_remote_bare()
        self.configure_remote_repo(bare, sync_mode=sync_mode, auth_mode=auth_mode)
        wt = self.add_remote_worktree(bare, task)
        commit_file(wt, "task-%s.txt" % task, "committed\n", "task commit")
        return bare, wt
