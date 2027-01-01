"""Command context: target resolution (machine / --here), record parsing and output helpers."""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any, Dict, Iterable, List, Optional, Sequence, Tuple

from .common import (
    CliError,
    Proc,
    RemoteError,
    UsageError,
    parse_slug_from_url,
    redact_url,
    sanitize_text,
)
from .config import Config, Machine, load_config, select_machine
from .state import read_active
from .transport import LocalTransport, SshTransport, Target


def first(records: Dict[str, List[str]], key: str, default: str = "") -> str:
    values = records.get(key)
    if not values:
        return default
    return values[0]


def all_values(records: Dict[str, List[str]], key: str) -> List[str]:
    return list(records.get(key, []))


def parse_records(stdout: str) -> Dict[str, List[str]]:
    result: Dict[str, List[str]] = {}
    for line in (stdout or "").splitlines():
        if "\t" in line:
            key, value = line.split("\t", 1)
            result.setdefault(key, []).append(value)
        elif line.strip():
            result.setdefault(line.strip(), []).append("")
    return result


def split_output(stdout: str) -> Tuple[str, str, str]:
    """Split stdout into (records_before, raw_output, records_after) using markers."""
    from .remote_scripts import OUTPUT_BEGIN, OUTPUT_END

    begin = OUTPUT_BEGIN + "\n"
    end = "\n" + OUTPUT_END
    if OUTPUT_BEGIN not in stdout:
        return stdout, "", ""
    before, rest = stdout.split(OUTPUT_BEGIN, 1)
    if rest.startswith("\n"):
        rest = rest[1:]
    if end in rest:
        raw, after = rest.rsplit(end, 1)
    else:
        raw, after = rest, ""
    return before, raw, after


def remote_error_from(proc: Proc, home: Optional[Path] = None, address: Optional[str] = None) -> RemoteError:
    message = ""
    for line in (proc.stderr or "").splitlines():
        stripped = line.strip()
        if stripped.startswith("error: "):
            message = stripped[len("error: "):]
            break
    if not message:
        snippet = sanitize_text(proc.stderr or proc.stdout or "remote command failed", home, 500)
        message = snippet or "remote command failed (exit %s)" % proc.returncode
    combined = (proc.stderr or "") + "\n" + (proc.stdout or "")
    hint = None
    if "Host key verification failed" in combined or "REMOTE HOST IDENTIFICATION HAS CHANGED" in combined:
        hint = (
            "SSH refused the host key for %s; verify it yourself in a terminal (`ssh %s`) and add it to ~/.ssh/known_hosts. "
            "This tool never auto-accepts a key." % (address or "the machine", address or "<address>")
        )
    elif "Permission denied" in combined or "publickey" in combined:
        hint = (
            "SSH authentication failed for %s; check the local key/agent for direct transport "
            "(the remote id_gh is only used on the remote side)." % (address or "the machine")
        )
    return RemoteError(message, hint=hint, stdout=proc.stdout, stderr=proc.stderr)


def run_script(runtime: Any, target: Target, script: str, *, timeout: Optional[float] = None, allow_failure: bool = False) -> Proc:
    """Run one helper script on the target and turn a nonzero exit into a CliError."""
    proc = target.transport.run(script, timeout=timeout)
    if proc.returncode != 0 and not allow_failure:
        raise remote_error_from(proc, runtime.home, target.address)
    return proc


