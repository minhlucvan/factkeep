"""Execution commands: ``run`` and ``agent start|attach|list|logs``."""

from __future__ import annotations

import shlex
from pathlib import Path
from typing import Any, Dict, List, Optional

from .common import CliError, UsageError, validate_task
from .context import (
    base_document,
    emit_json,
    first,
    header_line,
    parse_records,
    require_here_value,
    resolve_target,
    resolve_task,
    run_script,
    split_output,
    task_marker,
)
from .remote_scripts import (
    agent_follow_script,
    agent_list_script,
    agent_logs_script,
    agent_start_script,
    run_script as run_argv_script,
)


def _wt_root(target: Any) -> str:
    if target.worktree_root:
        return target.worktree_root
    if target.mode == "here":
        return require_here_value(target, target.worktree_root, "factkeep.worktreeRoot", purpose="find task worktrees")
    raise CliError("no worktree_root is configured", hint="set FACTKEEP_REMOTE_<ID>_WORKTREE_ROOT in .env")


def _task_branch(target: Any, task: str) -> str:
    return "rd/%s/%s" % (target.machine_id, task)


# ---------------------------------------------------------------------------
# run
# ---------------------------------------------------------------------------


def run_command(args: Any, runtime: Any) -> int:
    argv = list(getattr(args, "argv", None) or [])
    if argv and argv[0] == "--":
        argv = argv[1:]
    if not argv:
        raise UsageError(
            "run needs an explicit command after --",
            hint="for example `remote.py run --task fix-123 --apply -- cargo test --workspace`",
        )
    detach = bool(getattr(args, "detach", False))
    timeout_s = int(getattr(args, "timeout_s", 0) or 0)
    if timeout_s < 0:
        raise UsageError("--timeout-s must be zero or a positive number of seconds", hint="for example `--timeout-s 600`")
    apply = bool(args.apply)
    target = resolve_target(runtime, args)
    task, task_selected = resolve_task(args, runtime)
    wt_root = _wt_root(target)
    failed_kib = target.disk_fail_gib * 1024 * 1024
    warn_kib = target.disk_warn_gib * 1024 * 1024
    script = run_argv_script(
        git_dir=target.git_dir,
        worktree_root=wt_root,
        task=task,
        argv=argv,
        detach=detach,
        timeout_s=timeout_s,
        apply=apply,
        machine_id=target.machine_id,
        disk_fail_kib=failed_kib,
        disk_warn_kib=warn_kib,
        node_bin=target.node_bin or "",
    )
    proc = run_script(runtime, target, script, timeout=(timeout_s + 120 if timeout_s and not detach else None))
    before, raw, after = split_output(proc.stdout)
    records = parse_records(before + "\n" + after)
    statuses = records.get("status", [])
    status = statuses[-1] if statuses else ""
    exit_code = int(first(records, "exit_code") or "0")
    timed_out = first(records, "timed_out") == "1"
    truncated = first(records, "truncated") == "1"
    output_bytes = int(first(records, "output_bytes") or str(len(raw.encode("utf-8"))))
    session = first(records, "session") or None
    warnings: List[str] = []
    if first(records, "warn_dirty"):
        warnings.append(first(records, "warn_dirty"))
    if first(records, "warn_disk"):
        warnings.append(
            "disk free %s KiB is below the warn threshold (%s GiB); the command may consume more"
            % (first(records, "warn_disk"), target.disk_warn_gib)
        )
    if detach and timeout_s:
        warnings.append("--timeout-s is ignored for detached runs")
    path = first(records, "path")
    payload = base_document(
        "run",
        target,
        apply=apply,
        task=task,
        task_selected=task_selected,
        branch=_task_branch(target, task),
        path=path,
        argv=argv,
        command_line=shlex.join(argv),
        detach=detach,
        timeout_s=timeout_s or None,
        session=session,
        status=status,
        exit_code=exit_code if status == "finished" else None,
        timed_out=timed_out,
        truncated=truncated,
        output_bytes=output_bytes,
        output=raw if status == "finished" else None,
        disk_free_kib=int(first(records, "disk_free_kib") or "0") or None,
        warnings=warnings,
    )
    if args.json:
        emit_json(runtime.out, payload)
    else:
        out = runtime.out
        out.write(header_line(target) + "\n")
        out.write("run: %s\n" % ("apply" if apply else "dry run; pass --apply to execute"))
        out.write("task: %s%s\ncommand: %s\ncwd: %s\n" % (task, task_marker(task_selected), shlex.join(argv), path))
        if detach:
            out.write("tmux session: %s (no shell interpolation; argv passed as data)\n" % (session or "?"))
        if status == "planned":
            out.write("plan: run the explicit argv in the task worktree%s\n" % (" (detached via tmux)" if detach else ""))
            if timeout_s and not detach:
                out.write("timeout: %ss\n" % timeout_s)
            out.write("next: rerun with --apply to execute\n")
        elif status == "detached":
            out.write("detached in tmux session %s\n" % (session or "?"))
            out.write("next: `agent list` shows fk-* sessions\n")
        elif status == "finished":
            out.write("output (tail, %d bytes%s):\n" % (output_bytes, ", truncated" if truncated else ""))
            if raw:
                out.write(raw)
                if not raw.endswith("\n"):
                    out.write("\n")
            out.write("exit code: %s%s\n" % (exit_code, " (timed out)" if timed_out else ""))
        for warning in warnings:
            out.write("warning: %s\n" % warning)
        out.flush()
    if status == "finished":
        return 0 if exit_code == 0 and not timed_out else 1
    return 0


