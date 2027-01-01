"""Local SSH alias setup and conflict detection.

``setup --apply`` writes a regenerated managed file at
``~/.config/factkeep/remote-dev/ssh_config`` with one concrete ``Host <id>``
block per configured machine (no IdentityFile), and ensures the user's
``~/.ssh/config`` contains a top-level ``Include`` of that file. Existing
``Host <id>`` resolutions are compared with ``ssh -G <id>``; a differing
hostname/user is a conflict (blocker), never silently shadowed.
"""

from __future__ import annotations

import fnmatch
import os
import shlex
import shutil
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Dict, List, Mapping, Optional, Sequence, Tuple

from .common import (
    CliError,
    Proc,
    atomic_write_text,
    local_username,
    normalize_display_path,
    parse_address,
    read_text,
    sanitize_text,
)
from .transport import Target

MANAGED_SUBDIR = (".config", "factkeep", "remote-dev")
MANAGED_NAME = "ssh_config"
BACKUP_SUFFIX = ".factkeep-remote-dev.bak"
INCLUDE_COMMENT = "# Factkeep remote-dev SSH aliases (managed include; see scripts/remote/README.md)"


def managed_config_path(home: Path) -> Path:
    return Path(home).joinpath(*MANAGED_SUBDIR, MANAGED_NAME)


def user_ssh_config_path(home: Path) -> Path:
    return Path(home) / ".ssh" / "config"


def backup_path_for(config_path: Path) -> Path:
    return config_path.with_name(config_path.name + BACKUP_SUFFIX)


def render_managed(machines: Sequence[Any]) -> str:
    lines: List[str] = [
        "# Managed by Factkeep remote-dev. Generated from .env by `remote.py setup --apply`.",
        "# Do not edit by hand; rerun setup after changing the machine list.",
        "# One concrete Host block per machine; no identity key is set.",
        "",
    ]
    for machine in machines:
        user, host = parse_address(machine.address)
        lines.extend(
            [
                "Host %s" % machine.id,
                "    HostName %s" % host,
                "    User %s" % user,
                "    ServerAliveInterval 30",
                "    ServerAliveCountMax 4",
                "",
            ]
        )
    return "\n".join(lines)


def _include_target(managed: Path, home: Path) -> Tuple[str, bool]:
    """Return the path shown in the Include line and whether it needs quotes.

    ``~/.config/...`` is used when the expanded home path has no whitespace or
    quotes; otherwise the absolute path is quoted so OpenSSH tokenises it as one
    argument (an unquoted ``~`` expansion could otherwise split a home with spaces).
    """
    managed = Path(managed)
    home = Path(home)
    try:
        relative = managed.relative_to(home)
        shown = "~/" + relative.as_posix()
        expanded = str(managed)
    except ValueError:
        shown = str(managed)
        expanded = str(managed)
    needs_quotes = any(ch.isspace() or ch in ('"', "#") for ch in expanded) or any(
        ch in ('"', "#") for ch in shown
    )
    if needs_quotes:
        expanded = str(managed)
        return expanded, True
    return shown, False


def include_line(home: Path, managed: Optional[Path] = None) -> str:
    target = Path(managed) if managed is not None else managed_config_path(home)
    shown, needs_quotes = _include_target(target, Path(home))
    if needs_quotes:
        return 'Include "%s"' % shown.replace('"', '\\"')
    return "Include %s" % shown


def _split_config_line(line: str) -> Optional[List[str]]:
    stripped = line.strip()
    if not stripped or stripped.startswith("#"):
        return None
    try:
        tokens = shlex.split(stripped, comments=True)
    except ValueError:
        tokens = stripped.split()
    return tokens or None


