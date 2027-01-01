# Factkeep remote-development tools

A small, stdlib-only Python CLI for running Factkeep work on a remote machine while the laptop
stays a thin orchestrator. Each remote machine has one stable identifier. Work happens in a bare
repository plus per-task worktrees on the remote, and git is the only road between machines.
GitHub sync is the default; SSH-only **direct sync**, temporary **forwarded-agent** GitHub access,
and fast **cleanup** of an ephemeral machine are supported.

The CLI enforces the same gates for a local agent, Claude Code and DSH: no force, no deletion of
unbacked work, no secrets in git or argv, owner-gated pushes, and dry-run by default. The shared
skill and operator guide live elsewhere in the repository; this file is the tool's contract.

## Safety model

- **Dry run is the default.** Every mutating command writes nothing and creates no directories,
  refs, tmux sessions or pushes without `--apply`. Read-only checks are allowed in a dry run
  (including an SSH reachability probe, a read-only `status` probe, and a `push --dry-run`).
  `run` needs `--apply` to execute; without it, it only validates and prints the plan.
- **Local active state is local only.** `activate` writes
  `~/.local/state/factkeep/remote-dev/active.json` (dir 0700, file 0600; override the dir with
  `FACTKEEP_REMOTE_STATE_DIR`) holding only `{machine, task, branch, worktree, agent,
  activated_at}` — no addresses or secrets. It is never synced, committed or read by the remote.
  `deactivate` clears it offline; `cleanup --apply` clears it when it matches the cleaned machine.
- **Aliases are generated, not hand-written for you.** `setup --apply` regenerates the managed
  file `~/.config/factkeep/remote-dev/ssh_config` and installs one top-level `Include` in
  `~/.ssh/config`; `bootstrap --apply` runs the same sync before its remote work. An existing
  `Host <id>` whose `ssh -G <id>` hostname/user differs is a **conflict** (blocker): nothing is
  written and the user's alias is never shadowed. Existing `~/.ssh/config` content is preserved,
  the Include is never duplicated, and a one-time backup is made before the first change.
- **No shell for local commands.** Local commands are explicit argv lists (`shell=True` is never
  used). Remote commands run as one `ssh -o BatchMode=yes -o ConnectTimeout=10 -o
  ServerAliveInterval=30 -o ServerAliveCountMax=4 <address> bash -s` script on stdin; `--here`
  runs the same script locally through `bash -s`. Values are embedded with `shlex.quote`; no
  unquoted `user@host:path` is ever composed. The one scp-like form is a single argv token for
  direct `git push`/`git fetch` (`<address>:<git_dir>`), where the path is quoted by git and
  tilde-expanded by the remote git; it is tested with `@` and spaces in the path.
- **Owner-gated push.** `push` requires `--apply`, an explicit `--branch`, a nonblank `--reason`,
  the task branch `rd/<machine>/<task>` (never the base branch), and a clean worktree unless
  `--allow-dirty` (uncommitted work is **not** pushed). Identity is verified against
  `Hi <login>!`; a dry-run push runs before the real push. The git argv never contains
  `--force`, `--force-with-lease`, `--delete`, `--tags`, `--all`, `--mirror`, `--prune`, a `+`
  refspec or a deleting `:` refspec. A non-fast-forward stops. No tool can prove the owner said
  so; `--reason` is an audit gate and the skill states the rule honestly.
- **No destructive git.** Only fetch, fast-forward, add/remove worktree, explicit push, direct
  `send`/`bring`, and cleanup's explicit `--discard-dirty` override. There is no `git clean`,
  `reset --hard`, forced checkout, branch delete or forced worktree removal in the normal path.
  `worktree remove` is non-force and keeps the branch. `cleanup --discard-dirty` is the only
  place that force-removes dirty worktrees, and it says what is lost.
- **No secrets.** The CLI never reads or prints key material, never copies keys, never forwards
  the laptop's agent unless the machine has `_FORWARD_AGENT=1` or the command passes
  `--forward-agent`, and never changes global SSH/git config. `.env` is never synced, committed
  or printed. `status` reports key presence/mode only. Examples in this repository are invented;
  no home-folder path is written in tracked files (the repository's private-path check scans all
  files on disk, including tests and bytecode).
- **Shared machine.** No `sudo`, `apt`, global config edits, `pkill`/`killall`, or pattern kills.
  Only tmux sessions with the exact prefix `fk-<id>-` are touched by `cleanup`. Rust installs only
  in user space and only with `--install-rust`; no caches or other projects are deleted.
- **Disk guard.** `bootstrap` fails below 25 GiB free and warns below 40 GiB (overridable with
  `FACTKEEP_REMOTE_DISK_FAIL_GIB`/`_WARN_GIB`). `run` uses the same thresholds. Nothing is
  cleaned automatically.
