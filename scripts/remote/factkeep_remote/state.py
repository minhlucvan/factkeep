"""Local active-state file for the venv-like activate/deactivate lifecycle.

The state is local only: ``<state_dir>/active.json`` (dir 0700, file 0600),
holding ``{machine, task, branch, worktree, agent, activated_at}``. The state
directory defaults to ``~/.local/state/factkeep/remote-dev`` and can be
overridden with ``FACTKEEP_REMOTE_STATE_DIR`` (environment, or the repo .env).
"""

from __future__ import annotations

import json
import os
from datetime import datetime, timezone
from pathlib import Path
from typing import Any, Dict, Optional

from .common import CliError, atomic_write_text

ACTIVE_NAME = "active.json"
STATE_DIR_ENV = "FACTKEEP_REMOTE_STATE_DIR"


def _configured_state_dir(runtime: Any) -> Optional[str]:
    raw = (runtime.env or {}).get(STATE_DIR_ENV)
    if raw is not None and str(raw).strip():
        return str(raw).strip()
    # Also honor the key when it lives in the repo .env (parsing only that file).
    try:
        from .config import parse_env_file

        path = Path(getattr(runtime, "repo_root", Path(runtime.cwd))) / ".env"
        if path.exists():
            values = parse_env_file(path)
            value = values.get(STATE_DIR_ENV)
            if value is not None and value.strip():
                return value.strip()
    except Exception:
        pass
    return None


def state_dir(runtime: Any) -> Path:
    raw = _configured_state_dir(runtime)
    if raw is None:
        return Path(runtime.home) / ".local" / "state" / "factkeep" / "remote-dev"
    if raw == "~" or raw.startswith("~/"):
        return Path(runtime.home).joinpath(raw[2:] if raw.startswith("~/") else "")
    path = Path(raw)
    if not path.is_absolute():
        path = (Path(runtime.cwd) / path).resolve()
    return path


def active_path(runtime: Any) -> Path:
    return state_dir(runtime) / ACTIVE_NAME


def read_active(runtime: Any) -> Optional[Dict[str, Any]]:
    """Read the active state; missing or unreadable/corrupt states are treated as absent."""
    path = active_path(runtime)
    try:
        text = path.read_text(encoding="utf-8")
    except (FileNotFoundError, OSError):
        return None
    try:
        data = json.loads(text)
    except Exception:
        return None
    if not isinstance(data, dict):
        return None
    if not isinstance(data.get("machine"), str) or not data.get("machine"):
        return None
    if not isinstance(data.get("task"), str) or not data.get("task"):
        return None
    return data


def active_preview(machine: str, task: str, branch: str, worktree: str, agent: Optional[str]) -> Dict[str, Any]:
    return {
        "machine": machine,
        "task": task,
        "branch": branch,
        "worktree": worktree,
        "agent": agent,
        "activated_at": None,
    }


def write_active(
    runtime: Any,
    *,
    machine: str,
    task: str,
    branch: str,
    worktree: str,
    agent: Optional[str],
) -> Dict[str, Any]:
    """Write the active state atomically (0700 dir, 0600 file); never stores addresses/secrets."""
    state = {
        "machine": machine,
        "task": task,
        "branch": branch,
        "worktree": worktree,
        "agent": agent,
        "activated_at": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    }
    path = active_path(runtime)
    try:
        path.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
        if path.parent.exists():
            os.chmod(path.parent, 0o700)
        atomic_write_text(path, json.dumps(state, indent=2, ensure_ascii=False) + "\n", mode=0o600, preserve_mode=False)
        os.chmod(path, 0o600)
    except CliError as exc:
        message = exc.message.replace(str(runtime.home), "~")
        hint = (exc.hint or "").replace(str(runtime.home), "~")
        raise CliError(
            "could not write active state %s: %s" % (runtime.display_path(path), message),
            hint=hint or "check that the state directory is writable (FACTKEEP_REMOTE_STATE_DIR or ~/.local/state); nothing was activated",
        )
    except OSError as exc:
        raise CliError(
            "could not write active state %s: %s" % (runtime.display_path(path), exc.strerror or exc),
            hint="check that the state directory is writable (FACTKEEP_REMOTE_STATE_DIR or ~/.local/state); nothing was activated",
        )
    return state


def clear_active(runtime: Any) -> Dict[str, Any]:
    """Remove the active state file; returns what was found and whether the file was removed."""
    path = active_path(runtime)
    previous = read_active(runtime)
    existed = path.exists()
    try:
        if existed:
            path.unlink()
    except OSError as exc:
        raise CliError(
            "could not clear active state %s: %s" % (runtime.display_path(path), exc.strerror or exc),
            hint="check the permissions of the state directory (FACTKEEP_REMOTE_STATE_DIR or ~/.local/state), then retry",
        )
    return {"previous": previous, "existed": existed, "removed": existed and not path.exists()}


def active_display(runtime: Any, state: Optional[Dict[str, Any]]) -> Optional[str]:
    if not state:
        return None
    parts = ["machine=%s" % state.get("machine"), "task=%s" % state.get("task")]
    if state.get("branch"):
        parts.append("branch=%s" % state.get("branch"))
    if state.get("agent"):
        parts.append("agent=%s" % state.get("agent"))
    if state.get("activated_at"):
        parts.append("activated_at=%s" % state.get("activated_at"))
    return " ".join(parts)
