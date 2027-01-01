"""Command-line interface for the Factkeep remote-development tools.

Entry point: ``python3 scripts/remote/remote.py``. Standard library only. Every
mutating command is a read-only dry run unless it is given ``--apply``.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path
from typing import Any, List, Optional, Sequence

from .common import CliError, UsageError
from .context import emit_error
from .runtime import Runtime
from . import bootstrap_cmd, commands_exec, commands_git, commands_lifecycle, commands_local

DESCRIPTION = """\
Remote-development CLI for Factkeep.

Each remote machine has a stable identifier; code work happens in a bare repo plus
task worktrees on the remote, and git is the only road between machines. GitHub
sync is the default; SSH-only direct sync, temporary forwarded-agent GitHub access
and ephemeral-machine cleanup are supported.

Safety: every mutating command is a read-only dry run unless --apply is given.
The tool never commits, stashes, merges, rebases, cleans, deletes branches, forces
a push or edits global SSH/git config. See scripts/remote/README.md.
"""

EPILOG = """\
Machines come from <repo>/.env (or --env-file), overridden by process env keys
starting with FACTKEEP_REMOTE_. With no --machine/--here flag, the tool selects
FACTKEEP_REMOTE_DEFAULT if set, otherwise the first configured machine that
answers a read-only SSH probe, and prints which one it chose.

Examples:
  python3 scripts/remote/remote.py setup                      # dry-run alias plan
  python3 scripts/remote/remote.py setup --apply
  python3 scripts/remote/remote.py machines list
  python3 scripts/remote/remote.py status --machine build-1
  python3 scripts/remote/remote.py bootstrap --apply
  python3 scripts/remote/remote.py bootstrap --apply --from-local --install-rust
  python3 scripts/remote/remote.py worktree create --task fix-123 --apply
  python3 scripts/remote/remote.py run --task fix-123 --apply -- cargo test
  python3 scripts/remote/remote.py agent start --task fix-123 --agent claude --apply
  python3 scripts/remote/remote.py send --task fix-123 --apply
  python3 scripts/remote/remote.py bring --task fix-123 --apply
  python3 scripts/remote/remote.py push --task fix-123 --branch rd/build-1/fix-123 \\
      --reason "<owner's words>" --apply
  python3 scripts/remote/remote.py activate --task fix-123 --shell --apply
  python3 scripts/remote/remote.py run --apply -- cargo test        # uses the active task
  python3 scripts/remote/remote.py deactivate --stop
  python3 scripts/remote/remote.py cleanup --apply --remove-repo

