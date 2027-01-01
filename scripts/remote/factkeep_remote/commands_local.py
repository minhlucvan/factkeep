"""Local-only commands: ``machines``, ``setup``, and read-only ``status``."""

from __future__ import annotations

from typing import Any, Dict, List, Optional

from .common import CliError, UsageError, normalize_display_path
from .config import Config, load_config
from .context import (
    emit_json,
    header_line,
    resolve_target,
)
from .sshconfig import apply_setup, inspect_setup
from .state import active_display, read_active
from .statusview import parse_probe, run_status_probe, status_lines, status_payload, status_warnings


def _load(runtime: Any, args: Any) -> Config:
    return load_config(
        runtime.repo_root,
        env_file=getattr(args, "env_file", None),
        env=runtime.env,
        runner=runtime.runner,
        cwd=runtime.cwd,
    )


def _state_for(config: Config, runtime: Any, machine_id: str) -> Dict[str, Any]:
    report = inspect_setup(runtime, config)
    for state in report.states:
        if state.machine_id == machine_id:
            return {
                "alias_state": state.state,
                "alias_detail": state.detail,
                "ssh": "ssh %s" % state.machine_id,
            }
    return {"alias_state": "missing", "alias_detail": "not inspected", "ssh": "ssh %s" % machine_id}


def machines_list(args: Any, runtime: Any) -> int:
    config = _load(runtime, args)
    report = inspect_setup(runtime, config)
    by_id = {state.machine_id: state for state in report.states}
    active = read_active(runtime)
    active_machine = active.get("machine") if active else None
    rows: List[Dict[str, Any]] = []
    for machine in config.machines:
        state = by_id.get(machine.id)
        row = machine.display()
        row["default"] = config.default == machine.id
        row["active"] = active_machine == machine.id
        row["alias_state"] = state.state if state else "missing"
        row["alias_detail"] = state.detail if state else ""
        row["ssh"] = "ssh %s" % machine.id
        rows.append(row)
    if args.json:
        emit_json(
            runtime.out,
            {
                "ok": True,
                "command": "machines list",
                "repo_slug": config.repo_slug,
                "base_branch": config.base_branch,
                "default": config.default,
                "active": active,
                "machines": rows,
            },
        )
        return 0
    out = runtime.out
    out.write("machines (from %s)\n" % (runtime.display_path(config.env_file) if config.env_file else ".env"))
    if config.default:
        out.write("default: %s\n" % config.default)
    if active:
        out.write("active: %s\n" % active_display(runtime, active))
        if active_machine and not any(row["id"] == active_machine for row in rows):
            out.write("  ! active machine %r is no longer in FACTKEEP_REMOTE_MACHINES\n" % (active_machine,))
    else:
        out.write("active: (none)\n")
    width_id = max([len("machine")] + [len(row["id"]) for row in rows])
    width_addr = max([len("address")] + [len(row["address"]) for row in rows])
    width_alias = max([len("alias")] + [len(row["alias_state"]) for row in rows])
    out.write("%-*s  %-*s  %-*s  %-7s  %s\n" % (width_id, "machine", width_addr, "address", width_alias, "alias", "default", "git_dir"))
    for row in rows:
        out.write(
            "%-*s  %-*s  %-*s  %-7s  %s\n"
            % (
                width_id,
                row["id"],
                width_addr,
                row["address"],
                width_alias,
                row["alias_state"],
                "yes" if row["default"] else "no",
                row["git_dir"],
            )
        )
        if row["alias_detail"]:
            out.write("  ! %s: %s\n" % (row["id"], row["alias_detail"]))
    out.write("\nRun `remote.py setup --apply` to generate/refresh the managed SSH aliases (dry-run without --apply).\n")
    out.flush()
    return 0