# ---------------------------------------------------------------------------
# agent
# ---------------------------------------------------------------------------


def _agent_prompt(args: Any, runtime: Any) -> str:
    prompt = getattr(args, "prompt", None)
    prompt_file = getattr(args, "prompt_file", None)
    if prompt is not None and prompt_file is not None:
        raise UsageError("pass either --prompt or --prompt-file, not both")
    if prompt_file is not None:
        path = Path(prompt_file)
        if not path.is_absolute():
            path = (Path(runtime.cwd) / path).resolve()
        try:
            return path.read_text(encoding="utf-8")
        except FileNotFoundError:
            raise CliError(
                "prompt file %s does not exist" % path,
                hint="pass an existing file path to --prompt-file, or use --prompt <text>",
            )
        except OSError as exc:
            raise CliError("could not read prompt file %s: %s" % (path, exc), hint="check the file permissions")
    return str(prompt) if prompt is not None else ""


def _attach_command(target: Any, task: str) -> str:
    session = "fk-%s-%s" % (target.machine_id, task)
    if target.mode == "here":
        return "tmux attach -t %s" % session
    return "ssh -t %s tmux attach -t %s" % (target.machine_id, session)


def agent_start_command(args: Any, runtime: Any) -> int:
    target = resolve_target(runtime, args)
    task, task_selected = resolve_task(args, runtime)
    agent = getattr(args, "agent", None) or target.agent or "claude"
    if agent not in ("claude", "dsh"):
        raise UsageError("--agent must be `claude` or `dsh`", hint="for example `--agent claude`")
    prompt = _agent_prompt(args, runtime)
    if agent == "dsh" and not prompt.strip():
        raise UsageError(
            "agent start --agent dsh needs a prompt for the headless one-shot",
            hint="pass --prompt <text> or --prompt-file <path>",
        )
    wt_root = _wt_root(target)
    session = "fk-%s-%s" % (target.machine_id, task)
    script = agent_start_script(
        git_dir=target.git_dir,
        worktree_root=wt_root,
        machine_id=target.machine_id,
        task=task,
        agent=agent,
        prompt=prompt,
        node_bin=target.node_bin or "",
        apply=bool(args.apply),
    )
    proc = run_script(runtime, target, script, timeout=300)
    records = parse_records(proc.stdout)
    status = first(records, "status")
    payload = base_document(
        "agent start",
        target,
        apply=bool(args.apply),
        task=task,
        task_selected=task_selected,
        agent=agent,
        path=first(records, "path"),
        session=session,
        agent_bin=first(records, "agent_bin") or None,
        log=first(records, "log") or None,
        prompt_chars=int(first(records, "prompt_chars") or "0"),
        attach_command=_attach_command(target, task),
        status=status,
    )
    if args.json:
        emit_json(runtime.out, payload)
        return 0
    out = runtime.out
    out.write(header_line(target) + "\n")
    out.write("agent start: %s\n" % ("apply" if args.apply else "dry run; pass --apply to start"))
    out.write("task: %s%s\nagent: %s\nworktree: %s\n" % (task, task_marker(task_selected), agent, payload["path"]))
    if payload.get("agent_bin"):
        out.write("agent binary: %s\n" % payload["agent_bin"])
    out.write("tmux session: %s%s\n" % (session, " (refuses an existing session)" if status == "planned" else ""))
    if agent == "claude":
        out.write("command: claude --name %s%s (interactive; no --bare, no --dangerously-skip-permissions)\n" % (task, (" <prompt>" if prompt else "")))
    else:
        out.write("command: dsh --profile headless --json <prompt> (logged)\n")
        out.write("log: %s\n" % (payload.get("log") or "?"))
    if status == "planned":
        out.write("next: rerun with --apply to create the tmux session\n")
    else:
        out.write("started in tmux session %s\n" % session)
        out.write("attach: %s\n" % payload["attach_command"])
        if agent == "dsh":
            out.write("logs: remote.py agent logs --task %s (add --follow to stream)\n" % task)
    out.flush()
    return 0


