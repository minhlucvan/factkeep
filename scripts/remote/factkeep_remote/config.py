"""Load remote-machine configuration from ``<repo>/.env`` and process environment.

Machine list format (owner clarification):

    FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid,build-2

Each entry is either ``id=user@host`` (address inline) or a bare ``id`` whose
address is ``FACTKEEP_REMOTE_<ID>_ADDRESS``. ``<ID>`` is the identifier
uppercased with ``-`` replaced by ``_``. Process environment keys starting with
``FACTKEEP_REMOTE_`` override the same keys from the file.
"""

from __future__ import annotations

import os
from dataclasses import dataclass, field
from pathlib import Path
from typing import Dict, List, Mapping, Optional, Sequence, Tuple

from .common import (
    DEFAULT_DISK_FAIL_GIB,
    DEFAULT_DISK_WARN_GIB,
    CliError,
    Runner,
    UsageError,
    home_from_env,
    parse_address,
    parse_slug_from_url,
    run_argv,
    validate_address,
    validate_branch,
    validate_machine_id,
    validate_remote_path,
    validate_slug,
)

ENV_PREFIX = "FACTKEEP_REMOTE_"

DEFAULT_GIT_DIR = "~/Projects/factkeep.git"
DEFAULT_WORKTREE_ROOT = "~/Projects/factkeep-wt"
DEFAULT_KEY = "~/.ssh/id_gh"
DEFAULT_AGENT = "claude"
DEFAULT_BASE_BRANCH = "main"
DEFAULT_SYNC = "github"
AGENTS = ("claude", "dsh")
SYNC_MODES = ("github", "direct")


class ConfigError(CliError):
    """Configuration is missing, malformed or inconsistent."""


@dataclass
class Machine:
    """One configured remote machine; values come only from non-secret settings."""

    id: str
    address: str
    git_dir: str = DEFAULT_GIT_DIR
    worktree_root: str = DEFAULT_WORKTREE_ROOT
    github_login: Optional[str] = None
    key: str = DEFAULT_KEY
    agent: str = DEFAULT_AGENT
    node_bin: Optional[str] = None
    #: Explicitly configured sync mode (None means: read the remote repo, else github).
    sync: Optional[str] = None
    #: Explicit ``_FORWARD_AGENT`` value and whether the key was present.
    forward_agent: bool = False
    forward_explicit: bool = False

    def display(self) -> Dict[str, object]:
        return {
            "id": self.id,
            "address": self.address,
            "git_dir": self.git_dir,
            "worktree_root": self.worktree_root,
            "github_login": self.github_login,
            "key": self.key,
            "agent": self.agent,
            "node_bin": self.node_bin,
            "sync": self.sync,
            "forward_agent": self.forward_agent,
        }


@dataclass
class Config:
    machines: List[Machine]
    default: Optional[str]
    base_branch: str
    repo_slug: Optional[str]
    disk_fail_gib: int
    disk_warn_gib: int
    env_file: Optional[Path] = None
    env_file_used: bool = False
    warnings: List[str] = field(default_factory=list)

    def machine(self, machine_id: str) -> Machine:
        for machine in self.machines:
            if machine.id == machine_id:
                return machine
        raise ConfigError(
            "unknown machine %r" % (machine_id,),
            hint="configured machines: %s; add it to FACTKEEP_REMOTE_MACHINES in .env"
            % (", ".join(m.id for m in self.machines) or "(none)"),
        )

    def has(self, machine_id: str) -> bool:
        return any(machine.id == machine_id for machine in self.machines)

    def ids(self) -> List[str]:
        return [machine.id for machine in self.machines]


def _strip_inline_comment(value: str) -> str:
    """Remove an unquoted `` #`` comment from a dotenv value."""
    quote = None
    escaped = False
    for index, ch in enumerate(value):
        if escaped:
            escaped = False
            continue
        if ch == "\\" and quote == '"':
            escaped = True
            continue
        if quote:
            if ch == quote:
                quote = None
            continue
        if ch in ("'", '"'):
            quote = ch
        elif ch == "#" and index > 0 and value[index - 1] in (" ", "\t"):
            return value[:index].rstrip()
        elif ch == "#" and index == 0:
            return ""
    return value


