"""Git sync and worktree commands: fetch, worktree, pull, push, send, bring, cleanup."""

from __future__ import annotations

from pathlib import Path
from typing import Any, Dict, List, Optional

from .common import CliError, RemoteError, UsageError, redact_url, validate_branch, validate_ref, validate_task
from .context import (
    all_values,
    base_document,
    effective_sync,
    emit_json,
    first,
    header_line,
    parse_records,
    remote_error_from,
    require_here_value,
    resolve_target,
    resolve_task,
    run_script,
    task_marker,
)
from .localgit import direct_git, git_failure, local_git, local_git_out, scp_like_url
from .remote_scripts import (
    cleanup_script,
    fetch_script,
    modes_script,
    pull_script,
    push_apply_script,
    push_preflight_script,
    worktree_create_script,
    worktree_list_script,
    worktree_remove_script,
)
from .state import clear_active, read_active
from .statusview import probe_auth_args
from .transport import SshTransport

STATE_DIR_RAW = "~/.local/state/factkeep/remote-dev"


def _require_worktree_root(target: Any) -> str:
    if not target.worktree_root:
        if target.mode == "here":
            return require_here_value(target, target.worktree_root, "factkeep.worktreeRoot", purpose="find task worktrees")
        raise CliError("no worktree_root is configured", hint="set FACTKEEP_REMOTE_<ID>_WORKTREE_ROOT in .env")
    return target.worktree_root


def _require_base(target: Any) -> str:
    if not target.base_branch:
        return require_here_value(target, target.base_branch, "factkeep.baseBranch", purpose="choose the base branch")
    return target.base_branch


def _task_branch(target: Any, task: str) -> str:
    return "rd/%s/%s" % (target.machine_id, task)


