"""Transports: remote commands run through SSH with a bash script on stdin;
``--here`` runs the same bash script locally. No shell is spawned locally by us.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, List, Mapping, Optional

from .common import Proc, Runner, run_argv

#: Options used for every SSH invocation that transports a script.
SSH_OPTIONS: List[str] = [
    "-o",
    "BatchMode=yes",
    "-o",
    "ConnectTimeout=10",
    "-o",
    "ServerAliveInterval=30",
    "-o",
    "ServerAliveCountMax=4",
]

#: Short probe options; no host-key auto-accept, ever.
PROBE_OPTIONS: List[str] = ["-o", "BatchMode=yes", "-o", "ConnectTimeout=5"]


def ssh_command_prefix(forward_agent: bool = False) -> List[str]:
    """The ssh argv prefix used for direct git operations (via GIT_SSH_COMMAND)."""
    parts = ["ssh"]
    if forward_agent:
        parts.append("-A")
    parts.extend(SSH_OPTIONS)
    return parts


def ssh_command_string(forward_agent: bool = False) -> str:
    import shlex

    return " ".join(shlex.quote(part) for part in ssh_command_prefix(forward_agent))


@dataclass
class Target:
    """Resolved mode/machine facts shared by commands."""

    mode: str  # "machine" | "here"
    selected: str  # "auto" | "explicit" | "here"
    machine_id: str
    address: Optional[str]
    git_dir: str
    worktree_root: Optional[str]
    base_branch: str
    github_login: Optional[str]
    key: str
    agent: str
    node_bin: Optional[str]
    repo_slug: Optional[str]
    sync_explicit: Optional[str]
    forward_agent: bool
    forward_explicit: bool
    disk_fail_gib: int
    disk_warn_gib: int
    transport: Any
    config: Any = None
    machine: Any = None
    warnings: List[str] = field(default_factory=list)

    @property
    def remote(self) -> bool:
        return self.mode == "machine"


class SshTransport:
    """Run a bash script on a remote machine over SSH."""

    def __init__(
        self,
        address: str,
        *,
        runner: Runner = run_argv,
        env: Optional[Mapping[str, str]] = None,
        forward_agent: bool = False,
    ) -> None:
        self.address = address
        self.runner = runner
        self.env = env
        self.forward_agent = forward_agent

    def argv(self) -> List[str]:
        argv = ["ssh"]
        if self.forward_agent:
            argv.append("-A")
        argv.extend(SSH_OPTIONS)
        argv.extend([self.address, "bash", "-s"])
        return argv

    def run(self, script: str, *, timeout: Optional[float] = None, capture: bool = True) -> Proc:
        return self.runner(self.argv(), input_text=script, timeout=timeout, env=self.env, capture=capture)

    def interactive_argv(self, tty: bool = False) -> List[str]:
        argv = ["ssh"]
        if tty:
            argv.append("-t")
        if self.forward_agent:
            argv.append("-A")
        argv.extend(SSH_OPTIONS)
        argv.append(self.address)
        return argv


class LocalTransport:
    """Run the same bash script locally for ``--here`` mode."""

    def __init__(
        self,
        *,
        runner: Runner = run_argv,
        env: Optional[Mapping[str, str]] = None,
        cwd: Optional[Path] = None,
    ) -> None:
        self.runner = runner
        self.env = env
        self.cwd = cwd

    def argv(self) -> List[str]:
        return ["bash", "-s"]

    def run(self, script: str, *, timeout: Optional[float] = None, capture: bool = True, cwd: Optional[Path] = None) -> Proc:
        return self.runner(self.argv(), input_text=script, timeout=timeout, env=self.env, capture=capture, cwd=cwd if cwd is not None else self.cwd)

    def interactive_argv(self, tty: bool = False) -> List[str]:
        return ["bash", "-s"]


def shell_preamble() -> str:
    """Bash helpers shared by every remote script.

    The scripts target bash 3.2+ (macOS) and Linux bash. ``$HOME`` may contain
    ``@`` and spaces; every value is quoted as data, and output paths are
    normalised to ``~`` so local logs do not repeat a home path.
    """
    return r"""
set -u
umask 077

die() {
  local m="${1//$HOME/~}"
  printf 'error: %s\n' "$m" >&2
  exit 1
}

emit() {
  printf '%s\t%s\n' "$1" "$2"
}

expand_path() {
  case "$1" in
    "~") printf '%s' "$HOME" ;;
    "~/"*) printf '%s/%s' "$HOME" "${1:2}" ;;
    *) printf '%s' "$1" ;;
  esac
}

home_display() {
  case "$1" in
    "$HOME") printf '~' ;;
    "$HOME"/*) printf '~/%s' "${1#"$HOME"/}" ;;
    *) printf '%s' "$1" ;;
  esac
}

sanitize() {
  printf '%s' "${1//$HOME/~}"
}

have() {
  command -v "$1" >/dev/null 2>&1
}

first_line() {
  head -n 1 2>/dev/null || true
}

version_of() {
  "$1" --version 2>/dev/null | first_line
}

# Resolve a path relative to the remote home for git and filesystem checks.
# Config paths are validated to start with ~/ or /.
"""


def parse_records(stdout: str) -> List[Any]:
    """Parse ``key\tvalue`` lines into ``(key, value)`` pairs; marker lines are kept."""
    records: List[Any] = []
    for line in (stdout or "").splitlines():
        if "\t" in line:
            key, value = line.split("\t", 1)
            records.append((key, value))
        elif line:
            records.append((line, ""))
    return records


def records_dict(records: List[Any]) -> dict:
    result: dict = {}
    for key, value in records:
        result.setdefault(key, []).append(value)
    return result
