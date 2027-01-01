"""Run and interpret the read-only status/bootstrap probe."""

from __future__ import annotations

from pathlib import Path
from typing import Any, Dict, List, Optional, Tuple

from .common import RemoteError, disk_guard, redact_url
from .config import Config, Machine
from .context import (
    all_values,
    effective_sync,
    first,
    parse_records,
    remote_error_from,
    run_script,
)
from .remote_scripts import status_script
from .transport import SshTransport, Target


def _int_or_none(value: str) -> Optional[int]:
    try:
        return int(str(value).strip())
    except (TypeError, ValueError):
        return None


def _float_or_none(value: str) -> Optional[float]:
    try:
        return float(str(value).strip().rstrip("%"))
    except (TypeError, ValueError):
        return None


def _bool(value: str) -> bool:
    return str(value).strip() in ("1", "true", "True")


def probe_auth_args(target: Target) -> Tuple[str, bool]:
    """Return (AUTH_ENV, explicit) for the probe script."""
    if target.forward_explicit:
        return ("forward" if target.forward_agent else "id_gh"), True
    if target.forward_agent:
        return "forward", False
    return "", False


def run_status_probe(runtime: Any, target: Target, *, expected_login: Optional[str] = None) -> Tuple[Dict[str, List[str]], str, bool]:
    """Run the read-only probe; retry once with -A if the repo records forward-agent auth."""
    expected = expected_login if expected_login is not None else (target.github_login or "")
    auth_env, auth_explicit = probe_auth_args(target)
    script = status_script(
        git_dir=target.git_dir,
        key=target.key,
        expected_login=expected,
        node_bin=target.node_bin or "",
        sync_env=target.sync_explicit or "",
        auth_env=auth_env,
        auth_explicit=auth_explicit,
    )
    proc = run_script(runtime, target, script, timeout=120)
    records = parse_records(proc.stdout)
    used_forward = bool(getattr(target.transport, "forward_agent", False))
    if first(records, "auth_mode") == "forward" and target.mode == "machine" and not used_forward:
        # The remote repo records temporary forwarded-agent access; rebuild the connection with -A.
        forward_transport = SshTransport(
            target.address or "",
            runner=runtime.runner,
            env=runtime.env,
            forward_agent=True,
        )
        proc = forward_transport.run(script, timeout=120)
        if proc.returncode != 0:
            raise remote_error_from(proc, runtime.home, target.address)
        records = parse_records(proc.stdout)
        used_forward = True
    return records, proc.stdout, used_forward


