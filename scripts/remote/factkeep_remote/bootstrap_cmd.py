"""``bootstrap``: check -> plan -> apply for a remote machine."""

from __future__ import annotations

from pathlib import Path
from typing import Any, Dict, List, Optional, Tuple

from .common import CliError, RemoteError, UsageError, parse_address, parse_slug_from_url, validate_branch, validate_ref
from .context import emit_json, parse_records, run_script, resolve_target
from .localgit import direct_git, git_failure, local_git, local_git_out, scp_like_url
from .remote_scripts import (
    bootstrap_apply_script,
    core_ssh_command_for,
    verify_refs_script,
)
from .sshconfig import apply_setup
from .statusview import parse_probe, run_status_probe, status_warnings

REQUIRED_FETCH_REFSPEC = "+refs/heads/*:refs/remotes/origin/*"


def _failed(ok: bool) -> str:
    return "ok" if ok else "FAIL"


def _local_identity(runtime: Any, repo_root: Path) -> Tuple[Optional[str], Optional[str]]:
    name = local_git_out(runtime, repo_root, ["config", "--get", "user.name"])
    email = local_git_out(runtime, repo_root, ["config", "--get", "user.email"])
    return (name or None, email or None)


def _current_branch(runtime: Any, repo_root: Path) -> Optional[str]:
    proc = local_git(runtime, repo_root, ["symbolic-ref", "--short", "-q", "HEAD"])
    if proc.returncode != 0:
        return None
    value = (proc.stdout or "").strip()
    return value or None


def _ref_branch_name(runtime: Any, repo_root: Path, ref: str) -> Optional[str]:
    """Return the local branch name when ``ref`` names a local branch, else None."""
    candidate = ref[len("refs/heads/"):] if ref.startswith("refs/heads/") else ref
    if not candidate or candidate in ("HEAD", "@"):
        return None
    proc = local_git(runtime, repo_root, ["show-ref", "--verify", "--quiet", "refs/heads/%s" % candidate])
    if proc.returncode != 0:
        return None
    return candidate


def _local_dirty_count(runtime: Any, repo_root: Path) -> int:
    proc = local_git(runtime, repo_root, ["status", "--porcelain=v1", "--untracked-files=all"])
    if proc.returncode != 0:
        return 0
    text = (proc.stdout or "").strip()
    return len(text.splitlines()) if text else 0


def _extract_applied(records: Dict[str, List[str]], target: Any, sync_mode: str) -> List[str]:
    applied: List[str] = []
    repo_state = (records.get("repo_state") or [""])[0]
    if repo_state == "initialized":
        applied.append("initialized bare repository at %s" % target.git_dir)
    elif repo_state == "existing":
        applied.append("bare repository already present at %s" % target.git_dir)
    origin_action = (records.get("origin_action") or [""])[0]
    if origin_action == "added":
        applied.append("added remote origin")
    elif origin_action == "updated":
        applied.append("updated remote origin to git@github.com expected url")
    elif origin_action == "kept":
        applied.append("remote origin already correct")
    for key in records.get("config_changed", []):
        if key == "core.sshCommand (unset for forward-agent auth)":
            applied.append("unset core.sshCommand (forward-agent auth does not pin id_gh)")
        else:
            applied.append("configured %s" % key)
    if (records.get("fetch_refspec") or [""])[0] == REQUIRED_FETCH_REFSPEC:
        applied.append("set remote.origin.fetch = %s" % REQUIRED_FETCH_REFSPEC)
    if (records.get("rust_installed") or ["0"])[0] == "1":
        applied.append("installed rustup in user space (no sudo, no apt)")
    if (records.get("pnpm_installed") or ["0"])[0] == "1":
        applied.append("installed pnpm 12.28.0 under Node 24")
    if (records.get("fetched") or ["0"])[0] == "1":
        applied.append("fetched origin (no tags, no submodules, no prune)")
    return applied