def _expand_include_token(token: str, home: Path) -> List[Path]:
    candidates: List[Path] = []
    text = token.strip().strip('"')
    if not text:
        return candidates
    if text == "~" or text.startswith("~/"):
        candidates.append(Path(home).joinpath(text[2:] if text.startswith("~/") else ""))
    elif text.startswith("/"):
        candidates.append(Path(text))
    else:
        # OpenSSH resolves a relative Include from the user's home (and some builds
        # from ~/.ssh); accept either interpretation when looking for our file.
        candidates.append(Path(home) / text)
        candidates.append(Path(home) / ".ssh" / text)
    return candidates


def _same_path(left: Path, right: Path) -> bool:
    try:
        return os.path.normpath(str(left)) == os.path.normpath(str(right))
    except Exception:
        return False


def has_top_level_include(text: str, managed: Path, home: Path) -> bool:
    """True when ``text`` has a top-level Include of the managed file (before any Host/Match)."""
    managed = Path(managed)
    for line in (text or "").splitlines():
        tokens = _split_config_line(line)
        if not tokens:
            continue
        keyword = tokens[0].lower()
        if keyword in ("host", "match"):
            return False
        if keyword == "include":
            for token in tokens[1:]:
                for candidate in _expand_include_token(token, Path(home)):
                    if _same_path(candidate, managed):
                        return True
    return False


def insert_top_level_include(text: str, line: str) -> str:
    """Insert the Include block before the first Host/Match, preserving all existing content."""
    text = text or ""
    lines = text.splitlines(keepends=True)
    insert_at = len(lines)
    for index, raw in enumerate(lines):
        tokens = _split_config_line(raw)
        if tokens and tokens[0].lower() in ("host", "match"):
            insert_at = index
            break
    block = "%s\n%s\n" % (INCLUDE_COMMENT, line)
    prefix = "".join(lines[:insert_at])
    suffix = "".join(lines[insert_at:])
    if prefix:
        if not prefix.endswith("\n"):
            prefix += "\n"
        if not prefix.endswith("\n\n"):
            block = "\n" + block
    if suffix:
        block = block + "\n"
    return prefix + block + suffix


def _host_pattern_matches(pattern: str, name: str) -> bool:
    return fnmatch.fnmatchcase(name, pattern)


def _host_line_matches(patterns: Sequence[str], name: str) -> bool:
    positive = False
    for pattern in patterns:
        if pattern.startswith("!"):
            if _host_pattern_matches(pattern[1:], name):
                return False
        elif _host_pattern_matches(pattern, name):
            positive = True
    return positive


@dataclass
class UserAlias:
    hostname: Optional[str] = None
    user: Optional[str] = None
    exact_blocks: int = 0
    matching_blocks: int = 0


def evaluate_user_alias(text: str, machine_id: str) -> UserAlias:
    """Evaluate HostName/User for ``machine_id`` from user SSH config text.

    This is a deliberately small evaluator for the two fields the conflict
    detection compares. ``Match`` blocks and Include files are ignored here;
    ``ssh -G`` covers resolution for configs without our managed Include.
    """
    result = UserAlias()
    section = "global"
    matches = False
    for raw in (text or "").splitlines():
        tokens = _split_config_line(raw)
        if not tokens:
            continue
        keyword = tokens[0].lower()
        if keyword == "host":
            section = "host"
            patterns = tokens[1:]
            exact = any(pattern == machine_id for pattern in patterns if not pattern.startswith("!"))
            matches = _host_line_matches(patterns, machine_id)
            if exact:
                result.exact_blocks += 1
            if matches:
                result.matching_blocks += 1
            continue
        if keyword == "match":
            section = "match"
            matches = False
            continue
        if keyword not in ("hostname", "user"):
            continue
        if section == "match":
            continue
        if section == "host" and not matches:
            continue
        if len(tokens) < 2:
            continue
        value = tokens[1]
        if keyword == "hostname" and result.hostname is None:
            result.hostname = value
        elif keyword == "user" and result.user is None:
            result.user = value
    return result


