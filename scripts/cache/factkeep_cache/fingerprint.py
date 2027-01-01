"""L0 provenance: the source tree, the tools and the relevant environment."""

from __future__ import annotations

import hashlib
import json
import os
import platform
import shutil
import stat
import subprocess
import sys
from pathlib import Path
from typing import Dict, Iterable, Mapping, Optional, Sequence


from . import CACHE_SCHEMA, CacheError


def _sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def _json_hash(payload: object) -> str:
    return _sha(json.dumps(payload, sort_keys=True, separators=(",", ":")).encode("utf-8"))


def _hash_file(path: Path, digest: "hashlib._Hash") -> None:
    with path.open("rb") as handle:
        while True:
            chunk = handle.read(1024 * 1024)
            if not chunk:
                break
            digest.update(chunk)


def git_root(cwd: Path) -> Path:
    """The root of the git worktree that holds cwd. A cache key needs git."""
    try:
        answer = subprocess.run(
            ["git", "-C", str(cwd), "rev-parse", "--show-toplevel"],
            capture_output=True,
            timeout=20,
        )
    except FileNotFoundError as error:
        raise CacheError("git is not on PATH", hint="install git or leave the cache off") from error
    if answer.returncode != 0:
        raise CacheError(
            "this directory is not inside a git worktree: " + str(cwd),
            hint="run from a checkout, or use FACTKEEP_CACHE_DISABLE=1 for a plain run",
        )
    return Path(os.fsdecode(answer.stdout.strip())).resolve()


def _git(root: Path, *args: str) -> bytes:
    answer = subprocess.run(["git", "-C", str(root), *args], capture_output=True, timeout=60)
    if answer.returncode != 0:
        said = answer.stderr.decode("utf-8", "replace").strip().splitlines()
        first = said[0] if said else "git failed"
        raise CacheError(first, hint="check the git worktree, then run again")
    return answer.stdout


def _dirty_entries(root: Path, raw: bytes) -> list:
    entries = []
    for record in raw.split(b"\0"):
        if len(record) < 4:
            continue
        status = record[:2].decode("ascii", "replace")
        path = os.fsdecode(record[3:])
        target = root / path
        digest = hashlib.sha256()
        try:
            info = os.lstat(target)
        except FileNotFoundError:
            digest.update(b"deleted")
        else:
            if stat.S_ISLNK(info.st_mode):
                digest.update(b"symlink:")
                digest.update(os.fsencode(os.readlink(target)))
            elif stat.S_ISREG(info.st_mode):
                digest.update(b"file:")
                digest.update(b"x" if info.st_mode & 0o111 else b"-")
                _hash_file(target, digest)
            elif stat.S_ISDIR(info.st_mode):
                digest.update(b"directory")
            else:
                digest.update(b"other")
        entries.append({"path": path, "status": status, "digest": digest.hexdigest()})
    entries.sort(key=lambda one: one["path"])
    return entries


def source_fingerprint(root: Path) -> str:
    """The commit tree plus every dirty or untracked file, read from the working tree.

    Ignored files (build caches, node_modules, .env) are deliberately outside it. The cache
    directory is refused inside the repository, so writing a cache never changes this key.
    """
    head = _git(root, "rev-parse", "HEAD").decode("ascii", "replace").strip()
    tree = _git(root, "rev-parse", "HEAD^{tree}").decode("ascii", "replace").strip()
    raw = _git(root, "status", "--porcelain=v1", "-z", "--no-renames", "--untracked-files=all")
    payload = {
        "schema": CACHE_SCHEMA,
        "kind": "source",
        "head": head,
        "tree": tree,
        "changes": _dirty_entries(root, raw),
    }
    return _json_hash(payload)


_ENV_EXACT = {
    "CC",
    "CXX",
    "AR",
    "LD",
    "CFLAGS",
    "CXXFLAGS",
    "LDFLAGS",
    "MACOSX_DEPLOYMENT_TARGET",
    "SDKROOT",
    "SOURCE_DATE_EPOCH",
    "TZ",
    "LANG",
    "LC_ALL",
    "CI",
}
_ENV_PREFIXES = ("CARGO_", "RUST", "NODE_", "PNPM_")
_ENV_EXCLUDE = {"CARGO_TARGET_DIR", "CARGO_BUILD_JOBS", "CARGO_INCREMENTAL"}
_SECRET_WORDS = ("TOKEN", "SECRET", "PASSWORD", "CREDENTIAL", "AUTH", "PRIVATE_KEY")