def _apply_direct_push(
    runtime: Any,
    repo_root: Path,
    address: str,
    git_dir: str,
    local_ref: str,
    base_branch: str,
) -> str:
    url = scp_like_url(address, git_dir)
    refspecs = [
        "%s:refs/heads/%s" % (local_ref, base_branch),
        "%s:refs/remotes/origin/%s" % (local_ref, base_branch),
    ]
    proc = direct_git(runtime, repo_root, ["push", url, *refspecs], forward_agent=False, timeout=600)
    if proc.returncode != 0:
        raise git_failure(proc, "local direct push to %s" % url, runtime)
    return (proc.stdout or "").strip()


def bootstrap_command(args: Any, runtime: Any) -> int:
    target = resolve_target(
        runtime,
        args,
        allow_here=False,
        forward_override=(True if getattr(args, "forward_agent", False) else None),
    )
    repo_root = Path(runtime.repo_root)
    config = target.config
    apply = bool(args.apply)
    warnings: List[str] = list(target.warnings)
    blockers: List[str] = []
    plan: List[Dict[str, str]] = []
    applied: List[str] = []
    hint: Optional[str] = None

    def emit(ok: bool) -> int:
        result: Dict[str, Any] = {
            "ok": ok and not blockers,
            "command": "bootstrap",
            "mode": target.mode,
            "machine": target.machine_id,
            "selected": target.selected,
            "address": target.address,
            "apply": apply,
            "sync_mode": sync_mode,
            "auth_mode": auth_mode,
            "alias": {
                "ok": alias_result.get("ok"),
                "applied": alias_result.get("applied"),
                "changes": alias_result.get("changes", []),
                "blockers": alias_result.get("blockers", []),
                "ssh_config": alias_result.get("ssh_config"),
                "user_config": alias_result.get("user_config"),
                "include": alias_result.get("include"),
                "backup": alias_result.get("backup"),
                "machines": alias_result.get("machines", []),
            },
            "checks": {
                "host": state.get("host") if state else None,
                "disk": state.get("disk") if state else None,
                "tools": state.get("tools") if state else None,
                "key": state.get("key") if state else None,
                "github": state.get("github") if state else None,
                "repo": state.get("repo") if state else None,
            },
            "plan": plan,
            "applied": applied,
            "direct": direct_info,
            "warnings": warnings,
            "blockers": blockers,
        }
        if hint:
            result["hint"] = hint
        if args.json:
            emit_json(runtime.out, result)
            return 0 if result["ok"] else 1
        out = runtime.out
        out.write("machine: %s (selected: %s)\n" % (target.machine_id, target.selected))
        if target.address:
            out.write("address: %s\n" % target.address)
        out.write("bootstrap: %s\n" % ("apply" if apply else "dry run; pass --apply to perform the plan"))
        if state:
            host = state["host"]
            disk = state["disk"]
            tools = state["tools"]
            github = state["github"]
            key = state["key"]
            out.write(
                "checks: host=%s/%s user=%s; disk=%s GiB free (guard %s); git=%s; node24=%s; pnpm=%s; id_gh=%s mode=%s; github=%s (expected %s)\n"
                % (
                    host.get("os") or "?",
                    host.get("arch") or "?",
                    host.get("user") or "?",
                    disk.get("free_gib") if disk.get("free_gib") is not None else "?",
                    disk.get("guard"),
                    tools["git"]["version"] or "missing",
                    tools["node24"]["version"] or "missing",
                    tools["pnpm"]["version"] or "missing",
                    "present" if key["present"] else "missing",
                    key["mode"] or "-",
                    github["login"] or "unavailable",
                    github["expected_login"] or "(not set)",
                )
            )
            repo = state["repo"]
            out.write(
                "check repo: %s exists=%s bare=%s sync=%s auth=%s\n"
                % (target.git_dir, "yes" if repo["exists"] else "no", "yes" if repo["bare"] else "no", state["sync_mode"], state["auth_mode"])
            )
        if alias_result.get("changes"):
            out.write("alias changes:\n")
            for change in alias_result["changes"]:
                out.write("  - %s\n" % change)
        out.write("plan:\n")
        for step in plan:
            out.write("  [%s] %s%s\n" % (step.get("status", "pending"), step.get("step", ""), (": " + step["detail"]) if step.get("detail") else ""))
        if not plan:
            out.write("  (nothing to do)\n")
        if direct_info:
            out.write("direct sync: ref=%s base=%s sha=%s\n" % (direct_info.get("ref"), direct_info.get("base"), direct_info.get("sha") or "?"))
        if warnings:
            out.write("warnings:\n")
            for warning in warnings:
                out.write("  - %s\n" % warning)
        if blockers:
            out.write("blockers:\n")
            for blocker in blockers:
                out.write("  - %s\n" % blocker)
        if applied:
            out.write("applied:\n")
            for item in applied:
                out.write("  - %s\n" % item)
        if blockers:
            out.write("next: fix the blockers above and rerun; nothing was applied while blockers remain\n")
        elif not apply:
            out.write("next: review the plan, then rerun with --apply; afterwards `remote.py activate --task <t> --apply` selects a task and active state\n")
        else:
            out.write("next: `remote.py activate --task <t> --apply` selects a task worktree and active state; `remote.py deactivate` clears it\n")
        if hint:
            out.write("note: %s\n" % hint)
        out.flush()
        return 0 if result["ok"] else 1

    # --- alias sync (the same sync as `setup`; applied before remote work) ------
    alias_result = apply_setup(runtime, config, apply=apply)
    if not alias_result.get("ok"):
        state = None
        sync_mode = target.sync_explicit or "github"
        auth_mode = "forward" if target.forward_agent else "id_gh"
        direct_info = None
        for blocker in alias_result.get("blockers", []):
            blockers.append(blocker)
        return emit(False)

    # --- remote check -----------------------------------------------------------
    records, raw, used_forward = run_status_probe(runtime, target)
    state = parse_probe(records, raw, target)
    warnings.extend(status_warnings(state, target))

    # Filter warnings that only make sense for status.
    warnings[:] = [
        w
        for w in warnings
        if not w.startswith("remote bare repository is missing; run bootstrap --apply")
        and not (w.startswith("no GitHub login is known") and target.github_login)
    ]

    remote_sync = state["repo"].get("sync_mode") or ""
    sync_mode = target.sync_explicit or remote_sync or "github"
    if getattr(args, "from_local", False):
        sync_mode = "direct"
    if getattr(args, "ref", None) is not None and sync_mode != "direct":
        raise UsageError(
            "--ref applies only to direct sync (bootstrap --from-local or _SYNC=direct); this run would use GitHub sync",
            hint="add --from-local to seed the remote from a local ref, or remove --ref",
        )

    remote_auth = state["repo"].get("auth_mode") or ""
    if target.forward_explicit and not target.forward_agent:
        forward = False
    elif target.forward_agent:
        forward = True
    else:
        forward = bool(used_forward or remote_auth == "forward")
    key_ok = bool(state["key"]["present"] and state["key"]["readable"])
    if forward:
        auth_mode = "forward"
    elif key_ok:
        auth_mode = "id_gh"
    elif sync_mode == "direct":
        auth_mode = "none"
    else:
        auth_mode = "id_gh"
    state["auth_mode"] = auth_mode
    state["sync_mode"] = sync_mode

    # --- local facts ------------------------------------------------------------
    local_name, local_email = _local_identity(runtime, repo_root)
    if not local_name:
        blockers.append("local git user.name is not set; set it with `git config user.name <name>` so the remote commit identity is right")
    if not local_email:
        blockers.append("local git user.email is not set; set it with `git config user.email <email>` so the remote commit identity is right")
    if not target.repo_slug:
        blockers.append(
            "no repository slug is known; set FACTKEEP_REMOTE_REPO_SLUG=owner/repo in .env or add a GitHub origin to the local repository"
        )
    if not target.github_login:
        blockers.append(
            "no GitHub login is known; set FACTKEEP_REMOTE_<ID>_GITHUB_LOGIN=owner in .env or FACTKEEP_REMOTE_REPO_SLUG=owner/repo"
        )
    expected_origin = "git@github.com:%s.git" % target.repo_slug if target.repo_slug else ""

    address_user = parse_address(target.address)[0] if target.address else ""
    if state["host"]["user"] and address_user and state["host"]["user"] != address_user:
        blockers.append(
            "remote login is %s but the address says %s; fix the address in .env (or the SSH config) so bootstrap works as the right user"
            % (state["host"]["user"], address_user)
        )

    disk = state["disk"]
    if disk["guard"] == "fail":
        blockers.append(
            "disk guard: %.2f GiB free is below the fail threshold (%s GiB); clean caches yourself or lower FACTKEEP_REMOTE_DISK_FAIL_GIB only if you accept the risk"
            % (disk.get("free_gib") or 0.0, target.disk_fail_gib)
        )

    tools = state["tools"]
    if not tools["git"]["path"]:
        blockers.append("git is not installed on the remote; install git and retry")
    if not tools["node24"]["path"]:
        blockers.append(
            "no Node 24.x was found on the remote (%s); install Node 24 or point FACTKEEP_REMOTE_<ID>_NODE_BIN at it"
            % (tools["node24"].get("error") or "not found")
        )
    need_pnpm = False
    if tools["node24"]["path"] and not tools["pnpm"]["pinned"]:
        if not tools["npm"]["path"]:
            blockers.append(
                "pnpm 12.28.0 is required under Node 24 but npm was not found; install the Node 24 toolchain (including npm) or set FACTKEEP_REMOTE_<ID>_NODE_BIN"
            )
        else:
            need_pnpm = True
    need_rust = bool(tools["cargo"]["path"] is None and getattr(args, "install_rust", False))
    if tools["cargo"]["path"] is None and not getattr(args, "install_rust", False):
        warnings.append("Rust/cargo is missing; rerun with --install-rust to install rustup in user space (no sudo, no apt)")

    github = state["github"]
    key = state["key"]
    if auth_mode == "forward":
        if github["error"]:
            message = "GitHub identity check via the forwarded agent failed: %s" % github["error"]
            if sync_mode == "github":
                blockers.append(message + "; make sure the local ssh-agent has a GitHub key and retry (temporary access is for trusted/ephemeral machines)")
            else:
                warnings.append(message + "; direct sync still works over SSH, but GitHub push will not")
        elif github["matches"] is False:
            blockers.append(
                "GitHub login mismatch: the forwarded agent authenticates as %s, expected %s; fix the local agent key or the expected login before bootstrapping"
                % (github["login"], github["expected_login"])
            )
        elif github["matches"] is None and sync_mode == "github":
            blockers.append("could not verify the GitHub login via the forwarded agent; no 'Hi <login>!' was reported")
    elif auth_mode == "id_gh":
        if not key_ok:
            blockers.append(
                "id_gh is missing or unreadable at %s; add it on the remote, or use --forward-agent / FACTKEEP_REMOTE_<ID>_FORWARD_AGENT=1 for temporary GitHub access"
                % key["path"]
            )
        elif github["error"]:
            blockers.append(
                "GitHub identity check with id_gh failed: %s; fix the key/host key, or use --forward-agent for temporary access" % github["error"]
            )
        elif github["matches"] is False:
            blockers.append(
                "GitHub login mismatch: id_gh authenticates as %s, expected %s; fix the key on the remote or the expected login before bootstrapping"
                % (github["login"], github["expected_login"])
            )
        elif github["matches"] is None:
            blockers.append("could not verify the GitHub login with id_gh; no 'Hi <login>!' was reported")
    elif auth_mode == "none":
        warnings.append(
            "no id_gh on the remote and no forwarded agent: GitHub fetch/push is skipped; direct sync uses SSH only. "
            "Add ~/.ssh/id_gh (and rerun bootstrap) or use --forward-agent later for GitHub access"
        )

    repo = state["repo"]
    origin_action = "keep"
    if repo["exists"]:
        if not repo["bare"]:
            blockers.append("%s exists but is not a bare git repository; refusing to touch it (choose another git_dir)" % target.git_dir)
        origin = repo["origin"]
        if not origin:
            origin_action = "add"
        elif expected_origin and origin != expected_origin:
            if parse_slug_from_url(origin or "") == target.repo_slug:
                origin_action = "set-url"
            else:
                blockers.append(
                    "remote origin is %s, which points at another repository; refusing to rewrite it (choose another git_dir or fix it yourself)"
                    % (origin or "(missing)")
                )
    elif repo["path_exists_nonrepo"]:
        blockers.append("%s exists but is not a git repository; refusing to touch it (choose another git_dir)" % target.git_dir)
    else:
        origin_action = "add"

    # --- base branch and direct sync local ref -----------------------------------
    explicit_base = getattr(args, "base", None)
    base = validate_branch(explicit_base, "--base") if explicit_base is not None else (target.base_branch or "main")
    direct_info: Optional[Dict[str, Any]] = None
    local_ref: Optional[str] = None
    local_sha: Optional[str] = None
    if sync_mode == "direct":
        if getattr(args, "ref", None) is not None:
            local_ref = validate_ref(args.ref, "--ref")
        else:
            local_ref = _current_branch(runtime, repo_root)
            if not local_ref:
                blockers.append("cannot choose a local ref for direct sync: HEAD is detached; pass --ref <branch or commit>")
        if local_ref:
            proc = local_git(runtime, repo_root, ["rev-parse", "--verify", "--quiet", "%s^{commit}" % local_ref])
            if proc.returncode != 0:
                blockers.append("local ref %r was not found or is not a commit; pass --ref <branch or SHA>" % (local_ref,))
                local_sha = None
            else:
                local_sha = (proc.stdout or "").strip() or None
            if local_sha and explicit_base is None:
                # Push a branch to a remote base of the same name, so feature content does
                # not land on the configured main by accident; commits/tags keep the base.
                branch_name = _ref_branch_name(runtime, repo_root, local_ref)
                if branch_name:
                    base = validate_branch(branch_name, "derived base branch")
            dirty_count = _local_dirty_count(runtime, repo_root)
            if dirty_count:
                warnings.append(
                    "local working tree has %d uncommitted/untracked entries; only the committed ref %s travels (uncommitted work stays local)"
                    % (dirty_count, local_ref)
                )
        direct_info = {"ref": local_ref, "base": base, "sha": local_sha}
    else:
        direct_info = None

    # --- plan ----------------------------------------------------------------------
    for change in alias_result.get("changes", []):
        plan.append({"step": "SSH alias sync", "status": "apply", "detail": change})
    if not alias_result.get("changes"):
        plan.append({"step": "SSH alias sync", "status": "already", "detail": "managed ssh_config and Include are current"})
    if not repo["exists"]:
        plan.append({"step": "init bare repository", "status": "apply", "detail": target.git_dir})
    elif repo["bare"]:
        plan.append({"step": "bare repository", "status": "already", "detail": target.git_dir})
    plan.append(
        {
            "step": "remote origin",
            "status": "already" if origin_action == "keep" else "apply",
            "detail": expected_origin if origin_action != "keep" else expected_origin,
        }
    )
    if repo.get("fetch_refspec") == REQUIRED_FETCH_REFSPEC:
        plan.append({"step": "remote.origin.fetch", "status": "already", "detail": REQUIRED_FETCH_REFSPEC})
    else:
        plan.append({"step": "remote.origin.fetch", "status": "apply", "detail": REQUIRED_FETCH_REFSPEC})

    desired_config: List[Tuple[str, str, Optional[str]]] = [
        ("user.name", local_name or "", repo.get("user_name")),
        ("user.email", local_email or "", repo.get("user_email")),
        ("factkeep.remoteId", target.machine_id, repo.get("remote_id")),
        ("factkeep.githubLogin", target.github_login or "", repo.get("github_login")),
        ("factkeep.worktreeRoot", target.worktree_root or "", repo.get("worktree_root")),
        ("factkeep.baseBranch", base, repo.get("base_branch")),
        ("factkeep.syncMode", sync_mode, repo.get("sync_mode")),
        ("factkeep.authMode", auth_mode, repo.get("auth_mode")),
    ]
    desired_core_ssh = core_ssh_command_for(target.key) if auth_mode == "id_gh" else ""
    desired_config.append(("core.sshCommand", desired_core_ssh, repo.get("ssh_command")))
    for key_name, desired, current in desired_config:
        if key_name == "core.sshCommand":
            if auth_mode == "forward":
                if current:
                    plan.append({"step": "unset core.sshCommand", "status": "apply", "detail": "forward-agent auth does not pin id_gh"})
                else:
                    plan.append({"step": "core.sshCommand", "status": "already", "detail": "unset (forward-agent auth)"})
                continue
            if auth_mode == "none":
                plan.append({"step": "core.sshCommand", "status": "skip", "detail": "no id_gh on the remote; GitHub push is not configured"})
                continue
            if current == desired:
                plan.append({"step": "core.sshCommand", "status": "already", "detail": "pin id_gh"})
            else:
                plan.append({"step": "core.sshCommand", "status": "apply", "detail": "pin id_gh with IdentitiesOnly=yes and BatchMode=yes"})
            continue
        if current == desired:
            plan.append({"step": "config %s" % key_name, "status": "already", "detail": desired})
        else:
            plan.append({"step": "config %s" % key_name, "status": "apply", "detail": desired})
    if need_rust:
        plan.append({"step": "install rustup (user space)", "status": "apply", "detail": "--default-toolchain none --profile minimal --no-modify-path"})
    if need_pnpm:
        plan.append({"step": "install pnpm 12.28.0 under Node 24", "status": "apply", "detail": "npm install --global pnpm@12.28.0"})
    if sync_mode == "github":
        plan.append({"step": "fetch origin", "status": "apply", "detail": "no tags, no submodules, no prune"})
    elif local_ref:
        plan.append(
            {
                "step": "local direct push",
                "status": "apply",
                "detail": "git push %s %s:refs/heads/%s %s:refs/remotes/origin/%s"
                % (
                    scp_like_url(target.address or "", target.git_dir),
                    local_ref,
                    base,
                    local_ref,
                    base,
                ),
            }
        )

    if blockers:
        return emit(False)
    if not apply:
        return emit(True)

    # --- apply ----------------------------------------------------------------------
    script = bootstrap_apply_script(
        machine_id=target.machine_id,
        git_dir=target.git_dir,
        worktree_root=target.worktree_root or "~/Projects/factkeep-wt",
        key=target.key,
        github_login=target.github_login or "",
        base_branch=base,
        repo_slug=target.repo_slug or "",
        local_name=local_name or "",
        local_email=local_email or "",
        sync_mode=sync_mode,
        auth_mode=auth_mode,
        install_rust=bool(getattr(args, "install_rust", False)),
        install_pnpm=need_pnpm,
        origin_action=origin_action,
        node_bin=target.node_bin or "",
        core_ssh_command=desired_core_ssh,
    )
    proc = target.transport.run(script, timeout=1200)
    apply_records = parse_records(proc.stdout)
    applied.extend(_extract_applied(apply_records, target, sync_mode))
    if proc.returncode != 0:
        from .context import remote_error_from

        err = remote_error_from(proc, runtime.home, target.address)
        blockers.append(err.message)
        hint = err.hint
        return emit(False)

    if sync_mode == "direct":
        try:
            pushed = _apply_direct_push(
                runtime,
                repo_root,
                target.address or "",
                target.git_dir,
                local_ref or "",
                base,
            )
            if pushed:
                # git push prints the updated refs; keep only a bounded, useful note.
                applied.append("pushed %s to %s as refs/heads/%s and refs/remotes/origin/%s" % (local_ref, scp_like_url(target.address or "", target.git_dir), base, base))
        except CliError as exc:
            blockers.append(exc.message)
            hint = exc.hint
            return emit(False)

    verify_script = verify_refs_script(
        git_dir=target.git_dir,
        base_branch=base,
        expect_heads=(sync_mode == "direct"),
    )
    vproc = target.transport.run(verify_script, timeout=120)
    vrecords = parse_records(vproc.stdout)
    if vproc.returncode != 0:
        from .context import remote_error_from

        err = remote_error_from(vproc, runtime.home, target.address)
        blockers.append("post-bootstrap verification failed: %s" % err.message)
        hint = err.hint
        return emit(False)

    def v(key: str) -> str:
        return (vrecords.get(key) or [""])[0]

    problems: List[str] = []
    if v("remote_id") != target.machine_id:
        problems.append("factkeep.remoteId is %r, expected %r" % (v("remote_id"), target.machine_id))
    if v("github_login") != (target.github_login or ""):
        problems.append("factkeep.githubLogin is %r, expected %r" % (v("github_login"), target.github_login or ""))
    if v("base_branch") != base:
        problems.append("factkeep.baseBranch is %r, expected %r" % (v("base_branch"), base))
    if v("sync_mode") != sync_mode:
        problems.append("factkeep.syncMode is %r, expected %r" % (v("sync_mode"), sync_mode))
    if v("auth_mode") != auth_mode:
        problems.append("factkeep.authMode is %r, expected %r" % (v("auth_mode"), auth_mode))
    if v("fetch_refspec") != REQUIRED_FETCH_REFSPEC:
        problems.append("remote.origin.fetch is %r, expected %r" % (v("fetch_refspec"), REQUIRED_FETCH_REFSPEC))
    expected_origin_value = "git@github.com:%s.git" % (target.repo_slug or "")
    if target.repo_slug and v("repo_origin") != expected_origin_value:
        problems.append("remote origin is %r, expected %r" % (v("repo_origin"), expected_origin_value))
    if v("repo_bare") != "true":
        problems.append("remote repository is not bare")
    if auth_mode == "id_gh":
        if v("ssh_command") != desired_core_ssh:
            problems.append("core.sshCommand is %r, expected the id_gh pin" % v("ssh_command"))
    elif v("ssh_command"):
        problems.append("core.sshCommand is set (%r) but auth mode %s must not pin id_gh" % (v("ssh_command"), auth_mode))
    if v("user_name") != (local_name or ""):
        problems.append("user.name is %r, expected local %r" % (v("user_name"), local_name or ""))
    if v("user_email") != (local_email or ""):
        problems.append("user.email is %r, expected local %r" % (v("user_email"), local_email or ""))
    if sync_mode == "direct":
        if not v("head_ref"):
            problems.append("refs/heads/%s is missing after the direct push" % base)
        if not v("remote_ref"):
            problems.append("refs/remotes/origin/%s is missing after the direct push" % base)
        if local_sha and v("head_ref") and v("head_ref") != local_sha:
            problems.append("remote refs/heads/%s is %s, expected local %s" % (base, v("head_ref"), local_sha))
        if local_sha and v("remote_ref") and v("remote_ref") != local_sha:
            problems.append("remote refs/remotes/origin/%s is %s, expected local %s" % (base, v("remote_ref"), local_sha))
        if not problems:
            applied.append(
                "verified refs/heads/%s and refs/remotes/origin/%s at %s"
                % (base, base, (local_sha or v("head_ref"))[:12])
            )
    else:
        if not v("remote_ref"):
            warnings.append(
                "refs/remotes/origin/%s is absent after fetch; check FACTKEEP_REMOTE_BASE_BRANCH and the branch on GitHub before worktree create"
                % base
            )
        else:
            applied.append("verified refs/remotes/origin/%s at %s" % (base, v("remote_ref")[:12]))
    if problems:
        blockers.extend(problems)
        return emit(False)

    result_sync = sync_mode
    return emit(True)