def parse_ssh_g(stdout: str) -> Dict[str, str]:
    values: Dict[str, str] = {}
    for line in (stdout or "").splitlines():
        stripped = line.strip()
        if not stripped:
            continue
        parts = stripped.split(None, 1)
        if len(parts) == 2:
            key = parts[0].lower()
            if key not in values:
                values[key] = parts[1].strip()
    return values


def run_ssh_g(runtime: Any, machine_id: str) -> Proc:
    return runtime.runner(["ssh", "-G", machine_id], env=runtime.env, timeout=15)


def managed_block_matches(text: Optional[str], machine_id: str, hostname: str, user: str) -> bool:
    if not text:
        return False
    current: Optional[str] = None
    blocks: Dict[str, Dict[str, str]] = {}
    for raw in text.splitlines():
        tokens = _split_config_line(raw)
        if not tokens:
            continue
        keyword = tokens[0].lower()
        if keyword in ("host", "match"):
            current = tokens[1] if keyword == "host" and len(tokens) >= 2 else None
            if current is not None:
                blocks.setdefault(current, {})
            continue
        if current is None or len(tokens) < 2:
            continue
        if keyword in ("hostname", "user") and keyword not in blocks[current]:
            blocks[current][keyword] = tokens[1]
    block = blocks.get(machine_id)
    if not block:
        return False
    return (
        block.get("hostname", "").casefold() == hostname.casefold()
        and block.get("user", "") == user
    )


@dataclass
class AliasState:
    machine_id: str
    address: str
    hostname: str
    user: str
    state: str  # configured | missing | conflict
    detail: str = ""
    ssh_g: Dict[str, str] = field(default_factory=dict)
    ssh_g_error: Optional[str] = None


def _conflict_from_user_alias(evaluation: UserAlias, machine_id: str, expected_host: str, expected_user: str, local_user: str) -> bool:
    host = evaluation.hostname or machine_id
    user = evaluation.user or local_user
    explicit = evaluation.hostname is not None or evaluation.user is not None
    if not explicit:
        return False
    return host.casefold() != expected_host.casefold() or user != expected_user


def check_alias(runtime: Any, machine: Any, managed_text: Optional[str], user_text: Optional[str]) -> AliasState:
    """Compute one machine's alias state using local reads and ``ssh -G``."""
    try:
        expected_user, expected_host = parse_address(machine.address)
    except CliError as exc:
        return AliasState(machine.id, machine.address, "", "", "conflict", exc.message)
    home = runtime.home
    managed = managed_config_path(home)
    include_ok = has_top_level_include(user_text or "", managed, home)
    managed_has = managed_block_matches(managed_text, machine.id, expected_host, expected_user)
    local_user = local_username(runtime.env)
    evaluation = evaluate_user_alias(user_text or "", machine.id)

    sshg = run_ssh_g(runtime, machine.id)
    values: Dict[str, str] = {}
    sshg_error: Optional[str] = None
    if sshg.returncode != 0:
        detail = sanitize_text(sshg.stderr or sshg.stdout or "ssh -G failed", home, 300)
        sshg_error = detail or "ssh -G failed"
    else:
        values = parse_ssh_g(sshg.stdout)
    effective_host = values.get("hostname", "")
    effective_user = values.get("user", "")

    conflict = False
    details: List[str] = []
    if sshg_error:
        conflict = True
        details.append("ssh -G %s failed: %s" % (machine.id, sshg_error))
    else:
        effective_matches = (
            effective_host.casefold() == expected_host.casefold() and effective_user == expected_user
        )
        defaults_match = effective_host.casefold() == machine.id.casefold() and effective_user == local_user
        if not effective_matches:
            if _conflict_from_user_alias(evaluation, machine.id, expected_host, expected_user, local_user):
                conflict = True
                details.append(
                    "existing Host %s resolves to %s@%s, expected %s@%s"
                    % (
                        machine.id,
                        evaluation.user or local_user,
                        evaluation.hostname or machine.id,
                        expected_user,
                        expected_host,
                    )
                )
            elif not defaults_match or include_ok:
                conflict = True
                details.append(
                    "ssh -G %s resolves to %s@%s, expected %s@%s"
                    % (machine.id, effective_user or "?", effective_host or "?", expected_user, expected_host)
                )
        elif include_ok and managed_has and not effective_matches:
            conflict = True
            details.append("managed Host %s is shadowed by another entry" % machine.id)

    if conflict:
        state = "conflict"
    elif include_ok and managed_has and not sshg_error and (
        effective_host.casefold() == expected_host.casefold() and effective_user == expected_user
    ):
        state = "configured"
    else:
        state = "missing"
        if sshg_error:
            details.append(sshg_error)
    return AliasState(
        machine_id=machine.id,
        address=machine.address,
        hostname=expected_host,
        user=expected_user,
        state=state,
        detail="; ".join(details),
        ssh_g=values,
        ssh_g_error=sshg_error,
    )