def env_fingerprint(env: Optional[Mapping[str, str]] = None) -> str:
    """Only the environment that can change a build or a test. Values are hashed, never stored."""
    env = os.environ if env is None else env
    selected: Dict[str, str] = {}
    for key in sorted(env):
        if key in _ENV_EXCLUDE:
            continue
        if not (key in _ENV_EXACT or key.startswith(_ENV_PREFIXES)):
            continue
        if any(word in key.upper() for word in _SECRET_WORDS):
            continue
        selected[key] = env[key]
    return _json_hash({"schema": CACHE_SCHEMA, "kind": "env", "env": selected})


def collect_tools(env: Optional[Mapping[str, str]] = None) -> Dict[str, str]:
    """The versions of the tools that can decide a build or a test."""
    env = os.environ if env is None else env
    path = env.get("PATH")
    found: Dict[str, str] = {}
    commands = (
        ("git", ["--version"]),
        ("rustc", ["-vV"]),
        ("cargo", ["--version"]),
        ("node", ["--version"]),
        ("pnpm", ["--version"]),
    )
    for name, args in commands:
        exe = shutil.which(name, path=path)
        if exe is None:
            found[name] = "absent"
            continue
        try:
            answer = subprocess.run([exe, *args], capture_output=True, timeout=20, env=dict(env))
            text = (answer.stdout or answer.stderr).decode("utf-8", "replace").strip()
            if answer.returncode != 0:
                text = "error: " + text
        except (OSError, subprocess.SubprocessError) as error:
            text = "error: " + type(error).__name__
        if name == "rustc":
            found[name] = chr(10).join(text.splitlines()[:6])
        else:
            found[name] = text.splitlines()[0] if text else "absent"
    return found


def tools_fingerprint(tools: Mapping[str, str]) -> str:
    return _json_hash(
        {
            "schema": CACHE_SCHEMA,
            "kind": "tools",
            "platform": sys.platform,
            "machine": platform.machine(),
            "tools": dict(tools),
        }
    )


_TARGET_ENV = (
    "RUSTFLAGS",
    "CARGO_ENCODED_RUSTFLAGS",
    "RUSTUP_TOOLCHAIN",
    "CARGO_BUILD_TARGET",
    "RUSTC_WRAPPER",
    "RUSTC_WORKSPACE_WRAPPER",
    "CC",
    "CXX",
    "AR",
    "LD",
    "CFLAGS",
    "CXXFLAGS",
    "LDFLAGS",
    "MACOSX_DEPLOYMENT_TARGET",
    "SDKROOT",
)


def rust_target_fingerprint(
    tools: Mapping[str, str], env: Optional[Mapping[str, str]] = None
) -> str:
    """The shared cargo target layer: one per rust toolchain and build environment."""
    env = os.environ if env is None else env
    selected = {key: env[key] for key in _TARGET_ENV if key in env}
    return _json_hash(
        {
            "schema": CACHE_SCHEMA,
            "kind": "cargo-target",
            "platform": sys.platform,
            "machine": platform.machine(),
            "rustc": tools.get("rustc", "absent"),
            "cargo": tools.get("cargo", "absent"),
            "env": selected,
        }
    )


def task_key(
    root: Path,
    command: Sequence[str],
    env: Optional[Mapping[str, str]] = None,
    tools: Optional[Mapping[str, str]] = None,
    target_id: str = "",
    source: Optional[str] = None,
) -> str:
    """L1 task key: repository root, exact argv, source, tools, environment and target layer."""
    tools = collect_tools(env) if tools is None else tools
    source = source_fingerprint(root) if source is None else source
    return _json_hash(
        {
            "schema": CACHE_SCHEMA,
            "kind": "task",
            "root": str(Path(root).resolve()),
            "command": list(command),
            "source": source,
            "tools": tools_fingerprint(tools),
            "env": env_fingerprint(env),
            "target": target_id,
        }
    )