- **Bytecode stays out.** `remote.py` sets `sys.dont_write_bytecode = True` before importing the
  package; tests disable bytecode and remove caches; `scripts/remote/.gitignore` ignores
  `__pycache__/`, `*.pyc` and `.pytest_cache/`. Run tests with `python3 -B` or
  `PYTHONDONTWRITEBYTECODE=1` so no `.pyc` can embed a home path.

## Prerequisites

- Python 3.9 or newer, standard library only (no third-party packages).
- `git` and OpenSSH `ssh` locally. `ssh -G <id>` is used for alias conflict detection.
- A repository checkout, and a `<repo>/.env` (copy `.env.example`) when not using `--here`.
- On the remote: a POSIX shell (`bash`), `git`, and for agents/cleanup, `tmux`; Node 24.x for
  pnpm (found on PATH, under `~/.nvm/versions/node/v24*/bin`, or via `_NODE_BIN`).
- No network is needed for the unit tests; the tests use a fake SSH backend and local git repos.

## Configuration (`<repo>/.env`)

`--env-file PATH` reads another file; `--here` needs no `.env`. Process environment variables
starting with `FACTKEEP_REMOTE_` override the same keys from the file.

**Machine list.** `FACTKEEP_REMOTE_MACHINES` is a comma-separated list. Each entry is either:

- `id=user@host` — the address is inline (and may contain `@`); or
- a bare `id` — the address comes from `FACTKEEP_REMOTE_<ID>_ADDRESS`.

Whitespace around entries is ignored. Empty entries, malformed IDs and duplicate IDs are errors.
IDs are lowercase kebab-case (`^[a-z][a-z0-9-]{1,31}$`); `local` and names starting with `ssh-`
are reserved. `<ID>` in per-machine keys is the ID uppercased with `-` replaced by `_`.

Example (invented values):

```dotenv
FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid,build-2
FACTKEEP_REMOTE_DEFAULT=build-1
FACTKEEP_REMOTE_BUILD_2_ADDRESS=owner@build-2.example.invalid
FACTKEEP_REMOTE_REPO_SLUG=owner/factkeep
FACTKEEP_REMOTE_BASE_BRANCH=main
```

Per machine (all optional except the address):

| Key | Default | Meaning |
| --- | --- | --- |
| `FACTKEEP_REMOTE_<ID>_ADDRESS` | — (required for a bare entry) | `user@host` SSH destination |
| `FACTKEEP_REMOTE_<ID>_GIT_DIR` | `~/Projects/factkeep.git` | remote bare repository |
| `FACTKEEP_REMOTE_<ID>_WORKTREE_ROOT` | `~/Projects/factkeep-wt` | remote task worktrees |
| `FACTKEEP_REMOTE_<ID>_GITHUB_LOGIN` | owner of `FACTKEEP_REMOTE_REPO_SLUG` | expected GitHub login for `Hi <login>!` |
| `FACTKEEP_REMOTE_<ID>_KEY` | `~/.ssh/id_gh` | remote GitHub key path (presence/mode only) |
| `FACTKEEP_REMOTE_<ID>_AGENT` | `claude` | default agent for `agent start` (`claude`/`dsh`) |
| `FACTKEEP_REMOTE_<ID>_NODE_BIN` | auto-detect Node 24.x | node binary or its directory |
| `FACTKEEP_REMOTE_<ID>_SYNC` | unset → read remote `factkeep.syncMode`, else `github` | `github` or `direct` |
| `FACTKEEP_REMOTE_<ID>_FORWARD_AGENT` | unset → read remote `factkeep.authMode` | `1` to forward the local ssh-agent |

Global: `FACTKEEP_REMOTE_BASE_BRANCH` (default `main`), `FACTKEEP_REMOTE_REPO_SLUG` (default:
derived from the local `origin` when it is a GitHub URL), `FACTKEEP_REMOTE_DEFAULT` (optional; must
name a configured machine), `FACTKEEP_REMOTE_DISK_FAIL_GIB` (25), `FACTKEEP_REMOTE_DISK_WARN_GIB`
(40). `FACTKEEP_REMOTE_STATE_DIR` overrides the local active-state directory (default
`~/.local/state/factkeep/remote-dev`; process environment wins, the repo `.env` value is also
honored). `.env` values for keys not starting `FACTKEEP_REMOTE_` are read by the parser only to
skip them; they are never printed or used by this tool.

Rust installation is **not** automatic: `bootstrap --install-rust` installs rustup in user space
(`rustup-init -y --default-toolchain none --profile minimal --no-modify-path`) only when `cargo`
is missing. Node 24.x is not installed by this tool; missing Node 24 is a blocker with a next
step. `pnpm@12.28.0` is installed under Node 24 when missing (`npm install --global
pnpm@12.28.0`, with a user-space fallback prefix under `~/.local/share/factkeep/remote-dev/pnpm`).

### Machine selection (`--machine`, `--here`, or auto)

Machine-capable commands accept `--machine <id>` or `--here`; they are mutually exclusive (both is
a usage error, exit 2). With neither flag, the tool selects in this order:

1. **Active machine** from `active.json` (see [Lifecycle](#lifecycle-activate-and-deactivate)), if
   it is still in `FACTKEEP_REMOTE_MACHINES` — probed; if unreachable the command fails with a
   hint to fix SSH, pass `--machine`, or `deactivate`. If the active machine was removed from
   `.env`, a warning is written to stderr and selection continues below.
2. `FACTKEEP_REMOTE_DEFAULT` if set — probed; if unreachable the command fails (no silent
   fallback).
3. Otherwise the first machine in list order that answers the read-only probe
   `ssh -o BatchMode=yes -o ConnectTimeout=5 <address> true`.
4. If none answers, the command fails with the tried IDs and a next step.

An explicitly named `--machine` always wins and is never silently replaced. `--here` ignores
active state. The chosen ID is reported in human output (`machine: <id>
(selected: active|auto|explicit|here)`) and JSON (`"machine": "<id>"`, `"selected":
"active"|"auto"|"explicit"|"here"`; `--here` reports `"here"`). `deactivate` returns selection to
the active -> default -> auto order without it.

**Task default from active state.** `pull`, `run`, `send`, `bring`, `agent start`, `agent attach`,
`agent logs` and `push` may omit `--task` when an active task exists: it uses `active.json`'s task
and reports `"task_selected": "active"` in JSON and `task: <t> (selected: active)` in human output.
`push` still requires an explicit `--branch` (owner gate) and `worktree create`/`remove` always
require an explicit `--task`. Without an active task, omitting `--task` is a usage error (exit 2)
with a next step.
`--here` derives the machine ID and paths from the checkout's git config: `factkeep.remoteId`,
`factkeep.baseBranch`, `factkeep.githubLogin`, `factkeep.worktreeRoot`, and the git common dir
from `git rev-parse --git-common-dir`. It requires being inside a bootstrapped worktree; it needs
no `.env` and rejects `--env-file`. `bootstrap`, `send`, `bring` and `cleanup` run from the laptop
and do not accept `--here`.

## SSH aliases (`machines` and `setup`)

`setup` is local-only and dry-run by default. It reads the machine list, renders a managed file
`~/.config/factkeep/remote-dev/ssh_config` with one concrete block per machine (in list order),
and ensures `~/.ssh/config` has a top-level `Include` of it before the first `Host`/`Match`:

```sshconfig
Host build-1
    HostName build-1.example.invalid
    User owner
    ServerAliveInterval 30
    ServerAliveCountMax 4
```

- **No `IdentityFile` is set** — the local login may use another method.
- The managed file is **regenerated** on every run: removing a machine from `.env` removes its
  alias on the next `setup --apply`. Stale blocks are not appended.
- If `~/.ssh/config` already has the top-level Include, it is left alone (idempotent; never
  duplicated); existing content is preserved. The Include is inserted before the first
  `Host`/`Match`, or appended when there is none. A one-time backup is written next to the config
  (`config.factkeep-remote-dev.bak`) before the first modification; an existing backup is never
  overwritten. If `~/.ssh/config` is absent it is created with the Include (no backup to make).
- **Conflict detection:** for each machine, `ssh -G <id>` (plus a read of matching user entries)
  is compared with the address's hostname/user. If an existing `Host <id>` resolves differently,
  the state is `conflict`, `setup` exits 1 and writes nothing; rename the existing alias or choose
  another machine ID. Same hostname/user is not a conflict. A matching alias with the managed
  Include is `configured`; otherwise `missing`.
- On success the output prints the resulting `ssh <id>` aliases. After `setup --apply` (or
  `bootstrap --apply`), `ssh <id>` works and DSH Execution Host discovery sees the aliases
  (including those from the top-level Include).
- `machines list [--json]` shows each ID, address, default marker, git_dir/worktree_root and
  alias state (`configured`/`missing`/`conflict`) without touching the remote. `machines show <id>
  [--json]` shows the non-secret settings and alias state.

`bootstrap --apply` runs the same alias sync before its remote bootstrap so the alias is ready
before any bootstrap work; the CLI itself keeps using the `.env` address for transport (the alias
is for humans, agents and DSH).

## Command reference

All commands print human text by default and accept `--json` for exactly one JSON document.
`--env-file` and `--json` may also be given before the command. Exit codes:

- `0` success (including a dry run with no blockers, and `fetch`/`pull` no-ops in direct mode);
- `1` blocker or failure (unreachable/unknown machine, config error, alias conflict, dirty tree,
  push gate refusal, identity mismatch, non-fast-forward, missing upstream, command failure...);
- `2` usage (argparse errors, both mode flags, invalid task/ID/branch syntax, missing required
  arguments, `--env-file` with `--here`, `--follow` with `--json`, `--ref` in GitHub-mode
  bootstrap).

Errors say what is wrong and what to do next. With `--json`, errors are also one JSON document
(`{"ok": false, "error": ..., "hint": ...}`).

| Command | Mode | Mutates? | Summary |
| --- | --- | --- | --- |
| `machines list [--json]` | local | no | list machines, addresses, alias states |
| `machines show <id> [--json]` | local | no | one machine's non-secret settings |
| `setup [--apply] [--json]` | local | `--apply` | regenerate ssh_config + Include; conflict check |
| `status [--machine\|--here] [--json]` | either | no | host/disk/tools/GitHub identity/repo/worktrees |
| `bootstrap [--machine] [--apply] [--from-local] [--ref R] [--base B] [--install-rust] [--forward-agent] [--json]` | laptop | `--apply` | check → plan → apply |
| `activate [--machine] [--task T] [--shell \| --agent claude\|dsh] [--prompt TEXT\|--prompt-file PATH] [--apply] [--json]` | laptop | `--apply` | select active machine/task; create worktree; open shell/agent session |
| `deactivate [--stop] [--json]` | laptop | local state | clear active state; `--stop` kills only the active tmux session |
| `fetch [--machine\|--here] [--apply]` | either | `--apply` | GitHub-mode fetch; direct-mode explain/skip |
| `worktree create --task T [--from REF] [--branch B] [--machine\|--here] [--apply]` | either | `--apply` | create branch `rd/<id>/<T>` + worktree |
| `worktree list [--machine\|--here] [--json]` | either | no | list registered worktrees (bare excluded) |
| `worktree remove --task T [--machine\|--here] [--apply]` | either | `--apply` | non-force remove; keeps branch |
| `pull [--task T] [--machine\|--here] [--apply]` | either | `--apply` | fast-forward only; GitHub or direct mode |
| `push [--task T] --branch B --reason TEXT [--allow-dirty] [--forward-agent] [--machine\|--here] [--apply]` | either | `--apply` | owner-gated GitHub push |
| `send [--task T] [--ref R] [--machine] [--apply]` | laptop | `--apply` | local ref → remote `refs/remotes/origin/<task-branch>` |
| `bring [--task T] [--machine] [--apply]` | laptop | `--apply` | remote task branch → local `refs/remotes/<id>/<task-branch>` |
| `run [--task T] [--detach] [--timeout-s N] [--machine\|--here] [--apply] -- ARGV...` | either | `--apply` | explicit argv in the task worktree; bounded output |
| `agent start [--task T] [--agent claude\|dsh] [--prompt TEXT\|--prompt-file PATH] [--machine\|--here] [--apply]` | either | `--apply` | start agent in tmux `fk-<id>-<T>` |
| `agent attach [--task T] [--machine\|--here] [--print]` | either | no | attach interactively or print the command |
| `agent list [--machine\|--here] [--json]` | either | no | list `fk-*` tmux sessions |
| `agent logs [--task T] [--follow] [--machine\|--here]` | either | no | bounded log tail or stream |
| `cleanup [--machine] [--apply] [--remove-repo] [--discard-dirty] [--json]` | laptop | `--apply` | tear down tool-owned remote state |

## Lifecycle: `activate` and `deactivate`

The lifecycle is venv-like:

```sh
python3 scripts/remote/remote.py setup --apply
python3 scripts/remote/remote.py bootstrap --apply            # or --from-local on a VPS
python3 scripts/remote/remote.py activate --task fix-123 --agent claude --apply
python3 scripts/remote/remote.py run --apply -- cargo test    # --task optional: active task is used
python3 scripts/remote/remote.py deactivate --stop
python3 scripts/remote/remote.py cleanup --apply --remove-repo
```

`activate` is dry-run by default. It resolves the machine (explicit `--machine`, else the active
machine if configured/reachable, else auto-select) and the task (`--task`, else the active task,
else the default `work`), validates the task/branch, and runs a read-only probe of the remote
repository, task worktree and tmux session. Without `--apply` it writes nothing: it reports the
existing worktree or says that `--apply` would create it, and exits 0 unless there is a blocker
(worktree on another branch/detached/unregistered/prunable, missing remote repo, missing tmux or
agent binary). With `--apply` it:

1. creates the task worktree with the same safe logic as `worktree create` if it is missing
   (default start `origin/<recorded base>`, fallback configured base; `--no-track`; never force);
2. ensures the session when requested:
   - `--shell`: open/attach tmux session `fk-<id>-<task>` in the worktree (a detached session is
     created when absent);
   - `--agent claude|dsh`: if the session exists, attach it; otherwise start it with the
     `agent start` semantics (`claude --name <task> [prompt]`; `dsh --profile headless --json
     <prompt>` logged). `--agent dsh` needs `--prompt`/`--prompt-file` when no session exists
     (usage error 2); `--shell` and `--agent` are mutually exclusive (usage error 2);
3. writes `active.json` (`{machine, task, branch, worktree, agent, activated_at}`). `agent` is the
   requested agent, else the previous active agent for the same machine/task, else null. State is
   written even for a state-only activation (no `--shell`/`--agent`);
4. attaches when stdin is a TTY: `ssh -t <address> tmux attach -t fk-<id>-<task>` (state is
   written first so commands inside see it active). **Non-TTY never hangs:** the session is
   created/checked and the exact attach command (`ssh -t <id> tmux attach -t fk-<id>-<task>`) is
   printed, exit 0. `--here` is not accepted by `activate`; it runs from the laptop.

`activate --json` includes `ok, command, mode, machine, selected, task, task_selected, branch,
worktree, agent, apply, dry_run, state_file, state, state_written, worktree_state,
worktree_action, session {name, mode, exists, action, attach_command, log}, attach_command,
warnings, blockers` (plus `attach_exit_code` for a TTY attach). Human output starts with
`machine: ... (selected: ...)` and `task: ... (selected: active|default|explicit)` and prints the
attach command, state path and next commands.

`deactivate [--stop] [--json]` clears `active.json`; it needs no `--apply` and works offline. If
nothing is active it reports `cleared: false` and exits 0 (idempotent). With `--stop` it also
kills **only** tmux session `fk-<id>-<task>` on the active machine (a single `tmux kill-session -t`
for that exact name; never `pkill`/patterns or other sessions). If the active machine is
unreachable or no longer in `.env`, the local state is still cleared and a warning is reported
(`stop_requested: true`, `stopped: false`); exit 0 for a cleared state. It never removes
worktrees, branches or the repository. `status` shows `active` (and still reports local active
state in its JSON error/human output when the machine is unreachable); `machines list`/`show` mark
the active machine/task. `cleanup --apply` clears active state when it matches the cleaned
machine (`active_cleared: true`). `setup` and `bootstrap` print a short next-step hint mentioning
`activate`.

### `status`

Read-only. Reports OS/arch/kernel/user, load and CPUs, disk free/total and inodes (where the OS
reports them), `git`, rust/cargo/rustup, Node 24.x (and the default Node path), npm, pnpm
(pinned 12.28.0), `rg`, `bwrap` usability, `tmux` (`tmux -V`), `claude`/`dsh`, `id_gh`
presence/mode/readability (never contents), GitHub identity from `Hi <login>!` (expected vs
actual), remote repo config (`factkeep.syncMode`, `factkeep.authMode`, base, remoteId, login,
worktreeRoot, `core.sshCommand`, fetch refspec), worktrees and the local `active` state. It
reports warnings (disk guard, missing Node/pnpm, unusable `bwrap`, missing id_gh, login mismatch,
forwarded-agent tradeoff...) but exits 0 when the probe completes; unreachable machines exit 1
and still report the local active state in the JSON error document (and as an `active:` line in
human output). Paths are shown with `~`.

### `bootstrap`

Check → plan → apply. Auto-select is allowed; `--machine` is optional. `--apply` syncs SSH
aliases first, then runs the remote check and apply. It verifies the remote login matches the
address user, `git`/Node 24, disk guard, and GitHub identity when GitHub auth is required.
Idempotent: repeat runs report `already` for unchanged config/aliases and are safe. It never
uses `sudo`/`apt`, never edits global SSH/git config, never touches `.env` or other projects.

Apply does:

1. initialise a bare repo at `git_dir` if missing, with origin `git@github.com:<slug>.git` and
   `remote.origin.fetch=+refs/heads/*:refs/remotes/origin/*`;
2. set repo-local `user.name`/`user.email` from the local git config and `factkeep.remoteId`,
   `factkeep.githubLogin`, `factkeep.worktreeRoot`, `factkeep.baseBranch`, `factkeep.syncMode`,
   `factkeep.authMode`;
3. in `id_gh` auth mode, pin repo-local
   `core.sshCommand='ssh -i "$HOME/.ssh/id_gh" -o IdentitiesOnly=yes -o BatchMode=yes'`; in
   `forward` mode, unset `core.sshCommand` (agent keys are offered before the remote default
   IdentityFile); in `none` mode, leave it unset;
4. install rustup in user space only with `--install-rust` and only if `cargo` is missing;
5. install pnpm 12.28.0 under Node 24 if needed;
6. GitHub mode: `git fetch --no-tags --no-recurse-submodules origin` (no prune/tags/submodules);
   Direct mode: no GitHub fetch — the local ref is pushed into the bare repo as
   `refs/heads/<base>` and `refs/remotes/origin/<base>` (see below).

Auth modes: `id_gh` (remote `~/.ssh/id_gh`, no forward), `forward` (temporary GitHub access via
`-A`), `none` (direct sync only, no GitHub auth). GitHub mode requires working auth and a matching
login. In direct mode a missing id_gh is allowed: authMode is recorded as `none`, GitHub checks
are skipped, and the output says how to add access later. With `--from-local --apply`, alias sync
and remote config happen before the local direct push; verification checks both remote refs equal
the pushed commit and all recorded config values.

### Direct sync (`--from-local`, `send`, `bring`)

`FACTKEEP_REMOTE_<ID>_SYNC=direct` (or `bootstrap --from-local`) makes the machine use SSH-only
sync; when `_SYNC` is unset the remote repo's `factkeep.syncMode` decides (default `github`).

- **Bootstrap:** `bootstrap --apply --from-local [--ref <local-ref>] [--base <branch>]`. Default
  ref is the current local branch. When the chosen ref is a local branch, the remote **base is
  that branch name** (`remote-dev:refs/heads/remote-dev` and
  `remote-dev:refs/remotes/origin/remote-dev`); a commit/tag/`origin/<branch>` ref keeps the
  configured base (`FACTKEEP_REMOTE_BASE_BRANCH`, default `main`), and an explicit `--base`
  overrides both. `factkeep.baseBranch` records the base. The bare repo still gets origin
  `git@github.com:<slug>.git` and the fetch refspec for later GitHub use, but bootstrap does not
  contact GitHub in direct mode. The direct push uses
  `git -C <local repo> push "<address>:<git_dir>" <ref>:refs/heads/<base> <ref>:refs/remotes/origin/<base>`
  (scp-like URL as one argv token; `~/...` and `@` in the path work because git quotes the remote
  path and git expands `~`).
- **`send --task T [--ref R] [--apply]`:** from the laptop, pushes a local ref (default current
  local branch) with `git push "<address>:<git_dir>" <ref>:refs/remotes/origin/<task-branch>`. It
  never pushes to `refs/heads/<task-branch>` (the checked-out remote branch is not moved). Then
  run `pull --task T --apply` on the remote side (or through the CLI).
- **`bring --task T [--apply]`:** fetches the remote branch into the local repo as
  `refs/remotes/<id>/<task-branch>` (for example `refs/remotes/build-1/rd/build-1/fix-123`),
  reports the SHA, and never merges, resets or checks out local branches. Review with `git show`.
- **`pull` in direct mode** does not fetch GitHub: it fast-forwards the task worktree from
  `origin/<task-branch>` if present, or reports no incoming updates. Clean/detached/in-progress
  gates still apply; diverged stops.
- **`fetch` in direct mode** reports that GitHub fetch is skipped and points at `send`/`bring`
  (a no-op with `--apply`).
- **`push`** remains the owner-gated GitHub push when auth (`id_gh` or `forward`) is configured.
  If the recorded auth mode is `none`, it fails with next steps pointing at `bring`/`send` or
  `--forward-agent` (never copies keys).

### `worktree`, `fetch` and `pull`

- `worktree create` creates `<worktree_root>/<task>` on branch `rd/<machine>/<task>` (or
  `--branch <valid branch>`), with `git worktree add --no-track -b` so it does **not** track the
  base. Default `--from` is resolved from the remote repo's `factkeep.baseBranch` (fallback:
  configured base) as `origin/<base>`, so a base recorded by `bootstrap --from-local` is used
  automatically. It refuses an existing branch, an existing path that is not a registered
  worktree, or a registered worktree on another branch; an existing matching worktree is
  idempotent. Dry-run checks and plans without creating dirs/refs.
- `worktree remove` removes a clean, attached, non-in-progress, unlocked worktree with
  `git worktree remove` (no `--force`) and keeps its branch.
- `fetch` (GitHub mode) runs `git fetch --no-tags --no-recurse-submodules origin` — no prune,
  tags or submodules. Dry-run plans; `--apply` runs.
- `pull` refuses dirty/untracked, detached, and in-progress states. GitHub mode requires an
  upstream (no upstream is a blocker with instructions), fetches origin (`--apply`), then
  `git merge --ff-only @{u}`; direct mode skips the fetch and uses `origin/<branch>`. Diverged
  stops for the owner; it never merges, rebases, stashes or cleans.

### `push`

Owner-gated as described in the safety model. The wrapper does, in one remote shell:
identity (`eval "$(ssh-agent -s)"`, trap kill, `ssh-add -q ~/.ssh/id_gh`, `ssh -T
git@github.com`, parse `Hi <login>!` and compare with the expected login), `git push --dry-run
--porcelain origin HEAD:refs/heads/<branch>`, the same push without force, set upstream, report
the local SHA and verify the remote ref SHA. Without `--apply`, read-only preflight checks run
identity (using the key directly or the forwarded agent) and `--dry-run` push, so mismatches and
non-fast-forwards are reported before any agent is started. `--allow-dirty` warns that
uncommitted work is not pushed. Push only the task branch; the base branch and any
non-`rd/<machine>/<task>` branch are refused.

### Temporary GitHub access (`--forward-agent` / `_FORWARD_AGENT=1`)

For an ephemeral machine (for example an hourly VPS) without a remote GitHub key, set
`FACTKEEP_REMOTE_<ID>_FORWARD_AGENT=1` or pass `--forward-agent` to `bootstrap`/`push`. SSH adds
`-A`; remote GitHub operations (`ssh -T`, git fetch/push) use the **local** ssh-agent. No remote
`id_gh` is required and `ssh-add` is not run remotely (the push wrapper omits the agent entirely
in forward mode). Bootstrap records `factkeep.authMode=forward` and does not pin `core.sshCommand`
to `id_gh`. Because the remote can use the forwarded agent as you while connected, use this only
for trusted/ephemeral machines and never in `Host *`; long-lived/shared machines should use their
own `id_gh`. `cleanup` closes the forwarded connection naturally. If a remote records
`authMode=forward`, `push`/`status` reconnect with `-A` automatically unless
`_FORWARD_AGENT=0` is explicit.

### `run`

`run` takes an explicit argv after `--`. Without `--apply` it only checks (worktree, disk guard)
and prints the plan. With `--apply` it executes the argv in the task worktree with **no shell
interpolation** (bash array/`-e` environment arguments or `exec "$@"`-style delivery, never a
joined command line). Output is combined stdout+stderr, kept as a bounded tail (~20,000 bytes) with
byte count and `truncated`; the exit code is reported and the CLI exits 1 if the command exits
nonzero or times out. `--timeout-s N` kills the foreground command after N seconds (using
`timeout` when present, otherwise a bash watchdog; 124/137 map to timed out). `--detach` uses
tmux session `fk-<id>-<task>-run`; only one may exist at a time; `--timeout-s` is ignored for
detached runs.

### Agent commands

- `agent start` requires an existing task worktree, tmux and the agent binary. It refuses an
  existing tmux session `fk-<id>-<task>`. `--agent` defaults to the machine `_AGENT` (`claude`).
  - `claude`: interactive in tmux, `claude --name <task>` (plus the prompt as an argument when
    given). No `--bare`, no `--dangerously-skip-permissions`.
  - `dsh`: `dsh --profile headless --json <prompt>` in tmux session `fk-<id>-<task>`, output
    appended to `~/.local/state/factkeep/remote-dev/logs/<id>/<task>.log`. A prompt is required
    (`--prompt` or a local `--prompt-file`).
  - Prompts are handed to tmux through the environment (`PROMPT`/`FK_ARG_n`), never interpolated
    into a shell line. Dry-run validates and plans; `--apply` creates the session.
- `agent attach --task <T> [--print]`: `--print` prints `ssh -t <id> tmux attach -t
  fk-<id>-<task>` (or local `tmux attach -t ...` for `--here`) without connecting; without
  `--print` it attaches interactively (the CLI uses the `.env` address for transport). `--json`
  with attach requires `--print`.
- `agent list [--json]`: lists tmux sessions whose names start `fk-`.
- `agent logs --task <T> [--follow]`: bounded tail of the dsh log; missing log is exit 1 with a
  next step. `--follow` streams `tail -n 50 -f` (not with `--json`).

### `cleanup`

Fast teardown for an ephemeral machine. Dry-run by default; auto-select allowed. It touches only
tool-owned things:

1. kills **only** tmux sessions whose name starts exactly `fk-<id>-`, one `tmux kill-session -t`
   per session (never `pkill`/`killall`/pattern kills);
2. removes clean worktrees registered in the remote bare repo (non-force); dirty or in-progress
   worktrees are blockers unless `--discard-dirty`, which force-removes them and warns that
   uncommitted work is lost; locked worktrees are blockers; missing/prunable registrations are
   pruned (`git worktree prune`);
3. removes the remote state directory `~/.local/state/factkeep/remote-dev` (logs/locks);
4. with `--remove-repo`, removes the bare repo at `git_dir` (warns that commits/branches are lost);
   without it the bare repo and its branches stay;
5. removes `worktree_root` only when it is empty (`rmdir`).

Any blocker aborts before mutation. It never touches other projects, caches, `/tmp` state,
other users' tmux servers, or the local `.env`. `--discard-dirty` and `--remove-repo` work
together to discard and remove everything.

## One-connection VPS flow

An hourly VPS needs one SSH-reachable machine and no preinstalled GitHub key:

```sh
# 1. Add it to .env (invented ID/address) and generate the SSH alias:
#    FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid
python3 scripts/remote/remote.py setup --apply

# 2. Bootstrap over SSH only, seeding the remote bare repo from the local branch:
python3 scripts/remote/remote.py bootstrap --apply --from-local --install-rust

# 3. Work remotely (default base is the branch you pushed; from main it is origin/main):
python3 scripts/remote/remote.py activate --task fix-123 --agent claude --apply
#    or: activate --task fix-123 --shell --apply; or worktree create + agent start
python3 scripts/remote/remote.py run --apply -- cargo test --workspace   # active task

# 4. Bring the committed task branch back to the laptop (no GitHub needed):
python3 scripts/remote/remote.py bring --task fix-123 --apply
#    review with: git show refs/remotes/build-1/rd/build-1/fix-123

# 5. Leave and tear the machine down (deactivate clears local state; --stop kills the session):
python3 scripts/remote/remote.py deactivate --stop
python3 scripts/remote/remote.py cleanup --apply --remove-repo
```

When the machine has no `factkeep.githubLogin`/repo slug, set
`FACTKEEP_REMOTE_REPO_SLUG=owner/repo` in `.env` (the remote origin URL and recorded login derive
from it). `send --task <T> --apply` pushes new local commits to the remote
`refs/remotes/origin/rd/<id>/<T>`; the remote then runs `pull --task <T> --apply`.

## Tests

```sh
PYTHONDONTWRITEBYTECODE=1 python3 -B -m unittest discover -s scripts/remote/tests -v
```

No network and no real SSH: tests use a fake `ssh` backend that executes transport scripts locally
against a fresh temporary HOME, maps GitHub git transport to local bare repositories, answers the
reachability probe, simulates `ssh -T git@github.com`, and delegates `ssh -G` to the real local
ssh so alias conflict detection is exercised. A fake `tmux`, `ssh-agent`, `ssh-add`, and fake
toolchain binaries (node/npm/pnpm/cargo/rg/agents/id) make probes deterministic. Tests cover:
`.env` list parsing (inline and bare addresses), precedence and validation; ID/task/branch/ref/path
validation; `@`/space/shell quoting; auto-selection (default, first healthy, all unreachable,
explicit unreachable); setup dry-run no-write, apply, Include placement/idempotence/backup, alias
removal and conflicts; status fields/redaction/tmux version; bootstrap direct and GitHub plans and
applies, derived base, forward-agent, disk guard, missing tools/identity; worktree
create/list/remove; fetch/pull (GitHub and direct); send/bring command construction and
no-`refs/heads` push for send; push gate refusals (missing/blank reason, base branch, wrong
namespace, dirty, non-FF, identity mismatch, no auth), forward-agent `-A`/no-`ssh-add`, and no
force flags; `run` explicit argv/no-interpolation/timeout/detach; agent start/attach/list/logs;
cleanup dry-run/dirty refusal/tmux prefix/repo keep-or-remove; activate/deactivate (state write
and 0600/0700 modes, `FACTKEEP_REMOTE_STATE_DIR`, dry-run no-write, active machine/task
selection and explicit overrides, `--here` unaffected, missing-worktree creation, shell/agent
non-TTY attach printing, TTY `ssh -t` attach, dsh prompt rules, exact-session `--stop`, offline
deactivate and offline status active display, `cleanup --apply` clearing active state);
task-scoped commands defaulting `--task` from the active state; setup/bootstrap `activate` hints;
exit codes and JSON errors; and a runtime-built private-literal guard over `scripts/remote/` and
`.env.example`.

## Limitations (MVP)

- No local build and no local checkout of remote branches; review with `bring` + `git show`, or on
  GitHub. `bring` writes only `refs/remotes/<id>/...`.
- No automatic commit, stash, merge, rebase, clean, branch deletion or force-push. Uncommitted work
  stays on the machine where it was made.
- No secret/`.env` provisioning over SSH; remote model credentials for DSH headless are the
  owner's decision. No rsync and no second source of truth.
- Node 24 is not installed by this tool; `rg` is checked/reported but not installed. `bwrap`
  usability is reported (on the audited box it is blocked by AppArmor; DSH Execution Host confined
  modes need a working sandbox; Full Access needs the owner's approval).
- npm/pnpm install and rustup download need network on the remote; failures say what failed and
  what remains. No automatic rollback after a partial apply (re-running is idempotent).
- `agent` supports `claude` and `dsh` only. No Codex template, no interactive remote DSH profile,
  no PR creation, no Windows remote, no reboot resilience.
- `--here` requires a bootstrapped checkout (factkeep config in the repo); on the laptop use
  `--machine` or auto-select. `cleanup` only removes this tool's paths and `fk-<id>-` sessions.
- The disk guard is a free-space threshold (and inode reporting); it does not predict build growth
  and never deletes caches automatically.
- A skill/README cannot enforce anything by itself: the CLI gates are the enforcement point; the
  owner's word for a push remains an audit/trust gate (`--apply`, explicit branch, non-blank
  reason, no force).

## Shared-machine rules

- No `sudo`, no `apt`, no global SSH/git config edits; repo-local config only.
- Do not touch other projects, caches, other users' tmux sessions or `/tmp` state. Use private
  `mktemp -d` dirs for scratch (run/bootstrap/cleanup). `cleanup` only kills `fk-<id>-` sessions
  one by one and only removes the configured bare repo/worktrees/state dir.
- Report load, disk and inodes from `status`; stop and ask before heavy or destructive work.
- Do not copy keys from the laptop. Forwarded-agent access is temporary and only for
  trusted/ephemeral machines; never configure it globally.
- Every error should name the failed gate and the next step. When a check blocks, do not work
  around it; fix the cause or ask the owner.