@dataclass
class AliasReport:
    states: List[AliasState]
    managed_path: Path
    user_config_path: Path
    backup_path: Path
    managed_content: str
    managed_current: bool
    include_line: str
    include_ok: bool
    user_config_exists: bool
    backup_exists: bool
    will_write_managed: bool
    will_add_include: bool
    will_backup: bool
    conflicts: List[AliasState] = field(default_factory=list)

    def to_dict(self, runtime: Any) -> Dict[str, Any]:
        return {
            "ssh_config": runtime.display_path(self.managed_path),
            "user_config": runtime.display_path(self.user_config_path),
            "backup": runtime.display_path(self.backup_path) if self.will_backup or self.backup_exists else None,
            "include": self.include_line,
            "include_present": self.include_ok,
            "will_write_managed": self.will_write_managed,
            "will_add_include": self.will_add_include,
            "will_backup": self.will_backup,
            "managed_current": self.managed_current,
            "machines": [
                {
                    "id": state.machine_id,
                    "address": state.address,
                    "alias_state": state.state,
                    "detail": state.detail,
                    "ssh": "ssh %s" % state.machine_id,
                    "hostname": state.hostname,
                    "user": state.user,
                }
                for state in self.states
            ],
        }


def inspect_setup(runtime: Any, config: Any, machines: Optional[Sequence[Any]] = None) -> AliasReport:
    """Read-only planning for ``setup`` and ``machines list``."""
    selected = list(machines if machines is not None else config.machines)
    home = runtime.home
    managed = managed_config_path(home)
    user_config = user_ssh_config_path(home)
    rendered = render_managed(selected)
    managed_text = read_text(managed) if managed.exists() else None
    user_text = read_text(user_config) if user_config.exists() else None
    include_ok = has_top_level_include(user_text or "", managed, home)
    line = include_line(home, managed)
    states = [
        check_alias(runtime, machine, managed_text, user_text)
        for machine in selected
    ]
    conflicts = [state for state in states if state.state == "conflict"]
    managed_current = managed_text == rendered
    will_write_managed = not managed_current
    will_add_include = not include_ok
    backup = backup_path_for(user_config) if user_config.exists() else backup_path_for(user_config)
    backup_exists = backup.exists()
    will_backup = bool(will_add_include and user_config.exists() and not backup_exists)
    return AliasReport(
        states=states,
        managed_path=managed,
        user_config_path=user_config,
        backup_path=backup,
        managed_content=rendered,
        managed_current=managed_current,
        include_line=line,
        include_ok=include_ok,
        user_config_exists=user_config.exists(),
        backup_exists=backup_exists,
        will_write_managed=will_write_managed,
        will_add_include=will_add_include,
        will_backup=will_backup,
        conflicts=conflicts,
    )


