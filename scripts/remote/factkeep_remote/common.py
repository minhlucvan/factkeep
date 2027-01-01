"""Shared helpers for the Factkeep remote-development CLI.

The CLI never uses a shell for local commands and never interpolates a value
into a remote script without quoting it through :func:`q` (``shlex.quote``).
Every expected failure carries a message and, where useful, a next step.
"""

from __future__ import annotations

import json
import os
import re
import shlex
import subprocess
import tempfile
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Dict, List, Mapping, Optional, Sequence, Tuple

#: Machine identifiers are concrete SSH alias names: kebab-case, no dots, ``@``, ``_``, or slashes.
MACHINE_ID_RE = re.compile(r"^[a-z][a-z0-9-]{1,31}$")
#: Task slugs are used as one path segment, one branch section and one tmux name section.
TASK_RE = re.compile(r"^[a-z0-9][a-z0-9-]{0,31}$")
#: Branch and ref names accepted on the command line (also checked by git before use).
BRANCH_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._/-]{0,199}$")
REF_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._/@^~{}-]{0,199}$")
SLUG_RE = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$")
#: SSH destination: user@host[:port] or user@[ipv6]; no whitespace, list separators or shell metacharacters.
ADDRESS_RE = re.compile(r"^[A-Za-z0-9._@%+\[\]:-]+$")

#: Disk guard defaults in GiB; bootstrap fails below fail and warns below warn.
DEFAULT_DISK_FAIL_GIB = 25
DEFAULT_DISK_WARN_GIB = 40

#: Maximum bytes of command output kept for ``run`` and ``agent logs``.
OUTPUT_TAIL_BYTES = 20000


class CliError(Exception):
    """An expected failure with a message for the owner and an optional next step."""

    def __init__(self, message: str, hint: Optional[str] = None, code: int = 1) -> None:
        super().__init__(message)
        self.message = message
        self.hint = hint
        self.code = code


class UsageError(CliError):
    """A command-line usage problem (exit code 2)."""

    def __init__(self, message: str, hint: Optional[str] = None) -> None:
        super().__init__(message, hint=hint, code=2)


class RemoteError(CliError):
    """A remote script failed or reported a blocker."""

    def __init__(self, message: str, hint: Optional[str] = None, stdout: str = "", stderr: str = "") -> None:
        super().__init__(message, hint=hint, code=1)
        self.stdout = stdout
        self.stderr = stderr


@dataclass
class Proc:
    """The result of one local or SSH command invocation."""

    argv: List[str]
    returncode: int
    stdout: str = ""
    stderr: str = ""


Runner = Any  # Callable[..., Proc]; kept loose so tests can inject simple fakes.


def q(value: Any) -> str:
    """Quote one value as a single shell word for embedding in a remote script."""
    return shlex.quote(str(value))


def run_argv(
    argv: Sequence[str],
    *,
    input_text: Optional[str] = None,
    timeout: Optional[float] = None,
    cwd: Optional[Path] = None,
    env: Optional[Mapping[str, str]] = None,
    capture: bool = True,
) -> Proc:
    """Run an explicit argv locally without a shell.

    ``capture=False`` inherits stdio for interactive attach/follow commands.
    Expected failures (missing binary, timeout) are returned as a ``Proc`` with
    a useful return code instead of raising.
    """
    command = [str(part) for part in argv]
    kwargs: Dict[str, Any] = {
        "shell": False,
        "cwd": str(cwd) if cwd is not None else None,
        "env": dict(env) if env is not None else None,
    }
    if capture:
        kwargs.update(
            {
                "input": input_text,
                "stdout": subprocess.PIPE,
                "stderr": subprocess.PIPE,
                "text": True,
                "encoding": "utf-8",
                "errors": "replace",
                "timeout": timeout,
            }
        )
    try:
        proc = subprocess.run(command, **kwargs)
    except FileNotFoundError:
        return Proc(command, 127, "", "command not found: %s" % command[0])
    except subprocess.TimeoutExpired as exc:
        out = exc.stdout or ""
        err = exc.stderr or ""
        if isinstance(out, bytes):
            out = out.decode("utf-8", "replace")
        if isinstance(err, bytes):
            err = err.decode("utf-8", "replace")
        return Proc(command, 124, out, err + "\ntimed out after %s seconds" % timeout)
    out = proc.stdout if capture else ""
    err = proc.stderr if capture else ""
    return Proc(command, int(proc.returncode), out or "", err or "")


def decode(data: Any) -> str:
    if isinstance(data, bytes):
        return data.decode("utf-8", "replace")
    return data or ""


def validate_machine_id(value: str, what: str = "machine ID") -> str:
    """Validate a machine identifier and return it unchanged."""
    if not isinstance(value, str) or not MACHINE_ID_RE.match(value):
        raise CliError(
            "%s %r is not valid: use lowercase kebab-case letters and digits, 2-32 characters, starting with a letter" % (what, value),
            hint="for example `build-1`; identifiers cannot contain dots, `@`, `_` or `/`",
            code=2 if what == "machine ID" else 1,
        )
    if value == "local" or value.startswith("ssh-"):
        raise CliError(
            "%s %r is reserved" % (what, value),
            hint="`local` and names starting with `ssh-` are reserved by the protocol; choose another identifier",
            code=2 if what == "machine ID" else 1,
        )
    return value


