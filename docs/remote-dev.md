# Remote development

Factkeep's Rust, web and `cargo xtask verify` work can run on a remote Linux machine with disk to
spare, while the laptop stays a thin orchestrator: it starts work, approves it, and reviews the
result through git. A shared skill and the CLI `scripts/remote/remote.py` make the same rules hold
from Claude Code, DeepSeek Harness (DSH), and a human shell.

Any SSH-reachable Linux machine works, including an hourly VPS used for one job. `github` sync
uses GitHub as the hub when the remote has the owner's key; `direct` sync moves git refs over SSH
when it does not. `cleanup` tears down what the tool created on an ephemeral machine, and
temporary GitHub access can be forwarded from the laptop's ssh-agent when it is needed.

This page is the operator guide. [scripts/remote/README.md](../scripts/remote/README.md) is the CLI
reference, and [the research note](research/remote-dev/README.md) records why the protocol looks
like this. Everything here is code work: it does not change what Factkeep promises its users.

**Machine names and addresses are local only.** They live in `.env` at the repository root, which
is ignored by `.gitignore`, and they never enter git, docs, issues, or reports. The tracked
[`.env.example`](../.env.example) and every example on this page use invented values: `build-1`, `build-2`,
`owner@build-1.example.invalid`, `owner`. `.env` is not synced to the remote.

## Before you start

On the laptop:

- Python 3.9 or newer (the CLI uses the standard library only), `git`, and an SSH client that can
  reach the remote machine. The login key, passphrase, or hardware key you use to reach it is
  yours; the tool does not manage it.
- A checkout of this repository. For `github` sync its `origin` is the GitHub repository the
  remote clones, and you have push access there as the owner. `direct` sync works from local git
  history and needs no GitHub account or key on the remote. Local `git user.name` and
  `user.email` should be set, because bootstrap copies them as the remote commit identity.

On the remote machine:

- Linux with `bash`, `git`, `python3`, `tmux`, and a working SSH server for your account.
- User-space Node 24.x (already installed; bootstrap does not install Node), `pnpm` 12.28.0, and
  `rg`. `bootstrap` checks them and installs pnpm under the pinned Node if needed; it never uses
  `sudo` or `apt`.
- `claude` and/or `dsh` on the login `PATH`, or at a path you note in `.env`, for remote agent
  sessions. A DSH Execution Host workspace also needs remote Node 24.x and `rg`.
- Optional: Rust, installed in user space by `bootstrap --install-rust` only when you ask.
- For `github` sync (the default): `~/.ssh/id_gh`, the owner's personal GitHub key, present and
  authorized as the owner on GitHub. Never copy it from the laptop or print it.
- For `direct` sync: no GitHub key or account on the remote. `bootstrap --from-local` pushes a
  local ref over SSH into the remote bare repo, and `bring` fetches the task branch back.
- For temporary GitHub access without a remote key: `--forward-agent` or
  `FACTKEEP_REMOTE_<ID>_FORWARD_AGENT=1` forwards the laptop's ssh-agent for the connection. Use
  it only on a trusted, ephemeral machine; see
  [Temporary GitHub access](#temporary-github-access-agent-forwarding).

The host key of the remote should already be known to `ssh` on the laptop (connect once by hand if
it is not). The tool never accepts a new host key by itself.

## 1. Put the machines in `.env`

`.env` sits in the repository root and is ignored by the repository's `.gitignore` (`.env` and
`.env.*`, with `!.env.example`). It is local only: never commit it, never add it with `git add -f`,
and never copy its real values into a tracked file.

It lists one or more remote machines. Each entry in `FACTKEEP_REMOTE_MACHINES` is
`<id>=<user>@<host>`, and the command-line tool splits it on the first `=` and the first `@`, so a
bare ID can take its address from a separate key. Invented example:

```sh
# Comma-separated list; each entry may carry its address inline.
FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid,build-2=owner@build-2.example.invalid

# Optional: prefer this machine when --machine is omitted.
FACTKEEP_REMOTE_DEFAULT=build-1
```

The same list written with separate address keys:

```sh
FACTKEEP_REMOTE_MACHINES=build-1,build-2
FACTKEEP_REMOTE_BUILD_1_ADDRESS=owner@build-1.example.invalid
FACTKEEP_REMOTE_BUILD_2_ADDRESS=owner@build-2.example.invalid
```

An ephemeral machine that should sync directly over SSH instead of through GitHub, with invented
values:

```sh
FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid,vps-1=owner@vps-1.example.invalid
FACTKEEP_REMOTE_VPS_1_SYNC=direct
```

An ID is kebab-case: `^[a-z][a-z0-9-]{1,31}$`, with no dots, `@`, `_`, or slashes. Reserved IDs
are `local` and anything starting with `ssh-` (DSH derives the handle `ssh-<id>`). In per-machine
key names, uppercase the ID and write `-` as `_`, so `build-1` uses `FACTKEEP_REMOTE_BUILD_1_*`.

