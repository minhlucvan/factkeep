"""Command line for the layer cache: run, key, status and prune."""

from __future__ import annotations

import argparse
import contextlib
import hashlib
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path
from typing import Dict, List, Optional, Sequence, Tuple

from . import CacheError
from .fingerprint import (
    collect_tools,
    env_fingerprint,
    git_root,
    rust_target_fingerprint,
    source_fingerprint,
    task_key,
    tools_fingerprint,
)
from .store import (
    TargetStore,
    TaskStore,
    default_cache_root,
    ensure_outside_repo,
    human_size,
    is_disabled,
)


def parse_args(argv: Sequence[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        prog="cache.py",
        description="Layer cache for Factkeep tasks and builds: provenance, task results and shared cargo targets.",
    )
    sub = parser.add_subparsers(dest="action", required=True)

    def target_options(which: argparse.ArgumentParser) -> None:
        which.add_argument(
            "--shared-target",
            dest="shared_target",
            action="store_true",
            default=None,
            help="force the shared cargo target layer (CARGO_TARGET_DIR)",
        )
        which.add_argument(
            "--no-shared-target",
            dest="shared_target",
            action="store_false",
            help="leave CARGO_TARGET_DIR alone; a cargo command then uses the usual target",
        )
        which.add_argument("--jobs", type=int, metavar="N", help="set CARGO_BUILD_JOBS=N when it is unset")

    run = sub.add_parser("run", help="run a command through the layers")
    target_options(run)
    run.add_argument(
        "--task-cache",
        action="store_true",
        help="skip the command when a successful result with the same key is already cached",
    )
    run.add_argument("--force", action="store_true", help="run even when the task result is cached")
    run.add_argument("argv", nargs=argparse.REMAINDER, help="the argv to run (after --)")

    key = sub.add_parser("key", help="show the provenance and task keys without running anything")
    target_options(key)
    key.add_argument("argv", nargs=argparse.REMAINDER, help="the argv to key (after --)")

    sub.add_parser("status", help="show cache layers and their sizes")

    prune = sub.add_parser("prune", help="remove old cache entries (dry run unless --apply)")
    prune.add_argument("--apply", action="store_true", help="remove what the dry run listed")
    prune.add_argument("--task-days", type=float, default=14.0, metavar="DAYS", help="task results older than this (default 14)")
    prune.add_argument(
        "--target-days",
        type=float,
        default=30.0,
        metavar="DAYS",
        help="shared cargo targets unused for this long (default 30)",
    )
    prune.add_argument(
        "--max-target-gb",
        type=float,
        default=None,
        metavar="GB",
        help="also remove the oldest targets until the layer is at most this size",
    )
    return parser.parse_args(list(argv))


def _command_of(args: argparse.Namespace) -> List[str]:
    command = list(args.argv)
    if command and command[0] == "--":
        command = command[1:]
    if not command:
        raise CacheError("run needs a command after --", hint="example: cache.py run --task-cache -- cargo xtask check", code=2)
    return command


def _is_cargo(command: Sequence[str]) -> bool:
    name = Path(command[0]).name
    if name.endswith(".exe"):
        name = name[:-4]
    return name == "cargo"


def _target_plan(
    args: argparse.Namespace,
    env: Dict[str, str],
    tools: Dict[str, str],
    command: Sequence[str],
    cache: Path,
) -> Tuple[bool, Optional[Path], str]:
    store = TargetStore(cache)
    shared = args.shared_target
    if shared is None:
        if env.get("CARGO_TARGET_DIR"):
            shared = False
        elif env.get("FACTKEEP_CACHE_SHARED_TARGET", "1").strip().lower() in ("0", "false", "no", "off"):
            shared = False
        else:
            shared = _is_cargo(command)
    if shared:
        target_id = rust_target_fingerprint(tools, env)
        return True, store.path(target_id), target_id
    if env.get("CARGO_TARGET_DIR"):
        target_id = "env:" + hashlib.sha256(env["CARGO_TARGET_DIR"].encode("utf-8")).hexdigest()
        return False, None, target_id
    return False, None, ""


def _run_streaming(command: Sequence[str], root: Path, env: Dict[str, str], log_path: Path) -> int:
    try:
        child = subprocess.Popen(
            list(command),
            cwd=str(root),
            env=env,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            bufsize=0,
        )
    except FileNotFoundError:
        print("cache: command not found: " + str(command[0]), file=sys.stderr)
        return 127
    stream = getattr(sys.stdout, "buffer", None)
    assert child.stdout is not None
    with log_path.open("wb") as log:
        while True:
            chunk = child.stdout.read(8192)
            if not chunk:
                break
            log.write(chunk)
            log.flush()
            if stream is not None:
                stream.write(chunk)
                stream.flush()
            else:
                sys.stdout.write(chunk.decode("utf-8", "replace"))
                sys.stdout.flush()
    return child.wait()


def _copy_log(path: Path) -> None:
    stream = getattr(sys.stdout, "buffer", None)
    with path.open("rb") as log:
        if stream is not None:
            shutil.copyfileobj(log, stream)
            stream.flush()
        else:
            sys.stdout.write(log.read().decode("utf-8", "replace"))
            sys.stdout.flush()


def _cwd_root() -> Path:
    return git_root(Path.cwd())


def _checked_cache(env: Dict[str, str], root: Optional[Path]) -> Path:
    cache = default_cache_root(env)
    if root is not None:
        ensure_outside_repo(cache, root)
    return cache


def cmd_run(args: argparse.Namespace, env: Dict[str, str]) -> int:
    command = _command_of(args)
    root = _cwd_root()
    cache = _checked_cache(env, root)
    if is_disabled(env):
        return _run_streaming(command, root, env, Path(os.devnull))
    tools = collect_tools(env)
    shared, target_path, target_id = _target_plan(args, env, tools, command, cache)
    run_env = dict(env)
    if target_path is not None:
        TargetStore(cache).prepare(target_id)
        run_env["CARGO_TARGET_DIR"] = str(target_path)
    if args.jobs is not None:
        if args.jobs < 1:
            raise CacheError("--jobs must be at least 1", code=2)
        run_env.setdefault("CARGO_BUILD_JOBS", str(args.jobs))
    if shared:
        print("cache: shared cargo target " + str(target_path), file=sys.stderr)
    store = TaskStore(cache)
    targets = TargetStore(cache)
    target_lock = targets.lock(target_id) if target_path is not None else contextlib.nullcontext()
    if not args.task_cache:
        with target_lock:
            code = _run_streaming(command, root, run_env, Path(os.devnull))
        if target_path is not None:
            targets.touch(target_id)
        return code
    source = source_fingerprint(root)
    key = task_key(root, command, env, tools=tools, target_id=target_id, source=source)
    start = time.time()
    with store.lock(key):
        if not args.force:
            hit = store.read(key)
            if hit is not None:
                print("cache: hit " + key[:12], file=sys.stderr)
                if target_path is not None:
                    targets.touch(target_id)
                _copy_log(hit["log"])
                return 0
        temporary = store.temp_log(key)
        try:
            with target_lock:
                code = _run_streaming(command, root, run_env, temporary)
        except BaseException:
            try:
                temporary.unlink()
            except OSError:
                pass
            raise
        if code == 0:
            store.save(
                key,
                command,
                source,
                tools_fingerprint(tools),
                env_fingerprint(env),
                target_id,
                time.time() - start,
                temporary,
            )
        else:
            try:
                temporary.unlink()
            except OSError:
                pass
        if target_path is not None:
            targets.touch(target_id)
        return code


def cmd_key(args: argparse.Namespace, env: Dict[str, str]) -> int:
    command = _command_of(args)
    root = _cwd_root()
    cache = _checked_cache(env, root)
    tools = collect_tools(env)
    shared, target_path, target_id = _target_plan(args, env, tools, command, cache)
    source = source_fingerprint(root)
    key = task_key(root, command, env, tools=tools, target_id=target_id, source=source)
    print("repo: " + str(root))
    print("source: " + source)
    print("tools: " + tools_fingerprint(tools))
    print("env: " + env_fingerprint(env))
    print("target: " + (target_path.name if target_path is not None else (target_id or "-")))
    print("task: " + key)
    return 0


def cmd_status(args: argparse.Namespace, env: Dict[str, str]) -> int:
    root: Optional[Path] = None
    try:
        root = _cwd_root()
    except CacheError:
        root = None
    cache = _checked_cache(env, root)
    tasks = TaskStore(cache).status()
    targets = TargetStore(cache).status()
    print("cache: " + str(cache))
    print("tasks: %d entries, %d files, %s" % (tasks["entries"], tasks["files"], human_size(tasks["bytes"])))
    print("cargo targets: %d directories, %s" % (targets["targets"], human_size(targets["bytes"])))
    probe = cache
    while not probe.exists() and probe != probe.parent:
        probe = probe.parent
    try:
        free = shutil.disk_usage(probe).free
    except OSError:
        free = -1
    if free >= 0:
        print("disk free: " + human_size(free))
    return 0


def cmd_prune(args: argparse.Namespace, env: Dict[str, str]) -> int:
    root: Optional[Path] = None
    try:
        root = _cwd_root()
    except CacheError:
        root = None
    cache = _checked_cache(env, root)
    now = time.time()
    tasks = TaskStore(cache)
    targets = TargetStore(cache)
    task_cutoff = now - max(0.0, args.task_days) * 86400.0
    target_cutoff = now - max(0.0, args.target_days) * 86400.0
    planned_tasks = tasks.prune(task_cutoff)
    max_bytes = None if args.max_target_gb is None else int(args.max_target_gb * 1024**3)
    planned_targets = targets.prune(target_cutoff, max_bytes)
    task_bytes = sum(size for _, size in planned_tasks)
    target_bytes = sum(size for _, size in planned_targets)
    print("prune: " + ("apply" if args.apply else "dry run; pass --apply to remove"))
    print("task files: %d, %s" % (len(planned_tasks), human_size(task_bytes)))
    for path, size in planned_tasks:
        print("  " + str(path) + "  " + human_size(size))
    print("cargo targets: %d, %s" % (len(planned_targets), human_size(target_bytes)))
    for path, size in planned_targets:
        print("  " + str(path) + "  " + human_size(size))
    if args.apply:
        tasks.apply_prune(planned_tasks)
        targets.apply_prune(planned_targets)
    return 0


def main(argv: Optional[Sequence[str]] = None) -> int:
    args = parse_args(sys.argv[1:] if argv is None else argv)
    env = dict(os.environ)
    try:
        if args.action == "run":
            return cmd_run(args, env)
        if args.action == "key":
            return cmd_key(args, env)
        if args.action == "status":
            return cmd_status(args, env)
        if args.action == "prune":
            return cmd_prune(args, env)
        raise CacheError("unknown command: " + str(args.action), code=2)
    except CacheError as error:
        print("cache: " + error.message, file=sys.stderr)
        if error.hint:
            print("  next: " + error.hint, file=sys.stderr)
        return error.code
    except KeyboardInterrupt:
        return 130