def parse_probe(records: Dict[str, List[str]], raw: str, target: Target) -> Dict[str, Any]:
    """Turn probe records into a structured state dict (no home paths, no key material)."""
    free_kib = _int_or_none(first(records, "disk_free_kib"))
    disk = {
        "path": first(records, "disk_path") or "/",
        "total_kib": _int_or_none(first(records, "disk_total_kib")),
        "free_kib": free_kib,
        "free_gib": round(free_kib / (1024.0 * 1024.0), 2) if free_kib is not None else None,
        "used_pct": _float_or_none(first(records, "disk_used_pct")),
        "inodes_used_pct": _float_or_none(first(records, "inodes_used_pct")),
        "inodes_free_pct": (
            round(100.0 - _float_or_none(first(records, "inodes_used_pct")), 1)
            if _float_or_none(first(records, "inodes_used_pct")) is not None
            else None
        ),
        "guard": disk_guard(free_kib, target.disk_fail_gib, target.disk_warn_gib) if free_kib is not None else "unknown",
    }
    tools = {
        "git": {"path": first(records, "git_path") or None, "version": first(records, "git_version") or None},
        "tmux": {"path": first(records, "tmux_path") or None, "version": first(records, "tmux_version") or None},
        "curl": {"path": first(records, "curl_path") or None},
        "rg": {"path": first(records, "rg_path") or None, "version": first(records, "rg_version") or None},
        "bwrap": {
            "path": first(records, "bwrap_path") or None,
            "version": first(records, "bwrap_version") or None,
            "usable": _bool(first(records, "bwrap_usable")) if first(records, "bwrap_path") else None,
        },
        "cargo": {"path": first(records, "cargo_path") or None, "version": first(records, "cargo_version") or None},
        "rustc": {"path": first(records, "rustc_path") or None, "version": first(records, "rustc_version") or None},
        "rustup": {"path": first(records, "rustup_path") or None, "version": first(records, "rustup_version") or None},
        "node_default": {"path": first(records, "node_default_path") or None, "version": first(records, "node_default_version") or None},
        "node24": {"path": first(records, "node24_path") or None, "version": first(records, "node24_version") or None, "error": first(records, "node24_error") or None},
        "npm": {"path": first(records, "npm_path") or None, "version": first(records, "npm_version") or None},
        "pnpm": {
            "path": first(records, "pnpm_path") or None,
            "version": first(records, "pnpm_version") or None,
            "pinned": first(records, "pnpm_version") == "12.28.0",
        },
        "claude": {"path": first(records, "claude_path") or None, "version": first(records, "claude_version") or None},
        "dsh": {"path": first(records, "dsh_path") or None, "version": first(records, "dsh_version") or None},
    }
    key_mode = first(records, "key_mode") or None
    expected = first(records, "expected_login") or target.github_login or None
    login = first(records, "github_login") or None
    matches: Optional[bool] = None
    if expected and login:
        matches = login.casefold() == expected.casefold()
    checked_values = records.get("github_checked") or [""]
    github = {
        "expected_login": expected,
        "login": login,
        "matches": matches,
        "checked": _bool(checked_values[-1]),
        "error": first(records, "github_error") or None,
    }
    worktrees: List[Dict[str, Any]] = []
    for value in all_values(records, "worktree"):
        parts = value.split("|", 3)
        if len(parts) < 4:
            parts += [""] * (4 - len(parts))
        path, head, branch_ref, flags = parts
        flag_set = set(flag for flag in flags.split(",") if flag)
        branch = branch_ref
        if branch.startswith("refs/heads/"):
            branch = branch[len("refs/heads/"):]
        worktrees.append(
            {
                "path": path,
                "head": head or None,
                "branch": branch or None,
                "bare": "bare" in flag_set,
                "detached": "detached" in flag_set,
                "locked": "locked" in flag_set,
                "prunable": "prunable" in flag_set,
            }
        )
    worktrees = [wt for wt in worktrees if not wt["bare"]]
    repo = {
        "exists": _bool(first(records, "repo_exists")),
        "bare": first(records, "repo_bare") == "true",
        "origin": redact_url(first(records, "repo_origin") or "") or None,
        "base_branch": first(records, "repo_base_branch") or None,
        "sync_mode": first(records, "repo_sync_mode") or None,
        "auth_mode": first(records, "repo_auth_mode") or None,
        "remote_id": first(records, "repo_remote_id") or None,
        "github_login": first(records, "repo_github_login") or None,
        "worktree_root": first(records, "repo_worktree_root") or None,
        "ssh_command": first(records, "repo_ssh_command") or None,
        "fetch_refspec": first(records, "repo_fetch_refspec") or None,
        "user_name": first(records, "repo_user_name") or None,
        "user_email": first(records, "repo_user_email") or None,
        "path_exists_nonrepo": _bool(first(records, "repo_path_exists_nonrepo")),
    }
    load = [value for value in (first(records, "load1"), first(records, "load5"), first(records, "load15")) if value]
    host = {
        "user": first(records, "user") or None,
        "os": first(records, "os") or None,
        "arch": first(records, "arch") or None,
        "kernel": first(records, "kernel") or None,
        "cpus": _int_or_none(first(records, "cpus")),
        "load": [float(value) for value in load if _float_or_none(value) is not None],
    }
    sync_mode = effective_sync(target, first(records, "sync_mode") or repo["sync_mode"] or "")
    state = {
        "host": host,
        "disk": disk,
        "tools": tools,
        "key": {
            "path": first(records, "key_path") or target.key,
            "present": _bool(first(records, "key_present")),
            "readable": _bool(first(records, "key_readable")),
            "mode": key_mode,
        },
        "github": github,
        "repo": repo,
        "worktrees": worktrees,
        "sync_mode": sync_mode,
        "auth_mode": first(records, "auth_mode") or ("id_gh" if not target.forward_agent else "forward"),
    }
    return state


