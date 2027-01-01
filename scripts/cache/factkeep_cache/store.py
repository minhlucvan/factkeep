"""Cache storage: task results, locks, shared cargo targets and pruning."""

from __future__ import annotations

import contextlib
import hashlib
import json
import os
import shutil
import sys
import tempfile
import time
from datetime import datetime, timezone
from pathlib import Path
from typing import Dict, Iterator, List, Optional, Tuple

try:
    import fcntl
except ImportError:  # Windows: cargo and the cache still work; only the task lock is absent.
    fcntl = None  # type: ignore[assignment]

from . import CACHE_SCHEMA, CacheError


def default_cache_root(env: Optional[Dict[str, str]] = None) -> Path:
    env = dict(os.environ if env is None else env)
    if env.get("FACTKEEP_CACHE_DIR"):
        return Path(env["FACTKEEP_CACHE_DIR"]).expanduser().resolve()
    if sys.platform == "darwin":
        base = Path.home() / "Library" / "Caches"
    else:
        base = Path(env.get("XDG_CACHE_HOME") or (Path.home() / ".cache")).expanduser()
    return (base / "factkeep").resolve()


def is_disabled(env: Optional[Dict[str, str]] = None) -> bool:
    env = os.environ if env is None else env
    value = env.get("FACTKEEP_CACHE_DISABLE", "")
    return value.strip().lower() in ("1", "true", "yes", "on")


def ensure_outside_repo(cache: Path, root: Path) -> None:
    cache = cache.resolve()
    root = root.resolve()
    try:
        cache.relative_to(root)
    except ValueError:
        return
    raise CacheError(
        "the cache directory " + str(cache) + " is inside the repository " + str(root),
        hint="set FACTKEEP_CACHE_DIR to a path outside every checkout",
    )


def human_size(count: float) -> str:
    value = float(count)
    for unit in ("B", "KiB", "MiB", "GiB", "TiB"):
        if abs(value) < 1024.0 or unit == "TiB":
            if unit == "B":
                return str(int(value)) + " B"
            return ("%.1f" % value) + " " + unit
        value /= 1024.0
    return "%.1f TiB" % value


