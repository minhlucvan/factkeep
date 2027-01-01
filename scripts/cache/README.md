# Factkeep task and build cache

A Python 3.9+ stdlib-only wrapper that gives a checkout three cache layers and a small prune
command. It is for a machine that runs several worktrees or sessions of Factkeep and does not
want each one to rebuild the whole workspace.

The cache is outside the repository. A cache directory inside a checkout is refused, so writing
a cache never changes a source fingerprint, git status or the private-path check.

## Layers

| Layer | What it stores | Key | Invalidation |
| --- | --- | --- | --- |
| L0 provenance | Nothing; it is a fingerprint | git HEAD tree, every dirty or untracked file (content, mode, deleted), tool versions, the relevant environment | any such change |
| L1 task result | one successful command, its exit code 0 and its combined log | L0, repository root, exact argv and the target layer id | any L0 change, another argv or a force run |
| L2 shared cargo target | compiled dependencies for one rust toolchain and build environment | rustc/cargo versions, platform, machine, RUSTFLAGS, target, compiler and linker variables | a toolchain or build-environment change |
| L3 cleanup | nothing new; it prunes L1 and L2 | age and an optional target size | run by hand |

L0 ignores files git ignores: target caches, node_modules and .env. Lockfiles and
rust-toolchain.toml are tracked, so they are in it. Untracked source files are hashed too.
The environment is an allowlist of build/test variables (CARGO_*, RUST*, NODE_*, PNPM_*, CC,
CXX, AR, LD and a few date/locale ones); values are hashed and never stored, and names that look
like secrets are left out.

## Use

Run from a checkout. The shared cargo target is the default for a cargo command; a task result
is cached only with an explicit flag.

    python3 scripts/cache/cache.py run --task-cache -- cargo xtask check
    python3 scripts/cache/cache.py run --task-cache -- cargo xtask verify
    python3 scripts/cache/cache.py run -- cargo xtask app --check
    python3 scripts/cache/cache.py key -- cargo xtask verify
    python3 scripts/cache/cache.py status
    python3 scripts/cache/cache.py prune
    python3 scripts/cache/cache.py prune --apply

The wrapper prints the shared target on stderr, and a cache hit writes its note on stderr and
replays the stored log on stdout. A miss streams the command's combined output to stdout and
the log; a successful result is stored, a failure is not. The exit code of the command is the
exit code of the wrapper.

Options for run and key:

- --task-cache: reuse a successful result with the same key. Only read-only commands belong
  here: checks, tests, clippy, app --check, verify. A command that changes the repository
  (cargo xtask app, archive, doc generators) must not be skipped. A forced run still replaces the
  stored result when it succeeds. Do not cache a command that prints secrets: its log is stored.
- --force: run even when a result is cached.
- --shared-target / --no-shared-target: choose the L2 layer explicitly. Without a flag, an
  existing CARGO_TARGET_DIR is respected, FACTKEEP_CACHE_SHARED_TARGET=0 disables sharing, and
  otherwise a cargo command uses the shared target. Other commands are left alone.
- --jobs N: set CARGO_BUILD_JOBS=N when it is unset; useful to keep a shared build gentle.

Environment:

- FACTKEEP_CACHE_DIR: the cache root. Without it the platform cache directory is used
  (Library/Caches/factkeep on macOS, otherwise XDG_CACHE_HOME/factkeep or .cache/factkeep).
- FACTKEEP_CACHE_DISABLE=1: run the command directly, with no cache layers.
- FACTKEEP_CACHE_SHARED_TARGET=0: do not choose the shared target by default.

## Concurrency and the shared target

One cargo command at a time uses a shared target: the wrapper takes a file lock per target and a
second session waits with a message. This keeps two worktrees from replacing each other's
workspace binaries while tests run, and it keeps the load from several builds off the machine.

The shared target holds compiled dependencies once per toolchain and build environment across
worktrees. Cargo still rebuilds workspace crates whose package path differs, so a new worktree
gets the expensive dependencies and rebuilds only its own crates. Do not run cargo clean
through the wrapper when other sessions use the same shared target; clean a worktree target
with --no-shared-target instead. A command outside the wrapper is not serialized.

A task key includes the repository root, so the L1 task cache is per worktree. L2 is the layer
that is shared across worktrees.

## Cleanup

prune is a dry run unless --apply is passed. It prints what it would remove and never touches
the repository. Defaults: task results older than 14 days and shared targets unused for 30 days.
--max-target-gb N also removes the oldest targets until the layer fits N GiB. A target's age is
its .factkeep-used marker, written after each run. Do not prune while a build is running.

## Remote development

The script is tracked with the source, so it works in a remote task worktree too. Run it inside
the worktree through remote.py, for example:

    python3 scripts/remote/remote.py run --apply -- python3 scripts/cache/cache.py run --task-cache -- cargo xtask verify

The remote has its own cache root and its own shared target; nothing in the cache is synced.
A machine with several task worktrees gets the same L2 reuse and one-build-at-a-time rule.

## Tests

    PYTHONDONTWRITEBYTECODE=1 python3 -B -m unittest discover -s scripts/cache/tests -v

The tests use a temporary git repository and cache directory, a fake cargo executable and a
counting command; they need no network and no real build. They cover key invalidation
(tracked, untracked, ignored, command, toolchain, target), secret-free keys and logs, hit and
replay, failures not cached, force, source changes, disabled mode, shared/forced/explicit
targets, a cache inside the repository refused, status, and prune dry-run versus apply.