def status_warnings(state: Dict[str, Any], target: Target) -> List[str]:
    warnings: List[str] = []
    disk = state["disk"]
    if disk["guard"] == "fail":
        warnings.append(
            "disk free %.2f GiB is below the fail threshold (%s GiB); clean caches or change the threshold"
            % (disk["free_gib"] or 0.0, target.disk_fail_gib)
        )
    elif disk["guard"] == "warn":
        warnings.append(
            "disk free %.2f GiB is below the warn threshold (%s GiB); Rust builds can consume tens of GiB"
            % (disk["free_gib"] or 0.0, target.disk_warn_gib)
        )
    tools = state["tools"]
    if not tools["git"]["path"]:
        warnings.append("git is not installed on the remote")
    if not tools["node24"]["path"]:
        warnings.append("no Node 24.x found: %s" % (tools["node24"].get("error") or "install Node 24 or set NODE_BIN"))
    if tools["node24"]["path"] and not tools["pnpm"]["pinned"]:
        warnings.append("pnpm is %s, pinned is 12.28.0 under Node 24; bootstrap can install it" % (tools["pnpm"]["version"] or "missing"))
    if not tools["rg"]["path"]:
        warnings.append("rg (ripgrep) is not installed; DSH Execution Host expects it")
    if tools["bwrap"]["path"] and tools["bwrap"]["usable"] is False:
        warnings.append(
            "bwrap is present but unusable (restricted user namespaces?); DSH Execution Host confined modes need a working sandbox, and Full Access needs the owner's approval"
        )
    if not tools["tmux"]["path"]:
        warnings.append("tmux is not installed; agent start, run --detach and agent attach need it")
    if not tools["cargo"]["path"]:
        warnings.append("Rust/cargo is not installed; rerun bootstrap with --install-rust for user-space rustup (no sudo)")
    key = state["key"]
    if key["present"] and key["mode"] and key["mode"] not in ("600", "400"):
        warnings.append("id_gh mode is %s; `chmod 600` is recommended (the tool never changes key permissions itself)" % key["mode"])
    auth_mode = state["auth_mode"]
    github = state["github"]
    if auth_mode == "none":
        warnings.append("GitHub access is not configured (factkeep.authMode=none); use bring/send over SSH or --forward-agent")
    if auth_mode == "id_gh" and not key["present"]:
        warnings.append("id_gh is missing; add it on the remote or use temporary access with --forward-agent")
    if github["error"]:
        warnings.append("GitHub identity check: %s" % github["error"])
    elif github["matches"] is False:
        warnings.append(
            "GitHub login mismatch: authenticated as %s, expected %s; bootstrap and push refuse this"
            % (github["login"], github["expected_login"])
        )
    if auth_mode == "forward":
        warnings.append(
            "temporary GitHub access: SSH forwards the local ssh-agent (-A) for this machine; use only for trusted/ephemeral machines and never in `Host *`"
        )
    repo = state["repo"]
    if target.mode == "machine" and not repo["exists"]:
        warnings.append("remote bare repository is missing; run bootstrap --apply")
    if repo["exists"] and not repo["bare"]:
        warnings.append("remote path is a git repository but not bare; bootstrap expects a bare repo")
    if target.mode == "here":
        if not target.worktree_root:
            warnings.append("git config factkeep.worktreeRoot is missing; worktree commands need it")
        if not target.base_branch:
            warnings.append("git config factkeep.baseBranch is missing; worktree create and push need it")
        if not target.github_login:
            warnings.append("git config factkeep.githubLogin is missing; push identity checks need it")
    if not target.github_login:
        warnings.append(
            "no GitHub login is known; set FACTKEEP_REMOTE_<ID>_GITHUB_LOGIN or FACTKEEP_REMOTE_REPO_SLUG (or add a GitHub origin)"
        )
    return warnings


def status_payload(state: Dict[str, Any], target: Target, warnings: List[str]) -> Dict[str, Any]:
    return {
        "ok": True,
        "command": "status",
        "mode": target.mode,
        "machine": target.machine_id,
        "selected": target.selected,
        "address": target.address,
        "host": state["host"],
        "disk": state["disk"],
        "tools": state["tools"],
        "github": state["github"],
        "key": state["key"],
        "repo": state["repo"],
        "worktrees": state["worktrees"],
        "sync_mode": state["sync_mode"],
        "auth_mode": state["auth_mode"],
        "active": state.get("active"),
        "warnings": warnings,
    }