def _unquote(value: str) -> str:
    value = _strip_inline_comment(value).strip()
    if len(value) >= 2 and value[0] == value[-1] and value[0] in ("'", '"'):
        inner = value[1:-1]
        if value[0] == "'":
            return inner
        out = []
        index = 0
        while index < len(inner):
            ch = inner[index]
            if ch == "\\" and index + 1 < len(inner):
                nxt = inner[index + 1]
                if nxt == "n":
                    out.append("\n")
                elif nxt == "r":
                    out.append("\r")
                elif nxt == "t":
                    out.append("\t")
                elif nxt in ('"', "\\"):
                    out.append(nxt)
                else:
                    out.append("\\" + nxt)
                index += 2
                continue
            out.append(ch)
            index += 1
        return "".join(out)
    return value


def parse_env_file(path: Path) -> Dict[str, str]:
    """Parse a simple ``KEY=VALUE`` dotenv file; foreign keys are kept but never printed."""
    values: Dict[str, str] = {}
    try:
        text = path.read_text(encoding="utf-8")
    except FileNotFoundError:
        return values
    except OSError as exc:
        raise ConfigError("cannot read %s: %s" % (path, exc), hint="check the file permissions and retry")
    for number, raw_line in enumerate(text.splitlines(), start=1):
        line = raw_line.strip()
        if not line or line.startswith("#"):
            continue
        if line.startswith("export "):
            line = line[len("export "):].lstrip()
        if "=" not in line:
            # A malformed line is only an error when it claims to be one of our keys;
            # other application values in the shared .env are left alone.
            if line.startswith(ENV_PREFIX):
                raise ConfigError(
                    "%s:%d is not a KEY=VALUE line" % (path, number),
                    hint="write `FACTKEEP_REMOTE_...=<value>` (values are never printed by this tool)",
                )
            continue
        key, _, value = line.partition("=")
        key = key.strip()
        if not key or not all(ch.isalnum() or ch == "_" for ch in key):
            if key.startswith(ENV_PREFIX):
                raise ConfigError("%s:%d has an invalid key name" % (path, number), hint="use letters, digits and `_` in the key")
            continue
        values[key] = _unquote(value)
    return values


def _merge_env(file_values: Mapping[str, str], process_env: Mapping[str, str]) -> Dict[str, str]:
    merged = dict(file_values)
    for key, value in process_env.items():
        if key.startswith(ENV_PREFIX):
            merged[key] = value
    return merged


def _parse_bool(value: str, key: str) -> bool:
    lowered = value.strip().lower()
    if lowered in ("1", "true", "yes", "on"):
        return True
    if lowered in ("0", "false", "no", "off", ""):
        return False
    raise ConfigError(
        "%s must be 1 or 0" % key,
        hint="set `FACTKEEP_REMOTE_<ID>_FORWARD_AGENT=1` to forward the local ssh-agent, or `=0`",
    )


def _parse_int(value: str, key: str, default: int) -> int:
    try:
        number = int(value.strip())
    except ValueError:
        raise ConfigError("%s must be a whole number of GiB" % key, hint="for example `25`")
    if number < 0:
        raise ConfigError("%s must not be negative" % key, hint="use 0 to disable the threshold")
    return number


def local_origin_url(repo_root: Path, runner: Runner, env: Mapping[str, str]) -> Optional[str]:
    proc = runner(["git", "-C", str(repo_root), "remote", "get-url", "origin"], env=env, timeout=15)
    if proc.returncode != 0:
        return None
    url = (proc.stdout or "").strip()
    return url or None