def _write_json(path: Path, payload: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    handle, temporary = tempfile.mkstemp(prefix="." + path.name + ".", dir=str(path.parent))
    try:
        with os.fdopen(handle, "w", encoding="utf-8") as stream:
            json.dump(payload, stream, sort_keys=True, separators=(",", ":"))
            stream.write(chr(10))
        os.replace(temporary, path)
    except BaseException:
        try:
            os.unlink(temporary)
        except OSError:
            pass
        raise


@contextlib.contextmanager
def _lock_file(path: Path, note: str) -> Iterator[None]:
    if fcntl is None:
        yield
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    handle = path.open("a+b")
    locked = False
    try:
        try:
            fcntl.flock(handle.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            print(note, file=sys.stderr)
            fcntl.flock(handle.fileno(), fcntl.LOCK_EX)
        locked = True
        yield
    finally:
        if locked:
            try:
                fcntl.flock(handle.fileno(), fcntl.LOCK_UN)
            except OSError:
                pass
        handle.close()


class TaskStore:
    """L1: successful task results, keyed by the provenance layer and the exact command."""

    def __init__(self, cache: Path) -> None:
        self.cache = cache
        self.dir = cache / "tasks"
        self.locks = cache / "locks"

    def paths(self, key: str) -> Tuple[Path, Path]:
        return self.dir / (key + ".json"), self.dir / (key + ".log")

    def read(self, key: str) -> Optional[dict]:
        meta_path, log_path = self.paths(key)
        if not meta_path.is_file() or not log_path.is_file():
            return None
        try:
            meta = json.loads(meta_path.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            return None
        if (
            not isinstance(meta, dict)
            or meta.get("schema") != CACHE_SCHEMA
            or meta.get("key") != key
            or meta.get("exit_code") != 0
        ):
            return None
        return {"meta": meta, "log": log_path}

    def temp_log(self, key: str) -> Path:
        self.dir.mkdir(parents=True, exist_ok=True)
        handle, name = tempfile.mkstemp(prefix="." + key[:12] + ".", suffix=".log", dir=str(self.dir))
        os.close(handle)
        return Path(name)

    def save(
        self,
        key: str,
        command: List[str],
        source: str,
        tools: str,
        env: str,
        target_id: str,
        duration: float,
        temp_log: Path,
    ) -> None:
        meta_path, log_path = self.paths(key)
        self.dir.mkdir(parents=True, exist_ok=True)
        os.replace(temp_log, log_path)
        now = datetime.now(timezone.utc).isoformat()
        meta = {
            "schema": CACHE_SCHEMA,
            "key": key,
            "command": list(command),
            "source": source,
            "tools": tools,
            "env": env,
            "target": target_id,
            "exit_code": 0,
            "duration_seconds": round(duration, 3),
            "completed_at": now,
            "completed_epoch": time.time(),
            "log": log_path.name,
        }
        _write_json(meta_path, meta)

    @contextlib.contextmanager
    def lock(self, key: str) -> Iterator[None]:
        """One writer per task key across sessions on this machine."""
        with _lock_file(self.locks / (key + ".lock"), "cache: waiting for another run with the same key..."):
            yield

    def prune(self, cutoff: float) -> List[Tuple[Path, int]]:
        planned: List[Tuple[Path, int]] = []
        if not self.dir.is_dir():
            return planned
        for meta_path in sorted(self.dir.glob("*.json")):
            try:
                meta = json.loads(meta_path.read_text(encoding="utf-8"))
            except (OSError, ValueError):
                continue
            finished = meta.get("completed_epoch", 0)
            if not isinstance(finished, (int, float)) or finished > cutoff:
                continue
            _, log_path = self.paths(meta_path.stem)
            for path in (meta_path, log_path):
                if path.is_file():
                    planned.append((path, path.stat().st_size))
            lock_path = self.locks / (meta_path.stem + ".lock")
            if lock_path.is_file() and lock_path.stat().st_mtime <= cutoff:
                planned.append((lock_path, lock_path.stat().st_size))
        return planned

    def apply_prune(self, planned: List[Tuple[Path, int]]) -> None:
        for path, _ in planned:
            try:
                path.unlink()
            except FileNotFoundError:
                pass

    def status(self) -> Dict[str, int]:
        files = 0
        size = 0
        entries = 0
        if self.dir.is_dir():
            for path in self.dir.glob("*.json"):
                entries += 1
            for path in self.dir.iterdir():
                if path.is_file():
                    files += 1
                    size += path.stat().st_size
        locks = len(list(self.locks.glob("*.lock"))) if self.locks.is_dir() else 0
        return {"entries": entries, "files": files, "bytes": size, "locks": locks}


class TargetStore:
    """L2: one cargo target directory per rust toolchain and build environment, shared across worktrees."""

    def __init__(self, cache: Path) -> None:
        self.cache = cache
        self.dir = cache / "cargo-target"

    def path(self, key: str) -> Path:
        return self.dir / key

    def prepare(self, key: str) -> Path:
        path = self.path(key)
        path.mkdir(parents=True, exist_ok=True)
        return path

    def touch(self, key: str) -> None:
        path = self.path(key)
        if not path.is_dir():
            return
        marker = path / ".factkeep-used"
        marker.write_text(str(int(time.time())) + chr(10), encoding="utf-8")

    def _age(self, path: Path) -> float:
        marker = path / ".factkeep-used"
        if marker.is_file():
            return marker.stat().st_mtime
        try:
            return path.stat().st_mtime
        except OSError:
            return 0.0

    def _size(self, path: Path) -> int:
        total = 0
        for folder, _, files in os.walk(path):
            for name in files:
                try:
                    total += os.lstat(os.path.join(folder, name)).st_size
                except OSError:
                    pass
        return total

    def entries(self) -> List[Tuple[float, int, Path]]:
        if not self.dir.is_dir():
            return []
        found = []
        for path in self.dir.iterdir():
            if path.is_symlink() or not path.is_dir():
                continue
            found.append((self._age(path), self._size(path), path))
        found.sort(key=lambda one: (one[0], str(one[2])))
        return found

    @contextlib.contextmanager
    def lock(self, key: str) -> Iterator[None]:
        """One cargo command at a time per shared target, so worktrees cannot clobber each other."""
        with _lock_file(
            self.cache / "locks" / ("cargo-target-" + key + ".lock"),
            "cache: waiting for another cargo command to finish using the shared target...",
        ):
            yield

    def prune(self, cutoff: float, max_bytes: Optional[int]) -> List[Tuple[Path, int]]:
        entries = self.entries()
        remove = {path: size for age, size, path in entries if age <= cutoff}
        if max_bytes is not None:
            total = sum(size for _, size, path in entries if path not in remove)
            for _age, size, path in entries:
                if total <= max_bytes:
                    break
                if path in remove:
                    continue
                remove[path] = size
                total -= size
        return [(path, size) for path, size in remove.items()]

    def apply_prune(self, planned: List[Tuple[Path, int]]) -> None:
        for path, _ in planned:
            if path.is_symlink() or not path.is_dir():
                continue
            if path.parent.resolve() != self.dir.resolve():
                continue
            shutil.rmtree(path)

    def status(self) -> Dict[str, int]:
        entries = self.entries()
        return {
            "targets": len(entries),
            "bytes": sum(size for _, size, _ in entries),
        }