def resolve_target(
    runtime: Any,
    args: Any,
    *,
    allow_here: bool = True,
    forward_override: Optional[bool] = None,
    config: Optional[Config] = None,
) -> Target:
    """Resolve ``--machine <id>``, auto-select, or ``--here`` into a Target."""
    machine_arg = getattr(args, "machine", None)
    here_arg = bool(getattr(args, "here", False))
    if machine_arg is not None and here_arg:
        raise UsageError("pass either --machine <id> or --here, not both", hint="choose one mode")
    if here_arg:
        if not allow_here:
            raise UsageError("this command runs from the laptop with --machine <id> (or auto-select); --here is not supported")
        return discover_here(runtime)
    effective_config = config
    if effective_config is None:
        effective_config = load_config(
            _repo_root(runtime),
            env_file=getattr(args, "env_file", None),
            env=runtime.env,
            runner=runtime.runner,
            cwd=runtime.cwd,
        )
    active = read_active(runtime) if machine_arg is None else None
    active_machine = active.get("machine") if active else None
    select_warnings: List[str] = []
    machine, selected = select_machine(
        effective_config,
        machine_arg,
        runner=runtime.runner,
        env=runtime.env,
        probe=runtime.probe,
        active_machine=active_machine if isinstance(active_machine, str) else None,
        warnings=select_warnings,
    )
    for warning in select_warnings:
        runtime.err.write("warning: %s\n" % warning)
        runtime.err.flush()
    forward = machine.forward_agent
    forward_explicit = machine.forward_explicit
    if forward_override is not None:
        forward = forward_override
        forward_explicit = True
    transport = SshTransport(
        machine.address,
        runner=runtime.runner,
        env=runtime.env,
        forward_agent=forward,
    )
    return Target(
        mode="machine",
        selected=selected,
        machine_id=machine.id,
        address=machine.address,
        git_dir=machine.git_dir,
        worktree_root=machine.worktree_root,
        base_branch=effective_config.base_branch,
        github_login=machine.github_login,
        key=machine.key,
        agent=machine.agent,
        node_bin=machine.node_bin,
        repo_slug=effective_config.repo_slug,
        sync_explicit=machine.sync,
        forward_agent=forward,
        forward_explicit=forward_explicit,
        disk_fail_gib=effective_config.disk_fail_gib,
        disk_warn_gib=effective_config.disk_warn_gib,
        transport=transport,
        config=effective_config,
        machine=machine,
        warnings=select_warnings,
    )


def _repo_root(runtime: Any) -> Path:
    root = getattr(runtime, "repo_root", None)
    if root is not None:
        return Path(root)
    # cli.main attaches repo_root to the runtime; fall back to the script location.
    return Path(__file__).resolve().parents[3]


def _git_value(runtime: Any, cwd: Path, key: str) -> Optional[str]:
    proc = runtime.runner(["git", "-C", str(cwd), "config", "--get", key], env=runtime.env, timeout=15)
    if proc.returncode != 0:
        return None
    value = (proc.stdout or "").strip()
    return value or None


def _git_common_dir(runtime: Any, cwd: Path) -> Optional[Path]:
    proc = runtime.runner(["git", "-C", str(cwd), "rev-parse", "--git-common-dir"], env=runtime.env, timeout=15)
    if proc.returncode != 0:
        return None
    raw = (proc.stdout or "").strip()
    if not raw:
        return None
    path = Path(raw)
    if not path.is_absolute():
        path = (cwd / path).resolve()
    return path


def _env_threshold(env: Any, key: str, default: int) -> int:
    raw = (env or {}).get(key)
    if raw is None or str(raw).strip() == "":
        return default
    try:
        value = int(str(raw).strip())
    except (TypeError, ValueError):
        return default
    return value if value >= 0 else default


def discover_here(runtime: Any) -> Target:
    """Resolve ``--here`` from the current checkout's git config (no .env needed)."""
    cwd = Path(runtime.cwd)
    inside = runtime.runner(["git", "-C", str(cwd), "rev-parse", "--is-inside-work-tree"], env=runtime.env, timeout=15)
    if inside.returncode != 0 or (inside.stdout or "").strip() != "true":
        raise CliError(
            "not inside a git checkout, so --here has no worktree to use",
            hint="run this from a worktree, or pass --machine <id> from the laptop",
        )
    remote_id = _git_value(runtime, cwd, "factkeep.remoteId")
    if not remote_id:
        raise CliError(
            "this checkout has no factkeep.remoteId, so --here cannot tell which machine it is",
            hint="bootstrap the machine from the laptop first, or pass --machine <id> from the laptop",
        )
    git_dir = _git_common_dir(runtime, cwd)
    if git_dir is None:
        raise CliError(
            "could not find the git common directory for --here",
            hint="run this from inside a registered worktree and check `git rev-parse --git-common-dir`",
        )
    base_branch = _git_value(runtime, cwd, "factkeep.baseBranch")
    login = _git_value(runtime, cwd, "factkeep.githubLogin")
    worktree_root = _git_value(runtime, cwd, "factkeep.worktreeRoot")
    sync_mode = _git_value(runtime, cwd, "factkeep.syncMode")
    origin_proc = runtime.runner(["git", "-C", str(cwd), "remote", "get-url", "origin"], env=runtime.env, timeout=15)
    origin_url = (origin_proc.stdout or "").strip() if origin_proc.returncode == 0 else None
    repo_slug = parse_slug_from_url(origin_url or "")
    transport = LocalTransport(runner=runtime.runner, env=runtime.env, cwd=cwd)
    return Target(
        mode="here",
        selected="here",
        machine_id=remote_id,
        address=None,
        git_dir=str(git_dir),
        worktree_root=worktree_root,
        base_branch=base_branch or "",
        github_login=login,
        key="~/.ssh/id_gh",
        agent="claude",
        node_bin=None,
        repo_slug=repo_slug,
        sync_explicit=sync_mode,
        forward_agent=False,
        forward_explicit=False,
        disk_fail_gib=_env_threshold(runtime.env, "FACTKEEP_REMOTE_DISK_FAIL_GIB", 25),
        disk_warn_gib=_env_threshold(runtime.env, "FACTKEEP_REMOTE_DISK_WARN_GIB", 40),
        transport=transport,
        config=None,
        machine=None,
        warnings=[],
    )