def machines_show(args: Any, runtime: Any) -> int:
    config = _load(runtime, args)
    machine = config.machine(args.id)
    state = _state_for(config, runtime, machine.id)
    active = read_active(runtime)
    row = machine.display()
    row.update(
        {
            "default": config.default == machine.id,
            "active": bool(active and active.get("machine") == machine.id),
            "base_branch": config.base_branch,
            "repo_slug": config.repo_slug,
            "alias_state": state["alias_state"],
            "alias_detail": state["alias_detail"],
            "ssh": state["ssh"],
        }
    )
    if args.json:
        emit_json(runtime.out, {"ok": True, "command": "machines show", "machine": row, "active": active})
        return 0
    out = runtime.out
    out.write("machine: %s\n" % row["id"])
    out.write("  address: %s\n" % row["address"])
    out.write("  ssh alias: %s (%s)\n" % (row["ssh"], row["alias_state"]))
    if row["alias_detail"]:
        out.write("  alias detail: %s\n" % row["alias_detail"])
    out.write("  git_dir: %s\n" % row["git_dir"])
    out.write("  worktree_root: %s\n" % row["worktree_root"])
    out.write("  github_login: %s\n" % (row["github_login"] or "(not set: set _GITHUB_LOGIN or a GitHub repo slug)"))
    out.write("  key: %s\n" % row["key"])
    out.write("  agent: %s\n" % row["agent"])
    out.write("  node_bin: %s\n" % (row["node_bin"] or "(auto-detect Node 24.x)"))
    out.write("  sync: %s\n" % (row["sync"] or "(from the remote repo; default github)"))
    out.write("  forward_agent: %s\n" % ("yes" if row["forward_agent"] else ("no (explicit)" if row.get("forward_explicit") else "no")))
    out.write("  base_branch: %s\n" % row["base_branch"])
    out.write("  repo_slug: %s\n" % (row["repo_slug"] or "(not set)"))
    out.write("  default: %s\n" % ("yes" if row["default"] else "no"))
    if active and active.get("machine") == machine.id:
        out.write("  active: yes (task %s%s)\n" % (active.get("task"), (", agent " + active["agent"]) if active.get("agent") else ""))
    else:
        out.write("  active: no\n")
    out.flush()
    return 0


def setup_command(args: Any, runtime: Any) -> int:
    config = _load(runtime, args)
    result = apply_setup(runtime, config, apply=bool(args.apply))
    result["command"] = "setup"
    result["dry_run"] = not bool(args.apply)
    if args.json:
        emit_json(runtime.out, result)
        return 0 if result.get("ok") else 1
    out = runtime.out
    out.write("SSH alias setup (%s)\n" % ("applied" if args.apply else "dry run; pass --apply to write"))
    out.write("managed ssh_config: %s\n" % result["ssh_config"])
    out.write("user config: %s\n" % result["user_config"])
    out.write("Include: %s\n" % result["include"])
    out.write("Include present: %s\n" % ("yes" if result["include_present"] else "no"))
    if result.get("backup"):
        out.write("backup: %s\n" % result["backup"])
    if result["changes"]:
        out.write("changes:\n")
        for change in result["changes"]:
            out.write("  - %s\n" % change)
    else:
        out.write("changes: none\n")
    out.write("SSH aliases:\n")
    for machine in result["machines"]:
        out.write(
            "  ssh %s -> %s (%s)\n"
            % (machine["id"], machine["address"], machine["alias_state"])
        )
        if machine.get("detail"):
            out.write("    ! %s\n" % machine["detail"])
    if result["warnings"]:
        out.write("warnings:\n")
        for warning in result["warnings"]:
            out.write("  - %s\n" % warning)
    if result["blockers"]:
        out.write("blockers:\n")
        for blocker in result["blockers"]:
            out.write("  - %s\n" % blocker)
        out.write("next: fix the conflicts above (or rename the machine ID) and rerun setup; nothing was written\n")
    elif not args.apply:
        out.write("next: rerun with --apply, then `remote.py bootstrap --apply` and `remote.py activate --task <t> --apply`\n")
    else:
        out.write("next: run `remote.py bootstrap --apply`; after bootstrap, `remote.py activate --task <t> --apply` selects a task and active state\n")
    out.flush()
    return 0 if result.get("ok") else 1


def status_command(args: Any, runtime: Any) -> int:
    active = read_active(runtime)
    try:
        target = resolve_target(runtime, args)
    except CliError as exc:
        # Offline/failed resolution still reports the local active state.
        if args.json:
            payload: Dict[str, Any] = {
                "ok": False,
                "command": "status",
                "error": exc.message,
                "hint": exc.hint,
                "exit_code": exc.code,
                "active": active,
            }
            if active:
                payload["machine"] = active.get("machine")
                payload["task"] = active.get("task")
            emit_json(runtime.out, payload)
        else:
            if active:
                runtime.out.write("active: %s\n" % active_display(runtime, active))
                runtime.out.flush()
            runtime.err.write("error: %s\n" % exc.message)
            if exc.hint:
                runtime.err.write("next: %s\n" % exc.hint)
            runtime.err.flush()
        return exc.code
    records, raw, used_forward = run_status_probe(runtime, target)
    state = parse_probe(records, raw, target)
    state["repo"]["path"] = normalize_display_path(target.git_dir, runtime.home)
    state["active"] = active
    warnings = list(target.warnings) + status_warnings(state, target)
    if used_forward:
        warnings.append("status used -A (forwarded local ssh-agent) because the remote records factkeep.authMode=forward")
    if args.json:
        emit_json(runtime.out, status_payload(state, target, warnings))
        return 0
    for line in status_lines(state, target, warnings):
        runtime.out.write(line + "\n")
    runtime.out.flush()
    return 0
