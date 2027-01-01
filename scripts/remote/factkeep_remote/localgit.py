"""Local git invocations, including direct (SSH-only) push/fetch transport."""

from __future__ import annotations

from pathlib import Path
from typing import Any, Dict, List, Mapping, Optional, Sequence

from .common import Proc, RemoteError, redact_url, sanitize_text
from .transport import ssh_command_string


def local_git(
    runtime: Any,
    repo_root: Path,
    args: Sequence[str],
    *,
    timeout: float = 120,
    env_extra: Optional[Mapping[str, str]] = None,
) -> Proc:
    env: Dict[str, str] = dict(runtime.env)
    if env_extra:
        env.update(env_extra)
    return runtime.runner(["git", "-C", str(repo_root), *args], env=env, timeout=timeout)


def local_git_out(runtime: Any, repo_root: Path, args: Sequence[str], **kwargs: Any) -> str:
    proc = local_git(runtime, repo_root, args, **kwargs)
    return (proc.stdout or "").strip()


def direct_git(
    runtime: Any,
    repo_root: Path,
    args: Sequence[str],
    *,
    forward_agent: bool = False,
    timeout: float = 600,
    env_extra: Optional[Mapping[str, str]] = None,
) -> Proc:
    """Run a local git command that talks to ``<address>:<git_dir>`` via SSH.

    SSH options come from ``GIT_SSH_COMMAND`` (taking precedence over any local
    core.sshCommand); the scp-like URL and refspec are explicit argv entries.
    """
    env: Dict[str, str] = dict(runtime.env)
    env["GIT_SSH_COMMAND"] = ssh_command_string(forward_agent)
    if env_extra:
        env.update(env_extra)
    return runtime.runner(["git", "-C", str(repo_root), *args], env=env, timeout=timeout)


def scp_like_url(address: str, git_dir: str) -> str:
    """Build the direct SSH git URL ``<address>:<git_dir>`` (a single argv token)."""
    return "%s:%s" % (address, git_dir)


def git_failure(proc: Proc, action: str, runtime: Any, *, hint: Optional[str] = None) -> RemoteError:
    text = sanitize_text((proc.stderr or "") + "\n" + (proc.stdout or ""), getattr(runtime, "home", None), 600)
    message = "%s failed: %s" % (action, text or ("git exited %s" % proc.returncode))
    combined = (proc.stderr or "") + "\n" + (proc.stdout or "")
    if hint is None:
        if "non-fast-forward" in combined or "fetch first" in combined or "rejected" in combined:
            hint = "the remote ref is not an ancestor; fetch/reconcile yourself on a branch; this tool never forces or deletes"
        elif "Permission denied" in combined or "publickey" in combined:
            hint = "SSH authentication to the machine failed; check local SSH config/agent for the address in .env"
        elif "Host key verification failed" in combined:
            hint = "the host key is unknown or changed; verify it yourself in a terminal and update known_hosts"
        elif "does not appear to be a git repository" in combined or "Could not read from remote repository" in combined:
            hint = "is the remote bare repository bootstrapped? run bootstrap --apply, or check git_dir in .env"
    return RemoteError(message, hint=hint, stdout=proc.stdout, stderr=proc.stderr)