def validate_task(value: str) -> str:
    """Validate a task slug (one safe path, branch and tmux name segment)."""
    if not isinstance(value, str) or not TASK_RE.match(value):
        raise UsageError(
            "task %r is not valid: use lowercase letters, digits and hyphens, starting with a letter or digit, at most 32 characters" % (value,),
            hint="for example `fix-123`",
        )
    return value


def validate_branch(value: str, what: str = "branch") -> str:
    """Validate a branch name; usage errors for malformed input."""
    if not isinstance(value, str) or not BRANCH_RE.match(value):
        raise UsageError(
            "%s %r is not valid: use letters, digits and `._/-`, starting with a letter or digit" % (what, value),
            hint="for example `main` or `rd/build-1/fix-123`",
        )
    if ".." in value or "//" in value or value.endswith("/") or value.endswith(".") or value.endswith(".lock"):
        raise UsageError(
            "%s %r is not a safe git branch name" % (what, value),
            hint="avoid `..`, `//`, a trailing `/`, `.` or `.lock`",
        )
    return value


def validate_ref(value: str, what: str = "ref") -> str:
    """Validate a local ref or revision passed to git as an argument."""
    if not isinstance(value, str) or not REF_RE.match(value):
        raise UsageError(
            "%s %r is not valid: use a branch, remote-tracking ref, tag or commit SHA" % (what, value),
            hint="for example `origin/main` or `main`",
        )
    if ".." in value or value.startswith("-") or value.endswith("/") or value.endswith(".lock"):
        raise UsageError(
            "%s %r is not a safe git ref" % (what, value),
            hint="avoid `..`, a leading `-` and a trailing `/`",
        )
    return value


def validate_remote_path(value: str, what: str = "path") -> str:
    """Validate a remote path used in config, scripts or git urls.

    Paths must be absolute or use the ``~/`` home shorthand. Spaces and ``@``
    are allowed (the remote home may contain ``@``), and every use is quoted.
    """
    if not isinstance(value, str) or not value.strip():
        raise CliError("%s is empty" % what, hint="use an absolute path or a `~/...` path in .env", code=2)
    if value != value.strip():
        raise CliError("%s %r has leading or trailing whitespace" % (what, value), hint="remove the whitespace around the path", code=2)
    if any(ord(ch) < 0x20 or ord(ch) == 0x7F for ch in value):
        raise CliError("%s %r contains a control character" % (what, value), hint="use a plain path without newlines or tabs", code=2)
    if not (value == "~" or value.startswith("~/") or value.startswith("/")):
        raise CliError(
            "%s %r must be absolute or start with `~/`" % (what, value),
            hint="for example `~/Projects/factkeep.git` or `/srv/factkeep.git`",
            code=2,
        )
    segments = value.split("/")
    if any(segment == ".." for segment in segments):
        raise CliError("%s %r may not contain `..`" % (what, value), hint="use a clean path inside the remote home or an absolute path", code=2)
    for bad in ('"', "$", "`", "\\"):
        if bad in value:
            raise CliError(
                "%s %r contains %r, which is not supported in a remote path" % (what, value, bad),
                hint="rename the path or choose another location; values are quoted as data",
                code=2,
            )
    return value


def validate_address(value: str) -> str:
    """Validate an SSH destination ``user@host`` and return it unchanged."""
    if not isinstance(value, str) or not value:
        raise CliError("machine address is empty", hint="set an address such as `owner@build-1.example.invalid` in .env", code=2)
    if value.startswith("-"):
        raise CliError("machine address %r starts with `-`" % (value,), hint="use `user@host`; values are not SSH options", code=2)
    if not ADDRESS_RE.match(value) or "@" not in value:
        raise CliError(
            "machine address %r is not valid" % (value,),
            hint="use `user@host` (letters, digits and `._@%+[]:-` only), for example `owner@build-1.example.invalid`",
            code=2,
        )
    user, host = value.rsplit("@", 1)
    if not user or not host or host.startswith("-"):
        raise CliError(
            "machine address %r needs a non-empty user and host" % (value,),
            hint="use `user@host`, for example `owner@build-1.example.invalid`",
            code=2,
        )
    return value


def parse_address(value: str) -> Tuple[str, str]:
    """Split a validated ``user@host`` address into ``(user, host)``."""
    validate_address(value)
    user, host = value.rsplit("@", 1)
    return user, host