def _worktrees_from(records: Dict[str, List[str]]) -> List[Dict[str, Any]]:
    result: List[Dict[str, Any]] = []
    for value in all_values(records, "worktree"):
        parts = value.split("|", 3)
        if len(parts) < 4:
            parts += [""] * (4 - len(parts))
        path, head, branch_ref, flags = parts
        flag_set = set(flag for flag in flags.split(",") if flag)
        branch = branch_ref[len("refs/heads/"):] if branch_ref.startswith("refs/heads/") else branch_ref
        result.append(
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
    return [wt for wt in result if not wt["bare"]]


# ---------------------------------------------------------------------------
# fetch
# ---------------------------------------------------------------------------


def fetch_command(args: Any, runtime: Any) -> int:
    target = resolve_target(runtime, args)
    base = _require_base(target)
    script = fetch_script(
        git_dir=target.git_dir,
        base_branch=base,
        sync_env=target.sync_explicit or "",
        apply=bool(args.apply),
    )
    proc = run_script(runtime, target, script, timeout=300)
    records = parse_records(proc.stdout)
    sync_mode = first(records, "sync_mode") or target.sync_explicit or "github"
    skipped = first(records, "skipped") == "1"
    action = first(records, "action")
    status = first(records, "status")
    message = first(records, "message")
    payload = base_document(
        "fetch",
        target,
        apply=bool(args.apply),
        sync_mode=sync_mode,
        action=action,
        status=status,
        skipped=skipped,
        message=message or None,
        origin=redact_url(first(records, "origin") or "") or None,
        base_branch=base,
        base_before=first(records, "base_before") or None,
        base_after=first(records, "base_after") or None,
    )
    if args.json:
        emit_json(runtime.out, payload)
        return 0
    out = runtime.out
    out.write(header_line(target) + "\n")
    out.write("fetch: %s\n" % ("apply" if args.apply else "dry run; pass --apply to fetch"))
    out.write("sync mode: %s\n" % sync_mode)
    if skipped:
        out.write("%s\n" % message)
        out.write("next: use `send --task <t>` to push local commits to the remote, and `bring --task <t>` to fetch remote commits\n")
    elif status == "planned":
        out.write("plan: git -C %s fetch --no-tags --no-recurse-submodules origin (no prune, no tags, no submodules)\n" % target.git_dir)
    else:
        out.write("fetched origin (no prune, no tags, no submodules)\n")
        if payload.get("base_before") or payload.get("base_after"):
            out.write("origin/%s: %s -> %s\n" % (base, (payload.get("base_before") or "(absent)")[:12], (payload.get("base_after") or "(absent)")[:12]))
    out.flush()
    return 0


# ---------------------------------------------------------------------------
# worktree
# ---------------------------------------------------------------------------


def worktree_create_command(args: Any, runtime: Any) -> int:
    task = validate_task(args.task)
    target = resolve_target(runtime, args)
    wt_root = _require_worktree_root(target)
    branch = _task_branch(target, task)
    if getattr(args, "branch", None) is not None:
        branch = validate_branch(args.branch, "--branch")
    base = _require_base(target)
    if getattr(args, "from_ref", None) is not None:
        from_ref = validate_ref(args.from_ref, "--from")
    else:
        # Resolved by the remote script from factkeep.baseBranch (fallback: configured base),
        # so `worktree create` follows a base recorded by `bootstrap --from-local`.
        from_ref = ""
    script = worktree_create_script(
        git_dir=target.git_dir,
        worktree_root=wt_root,
        machine_id=target.machine_id,
        task=task,
        branch=branch,
        from_ref=from_ref,
        base_branch=base,
        apply=bool(args.apply),
    )
    proc = run_script(runtime, target, script, timeout=300)
    records = parse_records(proc.stdout)
    status = first(records, "status")
    payload = base_document(
        "worktree create",
        target,
        apply=bool(args.apply),
        task=task,
        path=first(records, "path"),
        branch=branch,
        from_ref=first(records, "from") or from_ref,
        from_sha=first(records, "from_sha") or None,
        head=first(records, "head") or None,
        state=status,
        dirty_count=int(first(records, "dirty_count") or "0"),
    )
    if args.json:
        emit_json(runtime.out, payload)
        return 0
    out = runtime.out
    out.write(header_line(target) + "\n")
    out.write("worktree: %s\n" % ("apply" if args.apply else "dry run; pass --apply to create"))
    out.write("path: %s\n" % payload["path"])
    out.write("branch: %s (no upstream tracking)\n" % branch)
    out.write("from: %s%s\n" % (payload["from_ref"], (" (" + payload["from_sha"][:12] + ")") if payload.get("from_sha") else ""))
    if status == "already":
        out.write("state: already exists with the matching branch (nothing to do)\n")
        if payload.get("dirty_count"):
            out.write("note: the existing worktree is dirty (%d entries)\n" % payload["dirty_count"])
    elif status == "planned":
        out.write("plan: git -C %s worktree add --no-track -b %s %s %s\n" % (target.git_dir, branch, payload["path"], payload["from_ref"]))
        out.write("next: rerun with --apply to create the worktree\n")
    else:
        out.write("created at %s (HEAD %s)\n" % (payload["path"], (payload.get("head") or "")[:12]))
    out.flush()
    return 0


def worktree_list_command(args: Any, runtime: Any) -> int:
    target = resolve_target(runtime, args)
    script = worktree_list_script(git_dir=target.git_dir)
    proc = run_script(runtime, target, script)
    records = parse_records(proc.stdout)
    worktrees = _worktrees_from(records)
    payload = base_document(
        "worktree list",
        target,
        repo_exists=first(records, "repo_exists") == "1",
        bare=first(records, "repo_bare") == "true",
        worktrees=worktrees,
    )
    if args.json:
        emit_json(runtime.out, payload)
        return 0
    out = runtime.out
    out.write(header_line(target) + "\n")
    if not worktrees:
        out.write("worktrees: (none)\n")
    else:
        out.write("worktrees:\n")
        for wt in worktrees:
            flags = "".join(
                ",%s" % name
                for name, flag in (
                    ("bare", wt["bare"]),
                    ("detached", wt["detached"]),
                    ("locked", wt["locked"]),
                    ("prunable", wt["prunable"]),
                )
                if flag
            )
            out.write("  %s  %s  %s%s\n" % (wt["path"], wt["branch"] or "(detached)", (wt["head"] or "")[:12], flags))
    out.flush()
    return 0


def worktree_remove_command(args: Any, runtime: Any) -> int:
    task = validate_task(args.task)
    target = resolve_target(runtime, args)
    wt_root = _require_worktree_root(target)
    script = worktree_remove_script(
        git_dir=target.git_dir,
        worktree_root=wt_root,
        task=task,
        apply=bool(args.apply),
    )
    proc = run_script(runtime, target, script, timeout=300)
    records = parse_records(proc.stdout)
    status = first(records, "status")
    payload = base_document(
        "worktree remove",
        target,
        apply=bool(args.apply),
        task=task,
        path=first(records, "path"),
        branch=first(records, "branch") or None,
        head=first(records, "head") or None,
        state=status,
        branch_retained=first(records, "branch_retained") == "1" if first(records, "branch_retained") else None,
    )
    if args.json:
        emit_json(runtime.out, payload)
        return 0
    out = runtime.out
    out.write(header_line(target) + "\n")
    out.write("worktree remove: %s\n" % ("apply" if args.apply else "dry run; pass --apply to remove"))
    out.write("path: %s\n" % payload["path"])
    out.write("branch: %s (kept)\n" % (payload.get("branch") or "?"))
    if status == "planned":
        out.write("plan: git -C %s worktree remove %s (no --force; branch stays)\n" % (target.git_dir, payload["path"]))
        out.write("next: rerun with --apply to remove the worktree\n")
    else:
        out.write("removed %s; branch %s retained\n" % (payload["path"], payload.get("branch") or "(unknown)"))
    out.flush()
    return 0


# ---------------------------------------------------------------------------
# pull
# ---------------------------------------------------------------------------


def pull_command(args: Any, runtime: Any) -> int:
    target = resolve_target(runtime, args)
    task, task_selected = resolve_task(args, runtime)
    wt_root = _require_worktree_root(target)
    branch = _task_branch(target, task)
    script = pull_script(
        git_dir=target.git_dir,
        worktree_root=wt_root,
        machine_id=target.machine_id,
        task=task,
        branch=branch,
        sync_env=target.sync_explicit or "",
        apply=bool(args.apply),
    )
    proc = run_script(runtime, target, script, timeout=600)
    records = parse_records(proc.stdout)
    status = first(records, "status")
    payload = base_document(
        "pull",
        target,
        apply=bool(args.apply),
        task=task,
        task_selected=task_selected,
        branch=branch,
        path=first(records, "path"),
        sync_mode=first(records, "sync_mode") or target.sync_explicit or "github",
        action=first(records, "action") or None,
        state=status,
        status=status,
        upstream=first(records, "upstream") or None,
        ahead=int(first(records, "ahead") or "0"),
        behind=int(first(records, "behind") or "0"),
        head_before=first(records, "head_before") or None,
        head_after=first(records, "head_after") or None,
        message=first(records, "message") or None,
    )
    if args.json:
        emit_json(runtime.out, payload)
        return 0
    out = runtime.out
    out.write(header_line(target) + "\n")
    out.write("pull: %s\n" % ("apply" if args.apply else "dry run; pass --apply to pull"))
    out.write("task: %s%s\n" % (task, task_marker(task_selected)))
    out.write("branch: %s\n" % branch)
    out.write("sync mode: %s\n" % payload["sync_mode"])
    if payload.get("upstream"):
        out.write("upstream: %s (ahead %d, behind %d)\n" % (payload["upstream"], payload["ahead"], payload["behind"]))
    if payload.get("message"):
        out.write("%s\n" % payload["message"])
    if status == "planned" and not payload.get("message"):
        out.write("plan: fast-forward %s to %s only; no merge, rebase, stash or clean\n" % (branch, payload.get("upstream") or "upstream"))
    if payload.get("head_before") and payload.get("head_after"):
        out.write("HEAD: %s -> %s\n" % (payload["head_before"][:12], payload["head_after"][:12]))
    if payload.get("action") == "pull-github" and args.apply and not args.json:
        out.write("(GitHub mode fetched origin first: no tags, no submodules, no prune)\n")
    out.flush()
    return 0


# ---------------------------------------------------------------------------
# push
# ---------------------------------------------------------------------------


def _push_common(args: Any, runtime: Any, target: Any, task: str) -> Dict[str, Any]:
    branch_arg = getattr(args, "branch", None)
    if branch_arg is None:
        raise UsageError("push requires --branch <rd/<machine>/<task>>", hint="pass the explicit task branch")
    reason = getattr(args, "reason", None)
    if reason is None or not str(reason).strip():
        raise CliError(
            "push refused: --reason is required and must not be blank (the owner's word for this push)",
            hint="rerun with `--reason \"<the owner's words>\"` from the current conversation; no tool can prove the owner said so",
        )
    base = _require_base(target)
    if branch_arg == base:
        raise CliError(
            "push refused: %s is the base branch; remote pushes to the base branch are not allowed" % base,
            hint="push the task branch `rd/%s/%s`; the owner integrates base branches" % (target.machine_id, task),
        )
    expected = _task_branch(target, task)
    if branch_arg != expected:
        raise CliError(
            "push refused: branch %r is not the task branch %r" % (branch_arg, expected),
            hint="push only `rd/<machine>/<task>` branches; one writer per task branch",
        )
    if not target.github_login:
        raise CliError(
            "push refused: no expected GitHub login is known, so identity cannot be checked",
            hint="set FACTKEEP_REMOTE_<ID>_GITHUB_LOGIN or FACTKEEP_REMOTE_REPO_SLUG (and factkeep.githubLogin for --here)",
        )
    return {"task": task, "branch": expected, "base": base, "reason": str(reason).strip()}


def _read_modes(runtime: Any, target: Any) -> Dict[str, str]:
    auth_env, auth_explicit = probe_auth_args(target)
    script = modes_script(
        git_dir=target.git_dir,
        key=target.key,
        expected_login=target.github_login or "",
        worktree_root=target.worktree_root or "",
        sync_env=target.sync_explicit or "",
        auth_env=auth_env,
        auth_explicit=auth_explicit,
    )
    proc = run_script(runtime, target, script, timeout=120)
    records = parse_records(proc.stdout)
    return {key: (values[0] if values else "") for key, values in records.items()}


def push_command(args: Any, runtime: Any) -> int:
    target = resolve_target(
        runtime,
        args,
        forward_override=(True if getattr(args, "forward_agent", False) else None),
    )
    task, task_selected = resolve_task(args, runtime)
    common = _push_common(args, runtime, target, task)
    branch = common["branch"]
    reason = common["reason"]
    allow_dirty = bool(getattr(args, "allow_dirty", False))
    apply = bool(args.apply)

    modes = _read_modes(runtime, target)
    sync_mode = effective_sync(target, modes.get("sync_mode", ""))
    auth_mode = modes.get("auth_mode", "") or ("forward" if target.forward_agent else "id_gh")
    # If the remote records forward-agent auth and this run did not already use -A, reconnect with -A.
    if target.mode == "machine" and auth_mode == "forward" and not getattr(target.transport, "forward_agent", False):
        target.transport = SshTransport(
            target.address or "",
            runner=runtime.runner,
            env=runtime.env,
            forward_agent=True,
        )
        target.forward_agent = True

    if auth_mode == "none":
        raise CliError(
            "push refused: no GitHub auth is configured on this machine (factkeep.authMode=none)",
            hint="use `bring`/`send` over SSH instead, or run bootstrap/push with --forward-agent (or FACTKEEP_REMOTE_<ID>_FORWARD_AGENT=1) for temporary GitHub access; do not copy the laptop's key",
        )
    if auth_mode == "id_gh" and modes.get("key_present") != "1":
        raise CliError(
            "push refused: id_gh is missing on the remote, and no forwarded agent is configured",
            hint="add ~/.ssh/id_gh on the remote, use `bring`/`send` over SSH, or use --forward-agent for temporary GitHub access",
        )

    expected_login = target.github_login or ""
    preflight = push_preflight_script(
        git_dir=target.git_dir,
        worktree_root=target.worktree_root or "",
        task=task,
        branch=branch,
        key=target.key,
        expected_login=expected_login,
        auth_mode=auth_mode,
        sync_mode=sync_mode,
        allow_dirty=allow_dirty,
    )
    proc = run_script(runtime, target, preflight, timeout=600)
    pre = parse_records(proc.stdout)
    identity = first(pre, "identity")
    head = first(pre, "head")
    warn_dirty = first(pre, "warn_dirty") or None
    dry_run_ok = first(pre, "dry_run_ok") == "1"

    payload: Dict[str, Any] = base_document(
        "push",
        target,
        apply=apply,
        task=task,
        task_selected=task_selected,
        branch=branch,
        base_branch=common["base"],
        reason=reason,
        allow_dirty=allow_dirty,
        sync_mode=sync_mode,
        auth_mode=auth_mode,
        identity=identity or None,
        head=head or None,
        dry_run_ok=dry_run_ok,
        status="planned" if not apply else "pushing",
        warning=warn_dirty,
    )
    if not apply:
        payload["plan"] = [
            "verify GitHub identity (expected %s)" % expected_login,
            "git push --dry-run --porcelain origin HEAD:refs/heads/%s" % branch,
            "after --apply: start a throwaway ssh-agent in the same shell, add id_gh, verify again, push without force, set upstream, report SHA"
            if auth_mode == "id_gh"
            else "after --apply: verify again via the forwarded agent, push without force, set upstream, report SHA (no ssh-add)",
        ]
        if args.json:
            emit_json(runtime.out, payload)
            return 0
        out = runtime.out
        out.write(header_line(target) + "\n")
        out.write("push: dry run; pass --apply to push (owner-gated)\n")
        out.write("task: %s%s\nbranch: %s\nreason: %s\n" % (task, task_marker(task_selected), branch, reason))
        out.write("sync mode: %s; auth mode: %s\n" % (sync_mode, auth_mode))
        out.write("identity: %s (expected %s; match)\n" % (identity, expected_login))
        if warn_dirty:
            out.write("warning: %s\n" % warn_dirty)
        if payload.get("head"):
            out.write("HEAD: %s\n" % payload["head"][:12])
        out.write("dry-run push: ok (no ref created)\n")
        if auth_mode == "id_gh":
            out.write("next: with --apply the wrapper starts a throwaway ssh-agent, adds id_gh, verifies again, runs git push --dry-run then the real push without force, sets upstream and reports the SHA; never force, delete, tags, mirror or prune\n")
        else:
            out.write("next: with --apply the wrapper verifies via the forwarded agent (no ssh-add), runs git push --dry-run then the real push without force, sets upstream and reports the SHA; never force, delete, tags, mirror or prune\n")
        out.flush()
        return 0

    script = push_apply_script(
        git_dir=target.git_dir,
        worktree_root=target.worktree_root or "",
        task=task,
        branch=branch,
        key=target.key,
        expected_login=expected_login,
        auth_mode=auth_mode,
        sync_mode=sync_mode,
        allow_dirty=allow_dirty,
    )
    proc = run_script(runtime, target, script, timeout=900)
    recs = parse_records(proc.stdout)
    payload.update(
        {
            "status": first(recs, "status") or "pushed",
            "identity": first(recs, "identity") or identity,
            "head": first(recs, "head") or head,
            "sha": first(recs, "sha") or None,
            "remote_sha": first(recs, "remote_sha") or None,
            "verified": first(recs, "verified") == "1",
            "upstream": first(recs, "upstream") or None,
            "pushed": first(recs, "pushed") == "1",
            "warning": first(recs, "warn_dirty") or warn_dirty,
        }
    )
    if args.json:
        emit_json(runtime.out, payload)
        return 0
    out = runtime.out
    out.write(header_line(target) + "\n")
    out.write("push: applied (owner-gated)\n")
    out.write("task: %s%s\nbranch: %s\nreason: %s\n" % (task, task_marker(task_selected), branch, reason))
    out.write("sync mode: %s; auth mode: %s; identity: %s (expected %s)\n" % (sync_mode, auth_mode, payload["identity"], expected_login))
    if payload.get("warning"):
        out.write("warning: %s\n" % payload["warning"])
    out.write("pushed HEAD:refs/heads/%s -> %s\n" % (branch, payload.get("sha") or "?"))
    if payload.get("remote_sha"):
        out.write("remote refs/heads/%s: %s (verified=%s)\n" % (branch, payload["remote_sha"], "yes" if payload.get("verified") else "no"))
    if payload.get("upstream"):
        out.write("upstream: %s\n" % payload["upstream"])
    if auth_mode == "id_gh":
        out.write("throwaway ssh-agent stopped by the shell trap\n")
    out.flush()
    return 0


# ---------------------------------------------------------------------------
# send / bring (local side, SSH-only direct sync)
# ---------------------------------------------------------------------------


def _local_ref_for_send(runtime: Any, repo_root: Path, args: Any) -> str:
    if getattr(args, "ref", None) is not None:
        ref = validate_ref(args.ref, "--ref")
    else:
        proc = local_git(runtime, repo_root, ["symbolic-ref", "--short", "-q", "HEAD"])
        if proc.returncode != 0 or not (proc.stdout or "").strip():
            raise CliError(
                "send needs a local ref: HEAD is detached and --ref was not given",
                hint="pass --ref <branch or commit>, for example --ref main",
            )
        ref = (proc.stdout or "").strip()
    proc = local_git(runtime, repo_root, ["rev-parse", "--verify", "--quiet", "%s^{commit}" % ref])
    if proc.returncode != 0:
        raise CliError(
            "local ref %r was not found or is not a commit" % (ref,),
            hint="pass an existing branch or commit with --ref",
        )
    return ref


def send_command(args: Any, runtime: Any) -> int:
    target = resolve_target(runtime, args, allow_here=False)
    task, task_selected = resolve_task(args, runtime)
    repo_root = Path(runtime.repo_root)
    branch = _task_branch(target, task)
    if not target.address:
        raise CliError("send needs a configured remote address", hint="run it with --machine <id> from the laptop")
    ref = _local_ref_for_send(runtime, repo_root, args)
    sha = local_git_out(runtime, repo_root, ["rev-parse", "--verify", "%s^{commit}" % ref])
    url = scp_like_url(target.address, target.git_dir)
    refspec = "%s:refs/remotes/origin/%s" % (ref, branch)
    # Guard: send never updates the checked-out remote branch.
    if ":refs/heads/" in refspec or refspec.startswith("+") or refspec.startswith(":"):
        raise CliError("internal refusal: send only updates refs/remotes/origin/<task-branch>", hint="report this bug")
    payload = base_document(
        "send",
        target,
        apply=bool(args.apply),
        task=task,
        task_selected=task_selected,
        branch=branch,
        ref=ref,
        sha=sha,
        url=url,
        refspec=refspec,
        status="planned" if not args.apply else "sending",
    )
    if args.apply:
        proc = direct_git(runtime, repo_root, ["push", url, refspec], forward_agent=False, timeout=600)
        if proc.returncode != 0:
            raise git_failure(proc, "direct send to %s" % url, runtime)
        payload["status"] = "sent"
        payload["pushed"] = True
        payload["remote_ref"] = "refs/remotes/origin/%s" % branch
    else:
        payload["pushed"] = False
        payload["plan"] = ["git -C <local repo> push %s %s" % (url, refspec)]
    if args.json:
        emit_json(runtime.out, payload)
        return 0
    out = runtime.out
    out.write(header_line(target) + "\n")
    out.write("send: %s\n" % ("applied" if args.apply else "dry run; pass --apply to push"))
    out.write("task: %s%s\nbranch: %s\nlocal ref: %s (%s)\n" % (task, task_marker(task_selected), branch, ref, sha[:12]))
    out.write("remote ref: refs/remotes/origin/%s (never refs/heads; the checked-out task branch is not moved)\n" % branch)
    if args.apply:
        out.write("pushed to %s\n" % url)
        out.write("next: on the remote (or through the CLI) run `pull --task %s --apply`; it fast-forwards the task worktree from origin/%s\n" % (task, branch))
    else:
        out.write("plan: git -C <local repo> push %s %s\n" % (url, refspec))
        out.write("next: rerun with --apply to push the ref\n")
    out.flush()
    return 0


def bring_command(args: Any, runtime: Any) -> int:
    target = resolve_target(runtime, args, allow_here=False)
    task, task_selected = resolve_task(args, runtime)
    repo_root = Path(runtime.repo_root)
    branch = _task_branch(target, task)
    if not target.address:
        raise CliError("bring needs a configured remote address", hint="run it with --machine <id> from the laptop")
    url = scp_like_url(target.address, target.git_dir)
    local_ref = "refs/remotes/%s/%s" % (target.machine_id, branch)
    refspec = "refs/heads/%s:%s" % (branch, local_ref)
    existing = local_git(runtime, repo_root, ["rev-parse", "--verify", "--quiet", "%s^{commit}" % local_ref])
    existing_sha = (existing.stdout or "").strip() if existing.returncode == 0 else None
    payload = base_document(
        "bring",
        target,
        apply=bool(args.apply),
        task=task,
        task_selected=task_selected,
        branch=branch,
        url=url,
        refspec=refspec,
        local_ref=local_ref,
        status="planned" if not args.apply else "bringing",
        previous_sha=existing_sha or None,
    )
    if args.apply:
        proc = direct_git(runtime, repo_root, ["fetch", url, refspec], forward_agent=False, timeout=600)
        if proc.returncode != 0:
            raise git_failure(
                proc,
                "direct bring from %s" % url,
                runtime,
                hint="does the remote task branch exist? push it there first (remote `push --apply`, or send/bring workflow); this tool never merges or resets local branches",
            )
        sha_proc = local_git(runtime, repo_root, ["rev-parse", "--verify", "%s^{commit}" % local_ref])
        sha = (sha_proc.stdout or "").strip()
        payload["status"] = "brought"
        payload["sha"] = sha
        payload["fetched"] = True
    else:
        payload["fetched"] = False
        payload["plan"] = ["git -C <local repo> fetch %s %s" % (url, refspec)]
    if args.json:
        emit_json(runtime.out, payload)
        return 0
    out = runtime.out
    out.write(header_line(target) + "\n")
    out.write("bring: %s\n" % ("applied" if args.apply else "dry run; pass --apply to fetch"))
    out.write("task: %s%s\nbranch: %s\n" % (task, task_marker(task_selected), branch))
    out.write("local ref: %s\n" % local_ref)
    if existing_sha:
        out.write("previous local ref: %s\n" % existing_sha[:12])
    if args.apply:
        out.write("fetched remote refs/heads/%s -> %s at %s\n" % (branch, local_ref, (payload.get("sha") or "")[:12]))
        out.write("next: review with `git show %s` or diff it; no local branch was merged, reset or checked out\n" % local_ref)
    else:
        out.write("plan: git -C <local repo> fetch %s %s\n" % (url, refspec))
        out.write("next: rerun with --apply to fetch the remote task branch\n")
    out.flush()
    return 0


# ---------------------------------------------------------------------------
# cleanup
# ---------------------------------------------------------------------------


def cleanup_command(args: Any, runtime: Any) -> int:
    target = resolve_target(runtime, args, allow_here=False)
    remove_repo = bool(getattr(args, "remove_repo", False))
    discard_dirty = bool(getattr(args, "discard_dirty", False))
    apply = bool(args.apply)
    prefix = "fk-%s-" % target.machine_id
    script = cleanup_script(
        git_dir=target.git_dir,
        worktree_root=target.worktree_root or "~/Projects/factkeep-wt",
        machine_id=target.machine_id,
        state_dir=STATE_DIR_RAW,
        remove_repo=remove_repo,
        discard_dirty=discard_dirty,
        apply=apply,
    )
    active_before = read_active(runtime)
    proc = target.transport.run(script, timeout=1200)
    records = parse_records(proc.stdout)
    blockers = list(all_values(records, "blocker"))
    if proc.returncode != 0:
        err = remote_error_from(proc, runtime.home, target.address)
        if not blockers:
            blockers.append(err.message)
        elif "error: " in (proc.stderr or "") and err.message and err.message not in blockers:
            blockers.append(err.message)
    tmux_sessions = all_values(records, "tmux_session")
    worktrees: List[Dict[str, Any]] = []
    for value in all_values(records, "worktree"):
        parts = value.split("|", 4)
        if len(parts) < 5:
            parts += [""] * (5 - len(parts))
        path, branch_ref, state, dirty_count, in_progress = parts
        branch = branch_ref[len("refs/heads/"):] if branch_ref.startswith("refs/heads/") else branch_ref
        worktrees.append(
            {
                "path": path,
                "branch": branch or None,
                "state": state,
                "dirty_count": int(dirty_count or "0"),
                "in_progress": in_progress or None,
            }
        )
    active_cleared = False
    active_clear_warning: Optional[str] = None
    if apply and proc.returncode == 0 and not blockers:
        if active_before and active_before.get("machine") == target.machine_id:
            try:
                clear_active(runtime)
                active_cleared = True
            except CliError as exc:
                active_clear_warning = "could not clear the local active state: %s" % exc.message
    warnings: List[str] = []
    if discard_dirty:
        warnings.append(
            "--discard-dirty is set: dirty worktrees are force-removed and uncommitted work is lost; commits and branches are lost if --remove-repo is also set"
        )
    repo_exists = first(records, "repo_exists") == "1"
    if not remove_repo and repo_exists:
        warnings.append("bare repository kept at %s; pass --remove-repo to remove it too" % target.git_dir)
    if records.get("state_dir_exists", ["0"])[0] == "0":
        warnings.append("no remote state directory was present at %s" % STATE_DIR_RAW)
    if active_clear_warning:
        warnings.append(active_clear_warning)
    payload = base_document(
        "cleanup",
        target,
        apply=apply,
        ok=proc.returncode == 0 and not blockers,
        prefix=prefix,
        tmux_prefix=prefix,
        tmux_sessions=tmux_sessions,
        tmux_killed=all_values(records, "tmux_killed"),
        worktrees=worktrees,
        worktrees_removed=all_values(records, "worktree_removed"),
        worktrees_discarded=all_values(records, "worktree_discarded"),
        prune=first(records, "pruned") == "1",
        state_dir=STATE_DIR_RAW,
        state_dir_removed=first(records, "state_removed") or None,
        repo_exists=repo_exists,
        repo_removed=first(records, "repo_removed") or None,
        remove_repo=remove_repo,
        discard_dirty=discard_dirty,
        status=first(records, "status") or ("cleaned" if proc.returncode == 0 else "blocked"),
        blockers=blockers,
        warnings=warnings,
        active_cleared=active_cleared,
    )
    if args.json:
        emit_json(runtime.out, payload)
        return 0 if payload["ok"] else 1
    out = runtime.out
    out.write(header_line(target) + "\n")
    out.write("cleanup: %s\n" % ("apply" if apply else "dry run; pass --apply to remove"))
    out.write("tmux prefix: %s (only sessions with this exact prefix are touched; never pkill/killall/patterns)\n" % prefix)
    out.write("tmux sessions: %s\n" % (", ".join(tmux_sessions) if tmux_sessions else "(none)"))
    out.write("worktrees: %s\n" % (", ".join("%s [%s]" % (wt["path"], wt["state"]) for wt in worktrees) if worktrees else "(none)"))
    out.write("state dir: %s%s\n" % (STATE_DIR_RAW, " (exists)" if records.get("state_dir_exists", ["0"])[0] == "1" else " (absent)"))
    out.write("bare repository: %s (%s)\n" % (target.git_dir, "remove" if remove_repo else "keep"))
    if apply:
        for item in payload["tmux_killed"]:
            out.write("  killed tmux session %s\n" % item)
        for item in payload["worktrees_removed"]:
            out.write("  removed worktree %s\n" % item)
        for item in payload["worktrees_discarded"]:
            out.write("  discarded uncommitted changes in %s\n" % item)
        if payload["prune"]:
            out.write("  pruned worktree metadata\n")
        if payload["state_dir_removed"]:
            out.write("  removed state dir %s\n" % payload["state_dir_removed"])
        if payload["repo_removed"]:
            out.write("  removed bare repository %s\n" % payload["repo_removed"])
        if payload.get("active_cleared"):
            out.write("  cleared local active state for this machine\n")
        if not payload["tmux_killed"] and not payload["worktrees_removed"] and not payload["state_dir_removed"] and not payload["repo_removed"]:
            out.write("nothing was removed\n")
    else:
        out.write("plan: kill %d fk-%s-* tmux session(s), remove %d clean worktree(s), prune, remove the state dir%s\n" % (
            len(tmux_sessions),
            target.machine_id,
            len(worktrees),
            ", remove the bare repository" if remove_repo else "",
        ))
    if warnings:
        out.write("warnings:\n")
        for warning in warnings:
            out.write("  - %s\n" % warning)
    if blockers:
        out.write("blockers:\n")
        for blocker in blockers:
            out.write("  - %s\n" % blocker)
        out.write("next: commit/stash or use --discard-dirty (losing uncommitted work), then rerun; nothing was removed\n")
    elif not apply:
        out.write("next: rerun with --apply to clean up\n")
    out.flush()
    return 0 if payload["ok"] else 1