def apply_setup(runtime: Any, config: Any, *, apply: bool) -> Dict[str, Any]:
    """Plan (and with ``apply`` perform) the managed SSH alias sync.

    All conflicts are collected before any write; a conflict aborts the whole
    apply so a user-defined alias is never shadowed.
    """
    report = inspect_setup(runtime, config)
    result: Dict[str, Any] = {
        "ok": len(report.conflicts) == 0,
        "applied": False,
        "changes": [],
        "blockers": [],
        "warnings": [],
    }
    result.update(report.to_dict(runtime))
    for conflict in report.conflicts:
        result["blockers"].append(
            "alias conflict for %s: %s; rename the existing Host block or choose another machine ID"
            % (conflict.machine_id, conflict.detail or "existing resolution differs")
        )
    if report.conflicts:
        result["ok"] = False
        return result

    if report.will_write_managed:
        result["changes"].append("write %s" % runtime.display_path(report.managed_path))
    if report.will_add_include:
        if report.user_config_exists:
            result["changes"].append("insert top-level Include in %s" % runtime.display_path(report.user_config_path))
        else:
            result["changes"].append("create %s with the top-level Include" % runtime.display_path(report.user_config_path))
    if report.will_backup:
        result["changes"].append("back up %s to %s" % (runtime.display_path(report.user_config_path), runtime.display_path(report.backup_path)))

    if not apply:
        return result

    # Writes happen only after all conflicts were ruled out. Filesystem errors are
    # reported as clean blockers (what failed and what to do next), never tracebacks.
    try:
        if report.will_write_managed:
            managed = report.managed_path
            managed.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
            atomic_write_text(managed, report.managed_content, mode=0o600, preserve_mode=False)

        if report.will_add_include:
            user_config = report.user_config_path
            target = user_config
            if user_config.exists() and user_config.is_symlink():
                target = user_config.resolve()
            if target.exists() and target.is_dir():
                raise CliError(
                    "%s is a directory" % runtime.display_path(target),
                    hint="move the directory away and retry `setup --apply`",
                )
            target.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
            old_text = target.read_text(encoding="utf-8") if target.exists() else ""
            if report.will_backup and target.exists():
                backup = backup_path_for(target)
                if not backup.exists():
                    shutil.copy2(str(target), str(backup))
            new_text = insert_top_level_include(old_text, report.include_line)
            atomic_write_text(target, new_text, mode=0o600, preserve_mode=True)
            result["include_present"] = True
    except CliError as exc:
        message = exc.message.replace(str(runtime.home), "~")
        hint = (exc.hint or "").replace(str(runtime.home), "~")
        raise CliError(message, hint=hint or None)
    except OSError as exc:
        where = getattr(exc, "filename", None) or "the local configuration"
        raise CliError(
            "could not write the SSH alias configuration (%s): %s" % (where, exc.strerror or exc),
            hint="check that ~/.config/factkeep/remote-dev and ~/.ssh are writable by you (chmod/chown or fix a read-only home), then rerun setup --apply; no conflicting alias was shadowed",
        )

    result["applied"] = True

    # Verify the result; a failure after writing is reported, not hidden.
    verify = inspect_setup(runtime, config)
    result["machines"] = verify.to_dict(runtime)["machines"]
    result["include_present"] = verify.include_ok
    result["backup"] = (
        runtime.display_path(verify.backup_path) if verify.backup_path.exists() else None
    )
    if verify.conflicts:
        result["ok"] = False
        result["blockers"].extend(
            "post-write alias conflict for %s: %s" % (state.machine_id, state.detail or "resolution differs")
            for state in verify.conflicts
        )
    elif any(state.state != "configured" for state in verify.states):
        result["ok"] = False
        result["blockers"].append(
            "SSH alias verification did not reach `configured` for: %s; check ~/.ssh/config and `ssh -G <id>`"
            % ", ".join(state.machine_id for state in verify.states if state.state != "configured")
        )
    return result


def alias_states_for_list(runtime: Any, config: Any) -> List[AliasState]:
    """Alias states for ``machines list``/``show`` without writing anything."""
    report = inspect_setup(runtime, config)
    return report.states