def load_config(
    repo_root: Path,
    *,
    env_file: Optional[str] = None,
    env: Optional[Mapping[str, str]] = None,
    runner: Optional[Runner] = None,
    cwd: Optional[Path] = None,
) -> Config:
    """Load and validate configuration for local/``--machine`` commands."""
    process_env = dict(os.environ if env is None else env)
    runner = runner or run_argv
    cwd = Path(cwd) if cwd is not None else Path.cwd()
    explicit_file = env_file is not None
    if env_file is not None:
        path = Path(env_file)
        if not path.is_absolute():
            path = (cwd / path).resolve()
    else:
        path = (repo_root / ".env").resolve()
    file_values = parse_env_file(path) if path.exists() else {}
    used_file = path.exists()
    if explicit_file and not path.exists():
        raise ConfigError(
            "env file %s does not exist" % path,
            hint="pass an existing `--env-file` or omit it to use <repo>/.env (copy .env.example to .env)",
        )
    merged = _merge_env(file_values, process_env)
    if not used_file and not any(key.startswith(ENV_PREFIX) for key in process_env):
        raise ConfigError(
            "no .env at <repo>/.env and no FACTKEEP_REMOTE_* environment variables",
            hint="copy .env.example to .env and fill in the machine list (see scripts/remote/README.md)",
        )

    raw_machines = merged.get(ENV_PREFIX + "MACHINES")
    if raw_machines is None:
        raise ConfigError(
            "FACTKEEP_REMOTE_MACHINES is not set",
            hint="add a comma-separated list such as `build-1=owner@build-1.example.invalid` to .env (see .env.example)",
        )
    if raw_machines.strip() == "":
        raise ConfigError(
            "FACTKEEP_REMOTE_MACHINES is empty",
            hint="add at least one machine entry such as `build-1=owner@build-1.example.invalid`",
        )

    # Parse the list first so duplicate/empty/format errors mention only IDs, never addresses.
    entries: List[Tuple[str, Optional[str]]] = []
    seen: Dict[str, int] = {}
    for raw_entry in raw_machines.split(","):
        entry = raw_entry.strip()
        if not entry:
            raise ConfigError(
                "FACTKEEP_REMOTE_MACHINES contains an empty entry",
                hint="remove extra commas or empty list items; use `id=user@host` or a bare `id`",
            )
        if "=" in entry:
            raw_id, _, inline = entry.partition("=")
            machine_id = raw_id.strip()
            inline_address: Optional[str] = inline.strip()
            if not inline_address:
                raise ConfigError(
                    "machine entry %r has no address after `=`" % (machine_id or entry,),
                    hint="write `id=user@host` or use a bare `id` with `FACTKEEP_REMOTE_<ID>_ADDRESS`",
                )
        else:
            machine_id = entry
            inline_address = None
        try:
            validate_machine_id(machine_id)
        except CliError as exc:
            raise ConfigError(
                "machine entry %r is not a valid ID: %s" % (machine_id, exc.message),
                hint="use lowercase kebab-case IDs such as `build-1` (no dots, `@`, `_` or `/`)",
            )
        if machine_id in seen:
            raise ConfigError(
                "FACTKEEP_REMOTE_MACHINES lists machine %r more than once" % (machine_id,),
                hint="keep one entry per machine ID",
            )
        seen[machine_id] = len(entries)
        entries.append((machine_id, inline_address))

    # Repo slug: explicit, else derived from the local origin (GitHub only).
    repo_slug_value = merged.get(ENV_PREFIX + "REPO_SLUG")
    repo_slug: Optional[str] = None
    if repo_slug_value is not None and repo_slug_value.strip():
        try:
            repo_slug = validate_slug(repo_slug_value.strip())
        except CliError as exc:
            raise ConfigError(exc.message, hint=exc.hint)
    else:
        origin = local_origin_url(repo_root, runner, process_env)
        repo_slug = parse_slug_from_url(origin or "")
    derived_login = repo_slug.split("/", 1)[0] if repo_slug else None

    base_branch_raw = merged.get(ENV_PREFIX + "BASE_BRANCH", DEFAULT_BASE_BRANCH)
    if base_branch_raw.strip() == "":
        base_branch_raw = DEFAULT_BASE_BRANCH
    try:
        base_branch = validate_branch(base_branch_raw.strip(), "FACTKEEP_REMOTE_BASE_BRANCH")
    except UsageError as exc:
        raise ConfigError(exc.message, hint=exc.hint)

    disk_fail = _parse_int(merged.get(ENV_PREFIX + "DISK_FAIL_GIB", str(DEFAULT_DISK_FAIL_GIB)), ENV_PREFIX + "DISK_FAIL_GIB", DEFAULT_DISK_FAIL_GIB)
    disk_warn = _parse_int(merged.get(ENV_PREFIX + "DISK_WARN_GIB", str(DEFAULT_DISK_WARN_GIB)), ENV_PREFIX + "DISK_WARN_GIB", DEFAULT_DISK_WARN_GIB)

    machines: List[Machine] = []
    for machine_id, inline_address in entries:
        upper = machine_id.upper().replace("-", "_")
        prefix = "%s%s_" % (ENV_PREFIX, upper)
        address_raw = inline_address if inline_address is not None else merged.get(prefix + "ADDRESS")
        if address_raw is None or address_raw.strip() == "":
            raise ConfigError(
                "machine %r has no address" % (machine_id,),
                hint="write `%s=%s=user@host` in FACTKEEP_REMOTE_MACHINES or set %sADDRESS" % ("FACTKEEP_REMOTE_MACHINES", machine_id, prefix),
            )
        try:
            address = validate_address(address_raw.strip())
            parse_address(address)
        except CliError as exc:
            raise ConfigError("machine %r: %s" % (machine_id, exc.message), hint=exc.hint)

        def field_value(name: str, default: Optional[str] = None) -> Optional[str]:
            value = merged.get(prefix + name)
            if value is None or value.strip() == "":
                return default
            return value.strip()

        git_dir = field_value("GIT_DIR", DEFAULT_GIT_DIR) or DEFAULT_GIT_DIR
        worktree_root = field_value("WORKTREE_ROOT", DEFAULT_WORKTREE_ROOT) or DEFAULT_WORKTREE_ROOT
        try:
            git_dir = validate_remote_path(git_dir, "FACTKEEP_REMOTE_%s_GIT_DIR" % upper)
            worktree_root = validate_remote_path(worktree_root, "FACTKEEP_REMOTE_%s_WORKTREE_ROOT" % upper)
        except CliError as exc:
            raise ConfigError("machine %r: %s" % (machine_id, exc.message), hint=exc.hint)

        key = field_value("KEY", DEFAULT_KEY) or DEFAULT_KEY
        try:
            key = validate_remote_path(key, "FACTKEEP_REMOTE_%s_KEY" % upper)
        except CliError as exc:
            raise ConfigError("machine %r: %s" % (machine_id, exc.message), hint=exc.hint)

        node_bin = field_value("NODE_BIN")
        if node_bin:
            try:
                node_bin = validate_remote_path(node_bin, "FACTKEEP_REMOTE_%s_NODE_BIN" % upper)
            except CliError as exc:
                raise ConfigError("machine %r: %s" % (machine_id, exc.message), hint=exc.hint)

        agent = (field_value("AGENT", DEFAULT_AGENT) or DEFAULT_AGENT)
        if agent not in AGENTS:
            raise ConfigError(
                "machine %r: agent %r is not supported" % (machine_id, agent),
                hint="set FACTKEEP_REMOTE_%s_AGENT to `claude` or `dsh`" % upper,
            )

        github_login = field_value("GITHUB_LOGIN", derived_login)
        if github_login is not None and not all(ch.isalnum() or ch in "_-" for ch in github_login):
            raise ConfigError(
                "machine %r: GitHub login %r is not valid" % (machine_id, github_login),
                hint="use the GitHub account name (letters, digits, `-` and `_`)",
            )

        sync_raw = merged.get(prefix + "SYNC")
        sync: Optional[str] = None
        if sync_raw is not None and sync_raw.strip() != "":
            sync = sync_raw.strip().lower()
            if sync not in SYNC_MODES:
                raise ConfigError(
                    "machine %r: FACTKEEP_REMOTE_%s_SYNC must be `github` or `direct`" % (machine_id, upper),
                    hint="use `github` (default) or `direct` (SSH-only sync, no GitHub on the remote)",
                )

        forward_raw = merged.get(prefix + "FORWARD_AGENT")
        forward_agent = False
        forward_explicit = False
        if forward_raw is not None and forward_raw.strip() != "":
            forward_explicit = True
            forward_agent = _parse_bool(forward_raw, prefix + "FORWARD_AGENT")

        machines.append(
            Machine(
                id=machine_id,
                address=address,
                git_dir=git_dir,
                worktree_root=worktree_root,
                github_login=github_login,
                key=key,
                agent=agent,
                node_bin=node_bin,
                sync=sync,
                forward_agent=forward_agent,
                forward_explicit=forward_explicit,
            )
        )

    default_raw = merged.get(ENV_PREFIX + "DEFAULT")
    default: Optional[str] = None
    if default_raw is not None:
        default = default_raw.strip()
        if default == "":
            raise ConfigError(
                "FACTKEEP_REMOTE_DEFAULT is empty",
                hint="set it to one configured machine ID or remove the line",
            )
        if not any(machine.id == default for machine in machines):
            raise ConfigError(
                "FACTKEEP_REMOTE_DEFAULT=%r is not in FACTKEEP_REMOTE_MACHINES" % (default,),
                hint="configured machines: %s" % ", ".join(m.id for m in machines),
            )

    return Config(
        machines=machines,
        default=default,
        base_branch=base_branch,
        repo_slug=repo_slug,
        disk_fail_gib=disk_fail,
        disk_warn_gib=disk_warn,
        env_file=path,
        env_file_used=used_file,
    )