def parse_slug_from_url(url: str) -> Optional[str]:
    """Derive ``owner/repo`` from a GitHub remote URL, or return ``None``."""
    if not url:
        return None
    text = url.strip()
    path: Optional[str] = None
    scp = re.match(r"^[^@/\s]+@github\.com:(.+)$", text)
    if scp:
        path = scp.group(1)
    else:
        candidate = text
        if candidate.startswith("ssh://") or candidate.startswith("git://") or candidate.startswith("http://") or candidate.startswith("https://"):
            from urllib.parse import urlsplit

            parts = urlsplit(candidate)
            host = (parts.hostname or "").lower()
            if host != "github.com":
                return None
            path = parts.path.lstrip("/")
        else:
            return None
    if path is None:
        return None
    path = path.rstrip("/")
    if path.endswith(".git"):
        path = path[:-4]
    parts = [part for part in path.split("/") if part]
    if len(parts) != 2:
        return None
    slug = "%s/%s" % (parts[0], parts[1])
    if not SLUG_RE.match(slug) or ".." in slug:
        return None
    return slug


def validate_slug(value: str) -> str:
    if not isinstance(value, str) or not SLUG_RE.match(value) or ".." in value:
        raise CliError(
            "repository slug %r is not valid" % (value,),
            hint="use `owner/repo`, for example `owner/factkeep`",
            code=2,
        )
    return value


def redact_url(url: str) -> str:
    """Remove credentials from a URL before printing it; scp-like URLs pass through."""
    if not url:
        return url
    if "://" not in url:
        return url
    try:
        from urllib.parse import urlsplit, urlunsplit

        parts = urlsplit(url)
        if parts.username or parts.password:
            host = parts.hostname or ""
            if parts.port:
                host = "%s:%s" % (host, parts.port)
            return urlunsplit((parts.scheme, "***@" + host, parts.path, parts.query, parts.fragment))
    except Exception:
        pass
    return url


def normalize_display_path(text: str, home: Optional[Path]) -> str:
    """Replace a local home prefix in output text with ``~``."""
    if not text or home is None:
        return text
    home_text = str(home)
    if not home_text or home_text == "/":
        return text
    if text == home_text:
        return "~"
    if text.startswith(home_text + "/"):
        return "~" + text[len(home_text):]
    return text


def sanitize_text(text: str, home: Optional[Path] = None, limit: int = 4000) -> str:
    """Bound and redact a command output/error snippet for display."""
    cleaned = redact_url(text or "")
    if home is not None:
        cleaned = normalize_display_path(cleaned, home)
    cleaned = cleaned.strip()
    if len(cleaned) > limit:
        cleaned = cleaned[:limit] + "\n... (truncated)"
    return cleaned


def tail_text(text: str, limit: int = 20) -> str:
    lines = (text or "").strip().splitlines()
    return "\n".join(lines[-limit:])


def json_text(data: Any) -> str:
    return json.dumps(data, indent=2, ensure_ascii=False, sort_keys=False) + "\n"


def atomic_write_text(path: Path, text: str, mode: int = 0o600, preserve_mode: bool = True) -> None:
    """Write text atomically to ``path``, preserving an existing file's mode when asked."""
    path = Path(path)
    if path.is_dir():
        raise CliError("cannot write %s: it is a directory" % path, hint="remove or rename the directory and retry")
    actual_mode = mode
    if preserve_mode and path.exists() and not path.is_symlink():
        try:
            actual_mode = path.stat().st_mode & 0o777
        except OSError:
            actual_mode = mode
    handle = None
    temp_name = None
    try:
        handle, temp_name = tempfile.mkstemp(prefix=".%s." % path.name, dir=str(path.parent))
        with os.fdopen(handle, "w", encoding="utf-8", newline="") as stream:
            stream.write(text)
            stream.flush()
            os.fsync(stream.fileno())
        handle = None
        os.chmod(temp_name, actual_mode)
        os.replace(temp_name, str(path))
        temp_name = None
    except OSError as exc:
        raise CliError(
            "could not write %s: %s" % (path, exc.strerror or exc),
            hint="check that the directory exists and is writable by you (chmod/chown or fix a read-only home); nothing was changed by this write",
        )
    finally:
        if handle is not None:
            try:
                os.close(handle)
            except OSError:
                pass
        if temp_name is not None:
            try:
                os.unlink(temp_name)
            except OSError:
                pass


def read_text(path: Path) -> Optional[str]:
    try:
        return Path(path).read_text(encoding="utf-8")
    except FileNotFoundError:
        return None
    except OSError as exc:
        raise CliError("cannot read %s: %s" % (path, exc), hint="check the file permissions and retry")


def home_from_env(env: Mapping[str, str]) -> Path:
    raw = env.get("HOME") if env else None
    if raw:
        return Path(raw)
    return Path.home()


def local_username(env: Mapping[str, str]) -> str:
    for key in ("USER", "LOGNAME"):
        value = (env or {}).get(key)
        if value:
            return value
    try:
        import getpass

        return getpass.getuser()
    except Exception:
        return "user"


def disk_guard(free_kib: int, fail_gib: int, warn_gib: int) -> str:
    free_gib = free_kib / (1024.0 * 1024.0)
    if free_gib < fail_gib:
        return "fail"
    if free_gib < warn_gib:
        return "warn"
    return "ok"