def status_lines(state: Dict[str, Any], target: Target, warnings: List[str]) -> List[str]:
    lines = ["machine: %s (selected: %s)" % (target.machine_id, target.selected)]
    if target.address:
        lines.append("address: %s" % target.address)
    active = state.get("active")
    if active:
        lines.append(
            "active: machine=%s task=%s branch=%s agent=%s activated_at=%s"
            % (
                active.get("machine"),
                active.get("task"),
                active.get("branch") or "-",
                active.get("agent") or "-",
                active.get("activated_at") or "-",
            )
        )
    host = state["host"]
    os_bits = " / ".join(bit for bit in (host["os"], host["arch"], ("kernel " + host["kernel"]) if host["kernel"] else None) if bit)
    lines.append("host: user=%s os=%s" % (host["user"] or "?", os_bits or "?"))
    if host["load"]:
        lines.append("load: %s on %s CPUs" % (" / ".join("%.2f" % value for value in host["load"]), host["cpus"] or "?"))
    disk = state["disk"]
    if disk["free_gib"] is not None:
        inode = ("; inodes %.1f%% used" % disk["inodes_used_pct"]) if disk["inodes_used_pct"] is not None else ""
        lines.append(
            "disk: / %.2f GiB free of %s GiB (%.0f%% used)%s; guard=%s"
            % (
                disk["free_gib"],
                ("%.1f" % (disk["total_kib"] / (1024.0 * 1024.0))) if disk["total_kib"] is not None else "?",
                disk["used_pct"] or 0.0,
                inode,
                disk["guard"],
            )
        )
    tools = state["tools"]

    def shown(name: str) -> str:
        entry = tools[name]
        if not entry.get("path"):
            return "missing"
        return entry.get("version") or "present"

    bwrap_state = "usable" if tools["bwrap"]["usable"] else ("blocked" if tools["bwrap"]["path"] else "missing")
    tools_line = ", ".join(
        [
            "git=%s" % shown("git"),
            "cargo=%s" % shown("cargo"),
            "node24=%s (%s)" % (shown("node24"), tools["node24"]["path"] or "-"),
            "pnpm=%s" % shown("pnpm"),
            "rg=%s" % shown("rg"),
            "bwrap=%s" % bwrap_state,
            "tmux=%s" % shown("tmux"),
            "claude=%s" % shown("claude"),
            "dsh=%s" % shown("dsh"),
        ]
    )
    lines.append("tools: %s" % tools_line)
    github = state["github"]
    key = state["key"]
    identity = github["login"] or "unavailable"
    match = "match" if github["matches"] else ("mismatch" if github["matches"] is False else "not checked")
    lines.append(
        "github: key=%s present=%s mode=%s readable=%s; auth=%s; expected=%s actual=%s (%s)"
        % (
            key["path"],
            "yes" if key["present"] else "no",
            key["mode"] or "-",
            "yes" if key["readable"] else "no",
            state["auth_mode"],
            github["expected_login"] or "(not set)",
            identity,
            match,
        )
    )
    if github["error"]:
        lines.append("github detail: %s" % github["error"])
    repo = state["repo"]
    if repo["exists"]:
        lines.append(
            "repo: %s bare=%s origin=%s sync=%s auth=%s base=%s"
            % (
                repo.get("path") or target.git_dir,
                "yes" if repo["bare"] else "no",
                repo["origin"] or "(no origin)",
                state["sync_mode"],
                state["auth_mode"],
                repo["base_branch"] or "(unset)",
            )
        )
        if repo["ssh_command"]:
            lines.append("repo core.sshCommand: %s" % repo["ssh_command"])
        if repo["remote_id"]:
            lines.append("repo factkeep: remoteId=%s githubLogin=%s worktreeRoot=%s" % (repo["remote_id"], repo["github_login"] or "-", repo["worktree_root"] or "-"))
    else:
        lines.append("repo: %s (missing)" % (repo.get("path") or target.git_dir))
    linked = [wt for wt in state["worktrees"] if not wt["bare"]]
    if linked:
        lines.append("worktrees:")
        for wt in linked:
            flags = "".join(
                ",%s" % name for name, flag in (("detached", wt["detached"]), ("locked", wt["locked"]), ("prunable", wt["prunable"])) if flag
            )
            lines.append("  %s  %s  %s%s" % (wt["path"], wt["branch"] or "(detached)", (wt["head"] or "")[:12], flags))
    else:
        lines.append("worktrees: (none)")
    if warnings:
        lines.append("warnings:")
        for warning in warnings:
            lines.append("  - %s" % warning)
    return lines