def agent_attach_command(args: Any, runtime: Any) -> int:
    target = resolve_target(runtime, args)
    task, task_selected = resolve_task(args, runtime)
    session = "fk-%s-%s" % (target.machine_id, task)
    command_line = "ssh -t %s tmux attach -t %s" % (target.machine_id, session) if target.mode == "machine" else "tmux attach -t %s" % session
    print_only = bool(getattr(args, "print_only", False))
    if print_only:
        payload = base_document(
            "agent attach",
            target,
            task=task,
            task_selected=task_selected,
            session=session,
            command_line=command_line,
            printed=True,
        )
        if args.json:
            emit_json(runtime.out, payload)
        else:
            runtime.out.write(command_line + "\n")
            runtime.out.flush()
        return 0
    if getattr(args, "json", False):
        raise UsageError("--json with agent attach needs --print (interactive attach streams to the terminal)")
    runtime.out.write(header_line(target) + "\n")
    runtime.out.flush()
    if target.mode == "machine":
        argv = target.transport.interactive_argv(tty=True) + ["tmux", "attach", "-t", session]
    else:
        argv = ["tmux", "attach", "-t", session]
    proc = runtime.runner(argv, env=runtime.env, cwd=runtime.cwd, capture=False)
    return int(proc.returncode)


def agent_list_command(args: Any, runtime: Any) -> int:
    target = resolve_target(runtime, args)
    script = agent_list_script(git_dir=target.git_dir)
    proc = run_script(runtime, target, script)
    records = parse_records(proc.stdout)
    tmux_available = first(records, "tmux_available") == "1"
    sessions: List[Dict[str, Any]] = []
    for value in records.get("session", []):
        parts = value.split("|", 3)
        if len(parts) < 4:
            parts += [""] * (4 - len(parts))
        name, created, attached, windows = parts
        sessions.append(
            {
                "name": name,
                "created": int(created) if created.isdigit() else None,
                "attached": attached == "1" if attached else False,
                "windows": int(windows) if windows.isdigit() else None,
            }
        )
    payload = base_document("agent list", target, tmux_available=tmux_available, sessions=sessions)
    if args.json:
        emit_json(runtime.out, payload)
        return 0
    out = runtime.out
    out.write(header_line(target) + "\n")
    if not tmux_available:
        out.write("tmux is not installed on the remote; no fk-* sessions\n")
    elif not sessions:
        out.write("agent sessions: (none)\n")
    else:
        out.write("agent sessions (fk-* only):\n")
        for session in sessions:
            out.write(
                "  %s  attached=%s  windows=%s%s\n"
                % (
                    session["name"],
                    "yes" if session["attached"] else "no",
                    session["windows"] if session["windows"] is not None else "?",
                    ("  created=%s" % session["created"]) if session["created"] is not None else "",
                )
            )
    out.flush()
    return 0


def agent_logs_command(args: Any, runtime: Any) -> int:
    follow = bool(getattr(args, "follow", False))
    if follow and getattr(args, "json", False):
        raise UsageError("--follow streams output and cannot be combined with --json", hint="use --json without --follow for one JSON document")
    target = resolve_target(runtime, args)
    task, task_selected = resolve_task(args, runtime)
    if follow:
        script = agent_follow_script(machine_id=target.machine_id, task=task)
        runtime.out.write(header_line(target) + "\n")
        runtime.out.flush()
        proc = target.transport.run(script, capture=False)
        return int(proc.returncode)
    script = agent_logs_script(machine_id=target.machine_id, task=task)
    proc = run_script(runtime, target, script)
    before, raw, after = split_output(proc.stdout)
    records = parse_records(before + "\n" + after)
    payload = base_document(
        "agent logs",
        target,
        task=task,
        task_selected=task_selected,
        log=first(records, "log") or None,
        exists=first(records, "exists") == "1",
        bytes=int(first(records, "bytes") or str(len(raw.encode("utf-8")))),
        truncated=first(records, "truncated") == "1",
        content=raw,
        status=first(records, "status") or "ok",
    )
    if args.json:
        emit_json(runtime.out, payload)
        return 0
    out = runtime.out
    out.write(header_line(target) + "\n")
    out.write("task: %s%s\n" % (task, task_marker(task_selected)))
    out.write("log: %s%s\n" % (payload.get("log") or "?", " (tail, truncated)" if payload["truncated"] else ""))
    if raw:
        out.write(raw)
        if not raw.endswith("\n"):
            out.write("\n")
    out.flush()
    return 0
