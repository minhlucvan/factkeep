"""Venv-like lifecycle commands: ``activate`` and ``deactivate``."""

from __future__ import annotations

import sys
from pathlib import Path
from typing import Any, Dict, List, Optional, Tuple

from .commands_exec import _agent_prompt
from .common import CliError, UsageError, validate_task
from .config import load_config
from .context import (
    base_document,
    emit_json,
    first,
    header_line,
    parse_records,
    resolve_target,
    run_script,
    task_marker,
)
from .remote_scripts import (
    activate_shell_script,
    activation_probe_script,
    agent_start_script,
    stop_session_script,
    worktree_create_script,
)
from .state import active_path, active_preview, clear_active, read_active, write_active
from .transport import SshTransport


def stdin_is_tty() -> bool:
    try:
        return bool(sys.stdin.isatty())
    except Exception:
        return False


def _session_name(machine_id: str, task: str) -> str:
    return "fk-%s-%s" % (machine_id, task)


def _attach_command(machine_id: str, task: str) -> str:
    return "ssh -t %s tmux attach -t %s" % (machine_id, _session_name(machine_id, task))


def activate_command(args: Any, runtime: Any) -> int:
    shell = bool(getattr(args, "shell", False))
    agent_arg = getattr(args, "agent", None)
    if shell and agent_arg:
        raise UsageError("pass either --shell or --agent, not both", hint="a task has one tmux session fk-<id>-<task>; choose shell or an agent")
    apply = bool(args.apply)
    active = read_active(runtime)

    if getattr(args, "task", None) is not None:
        task = validate_task(args.task)
        task_selected = "explicit"
    elif active and isinstance(active.get("task"), str) and active.get("task"):
        task = validate_task(active["task"])
        task_selected = "active"
    else:
        task = validate_task("work")
        task_selected = "default"

    # Machine selection prefers the active machine (when still configured) before auto-select.
    target = resolve_target(runtime, args, allow_here=False)
    if not target.worktree_root:
        raise CliError("no worktree_root is configured for the machine", hint="set FACTKEEP_REMOTE_<ID>_WORKTREE_ROOT in .env")
    worktree_root = target.worktree_root.rstrip("/") or target.worktree_root
    worktree_display = "%s/%s" % (worktree_root, task)
    branch = "rd/%s/%s" % (target.machine_id, task)
    session = _session_name(target.machine_id, task)
    attach_command = _attach_command(target.machine_id, task)
    prompt = _agent_prompt(args, runtime) if agent_arg else ""
    mode = "shell" if shell else ("agent" if agent_arg else "state")
    tty = stdin_is_tty()
    state_file = runtime.display_path(active_path(runtime))

    if agent_arg:
        agent_record: Optional[str] = agent_arg
    elif active and active.get("machine") == target.machine_id and active.get("task") == task:
        agent_record = active.get("agent") if isinstance(active.get("agent"), str) else None
    else:
        agent_record = None

    warnings: List[str] = list(target.warnings)
    blockers: List[str] = []

    probe = activation_probe_script(
        git_dir=target.git_dir,
        worktree_root=target.worktree_root or "",
        machine_id=target.machine_id,
        task=task,
        agent=agent_arg or "",
    )
    proc = run_script(runtime, target, probe, timeout=120)
    records = parse_records(proc.stdout)
    repo_exists = first(records, "repo_exists") == "1"
    worktree_state = first(records, "worktree_state") or "missing"
    current_branch = first(records, "current_branch") or None
    tmux_available = first(records, "tmux_available") == "1"
    session_exists = first(records, "session_exists") == "1"
    agent_path = first(records, "agent_path") or None

    worktree_action = "create" if worktree_state == "missing" else "existing"
    if not repo_exists and worktree_state == "missing":
        blockers.append(
            "remote repository is missing at %s; run `remote.py bootstrap --apply` first (activate --apply only creates the task worktree)"
            % target.git_dir
        )
    elif worktree_state == "mismatch":
        blockers.append(
            "worktree %s is on branch %s, expected %s; resolve it yourself (activate never resets a worktree)"
            % (worktree_display, current_branch or "detached HEAD", branch)
        )
    elif worktree_state == "detached":
        blockers.append(
            "worktree %s is on a detached HEAD; check out %s before activating" % (worktree_display, branch)
        )
    elif worktree_state == "unregistered":
        blockers.append(
            "path %s exists but is not a registered worktree; activate refuses to touch it (choose another task)" % worktree_display
        )
    elif worktree_state == "prunable":
        blockers.append(
            "worktree %s is registered but its directory is missing; restore it or run cleanup/prune manually" % worktree_display
        )

    if mode in ("shell", "agent") and not tmux_available:
        blockers.append("tmux is not installed on the remote; install tmux to use --shell or agents")
    if mode == "agent" and not session_exists:
        if agent_arg == "dsh" and not prompt.strip():
            raise UsageError(
                "activate --agent dsh needs a prompt when no session exists",
                hint="pass --prompt <text> or --prompt-file <path>, or start it with `agent start --task %s --agent dsh --prompt ... --apply`" % task,
            )
        if not agent_path:
            blockers.append("agent %r was not found on the remote PATH; install it (usually under ~/.local/bin) or choose another agent" % agent_arg)

    if mode == "shell":
        if session_exists:
            session_action = "attach-existing"
        else:
            session_action = "create" if apply else "would-create"
    elif mode == "agent":
        if session_exists:
            session_action = "attach-existing"
        elif apply:
            session_action = "start-and-attach"
        else:
            session_action = "would-start-and-attach"
    else:
        session_action = "none"
    if not apply and session_action in ("create", "start-and-attach", "attach-existing"):
        session_action = "would-" + session_action if session_action in ("create", "start-and-attach") else "would-attach-existing"

    log_display: Optional[str] = None
    if mode == "agent" and agent_arg == "dsh":
        log_display = "~/.local/state/factkeep/remote-dev/logs/%s/%s.log" % (target.machine_id, task)

    preview_state = active_preview(target.machine_id, task, branch, worktree_display, agent_record)

    def emit(
        ok: bool,
        *,
        worktree_action_now: str,
        state_now: Optional[Dict[str, Any]],
        session_action_now: str,
        session_exists_now: bool,
        attach_rc: Optional[int] = None,
        extra_warnings: Optional[List[str]] = None,
    ) -> int:
        all_warnings = warnings + list(extra_warnings or [])
        result: Dict[str, Any] = base_document(
            "activate",
            target,
            ok=ok and not blockers,
            apply=apply,
            dry_run=not apply,
            task=task,
            task_selected=task_selected,
            branch=branch,
            worktree=worktree_display,
            agent=agent_record,
            state_file=state_file,
            state=state_now if state_now is not None else preview_state,
            state_written=state_now is not None,
            worktree_state=(
                ("created" if worktree_action_now == "created" else "existing")
                if apply
                else ("missing" if worktree_state == "missing" else ("existing" if worktree_state == "match" else worktree_state))
            ),
            worktree_action=worktree_action_now,
            session={
                "name": session,
                "mode": mode,
                "exists": session_exists_now,
                "action": session_action_now,
                "attach_command": attach_command if mode in ("shell", "agent") else None,
                "log": log_display,
            },
            attach_command=attach_command if mode in ("shell", "agent") else None,
            warnings=all_warnings,
            blockers=blockers,
        )
        if attach_rc is not None:
            result["attach_exit_code"] = attach_rc
        if args.json:
            emit_json(runtime.out, result)
            return 0 if result["ok"] else 1
        out = runtime.out
        out.write(header_line(target) + "\n")
        out.write("task: %s%s\n" % (task, task_marker(task_selected)))
        out.write("branch: %s\n" % branch)
        if worktree_action_now == "created":
            out.write("worktree: %s (created)\n" % worktree_display)
        elif worktree_state == "match":
            out.write("worktree: %s (exists)\n" % worktree_display)
        else:
            out.write("worktree: %s (missing; %s)\n" % (worktree_display, "will be created with --apply" if not apply else "was not created"))
        out.write("agent: %s\n" % (agent_record or "(none)"))
        if state_now is not None:
            out.write("state: written to %s\n" % state_file)
        elif apply:
            out.write("state: NOT written (%s)\n" % ("blocked" if blockers else "not written"))
        else:
            out.write("state: dry run; would write %s\n" % state_file)
        if mode in ("shell", "agent"):
            out.write("session: %s (%s)\n" % (session, session_action_now))
            if session_action_now.startswith(("would-", "create", "start-and-attach", "attach-existing")):
                out.write("attach: %s\n" % attach_command)
            if log_display:
                out.write("log: %s\n" % log_display)
        else:
            out.write("session: (none requested; state-only activation)\n")
        if all_warnings:
            out.write("warnings:\n")
            for warning in all_warnings:
                out.write("  - %s\n" % warning)
        if blockers:
            out.write("blockers:\n")
            for blocker in blockers:
                out.write("  - %s\n" % blocker)
            out.write("next: fix the blockers above and rerun; nothing was activated while blockers remain\n")
        elif not apply:
            out.write("next: rerun with --apply to activate %s / %s\n" % (target.machine_id, task))
        else:
            out.write("next: work with `remote.py run --task %s --apply -- <argv>` or `ssh -t %s`; `remote.py deactivate --stop` ends the active state\n" % (task, target.machine_id))
        out.flush()
        if attach_rc is not None:
            return 0 if (result["ok"] and attach_rc == 0) else 1
        return 0 if result["ok"] else 1

    if blockers:
        return emit(False, worktree_action_now="blocked", state_now=None, session_action_now=session_action, session_exists_now=session_exists)
    if not apply:
        return emit(True, worktree_action_now=worktree_action, state_now=None, session_action_now=session_action, session_exists_now=session_exists)

    # --- apply: worktree -> session -> state -> attach ---------------------------
    created = False
    try:
        if worktree_state == "missing":
            create_script = worktree_create_script(
                git_dir=target.git_dir,
                worktree_root=target.worktree_root or "",
                machine_id=target.machine_id,
                task=task,
                branch=branch,
                from_ref="",
                base_branch=target.base_branch or "main",
                apply=True,
            )
            cproc = run_script(runtime, target, create_script, timeout=300)
            crecords = parse_records(cproc.stdout)
            created = first(crecords, "status") in ("created", "already")
            worktree_action = "created" if created else "existing"
        else:
            worktree_action = "existing"
    except CliError as exc:
        blockers.append(exc.message)
        return emit(False, worktree_action_now="blocked", state_now=None, session_action_now=session_action, session_exists_now=session_exists)

    try:
        if mode == "shell":
            if not session_exists:
                sproc = run_script(runtime, target, activate_shell_script(
                    git_dir=target.git_dir,
                    worktree_root=target.worktree_root or "",
                    machine_id=target.machine_id,
                    task=task,
                ), timeout=180)
                srecords = parse_records(sproc.stdout)
                session_action = "created" if first(srecords, "session_created") == "1" else "attach-existing"
                session_exists = True
            else:
                session_action = "attach-existing"
        elif mode == "agent":
            if not session_exists:
                aproc = run_script(runtime, target, agent_start_script(
                    git_dir=target.git_dir,
                    worktree_root=target.worktree_root or "",
                    machine_id=target.machine_id,
                    task=task,
                    agent=agent_arg,
                    prompt=prompt,
                    node_bin=target.node_bin or "",
                    apply=True,
                ), timeout=300)
                arecords = parse_records(aproc.stdout)
                session_action = "started"
                session_exists = True
            else:
                session_action = "attach-existing"
    except CliError as exc:
        blockers.append(exc.message)
        return emit(False, worktree_action_now=worktree_action, state_now=None, session_action_now=session_action, session_exists_now=session_exists)

    try:
        written = write_active(
            runtime,
            machine=target.machine_id,
            task=task,
            branch=branch,
            worktree=worktree_display,
            agent=agent_record,
        )
    except CliError as exc:
        blockers.append(exc.message)
        return emit(False, worktree_action_now=worktree_action, state_now=None, session_action_now=session_action, session_exists_now=session_exists)

    # TTY attach happens after the state is written so commands inside the session see it active.
    attach_rc: Optional[int] = None
    if mode in ("shell", "agent") and tty:
        argv = target.transport.interactive_argv(tty=True) + ["tmux", "attach", "-t", session]
        proc = runtime.runner(argv, env=runtime.env, cwd=runtime.cwd, capture=False)
        attach_rc = int(proc.returncode)
    return emit(
        True,
        worktree_action_now=worktree_action,
        state_now=written,
        session_action_now=session_action,
        session_exists_now=session_exists,
        attach_rc=attach_rc,
    )