def probe_machine(machine: Machine, runner: Runner, env: Mapping[str, str]) -> bool:
    """Read-only SSH reachability probe; never changes the remote or local config."""
    argv = ["ssh", "-o", "BatchMode=yes", "-o", "ConnectTimeout=5", machine.address, "true"]
    try:
        proc = runner(argv, env=env, timeout=12, input_text=None)
    except Exception:
        return False
    return proc.returncode == 0


def select_machine(
    config: Config,
    explicit_id: Optional[str],
    *,
    runner: Runner,
    env: Mapping[str, str],
    probe: Optional[object] = None,
    active_machine: Optional[str] = None,
    warnings: Optional[List[str]] = None,
) -> Tuple[Machine, str]:
    """Choose a machine: explicit ID, active machine, configured default, else first reachable in list order.

    An explicit ID, an active machine or a configured default is never silently
    replaced by another machine; its probe failure is reported as an error.
    """
    probe_fn = probe or (lambda machine: probe_machine(machine, runner, env))
    if explicit_id is not None:
        machine = config.machine(explicit_id)
        try:
            ok = bool(probe_fn(machine))
        except Exception:
            ok = False
        if not ok:
            raise CliError(
                "machine %r did not answer the SSH reachability probe" % (machine.id,),
                hint="check its address in .env, the network and the host key (BatchMode never accepts a new key); "
                "or pass --machine <other> / --here",
            )
        return machine, "explicit"

    if active_machine is not None:
        if config.has(active_machine):
            machine = config.machine(active_machine)
            try:
                ok = bool(probe_fn(machine))
            except Exception:
                ok = False
            if not ok:
                raise CliError(
                    "active machine %r did not answer the SSH reachability probe" % (machine.id,),
                    hint="fix SSH for it, pass --machine <other>, or run `remote.py deactivate` to return to auto-select",
                )
            return machine, "active"
        if warnings is not None:
            warnings.append(
                "active machine %r is no longer in FACTKEEP_REMOTE_MACHINES; using auto-select (run `remote.py deactivate` to clear the active state)"
                % (active_machine,)
            )

    if config.default is not None:
        machine = config.machine(config.default)
        try:
            ok = bool(probe_fn(machine))
        except Exception:
            ok = False
        if not ok:
            raise CliError(
                "default machine %r did not answer the SSH reachability probe" % (machine.id,),
                hint="set FACTKEEP_REMOTE_DEFAULT to a reachable machine, pass --machine <id>, or fix SSH; "
                "the tool does not silently switch to another machine",
            )
        return machine, "auto"

    tried: List[str] = []
    for machine in config.machines:
        tried.append(machine.id)
        try:
            ok = bool(probe_fn(machine))
        except Exception:
            ok = False
        if ok:
            return machine, "auto"
    raise CliError(
        "no configured machine answered the SSH reachability probe",
        hint="tried: %s; check addresses/network/host keys in .env and ~/.ssh/config, or pass --machine <id> after fixing one"
        % (", ".join(tried) or "(none)"),
    )