| Key | Default | Meaning |
| --- | --- | --- |
| `FACTKEEP_REMOTE_MACHINES` | none; required | Comma-separated machine list. |
| `FACTKEEP_REMOTE_DEFAULT` | none | ID to choose when `--machine` is omitted. |
| `FACTKEEP_REMOTE_<ID>_ADDRESS` | none | `user@host`; required when the list entry is a bare ID. |
| `FACTKEEP_REMOTE_<ID>_GIT_DIR` | `~/Projects/factkeep.git` | Remote bare repository. |
| `FACTKEEP_REMOTE_<ID>_WORKTREE_ROOT` | `~/Projects/factkeep-wt` | Remote directory for task worktrees. |
| `FACTKEEP_REMOTE_<ID>_GITHUB_LOGIN` | derived from the repository slug | Login expected in the push identity check. |
| `FACTKEEP_REMOTE_<ID>_KEY` | `~/.ssh/id_gh` | Remote GitHub key used for clone and push in `github` mode. |
| `FACTKEEP_REMOTE_<ID>_AGENT` | `claude` | Default agent for `agent start`. |
| `FACTKEEP_REMOTE_<ID>_NODE_BIN` | auto-detected Node 24.x | Path to the remote Node 24.x binary, or its directory; Node 24.x must already exist. |
| `FACTKEEP_REMOTE_<ID>_SYNC` | unset: read remote `factkeep.syncMode`, else `github` | `github` or `direct`; see [Sync modes](#5-sync-modes-github-and-direct). |
| `FACTKEEP_REMOTE_<ID>_FORWARD_AGENT` | unset: read remote `factkeep.authMode` | `1` forwards the laptop's ssh-agent for temporary GitHub access. |
| `FACTKEEP_REMOTE_BASE_BRANCH` | `main` | Fallback base branch when the remote records none, and the base for `direct` bootstrap from a non-local ref; `--base` overrides. |
| `FACTKEEP_REMOTE_REPO_SLUG` | derived from local `origin` | `owner/repo` the remote clones. |
| `FACTKEEP_REMOTE_DISK_FAIL_GIB` | `25` | `bootstrap` refuses below this much free disk. |
| `FACTKEEP_REMOTE_DISK_WARN_GIB` | `40` | `bootstrap` warns below this much free disk. |
| `FACTKEEP_REMOTE_STATE_DIR` | `~/.local/state/factkeep/remote-dev` | Local directory for the active state (`active.json`), from the environment or `.env`; never synced to the remote. |

`--env-file <path>` (before or after the command) reads another file instead of `.env`; `--json`
likewise works before or after the command. Process environment variables starting with
`FACTKEEP_REMOTE_` override the file. The local output of `machines list` may show each machine's
address; that output stays on the laptop and is never put in a commit, issue, or report. If you
run from a linked worktree that has no `.env`, point `--env-file` at the checkout that has it.
`--here` needs no `.env`, and `--env-file` together with `--here` is a usage error.

Even in `direct` mode the tool wants an expected GitHub login: it comes from `_GITHUB_LOGIN`, or
from the repository slug (`_REPO_SLUG`, else the local `origin`). If the local checkout has no
GitHub `origin`, set `FACTKEEP_REMOTE_REPO_SLUG=owner/factkeep` and/or
`FACTKEEP_REMOTE_<ID>_GITHUB_LOGIN=owner` in `.env`.

### How a machine is chosen

For any command that needs a machine:

1. `--machine <id>` uses that machine. An unknown or unreachable explicit machine is an error; the
   tool never silently switches away from it.
2. Without `--machine`, if local active state names a machine that is still configured, the tool
   prefers it (see [section 4](#4-the-remote-environment-activate-work-deactivate-cleanup));
   if it is configured but unreachable the command fails (it never silently switches). If the
   active machine is no longer in `.env`, the tool warns and auto-selects. Otherwise it chooses
   `FACTKEEP_REMOTE_DEFAULT` if it is set (probed; if it is unreachable the command fails and
   never silently falls back), and otherwise the **first machine in the list that answers** a
   quick read-only SSH probe. Human output starts with `machine: <id> (selected:
   explicit|active|auto|here)`; `--json` reports `"machine": "<id>"` and `"selected"` one of
   those values. If no machine answers, it fails with the next step.
3. `--here` bypasses selection and runs on the current remote machine, reading the ID from the
   checkout's `git config factkeep.remoteId`. It needs no `.env`.
4. Passing both `--machine` and `--here`, or using `--here` outside a checkout, is a usage error.

This is the point of the skill's default: an agent or a person on the laptop runs commands
**without** `--machine`, gets `build-1` (the auto-selected ID) printed back, and uses that ID in
the task branch, session name, and report. Pin `--machine build-2` only when the owner asks for
that machine or two machines are configured and the work belongs to one.

## 2. Generate the SSH aliases with `setup`

You do not hand-write `Host` blocks. `remote.py setup` regenerates a managed SSH config from
`.env`:

```sh
python3 scripts/remote/remote.py setup          # plan only
python3 scripts/remote/remote.py setup --apply  # write the managed file and the Include
```

It writes `~/.config/factkeep/remote-dev/ssh_config` with one concrete `Host <id>` block per
machine — `HostName` and `User` from the address, plus `ServerAliveInterval 30` and
`ServerAliveCountMax 4`. It sets no `IdentityFile`, so your local login keeps using your agent,
key, or other settings as before. The managed file is regenerated from `.env` on each
`setup --apply`, so stale `Host` blocks are removed: removing a machine from `.env` removes its
alias on the next run.

It also ensures that `~/.ssh/config` has a top-level `Include` of
`~/.config/factkeep/remote-dev/ssh_config`. If the `Include` is missing, it is inserted before
the first `Host` or `Match` block (or appended when there is none), the existing file is backed
up once (when it exists) to `~/.ssh/config.factkeep-remote-dev.bak`, and existing content is preserved; running
`setup --apply` again is a no-op. After that, `ssh build-1` behaves like a local alias, and DSH
Execution Host discovery sees the concrete alias as `ssh-build-1` (with the default `ssh-` handle
prefix).

`setup` is local only and never contacts the remote. The CLI itself keeps using the address from
`.env` for transport; the alias is for humans, agents, and DSH.

**Conflicts.** If `~/.ssh/config` already defines a `Host <id>` with a different host or user, the
tool compares the effective settings with `ssh -G <id>` and stops with a conflict (exit 1) without
writing anything, instead of silently shadowing your alias. `machines list` shows each ID's alias
state as `configured`, `missing`, or `conflict`. To resolve a conflict, choose an unused ID in
`.env`, or remove your own block yourself; the tool does not edit blocks it did not write.

## 3. Bootstrap a machine

```sh
python3 scripts/remote/remote.py bootstrap                 # check and plan
python3 scripts/remote/remote.py bootstrap --apply         # carry out the plan
python3 scripts/remote/remote.py bootstrap --apply --install-rust   # also install Rust in user space
python3 scripts/remote/remote.py bootstrap --apply --from-local --install-rust   # direct sync from a local ref
python3 scripts/remote/remote.py bootstrap --apply --from-local --base main   # direct sync with an explicit remote base
python3 scripts/remote/remote.py bootstrap --apply --forward-agent   # temporary GitHub access
```

`bootstrap` is check → plan → apply. Without `--apply` it changes nothing on either machine. With
`--apply` it is safe to run again. It takes the auto-selected machine or `--machine <id>` (not
`--here`). It:

1. On `--apply`, runs the alias sync from `setup` first (idempotent), so `ssh <id>` works
   afterwards.
2. Confirms the SSH connection, that the host key is already known, and the disk, inode, and load
   state. The default disk guard fails below 25 GiB free and warns below 40 GiB; the thresholds
   are `FACTKEEP_REMOTE_DISK_FAIL_GIB` and `FACTKEEP_REMOTE_DISK_WARN_GIB`.
3. Installs Rust in user space only when `--install-rust` is given:
   `rustup-init -y --default-toolchain none --profile minimal --no-modify-path`, with
   `~/.cargo/bin` on the helper's `PATH`; `rust-toolchain.toml` then selects the pinned channel and
   components. No `sudo`, no `apt`.
4. Requires Node 24.x to already exist on the remote (or its binary or directory named by `_NODE_BIN`); bootstrap
   does not install Node and stops with a blocker when it is missing. It puts the Node 24.x
   directory on the helper's `PATH` (non-interactive SSH otherwise finds Node 18), installs or
   activates `pnpm` 12.28.0 under it if needed (`npm install -g pnpm@12.28.0`, with a user-space
   fallback prefix), and checks `rg` and the `bwrap` state. If an earlier `pnpm install` ran under
   Node 18, optional native bindings (for example `@rolldown/binding-linux-x64-gnu`) can be
   missing; run `pnpm install --force --frozen-lockfile` with Node 24 on `PATH` to reinstate
   them.
5. Gets the repository and the GitHub identity, according to the mode:
   - **`github` (default):** verifies `~/.ssh/id_gh` and a matching GitHub login before cloning;
     clones the bare repository at `~/Projects/factkeep.git` from `git@github.com:<slug>.git` with
     a normal remote-tracking refspec; discovers the base branch; sets repository-local
     `core.sshCommand` (`ssh -i "$HOME/.ssh/id_gh" -o IdentitiesOnly=yes -o BatchMode=yes`),
     `user.name` and `user.email` from your local git config, `factkeep.remoteId`,
     `factkeep.githubLogin`, `factkeep.worktreeRoot`, `factkeep.baseBranch`, `factkeep.syncMode`,
     and `factkeep.authMode`.
   - **`direct` (`--from-local [--ref <local-ref>]`):** does not require GitHub auth on the
     remote. Initializes the bare repository and pushes the chosen local ref over SSH directly
     (`git push "<address>:<git_dir>"`) as the remote's `refs/heads/<base>` and
     `refs/remotes/origin/<base>`. The local ref defaults to the current local branch (`--ref`
     selects another); when it is a local branch, `<base>` is that branch's name (so `main` gives
     `main`, and a branch `remote-dev` gives `remote-dev`). With a commit, tag, or
     `origin/<branch>` ref, `<base>` stays `FACTKEEP_REMOTE_BASE_BRANCH` (default `main`);
     `--base <branch>` overrides either way. Only that committed ref travels, and uncommitted
     local changes stay local (bootstrap warns). It records `factkeep.syncMode=direct`,
     `factkeep.baseBranch=<base>`, and the rest of the repository-local configuration, and still
     sets the commit identity. If `id_gh` exists on the remote it still pins `core.sshCommand`
     and the login; if not, it records `factkeep.authMode=none`, skips GitHub auth checks, and
     says how to add GitHub access later.
   - **Forwarded agent (`--forward-agent` or `FACTKEEP_REMOTE_<ID>_FORWARD_AGENT=1`):** SSH adds
     `-A` and GitHub operations use the laptop's ssh-agent. Bootstrap skips the remote `id_gh`
     requirement and `ssh-add`, records `factkeep.authMode=forward`, and does not pin
     `core.sshCommand` to `id_gh` (agent keys are offered before the remote's default
     `IdentityFile`). See [Temporary GitHub access](#temporary-github-access-agent-forwarding).
6. Never edits global SSH or git configuration, never touches other projects or `.env`, and never
   prints secrets.

`status` is read-only and shows the same picture without changing anything: the selected machine
and address, OS/arch/user, disk and inodes, load, git, Rust and Cargo, Node 24 path/version and
pnpm, `rg`, `bwrap`, tmux, agents, the remote repository and its worktrees, its `factkeep.syncMode`
and `factkeep.authMode`, whether `id_gh` is present (and not its contents), and the expected and
actual GitHub login. It exits 0 when the probe is collected and 1 when the machine is unreachable.

### Remote layout

```text
~/Projects/
  factkeep.git/                  # bare object store; shared config for every worktree
    config                       # core.sshCommand, user.name/email, remote.origin.fetch, factkeep.*
  factkeep-wt/
    <task>/                      # linked worktree on branch rd/<machine>/<task>
      AGENTS.md, CLAUDE.md, .agents/skills/remote-dev/, .claude/skills/remote-dev -> ...
~/.local/state/factkeep/remote-dev/
  logs/<machine>/<task>.log      # agent and run logs
```

A bare repository plus per-task worktrees means there is no canonical working directory to dirty
by accident, and shared configuration in `factkeep.git/config` covers every worktree. Removing a
worktree keeps its branch. The remote copies of the paths in the table above are stored as
`~/...` and expanded against the remote home folder, which may contain unusual characters such as
`@`; every path is passed as data or quoted, never composed into an unquoted `user@host:path`.

## 4. The remote environment: activate, work, deactivate, cleanup

The lifecycle is venv-like. `setup` and `bootstrap` prepare the environment, `activate` enters it,
work happens on the remote, `deactivate` leaves it (nothing is deleted), and `cleanup` tears down
the remote environment when you no longer need it.

```sh
# Once per machine: local SSH aliases, then the remote environment.
python3 scripts/remote/remote.py setup --apply
python3 scripts/remote/remote.py bootstrap --apply

# Enter: write the local active state and create the task worktree if it is missing.
python3 scripts/remote/remote.py activate --task fix-123 --agent claude --apply
#   or enter a remote tmux shell in the worktree:
python3 scripts/remote/remote.py activate --task fix-123 --shell --apply

# Work: from any session (Claude Code, DSH, or a shell), omit --machine and --task.
python3 scripts/remote/remote.py run --apply -- cargo test -p factkeep

# Leave: clear the active state; --stop also stops only the active tmux session.
python3 scripts/remote/remote.py deactivate --stop

# Tear down the remote environment (the bare repo only with --remove-repo).
python3 scripts/remote/remote.py cleanup --remove-repo --apply
```

**What activation is.** `activate` writes a small local state file,
`~/.local/state/factkeep/remote-dev/active.json` (the state directory is overridden by
`FACTKEEP_REMOTE_STATE_DIR`, in the environment or `.env`; the file is mode 0600 and its directory
0700): the machine ID, task, branch, worktree path, agent, and time. It is local only, holds no
address or secret beyond the machine ID, and is never synced. It is
machine-wide, not per shell, so any new Claude Code, DSH, or human session on this laptop gets the
same active machine and task.

- With active state, omit `--machine` and `--task`: the CLI uses the active machine and, for
  task-scoped commands (`pull`, `run`, `send`, `bring`, `agent start`/`attach`/`logs`, `push`),
  the active task, and reports the active selection (`selected: active`, and `task_selected:
  active` in `--json`). `push` still requires its explicit `--branch`; `worktree create` and
  `worktree remove` keep an explicit `--task`. `status` and `machines list` show the active
  machine and task; `status` still reports local active state when the machine cannot be reached
  (exiting 1).
- Explicit `--machine <id>` or `--task <t>` always wins. `--here` is unaffected by active state
  and never uses it. If the active machine is no longer in `.env`, the tool warns and
  auto-selects; if it is configured but unreachable, the command fails rather than silently
  switching. With no `--task` and no active task, a task-scoped command is a usage error (exit 2).
- Without active state, the CLI auto-selects from `.env` as described in section 1.
  `deactivate` returns to that auto-selection.
- `activate [--machine <id>] [--task <t>] [--agent claude|dsh] [--prompt <text>|--prompt-file
  <path>] [--shell] [--apply]` is laptop-side (no `--here`). `--shell` and `--agent` are mutually
  exclusive (usage error). Machine choice is explicit `--machine`, then the active machine if it
  is still configured, then auto-select. `--task` defaults to the current active task, otherwise
  `work`.
- Without `--apply`, `activate` validates (read-only) and prints the plan; a missing worktree is
  planned as "will create with `--apply`", not a blocker. With `--apply` it creates a missing
  worktree with the same safe worktree logic (never force, never commit or push) and writes the
  state.
- `--shell` opens or attaches the remote tmux shell session `fk-<id>-<task>` in the worktree;
  `--agent claude|dsh` starts the agent if no session exists and attaches, or attaches to an
  existing session. `--agent dsh` needs a prompt when it starts a session (usage error without
  one). An interactive attach runs only on a terminal: when stdin is not a TTY (an agent tool
  call, a pipe), the command ensures the detached session, prints the exact attach command
  (`ssh -t <id> tmux attach -t fk-<id>-<task>`) or log command, and returns 0 instead of hanging.
- `deactivate` clears the local active state and needs no `--apply`; it works offline and is
  idempotent (no active state exits 0). `--stop` also stops only the active `fk-<id>-<task>` tmux
  session (never another session); if the machine cannot be reached or is no longer configured it
  still clears the state and warns. The worktree and branch stay; it never removes worktrees or
  the repo.
- `cleanup` (section 9) removes the remote environment itself; it is the teardown, not the leave.
  `cleanup --apply` also clears the local active state when it matches the cleaned machine
  (`active_cleared: true` in `--json`). Deactivating first is still the clearest sequence.

**What activation does not do.** It does not rewrite or switch your local checkout, change your
shell or `PATH`, or sync files. The remote task worktree is the working copy; the laptop stays
thin.

In Claude Code, DSH, or a plain shell on the laptop, the workflow is the same:

- Run the CLI with active state (omit `--machine`/`--task`) or without `--machine` to auto-select
  from `.env`. Report the selected machine ID and task. Do not change daily habits to name a
  machine.
- `run` and `agent start` work in the task worktree on the remote; edits, searches, builds, tests,
  and commits happen there. The laptop does not build and does not get a new source tree.
- On the remote — a remote agent session, an SSH shell in the worktree, or DSH Execution Host
  bash — use the remote-side commands with `--here`. Never use `--machine` there. `setup` and
  `machines` are local only; `bootstrap`, `send`, `bring`, and `cleanup` run from the laptop and
  do not accept `--here`.
- Pin `--machine <id>` or `--task <t>` only when the owner names another machine or task, or
  several are configured and the work belongs to one.
- Sync mode is per machine: `github` (default) or `direct`, set in `.env` or by
  `bootstrap --from-local`. In `direct` mode, local work reaches the remote with `send` and comes
  back with `bring`; see [Sync modes](#5-sync-modes-github-and-direct).

From Claude Code or DSH on the laptop, the tracked skill at `.agents/skills/remote-dev/SKILL.md`
(and the Claude Code symlink `.claude/skills/remote-dev`) tells the agent this protocol. From DSH
with Execution Host, the same skill is read from the remote checkout. See
[Skill discovery](#11-skill-discovery) below.

## 5. Sync modes: `github` and `direct`

Two modes move git refs. `.env` sets `FACTKEEP_REMOTE_<ID>_SYNC=github|direct` (default `github`),
and the remote bare repo records the choice as `factkeep.syncMode`; the CLI reads the remote value
when `.env` does not set `_SYNC`. `bootstrap --from-local` selects `direct` for that run.

| | `github` (default) | `direct` |
| --- | --- | --- |
| When | The remote has `id_gh`; GitHub is the hub. | No GitHub account or key on the remote; any SSH-reachable machine, including an hourly VPS. |
| Bootstrap | Clones the GitHub bare repo. | `bootstrap --from-local [--ref <local-ref>] [--base <branch>]` pushes a local ref over SSH as the remote's `refs/heads/<base>` and `refs/remotes/origin/<base>`; for a local branch ref, `<base>` is its branch name unless `--base` overrides. |
| Local to remote | Push a branch to GitHub; the remote runs `fetch`. | `send --task <t> [--ref <local-ref>]` writes the remote's `refs/remotes/origin/<task-branch>`; the remote then runs `pull --task <t>`. |
| Remote to local | Remote `push` to `origin` (owner-gated); local `fetch` and review. | `bring --task <t>` fetches the remote task branch into local `refs/remotes/<id>/<task-branch>`; no local branch moves. |
| `fetch` / `pull` | GitHub fetch; pull fast-forwards the upstream. | `fetch` skips GitHub and points at `send`/`bring`; `pull` fast-forwards from `origin/<task-branch>` or reports no incoming updates. |
| `push` | Owner-gated GitHub push. | Owner-gated GitHub push only when GitHub auth exists (remote `id_gh` or a forwarded agent); otherwise use `bring` and integrate locally. |

Task-scoped commands (`pull`, `run`, `send`, `bring`, `agent start`/`attach`/`logs`, `push`) may
omit `--task` while active state names a task.

`send` never writes `refs/heads/<task-branch>` (that would move a checked-out branch). `bring`
never merges or resets a local branch. `pull` keeps its clean/detached/in-progress and
fast-forward-only gates in both modes. `worktree create --from origin/<base>` works in `direct`
mode because bootstrap placed `origin/<base>` in the remote bare repo. The tool never
force-pushes, deletes branches, or integrates on its own.

## 6. The daily loop

1. **Choose the handoff ref.** The owner names a branch or commit that is already on GitHub (or,
   in `direct` mode, in the local repository); push it first if needed. Never assume `main`, and
   never let a dirty laptop tree silently differ from the remote's starting point.
2. **Create the task worktree and activate it.** With active state, later commands can omit
   `--machine` and `--task`:

   ```sh
   python3 scripts/remote/remote.py activate --task fix-123 --apply
   ```

   `activate` prints the chosen machine (for example `build-1`), writes the local active state,
   and creates `~/Projects/factkeep-wt/fix-123` on branch `rd/build-1/fix-123` if it is missing.
   The worktree starts from `origin/<base>`: the remote's recorded `factkeep.baseBranch` first,
   falling back to `FACTKEEP_REMOTE_BASE_BRANCH`; pass `--from <ref>` for another start. A task
   slug is `[a-z0-9][a-z0-9-]{0,31}`; `--branch` names another valid branch instead of the
   default `rd/<id>/<task>` (only the task branch can be pushed later). `worktree create --task
   fix-123 --apply` is the explicit alternative when you do not want active state.
3. **Start or attach an agent.** With active state, `activate --task fix-123 --agent claude
   --apply` starts or attaches Claude Code (see [Claude Code on the remote](#7-claude-code-on-the-remote));
   `--agent dsh` starts or attaches a headless DSH one-shot (see
   [Remote DSH](#remote-dsh-headless)). `--shell` opens a remote tmux shell in the worktree
   instead. Alternatively open the remote worktree folder through DSH Execution Host. One writer
   per branch.
4. **Work remotely.** Read, edit, search, build, test, and commit in that worktree. Run
   `cargo xtask verify` there when the owner wants the full check and report whether the app
   comparison ran. `run` takes an explicit argv in the worktree and never interpolates a shell:

   ```sh
   python3 scripts/remote/remote.py run --apply -- cargo test -p factkeep
   ```

   The active task is used when `--task` is omitted; `--machine` and `--task` still override it.
   `--detach` runs the argv in tmux session `fk-<id>-<task>-run`; `--timeout-s N` bounds a
   foreground run; when applied, the command's exit code is the CLI's exit code (1 on failure or
   timeout). `run` puts the remote's Node 24.x directory on `PATH`, so build commands see Node
   24 and pnpm 12.28.0.
5. **Commit on the remote.** Stage explicit paths only; never `git add -A`, never `git add -f
   .env`. Commit with the repository's identity. Uncommitted work stays on that machine and is not
   visible on the other side.
6. **Move the work back.** In `github` mode, push only on the owner's word through the gate in
   [Push, auth, and temporary GitHub access](#10-push-auth-and-temporary-github-access) and review
   with `git fetch`; `--task` defaults to the active task, but `--branch` and `--reason` stay
   explicit. In `direct` mode, run `bring --task fix-123 --apply` on the laptop so the
   owner can integrate and review with `git show refs/remotes/<id>/rd/<id>/fix-123`;
   `send --task fix-123 --apply` and `pull --task fix-123 --apply` carry the other direction.
   Never merge, rebase, or reset automatically.
7. **Review on the laptop** with `git show` or a diff, or on GitHub. Do not build locally.
8. **Leave and retire.** `deactivate` clears the active state (`--stop` also stops the active
   `fk-<id>-<task>` tmux session; worktree and branch stay). Remove the worktree with `worktree
   remove --task fix-123` only when clean and idle; removal is non-force and keeps the branch;
   branch deletion is never automatic. On an ephemeral machine, finish with `cleanup` (see
   [Ephemeral machines and cleanup](#9-ephemeral-machines-and-cleanup)).

## 7. Claude Code on the remote

```sh
python3 scripts/remote/remote.py agent start --task fix-123 --agent claude --apply
python3 scripts/remote/remote.py agent attach --task fix-123
python3 scripts/remote/remote.py agent list
python3 scripts/remote/remote.py agent logs --task fix-123
```

`agent start` requires the task worktree, verifies `claude` on the remote, creates tmux session
`fk-<machine>-<task>` in the worktree, and starts `claude --name fix-123` interactively. It
refuses to start over an existing session. `--agent` is optional and defaults to the machine's
`_AGENT` (`claude`). `agent attach` attaches to that session; `--print` prints the SSH/Tmux
command instead of running it. `agent list` and `agent logs` are read-only; `agent logs --follow`
streams.

Claude Code reads `.claude/skills/remote-dev` (the tracked symlink to
`.agents/skills/remote-dev`) and `CLAUDE.md` (`@AGENTS.md`) from the worktree. Resume with
`--continue` or `--resume`. Do not use `--bare` (it skips skills and `CLAUDE.md`), and do not use
`--dangerously-skip-permissions` by default; choose an explicit permission policy for an
unattended run. The remote's configured Claude Code credentials are used; nothing is copied from
the laptop.

## 8. DSH options

### DSH with Execution Host (optional, opt-in)

DSH 0.4.0-rc.2 ships an experimental bundle, `@deepseek-ai/dsh-client-ui-exec-host`, that registers
the concrete `Host` aliases from the local SSH config as execution hosts. It is not enabled by
default, and **the tool does not change your DSH profile**. If the owner chooses to enable it:

1. Add `@deepseek-ai/dsh-client-ui-exec-host` to `dsh.profile.bundles` in the desktop profile's
   `package.json`.
2. Optionally shorten the host list and name the remote Node 24.x path in the profile's
   `cordis.patch.yml`:

   ```yaml
   - id: exec-host-ssh-config
     config:
       hosts: [build-1]
       ssh:
         node: <remote path to Node 24.x>
   ```

3. Restart DSH. The generated alias from `setup --apply` is discovered as `ssh-build-1`; the host
   key must already be known (DSH does not confirm it). **Add a folder on another machine** then
   offers the machine and the remote worktree folder `~/Projects/factkeep-wt/<task>`.
4. In that workspace the model loop and UI stay local, while file, search, and shell tools run on
   the remote. The model's skill catalog and instructions come from the remote checkout, so use
   the CLI with `--here` in remote bash. Do not launch a second agent inside a remote agent
   session.

Known limits: the bundle is experimental; the local file tree, terminals, changes panel, `/` skill
menu, and `@` file references show an empty local folder; DSH-created worktrees are unsupported on
an execution host (open a remote worktree folder as a workspace instead); one host per session;
remote bash has no PTY or streaming and is killed on timeout. Remote bash under Read-Only or
Workspace-Write needs a working `bwrap`; where unprivileged user namespaces are blocked by
AppArmor, only **Full Access** works. Full Access needs the owner's approval — never switch to it
silently, and never run unconfined when the owner has not agreed.

### Remote DSH headless

The remote needs `dsh` with its `headless` profile. `agent start --task <t> --agent dsh --prompt
"<prompt>" --apply` runs a headless one-shot in a tmux session `fk-<machine>-<task>` and appends
its JSON output to `~/.local/state/factkeep/remote-dev/logs/<machine>/<task>.log`. A DSH start
requires a prompt (`--prompt` or `--prompt-file`); omitting it is a usage error. `agent logs --task <t> --follow` follows the
log. This DSH version ships no interactive TUI profile, so a fully remote DSH session is headless
one-shot or a web profile reached by an SSH tunnel; for an interactive DSH session, local DSH plus
Execution Host is the smoother path. Model credentials for remote DSH come from the remote
environment or the remote DSH home, not from git; whether to provision them is the owner's
decision.

## 9. Ephemeral machines and cleanup

Any SSH-reachable Linux machine — including an hourly VPS — can be used for one job and then
discarded. It needs no GitHub key on the remote.

1. The owner adds it to `.env`:
   `FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid,vps-1=owner@vps-1.example.invalid`.
   Optionally set `FACTKEEP_REMOTE_VPS_1_SYNC=direct`.
2. `setup --apply` generates the `vps-1` alias.
3. `bootstrap --apply --from-local --install-rust` sets up `direct` sync: it pushes the current
   local branch as the remote's `refs/heads/<base>` and `refs/remotes/origin/<base>`, where
   `<base>` is that branch's name (from `main` it is `main`; `--ref` or `--base` chooses
   another), and installs Rust in user space. Only the committed ref travels.
4. `activate --task <t> --agent claude --apply` writes the local active state, creates the task
   worktree if it is missing (default start: `origin/<base>` from the recorded base; from `main`
   that is `origin/main`), and starts or attaches Claude Code. `activate --task <t> --apply` or
   `worktree create --task <t> --apply` are the same first step without the agent. Work and
   commit on the remote; later commands may omit `--task` while active.
5. `bring --task <t> --apply` on the laptop; the owner integrates there, or through GitHub with
   `push` if auth exists.
6. `deactivate --stop` clears the active state and stops only the active `fk-<vps-1>-<t>` tmux
   session; the worktree and branch stay on the machine.
7. `cleanup --machine vps-1 --apply --remove-repo` tears down what the tool created. Then remove
   the entry from `.env` and run `setup --apply` to drop its alias.

**`cleanup`.** Fast teardown for an ephemeral machine, dry-run by default; it uses the selected
machine or `--machine <id>`.

- Kills only tmux sessions whose name starts with `fk-<id>-`; never `pkill`, `killall`, or a
  pattern on other processes.
- Removes clean worktrees without force, prunes worktrees, and removes the remote state directory
  `~/.local/state/factkeep/remote-dev`. A dirty worktree refuses cleanup unless `--discard-dirty`,
  which force-removes it and loses uncommitted work, commits, and branches. Use it only on the
  owner's explicit word.
- `--remove-repo` also removes the remote bare repository (`git_dir`).
- Never touches other projects, caches, `/tmp` state, or the local `.env`.
- Reports what would be or was removed; `--json` gives one document.
- Any blocker (for example a dirty or locked worktree) aborts before anything is changed; it
  removes `worktree_root` only when it is empty.
- With `--apply`, cleanup clears the local active state when it matches the cleaned machine
  (`active_cleared: true`). It does not clear unrelated active state or the local `.env`.

Bring your work back before an hourly machine disappears: `bring --task <t>` copies the remote
branch into the laptop's git, so it survives the VPS. Uncommitted remote work does not. Removing
a machine from `.env` and running `setup --apply` removes its SSH alias.

## 10. Push, auth, and temporary GitHub access

`push` is the owner-gated GitHub push from the remote. It needs GitHub auth: a remote
`~/.ssh/id_gh` (default `github` mode) or a forwarded laptop agent (`--forward-agent`). In
`direct` mode with neither, it stops with the next step and points at `bring`/`send` or
`--forward-agent`. With active state, `--task` defaults to the active task; `--branch` and
`--reason` stay explicit.

**The push gate.** `push` requires:

- `--apply`; without it the command is a plan.
- `--branch`, which must be the task branch `rd/<machine>/<task>`. Any other branch is refused,
  including the configured or recorded base branch.
- `--reason`, nonblank and holding the owner's words.
- A clean worktree; `--allow-dirty` proceeds but warns that uncommitted work is **not** pushed.
- The identity check (`Hi <owner>!`), a `git push --dry-run` first, then an explicit full refspec
  without force, setting upstream and reporting the commit SHA.
- Never force, delete, mirror, push tags, prune, or use `+` or `:` refspecs. A non-fast-forward
  stops.

`--branch` is required; omitting it is a usage error (exit 2). A missing or blank `--reason`, the
base branch, a wrong branch namespace, a dirty tree, detached or in-progress state, a mismatched
identity, and a non-fast-forward are owner-gate refusals: exit 1, even in dry-run when a read-only
check can detect them. Invalid task, ID, or branch syntax and usage errors exit 2.

### Remote-local `id_gh` (default)

The remote's default `github.com` mapping may authenticate as another account. In `github` mode
bootstrap pins repo-local `core.sshCommand` to `~/.ssh/id_gh` with `IdentitiesOnly=yes`; that is
the durable fallback and is shared by every worktree. The owner's stated flow also works and is
the manual equivalent:

```sh
eval "$(ssh-agent -s)"
ssh-add ~/.ssh/id_gh
ssh -T git@github.com        # must print "Hi <owner>!"; anything else: stop
git push origin HEAD:refs/heads/rd/build-1/fix-123
ssh-agent -k
```

The agent dies with the shell, so start it in the same shell as the git command. The CLI `push`
does this for you: start the agent, add `id_gh`, verify the account, dry-run, push without force,
report, and kill the agent. Do not copy private keys or change the remote's global SSH config or
`gh` login. The remote's `gh` HTTPS credential may belong to another account; use SSH `id_gh` for
this repository.

### Temporary GitHub access: agent forwarding

When the remote has no key but must push, set `FACTKEEP_REMOTE_<ID>_FORWARD_AGENT=1` in `.env` or
pass `--forward-agent` to `bootstrap` or `push`.

- SSH adds `-A`, so the remote uses the laptop's ssh-agent. Load the owner's key into your local
  agent first (for example `ssh-add ~/.ssh/id_gh` on the laptop).
- Bootstrap skips the remote `id_gh` requirement and `ssh-add`, records
  `factkeep.authMode=forward`, and does not pin `core.sshCommand` to `id_gh` (agent keys are
  offered before the remote's default `IdentityFile`).
- `push` still requires `--apply`, the task branch, `--reason`, and the owner's word; it checks
  `ssh -T git@github.com` and compares `Hi <login>!`. When the remote records
  `factkeep.authMode=forward`, `push` uses the forwarded agent; `--forward-agent` turns forwarding
  on for that run, and an explicit `_FORWARD_AGENT=0` turns it off.
- **Security:** use forwarding only on a trusted, ephemeral machine you control. Never set
  `ForwardAgent` globally or for `Host *`; while connected, the remote can use every key in your
  local agent. Close the session or connection when done; forwarding ends with the connection.
  Prefer `direct` mode or a real key on the machine (a deploy key or the owner's `id_gh`) for
  long-lived machines.

## 11. Skill discovery

| Harness | Reads | How |
| --- | --- | --- |
| DSH | `.agents/skills` and `AGENTS.md` | Canonical `remote-dev` skill at `.agents/skills/remote-dev/SKILL.md`. |
| Claude Code | `.claude/skills` and `CLAUDE.md` | Tracked symlink `.claude/skills/remote-dev -> ../../.agents/skills/remote-dev`; do not copy the body. |

Both harnesses can run from the same checkout. `.claude/skills/remote-dev` is a symlink (git mode
`120000`), matching the existing skill pattern, so the skill has one home. It travels with git; no
separate installation is needed on the remote. `AGENTS.md` points sessions at the skill and this
guide.

## 12. Safety gates

| Gate | Rule |
| --- | --- |
| Owner's word | Never push, publish, or open a pull request without the owner's explicit request in the current conversation. `push` requires `--apply`, an explicit branch, and a nonblank `--reason`; a base-branch push is refused. `cleanup --discard-dirty` also needs the owner's explicit word, because it can lose uncommitted work, commits, and branches. No tool can prove the owner said so; this is an audit gate, stated honestly. |
| Identity | Every push checks the GitHub login from `ssh -T` against the expected login; every mutation checks the remote host before changing anything. Fail closed. |
| Dirty or in progress | Pull, remove, and cleanup refuse dirty, untracked, detached, or in-progress worktrees. Push refuses dirty unless `--allow-dirty`, which warns that uncommitted work is not pushed; cleanup refuses dirty unless `--discard-dirty`. |
| No destruction | A fixed argv allowlist: fetch, fast-forward, add/remove worktree, explicit push, cleanup. No clean, hard reset, forced checkout, branch delete, or force push. |
| Disk | Refuse or warn before clone, rustup, or run using free-space and inode thresholds; report usage; never delete caches automatically. |
| Shared box | No `sudo`, no `apt`, no global config changes in the default path; unique `fk-` names; stop only processes and sessions this tool started (never `pkill`, `killall`, or a pattern); private `mktemp -d` scratch dirs; do not touch other projects, caches, or `/tmp` state; report load. |
| Cleanup | `cleanup` kills only `fk-<id>-` tmux sessions, removes only clean worktrees and our state dir (dirty ones only with `--discard-dirty`), and never deletes local `.env` or other projects; `--remove-repo` removes only our bare repo; `--discard-dirty` only on the owner's word. Removal reports what it would do or did. |
| Active state | `activate` writes local active state only with `--apply`; `active.json` holds the machine ID, task, branch, worktree, agent, and time, no address or secret, and is never synced. `--shell` and `--agent` are mutually exclusive; `--agent dsh` needs a prompt when it starts a session. `deactivate` clears local state and needs no `--apply`; `--stop` stops only the active `fk-<id>-<task>` tmux session and leaves the worktree and branch. `cleanup --apply` clears active state only when it matches the cleaned machine. Do not edit `active.json` by hand. |
| Temporary GitHub access | Forwarding (`_FORWARD_AGENT=1`/`--forward-agent`) only on a trusted, ephemeral machine you control; the local agent must hold the key; never `ForwardAgent` globally or for `Host *`; close the connection when done; prefer `direct` mode or a real key on a long-lived machine. |
| Secrets | `.env` holds machine addresses and settings only; it is never committed, synced, or printed into reports. No key material or tokens in arguments, logs, or errors; `id_gh` is checked by presence and account, never read or printed. |
| Dry-run default | Mutating commands are plans without `--apply`; read-only commands never mutate. Repeat bootstrap, alias sync, and worktree creation are safe. |
| Agent permissions | No `--dangerously-skip-permissions` or `--bare` by default; Claude runs interactively or with explicit permissions; DSH remote bash under confined modes needs a working sandbox; Full Access only with the owner's approval. Stop and ask on ambiguity. |

## 13. Troubleshooting

| Symptom | What to do |
| --- | --- |
| `ssh <id>` does not resolve, or reports a conflict | Run `python3 scripts/remote/remote.py machines list` to see `missing` or `conflict`, then `setup` and `setup --apply`. Check that `~/.ssh/config` has the top-level `Include` of `~/.config/factkeep/remote-dev/ssh_config`. |
| A removed machine's alias still exists | `setup --apply` regenerates the managed SSH config from `.env` and removes stale `Host` blocks. |
| A machine in `.env` is not chosen | No `--machine` prefers the active machine while it is configured, then `FACTKEEP_REMOTE_DEFAULT` if set (probed; unreachable fails without falling back), else the first reachable machine; check `status`/`machines list` for active state and use `deactivate` to return to auto-select. An explicit `--machine` that is unreachable fails instead of switching. |
| A session uses the wrong machine or task | Active state is machine-wide; any session's CLI picks it up. `status` and `machines list` show the active machine and task; `deactivate` returns to auto-select, or pass `--machine`/`--task` explicitly. Do not edit `active.json` by hand. |
| `activate --shell` or `--agent` printed a command and returned | When stdin is not a terminal (an agent tool call or a pipe), the command prints the exact attach or log command instead of hanging. Run that command in a terminal. |
| `deactivate --stop` could not reach the machine | The local state is still cleared and the warning names the machine; stop the session later when it is reachable or let cleanup do it. |
| `cleanup` while active | `cleanup --apply` clears the local active state when it matches the cleaned machine (`active_cleared: true`); `deactivate` also clears it. Cleanup removes the remote environment, not your local checkout. |
| A task-scoped command fails asking for `--task` | No active state names a task: pass `--task <t>` or run `activate --task <t> --apply` first. |
| Host key unknown or wrong hostname | Stop; connect once by hand so the key is known, or fix the address in `.env`. The tool never auto-accepts or edits your SSH config. |
| Wrong GitHub account (`Hi <other>!`) | Abort before clone or push. Check the repo-local `core.sshCommand` and that `~/.ssh/id_gh` is the owner's key; do not change global config. |
| `id_gh` missing or `ssh-add` fails | Stop with the exact next step; never print key material; never copy keys from the laptop. |
| Dirty, diverged, or non-fast-forward | Stop with instructions; the owner commits or reconciles; never force or clean. |
| Disk low or load high | Refuse or warn before heavy work; report usage; ask before deleting anything. |
| Wrong or missing Node 24.x, pnpm, or `rg` | `bootstrap` does not install Node; install Node 24.x on the machine or set `_NODE_BIN`, then rerun. pnpm 12.28.0 is installed under Node 24 if needed; report the exact path and ask the owner. |
| A build reports a missing optional native binding (for example `@rolldown/binding-linux-x64-gnu`) | An earlier `pnpm install` likely ran under Node 18 and skipped it. Rerun `pnpm install --force --frozen-lockfile` with Node 24 on `PATH` (the CLI's `run` pins Node 24); then rerun the build or verify. |
| `push` stops: no GitHub auth in `direct` mode | Use `bring --task <t>` and integrate on the laptop, or give the remote GitHub access: `--forward-agent`/`_FORWARD_AGENT=1` (temporary, trusted machine) or a remote `id_gh`. `fetch` is skipped in `direct` mode; use `send` and `bring`. |
| `--from-local` chose an unexpected remote base | `<base>` is the pushed local branch's name; pass `--ref <local-ref>` and/or `--base <branch>`. `worktree create` defaults to `origin/<base>` from the recorded base; use `--from origin/<base>` explicitly or check `status` for the remote repository. |
| `cleanup` refuses a dirty worktree | Commit and `bring` the work first, or run `cleanup` after the worktree is clean. `--discard-dirty` loses uncommitted work, commits, and branches; only on the owner's word. |
| Forwarded agent is refused or `ssh-add` is skipped | Load the owner's key into the laptop's agent first (`ssh-add ~/.ssh/id_gh`), use `--forward-agent` or `FACTKEEP_REMOTE_<ID>_FORWARD_AGENT=1`, and use only a trusted machine. |
| `bwrap` unusable under DSH Execution Host | Confined modes fail as DSH reports; use Full Access only if the owner accepts, or use the remote-agent path; never run unconfined silently. |
| DSH worktrees or empty local UI | Known limits: open the remote worktree folder as a workspace instead of using DSH's worktree plugin; local file tree, terminals, and diffs show an empty folder. |
| Wrong mode (`--machine` on the remote, `--here` on the laptop) | The command fails with the next step; never guess silently. |
| Remote reboot or network loss | tmux sessions die on reboot and uncommitted work may be lost; commit often, reattach or recreate; there is no automatic recovery promise. |
| `.env` or another secret in a diff | Stop; do not push; remove it from the index and history as the owner directs; never print the value. |

## 14. Shared-machine rules

The remote may be someone's daily workstation with a live desktop, other tmux sessions, and other
projects. In the default path:

- No `sudo`, no `apt`, no global SSH or git configuration changes.
- Create only `fk-`-named tmux sessions, `~/Projects/factkeep.git`, and
  `~/Projects/factkeep-wt/<task>`; do not touch other projects, caches, or `/tmp` state.
- Stop only processes and sessions the tool started; never `pkill`, `killall`, or kill by pattern.
- Use private `mktemp -d` scratch directories and remove them.
- `cleanup` touches only the tool's own `fk-<id>-` tmux sessions, worktrees, state directory, and
  (with `--remove-repo`) our bare repository; it never touches other projects, caches, or local
  `.env`. Keep `--remove-repo` for a machine dedicated to the task.
- Report the load before long builds or agent sessions; ask the owner before heavy work on a busy
  machine.

## 15. Limits

- Only the Rust workspace, web, and `cargo xtask verify` run on the Linux remote. iOS/SwiftUI/Xcode
  and the macOS desktop build stay on macOS; the repo's Windows full check needs WSL.
- `cleanup` without `--remove-repo` keeps the remote bare repository and its branches; with
  `--remove-repo`, those remote refs are gone. Bring the task branch back with `bring` before
  tearing down an ephemeral machine. tmux sessions and uncommitted work are lost when the machine
  disappears.
- Active state is machine-wide, not per shell: every new Claude Code, DSH, or human session on the
  laptop shares the active machine and task. Override with `--machine`/`--task` or `deactivate`;
  `--here` ignores active state. The state directory is `FACTKEEP_REMOTE_STATE_DIR` (default
  `~/.local/state/factkeep/remote-dev`). A task-scoped command with no `--task` and no active
  task is a usage error (exit 2).
- In `direct` mode the remote does not reach GitHub unless GitHub auth exists there; `bring` never
  merges or resets a local branch, so the owner integrates. `send` and `bring` move refs through
  the remote bare repository over SSH.
- The MVP does not provision secrets to the remote over stdin, create pull requests, delete
  branches, clean up caches, survive a reboot, schedule work across machines, or keep a local
  review worktree. These are listed as later work in the research note.
- The skill and docs are reviewed by people; a repository check does not validate skill front
  matter or the symlink target, and a skill cannot enforce a rule by itself. The CLI gates and the
  rules above are what make the paths behave the same.
- DSH Execution Host is experimental and its limits are cited from its own documentation; the
  remote DSH headless path and remote Claude Code skill discovery in a linked worktree are not
  guaranteed by any check. The research note's "What was not verified" section lists what remains
  untested.