def resolve_task(args: Any, runtime: Any, *, default: Optional[str] = None) -> Tuple[str, str]:
    """Resolve ``--task``: explicit, else the active task, else a documented default or usage error.

    Returns ``(task, task_selected)`` where ``task_selected`` is ``explicit``,
    ``active`` or ``default``.
    """
    from .common import validate_task

    raw = getattr(args, "task", None)
    if raw is not None:
        return validate_task(raw), "explicit"
    # --here is unaffected by the local active-machine/task state.
    active = None if getattr(args, "here", False) else read_active(runtime)
    if active and isinstance(active.get("task"), str) and active.get("task"):
        try:
            return validate_task(active["task"]), "active"
        except CliError:
            pass
    if default is not None:
        return validate_task(default), "default"
    raise UsageError(
        "--task is required when no active task exists",
        hint="pass --task <t>, or run `remote.py activate --task <t> --apply` first (worktree create/remove always need an explicit --task)",
    )


def task_marker(task_selected: str) -> str:
    return " (selected: active)" if task_selected == "active" else ""


def require_here_value(target: Target, value: Optional[str], key: str, *, purpose: str) -> str:
    if value:
        return value
    raise CliError(
        "this checkout has no git config %s, needed to %s" % (key, purpose),
        hint="run bootstrap from the laptop to set the repo-local factkeep config, or pass --machine <id>",
    )


def effective_sync(target: Target, remote_value: str = "") -> str:
    if target.sync_explicit:
        return target.sync_explicit
    if remote_value in ("github", "direct"):
        return remote_value
    return "github"


def target_forward(target: Target, remote_auth: str = "") -> bool:
    """Whether SSH should add -A for this target, given the remote authMode."""
    if target.forward_explicit:
        return target.forward_agent
    if target.forward_agent:
        return True
    return remote_auth == "forward"


def header_line(target: Target) -> str:
    return "machine: %s (selected: %s)" % (target.machine_id, target.selected)


def base_document(command: str, target: Target, *, ok: bool = True, **extra: Any) -> Dict[str, Any]:
    data: Dict[str, Any] = {
        "ok": ok,
        "command": command,
        "mode": target.mode,
        "machine": target.machine_id,
        "selected": target.selected,
    }
    if target.address:
        data["address"] = target.address
    data.update(extra)
    return data


def emit_json(out: Any, data: Dict[str, Any]) -> None:
    out.write(json.dumps(data, indent=2, ensure_ascii=False, sort_keys=False) + "\n")
    out.flush()


def emit_error(err: Any, out: Any, message: str, hint: Optional[str], json_output: bool, *, command: Optional[str] = None, code: int = 1) -> None:
    if json_output:
        payload: Dict[str, Any] = {"ok": False, "error": message}
        if hint:
            payload["hint"] = hint
        if command:
            payload["command"] = command
        payload["exit_code"] = code
        emit_json(out, payload)
    else:
        err.write("error: %s\n" % message)
        if hint:
            err.write("next: %s\n" % hint)
        err.flush()