Exit codes: 0 success; 1 blocker/failure; 2 usage.
"""


class Parser(argparse.ArgumentParser):
    """ArgumentParser that raises UsageError instead of exiting, so --json can report it."""

    def error(self, message: str) -> None:  # type: ignore[override]
        raise UsageError(message, hint="run `remote.py --help` or `remote.py <command> --help`; usage errors exit 2")


def _add_common(parser: argparse.ArgumentParser) -> None:
    parser.add_argument("--json", action="store_true", default=argparse.SUPPRESS, help="print one machine-readable JSON document instead of text")
    parser.add_argument("--env-file", metavar="PATH", default=argparse.SUPPRESS, help="read config from PATH instead of <repo>/.env")


def _add_mode(parser: argparse.ArgumentParser, *, allow_here: bool = True) -> None:
    if allow_here:
        group = parser.add_mutually_exclusive_group()
        group.add_argument("--machine", metavar="ID", default=argparse.SUPPRESS, help="use this machine from .env (explicit; unreachable fails)")
        group.add_argument("--here", action="store_true", default=argparse.SUPPRESS, help="run on this machine inside a bootstrapped checkout; no .env needed")
    else:
        parser.add_argument("--machine", metavar="ID", default=argparse.SUPPRESS, help="use this machine from .env (or auto-select when omitted)")


def _add_apply(parser: argparse.ArgumentParser) -> None:
    parser.add_argument("--apply", action="store_true", help="perform the planned changes (default: read-only dry run)")


def build_parser() -> argparse.ArgumentParser:
    parser = Parser(
        prog="remote.py",
        description=DESCRIPTION,
        epilog=EPILOG,
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument("--json", action="store_true", default=False, help="print one machine-readable JSON document instead of text")
    parser.add_argument("--env-file", metavar="PATH", default=None, help="read config from PATH instead of <repo>/.env")
    root_mode = parser.add_mutually_exclusive_group()
    root_mode.add_argument("--machine", metavar="ID", default=None, help=argparse.SUPPRESS)
    root_mode.add_argument("--here", action="store_true", default=False, help=argparse.SUPPRESS)
    sub = parser.add_subparsers(dest="command", metavar="COMMAND")

    # machines list | show <id>  (local only)
    p_machines = sub.add_parser("machines", help="local: list or show configured machines (no remote calls)", description="Local-only machine registry view built from .env. Shows each address and its SSH alias state (configured/missing/conflict).")
    machines_sub = p_machines.add_subparsers(dest="machines_command", metavar="ACTION")
    pm = machines_sub.add_parser("list", help="list machines, addresses and alias state")
    _add_common(pm)
    pm = machines_sub.add_parser("show", help="show one machine's non-secret settings and alias state")
    pm.add_argument("id", metavar="ID")
    _add_common(pm)
    _add_common(p_machines)

    # setup (local only)
    p_setup = sub.add_parser("setup", help="local: generate managed SSH aliases from .env (dry-run by default)", description="Generate ~/.config/factkeep/remote-dev/ssh_config from .env and ensure a top-level Include in ~/.ssh/config. Removing a machine from .env removes its alias on the next run. An existing Host <id> whose ssh -G resolution differs is a conflict (blocker).")
    _add_apply(p_setup)
    _add_common(p_setup)

    # status
    p_status = sub.add_parser("status", help="read-only report: host, disk, tools, GitHub identity, remote repo/worktrees", description="Read-only check of a machine (or --here). Reports OS, disk/inodes/load, toolchains, agents, id_gh presence/mode, GitHub identity via id_gh or the forwarded agent, and remote repo/worktrees. Never prints key material.")
    _add_mode(p_status)
    _add_common(p_status)

    # bootstrap
    p_boot = sub.add_parser("bootstrap", help="check -> plan -> apply for a machine (dry-run by default)", description="Bootstrap a remote machine: alias sync, disk guard (fail <25 GiB, warn <40 GiB), identity checks, user-space rustup only with --install-rust, Node 24 pinning and pnpm 12.28.0 install, bare repo + remote config, fetch (GitHub) or --from-local direct push. Idempotent; no sudo/apt/global config; never touches .env or other projects.")
    _add_mode(p_boot, allow_here=False)
    _add_apply(p_boot)
    p_boot.add_argument("--from-local", action="store_true", help="direct sync: no GitHub auth on the remote; push a local ref into refs/heads/<base> and refs/remotes/origin/<base>")
    p_boot.add_argument("--ref", metavar="LOCAL_REF", default=None, help="local ref to push with --from-local (default: current local branch)")
    p_boot.add_argument("--base", metavar="BRANCH", default=None, help="remote base branch to record (default: the pushed branch name in direct mode, else FACTKEEP_REMOTE_BASE_BRANCH)")
    p_boot.add_argument("--install-rust", action="store_true", help="install rustup in user space only if cargo is missing (no sudo, no apt)")
    p_boot.add_argument("--forward-agent", action="store_true", help="temporary GitHub access: SSH -A, no remote id_gh/ssh-add; records factkeep.authMode=forward (trusted/ephemeral machines only)")
    _add_common(p_boot)

    # fetch
    p_fetch = sub.add_parser("fetch", help="fetch origin in GitHub mode; no-op explanation in direct mode", description="GitHub mode: git fetch --no-tags --no-recurse-submodules origin (no prune/tags/submodules). Direct mode: skipped; use send/bring.")
    _add_mode(p_fetch)
    _add_apply(p_fetch)
    _add_common(p_fetch)

    # worktree create | list | remove
    p_wt = sub.add_parser("worktree", help="create, list or remove task worktrees", description="Task worktrees live under worktree_root/<task> on branch rd/<machine>/<task> (default) with no upstream tracking. Removal is non-force, keeps the branch, and refuses dirty/detached/in-progress states.")
    wt_sub = p_wt.add_subparsers(dest="worktree_command", metavar="ACTION")
    pw = wt_sub.add_parser("create", help="create a task worktree + branch (dry-run by default)")
    pw.add_argument("--task", required=True, metavar="TASK")
    pw.add_argument("--from", dest="from_ref", metavar="REF", default=None, help="start ref (default: origin/<base>)")
    pw.add_argument("--branch", metavar="BRANCH", default=None, help="branch name (default: rd/<machine>/<task>)")
    _add_mode(pw)
    _add_apply(pw)
    _add_common(pw)
    pw = wt_sub.add_parser("list", help="list worktrees")
    _add_mode(pw)
    _add_common(pw)
    pw = wt_sub.add_parser("remove", help="remove a clean worktree, keeping its branch (dry-run by default)")
    pw.add_argument("--task", required=True, metavar="TASK")
    _add_mode(pw)
    _add_apply(pw)
    _add_common(pw)
    _add_common(p_wt)

    # pull
    p_pull = sub.add_parser("pull", help="fast-forward a task worktree only (dry-run by default)", description="Refuses dirty/detached/in-progress/diverged worktrees. GitHub mode fetches origin first and fast-forwards the upstream; direct mode fast-forwards from origin/<branch> without any GitHub fetch. Never merges, rebases, stashes or cleans.")
    p_pull.add_argument("--task", metavar="TASK", default=None, help="task slug (default: active task)")
    _add_mode(p_pull)
    _add_apply(p_pull)
    _add_common(p_pull)

    # push
    p_push = sub.add_parser("push", help="owner-gated GitHub push of a task branch (dry-run by default)", description="Owner gate: --apply, explicit --branch, nonblank --reason; branch must be rd/<machine>/<task> and not the base branch; clean unless --allow-dirty. Verifies GitHub identity, runs git push --dry-run, then pushes without force, sets upstream and reports the SHA. Never force/delete/tags/mirror/prune. Temporary access: --forward-agent or _FORWARD_AGENT=1 uses the local ssh-agent (-A) and skips ssh-add.")
    p_push.add_argument("--task", metavar="TASK", default=None, help="task slug (default: active task; --branch stays explicit)")
    p_push.add_argument("--branch", metavar="BRANCH", default=None, help="explicit task branch rd/<machine>/<task>")
    p_push.add_argument("--reason", metavar="TEXT", default=None, help="the owner's word for this push (must be nonblank)")
    p_push.add_argument("--allow-dirty", action="store_true", help="allow a dirty worktree (uncommitted work is NOT pushed)")
    p_push.add_argument("--forward-agent", action="store_true", help="temporary GitHub access: SSH -A, no ssh-agent/ssh-add on the remote; trust only ephemeral machines")
    _add_mode(p_push)
    _add_apply(p_push)
    _add_common(p_push)

    # send / bring (local side, direct sync)
    p_send = sub.add_parser("send", help="local: push a local ref to the remote refs/remotes/origin/<task-branch> (dry-run by default)", description="SSH-only direct sync: git push <address>:<git_dir> <ref>:refs/remotes/origin/<task-branch>. Never updates refs/heads (the checked-out remote branch is not moved). Then run remote pull --task.")
    p_send.add_argument("--task", metavar="TASK", default=None, help="task slug (default: active task)")
    p_send.add_argument("--ref", metavar="LOCAL_REF", default=None, help="local ref to send (default: current local branch)")
    _add_mode(p_send, allow_here=False)
    _add_apply(p_send)
    _add_common(p_send)

    p_bring = sub.add_parser("bring", help="local: fetch a remote task branch into refs/remotes/<id>/<task-branch> (dry-run by default)", description="SSH-only direct sync: git fetch <address>:<git_dir> refs/heads/<task-branch>:refs/remotes/<id>/<task-branch>. Reports the SHA; never merges, resets or checks out local branches.")
    p_bring.add_argument("--task", metavar="TASK", default=None, help="task slug (default: active task)")
    _add_mode(p_bring, allow_here=False)
    _add_apply(p_bring)
    _add_common(p_bring)

    # run
    p_run = sub.add_parser("run", help="run an explicit argv in the task worktree (dry-run by default; --apply executes)", description="Runs an explicit argv in the task worktree with no shell interpolation and a bounded output tail. --apply is required to execute. --detach uses tmux session fk-<machine>-<task>-run. Disk guard applies.")
    p_run.add_argument("--task", metavar="TASK", default=None, help="task slug (default: active task)")
    p_run.add_argument("--detach", action="store_true", help="run in a detached tmux session fk-<machine>-<task>-run")
    p_run.add_argument("--timeout-s", type=int, metavar="N", default=None, help="kill the foreground command after N seconds")
    _add_mode(p_run)
    _add_apply(p_run)
    _add_common(p_run)
    p_run.add_argument("argv", nargs=argparse.REMAINDER, metavar="-- ARGV...", help="explicit command argv after --")

    # agent start | attach | list | logs
    p_agent = sub.add_parser("agent", help="start, attach, list or read logs of remote agent sessions", description="Claude Code runs interactively in tmux (claude --name <task>); DSH runs a headless one-shot (dsh --profile headless --json <prompt>) logged under ~/.local/state/factkeep/remote-dev/logs/<id>/<task>.log. No --bare and no --dangerously-skip-permissions.")
    agent_sub = p_agent.add_subparsers(dest="agent_command", metavar="ACTION")
    pa = agent_sub.add_parser("start", help="start an agent in tmux fk-<machine>-<task> (dry-run by default)")
    pa.add_argument("--task", metavar="TASK", default=None, help="task slug (default: active task)")
    pa.add_argument("--agent", choices=("claude", "dsh"), default=None, help="agent kind (default: machine _AGENT, default claude)")
    prompt_group = pa.add_mutually_exclusive_group()
    prompt_group.add_argument("--prompt", metavar="TEXT", default=None, help="initial prompt")
    prompt_group.add_argument("--prompt-file", metavar="PATH", default=None, help="read the prompt from a local file")
    _add_mode(pa)
    _add_apply(pa)
    _add_common(pa)
    pa = agent_sub.add_parser("attach", help="attach to the agent tmux session (or print the command with --print)")
    pa.add_argument("--task", metavar="TASK", default=None, help="task slug (default: active task)")
    pa.add_argument("--print", dest="print_only", action="store_true", help="print the attach command only, without connecting")
    _add_mode(pa)
    _add_common(pa)
    pa = agent_sub.add_parser("list", help="list fk-* tmux sessions")
    _add_mode(pa)
    _add_common(pa)
    pa = agent_sub.add_parser("logs", help="show the bounded log tail for a task (or --follow to stream)")
    pa.add_argument("--task", metavar="TASK", default=None, help="task slug (default: active task)")
    pa.add_argument("--follow", action="store_true", help="stream the log (not with --json)")
    _add_mode(pa)
    _add_common(pa)
    _add_common(p_agent)

    # activate / deactivate (venv-like local active state)
    p_activate = sub.add_parser("activate", help="select an active machine/task and optionally open a remote shell or agent session", description="Venv-like activation. Dry-run by default; --apply writes ~/.local/state/factkeep/remote-dev/active.json (FACTKEEP_REMOTE_STATE_DIR overrides the dir) and creates the task worktree if missing. --shell opens/attaches tmux session fk-<id>-<task>; --agent claude|dsh uses the agent start/attach semantics. Non-TTY prints the exact attach command instead of hanging. --task defaults to the active task, else `work`.")
    _add_mode(p_activate, allow_here=False)
    p_activate.add_argument("--task", metavar="TASK", default=None, help="task slug (default: active task, else `work`)")
    mode_group = p_activate.add_mutually_exclusive_group()
    mode_group.add_argument("--shell", action="store_true", help="open/attach an interactive tmux shell session fk-<id>-<task> in the worktree")
    mode_group.add_argument("--agent", choices=("claude", "dsh"), default=None, help="open/attach an agent session in tmux fk-<id>-<task>")
    prompt_group = p_activate.add_mutually_exclusive_group()
    prompt_group.add_argument("--prompt", metavar="TEXT", default=None, help="prompt for --agent dsh when starting a new session")
    prompt_group.add_argument("--prompt-file", metavar="PATH", default=None, help="read the prompt from a local file")
    _add_apply(p_activate)
    _add_common(p_activate)

    p_deactivate = sub.add_parser("deactivate", help="clear the active machine/task state (offline; --stop also kills only the active tmux session)", description="Clear ~/.local/state/factkeep/remote-dev/active.json; works offline and needs no --apply. With --stop, also kill ONLY the active session fk-<id>-<task> on the active machine; if the machine is unreachable the local state is still cleared with a warning. Never removes worktrees/repo or other sessions.")
    p_deactivate.add_argument("--stop", action="store_true", help="also stop only the active tmux session fk-<id>-<task>")
    _add_common(p_deactivate)

    # cleanup
    p_clean = sub.add_parser("cleanup", help="tear down a machine's tool-owned state (dry-run by default)", description="Kill ONLY tmux sessions with prefix fk-<id>-, remove clean worktrees without force, prune worktree metadata, remove the remote state dir; with --remove-repo also remove the bare repo. Refuses dirty worktrees unless --discard-dirty (uncommitted work is lost). Never touches other projects/caches or the local .env.")
    _add_mode(p_clean, allow_here=False)
    _add_apply(p_clean)
    p_clean.add_argument("--remove-repo", action="store_true", help="also remove the remote bare repository (commits/branches are lost)")
    p_clean.add_argument("--discard-dirty", action="store_true", help="force-remove dirty worktrees and discard uncommitted work (use with --remove-repo loses commits/branches)")
    _add_common(p_clean)

    return parser


def _reject(args: Any, condition: bool, message: str, hint: Optional[str] = None) -> None:
    if condition:
        raise UsageError(message, hint=hint)


def main(
    argv: Optional[Sequence[str]] = None,
    *,
    repo_root: Optional[Path] = None,
    env: Any = None,
    cwd: Optional[Path] = None,
    runner: Any = None,
    probe: Any = None,
    stdout: Any = None,
    stderr: Any = None,
) -> int:
    raw_argv: List[str] = list(sys.argv[1:] if argv is None else argv)
    json_requested = "--json" in raw_argv
    out = stdout if stdout is not None else sys.stdout
    err = stderr if stderr is not None else sys.stderr
    parser = build_parser()
    try:
        args = parser.parse_args(raw_argv)
    except UsageError as exc:
        emit_error(err, out, exc.message, exc.hint, json_requested, code=2)
        return 2
    except SystemExit as exc:  # --help and friends
        code = exc.code
        if isinstance(code, int):
            return code
        return 2
    if not getattr(args, "command", None):
        parser.print_help(out)
        return 0
    root = Path(repo_root).resolve() if repo_root is not None else Path(__file__).resolve().parents[3]
    json_output = bool(getattr(args, "json", False))
    runtime = Runtime.build(env=env, cwd=cwd, runner=runner, probe=probe, out=out, err=err)
    runtime.repo_root = root
    command = args.command
    mode_machine = getattr(args, "machine", None)
    mode_here = bool(getattr(args, "here", False))
    try:
        if mode_machine is not None and mode_here:
            raise UsageError("pass either --machine <id> or --here, not both", hint="choose one mode")
        local_only = command in ("machines", "setup", "deactivate")
        no_here = command in ("bootstrap", "cleanup", "send", "bring", "activate")
        if local_only and (mode_machine is not None or mode_here):
            raise UsageError("%s is local-only and takes no --machine/--here flag" % command, hint="run `remote.py machines list`, `machines show <id>` or `setup` without a mode flag")
        if no_here and mode_here:
            raise UsageError("%s runs from the laptop with --machine <id> or auto-select; --here is not supported" % command, hint="omit --here (auto-selection picks a reachable machine) or pass --machine <id>")
        if mode_here and getattr(args, "env_file", None) is not None:
            raise UsageError("--env-file is not used with --here", hint="--here reads the checkout's git config and needs no .env")

        if command == "machines":
            subcommand = getattr(args, "machines_command", None)
            if subcommand == "list":
                return commands_local.machines_list(args, runtime)
            if subcommand == "show":
                return commands_local.machines_show(args, runtime)
            raise UsageError("machines needs an action: `list` or `show <id>`", hint="for example `remote.py machines list`")
        if command == "setup":
            return commands_local.setup_command(args, runtime)
        if command == "status":
            return commands_local.status_command(args, runtime)
        if command == "bootstrap":
            return bootstrap_cmd.bootstrap_command(args, runtime)
        if command == "fetch":
            return commands_git.fetch_command(args, runtime)
        if command == "worktree":
            subcommand = getattr(args, "worktree_command", None)
            if subcommand == "create":
                return commands_git.worktree_create_command(args, runtime)
            if subcommand == "list":
                return commands_git.worktree_list_command(args, runtime)
            if subcommand == "remove":
                return commands_git.worktree_remove_command(args, runtime)
            raise UsageError("worktree needs an action: `create`, `list` or `remove`", hint="for example `remote.py worktree list`")
        if command == "pull":
            return commands_git.pull_command(args, runtime)
        if command == "push":
            return commands_git.push_command(args, runtime)
        if command == "send":
            return commands_git.send_command(args, runtime)
        if command == "bring":
            return commands_git.bring_command(args, runtime)
        if command == "run":
            return commands_exec.run_command(args, runtime)
        if command == "agent":
            subcommand = getattr(args, "agent_command", None)
            if subcommand == "start":
                return commands_exec.agent_start_command(args, runtime)
            if subcommand == "attach":
                return commands_exec.agent_attach_command(args, runtime)
            if subcommand == "list":
                return commands_exec.agent_list_command(args, runtime)
            if subcommand == "logs":
                return commands_exec.agent_logs_command(args, runtime)
            raise UsageError("agent needs an action: `start`, `attach`, `list` or `logs`", hint="for example `remote.py agent list`")
        if command == "activate":
            return commands_lifecycle.activate_command(args, runtime)
        if command == "deactivate":
            return commands_lifecycle.deactivate_command(args, runtime)
        if command == "cleanup":
            return commands_git.cleanup_command(args, runtime)
        parser.print_help(out)
        return 2
    except CliError as exc:
        emit_error(err, out, exc.message, exc.hint, json_output, command=command, code=exc.code)
        return exc.code
    except BrokenPipeError:
        return 0