def deactivate_command(args: Any, runtime: Any) -> int:
    stop_requested = bool(getattr(args, "stop", False))
    path = active_path(runtime)
    state_file = runtime.display_path(path)
    existed = path.exists()
    state = read_active(runtime)
    warnings: List[str] = []
    stopped = False
    session: Optional[str] = None
    machine: Optional[str] = None
    task: Optional[str] = None

    if state is None:
        if existed:
            try:
                clear_active(runtime)
            except CliError as exc:
                raise exc
            warnings.append("active state was unreadable and was removed")
            cleared = True
        else:
            warnings.append("no active state to clear")
            cleared = False
    else:
        machine = state.get("machine") if isinstance(state.get("machine"), str) else None
        task = state.get("task") if isinstance(state.get("task"), str) else None
        cleared = existed
        if stop_requested:
            if not machine or not task:
                warnings.append("active state has no usable machine/task; nothing was stopped")
            else:
                session = _session_name(machine, task)
                try:
                    config = load_config(
                        Path(runtime.repo_root),
                        env_file=getattr(args, "env_file", None),
                        env=runtime.env,
                        runner=runtime.runner,
                        cwd=runtime.cwd,
                    )
                    if not config.has(machine):
                        warnings.append(
                            "active machine %r is no longer configured; cleared local state only (nothing was stopped)"
                            % (machine,)
                        )
                    else:
                        target_machine = config.machine(machine)
                        transport = SshTransport(
                            target_machine.address,
                            runner=runtime.runner,
                            env=runtime.env,
                            forward_agent=target_machine.forward_agent,
                        )
                        proc = transport.run(stop_session_script(machine_id=machine, task=task), timeout=120)
                        if proc.returncode != 0:
                            warnings.append(
                                "could not reach active machine %r to stop %s; cleared local state only"
                                % (machine, session)
                            )
                        else:
                            records = parse_records(proc.stdout)
                            stopped = first(records, "stopped") == "1"
                            if not stopped:
                                reason = first(records, "reason") or "session was not stopped"
                                warnings.append("tmux session %s was not stopped: %s" % (session, reason))
                except CliError as exc:
                    warnings.append(
                        "could not stop %s on %r (%s); cleared local state only" % (session, machine, exc.message)
                    )
                except Exception as exc:  # network/transport errors still leave local state clearable
                    warnings.append(
                        "could not stop %s on %r (%s); cleared local state only" % (session, machine, exc)
                    )
        try:
            clear_active(runtime)
        except CliError:
            raise

    result: Dict[str, Any] = {
        "ok": True,
        "command": "deactivate",
        "cleared": cleared,
        "state": state,
        "state_file": state_file,
        "stop_requested": stop_requested,
        "stopped": stopped,
        "session": session,
        "machine": machine,
        "task": task,
        "warnings": warnings,
    }
    if args.json:
        emit_json(runtime.out, result)
        return 0
    out = runtime.out
    if state is None:
        out.write("deactivate: nothing active (%s)\n" % state_file)
    else:
        out.write(
            "deactivate: cleared active state for machine=%s task=%s branch=%s (%s)\n"
            % (machine or "?", task or "?", state.get("branch") or "?", state_file)
        )
    if stop_requested:
        if stopped:
            out.write("stop: killed tmux session %s (only that exact session)\n" % (session or "?"))
        else:
            out.write("stop: no tmux session was killed\n")
    for warning in warnings:
        out.write("warning: %s\n" % warning)
    out.write("next: machine/task selection returns to active -> default -> auto-select; worktrees and branches were not removed\n")
    out.flush()
    return 0
