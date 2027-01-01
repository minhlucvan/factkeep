# Remote development

**1 Jan 2027 · Status: implemented on branch `remote-dev` (CLI, skill, docs, tests), proposed for the owner's merge, with real-machine smoke tests run on the audited remote. Setup, applied bootstrap, direct sync, worktree, run, and activate/deactivate were exercised there; the full remote `cargo xtask verify` did not complete, and the remaining real-machine gaps are listed under "What was not verified".**

The laptop's disk was 97% full when this research started. This makes a remote Linux machine the place where Factkeep is edited, built, tested, and run by agents, while the laptop stays a thin orchestrator. Each remote machine has one stable identifier; its address lives in the untracked `.env`; the tool picks a reachable machine, generates the SSH alias, and prints the chosen ID; the repository moves between machines only through git — GitHub in `github` mode, or the remote bare repo over SSH in `direct` mode for any SSH-reachable machine, including an hourly VPS; a remote push authenticates as the owner with the machine's own `~/.ssh/id_gh` or, temporarily, a forwarded local agent. The lifecycle is venv-like: `setup`/`bootstrap` prepare the environment, `activate` enters it, `deactivate` leaves it, and `cleanup` tears it down. The same protocol works for **Claude Code** and **DeepSeek Harness (DSH)**, and for a human shell.

The evidence is in three raw notes: [remote audit](raw/remote-audit.md), [prior art and design](raw/prior-art.md), and [repo integration audit](raw/repo-integration.md). Where this brief and a raw note differ, this brief is the recommendation and the raw note is the evidence. The raw notes preserve the audit as it was; real account names and key fingerprints are replaced with placeholders or `<redacted>` for this public repository.

The implemented pieces are the [skill](../../../.agents/skills/remote-dev/SKILL.md), the [operator guide](../../../docs/remote-dev.md), the [CLI README](../../../scripts/remote/README.md), and the [CLI](../../../scripts/remote/remote.py). `README.md`, `CONTRIBUTING.md`, and `AGENTS.md` each carry a one-line pointer to the guide.

## Recommendation in brief

1. **A machine is identified by a short ID in the untracked `.env`.** `FACTKEEP_REMOTE_MACHINES` lists one or more machines, each `build-1=owner@build-1.example.invalid` or a bare ID with `FACTKEEP_REMOTE_<ID>_ADDRESS`; `FACTKEEP_REMOTE_DEFAULT` names the preferred one. When `--machine` is omitted, the tool probes the default (failing rather than silently falling back), else takes the first reachable machine, and prints the chosen ID. `--machine <id>` overrides; `--here` runs on the current remote. Per-machine `_SYNC` chooses `github` (default) or `direct`; `_FORWARD_AGENT=1` gives temporary GitHub access on a trusted ephemeral machine. `remote.py setup --apply` (also run by `bootstrap --apply`) regenerates `~/.config/factkeep/remote-dev/ssh_config` with a concrete `Host <id>` block per machine and ensures a top-level `Include` in `~/.ssh/config`, so `ssh <id>` works and DSH Execution Host discovery sees `ssh-<id>`; removing a machine from `.env` removes its alias. Machine addresses stay local and are never committed; `.env.example` holds placeholders.
2. **The remote owns the work.** Each task gets a remote worktree and branch `rd/<machine>/<task>`. File edits, searches, shell commands, builds, tests, agent sessions, and commits happen there. The laptop orchestrates, approves, and reviews; it does not run builds. Any session — Claude Code, DSH, or a human shell — runs the CLI without `--machine` by default: it uses the active machine/task when there is active state, else auto-selects from `.env`, and pins a machine only when the owner asks or several machines need a specific one.
3. **Git is the only road between machines, in two sync modes.** `github` (default) uses GitHub as the hub; `direct` pushes and fetches git refs over SSH into the remote bare repo, so a machine needs no GitHub account or key — an hourly VPS works with one SSH connection. Fast-forward only, never force; the owner integrates; remote pushes target task branches, never the base branch by default. No rsync, no second source of truth.
4. **Auth is remote-local by default; forwarding is temporary and opt-in.** The remote key is `~/.ssh/id_gh`. The stated flow — `eval "$(ssh-agent -s)"` + `ssh-add ~/.ssh/id_gh` in the same shell as the git command — is verified and documented. Because agent state dies with the shell and the remote's default `github.com` mapping points at another account, bootstrap also pins repo-local `core.sshCommand` and commit identity. For a machine without a key, `--forward-agent` or `_FORWARD_AGENT=1` forwards the laptop's agent with `ssh -A`; that is only for trusted, ephemeral machines (never a global `ForwardAgent` or `Host *`), and the connection is closed after. `direct` mode needs no GitHub auth at all. No global SSH or git config is changed.
5. **Two surfaces, one protocol.** The shared skill and CLI enforce the same identity, sync, and push rules. Only how an agent is started differs:
   - **Claude Code** has no remote-execution equivalent; it runs on the remote in tmux, loading `.claude/skills/remote-dev` from the checkout.
   - **DSH** either runs locally with the existing experimental **Execution Host** bundle, whose tool calls run on the remote (generated `ssh-<id>` aliases are discovered; the skill loads from the remote checkout), or runs on the remote (headless one-shot or its web profile).
6. **The laptop never gets a new source tree.** It uses `git fetch`/`git show` or GitHub review. A local checkout of the remote branch is optional and not part of the MVP, given the disk state.
7. **No custom DSH plugin in the MVP.** A tracked project skill plus a stdlib-only Python CLI is portable across Claude Code, DSH, and a human shell. The only DSH profile change is the existing Execution Host bundle, opt-in and owner-approved; the tool itself changes no profile.
8. **Any SSH-reachable machine, including an hourly VPS.** `bootstrap --from-local` seeds the remote bare repo from a local ref; `send` and `bring` move branches in both directions over SSH; `cleanup` tears down only what the tool created — `fk-<id>-` tmux sessions, clean worktrees, its state directory, and optionally the bare repo — and never touches other projects or the local `.env`.
9. **A venv-like lifecycle: setup → activate → work → deactivate / cleanup.** `activate --task <t> --apply` writes local active state at `~/.local/state/factkeep/remote-dev/active.json` (machine ID, task, branch, worktree, agent, time; no address or secret; never synced) and creates the task worktree if missing. `--shell` opens or attaches a remote tmux shell; `--agent claude|dsh` starts or attaches the agent; on a non-TTY both print the exact command instead of hanging. Active state is machine-wide, so any new Claude Code, DSH, or human session's CLI uses the active machine and task by default; explicit `--machine`/`--task` override, and `--here` ignores it. `deactivate [--stop]` clears the state, returns to auto-select, and with `--stop` stops only the active `fk-<id>-<task>` tmux session (worktree and branch stay).

## Goal and non-goals

**Goal.** Move Factkeep development — edit, search, build, verify, agent work, and commit — onto a remote machine with enough disk, without losing the repository's rules: the owner's word before a push, no force, no destruction of unbacked work, no secrets in git, and no weakening of checks. A second machine — another workstation or an ephemeral hourly VPS — must be addable by adding its ID and address to `.env` and running `setup --apply` and `bootstrap --apply` (or `bootstrap --apply --from-local` when it has no GitHub key).

**Non-goals.**

- No replacement for GitHub, and no custom sync daemon. Git is the transport of source and history — GitHub in `github` mode, the remote bare repo over SSH in `direct` mode; build artefacts, caches, and secrets never travel.
- No automatic commit, stash, merge, rebase, clean, branch deletion, or force-push.
- No editing another machine's existing projects, caches, or cleanup. The audited box is the owner's daily workstation with a live desktop, other tmux sessions, and 34 GiB of projects; the tool touches only its own remote paths.
- No DSH profile change by the tool, and no custom DSH bundle or preset. Execution Host remains opt-in and owner-enabled.
- No mobile/iOS or desktop-shell build on the Linux remote. Linux runs the Rust workspace, web, and `cargo xtask verify`; iOS/SwiftUI/Xcode and a macOS desktop build remain macOS-only.
- No product behaviour change. This is developer tooling and documentation; the repo-integration audit found no OpenSpec change indicated.

## What we measured

| Thing | Result |
| --- | --- |
| Laptop | macOS arm64; disk 97% used (about 6–7 GiB free) at the start of the audit, 93% / 15 GiB free at the end; full `.git` 232 MB; 45 worktrees (about 11 GB); 148 dirty entries in the main tree |
| Local git | `add-past-views` is at `origin/add-past-views` = `9d4ae117`; `origin/main` = `bfc3dc26` is a different line; many local-only branches |
| Remote OS / resources | Ubuntu 24.04 x86_64, 6 cores, 31 GiB RAM (23 GiB available), 74 GiB free on `/`, inodes 29% used, load 2–3.5 |
| Remote build deps | gcc 13.3, cc/g++, make 4.3, cmake 3.28.3, pkg-config 1.8.1, binutils, perl, python3 3.12, git 2.43, tmux 3.4 already present. `libssl-dev`/`libsqlite3-dev` are absent and **not needed**: the lock has no openssl-sys, `ureq` uses rustls + aws-lc-rs, `rusqlite` is bundled |
| Remote user-space toolchain | No rustup/cargo. `rustup-init`, Rust 1.99.0 channel, crates.io, npm, GitHub all reachable (HTTP 200); user-space install needs no sudo; `rust-toolchain.toml` pins Rust 1.99.0 with clippy and rustfmt |
| Node / pnpm | `/usr/bin/node` is 18.19.1 and is what non-interactive SSH finds; nvm has 22.23.3 and 24.24.0. Repo needs Node ≥22.20 for openspec; `pnpm` is 12.8.1 vs pinned 12.28.0, corepack absent. Prefix `PATH` with nvm v24.24.0 |
| Remote agents | `dsh` 0.4.0-rc.2, `claude` 2.1.318, `codex` 0.145.0, under `~/.local/bin` and callable by absolute path; DSH home has `web`, `headless`, `desktop`, and other profiles; tmux `dsh-web` has run since 31 Dec. `rg` is 14.1.0 |
| Remote git auth | Default `github.com` config uses a second key and authenticates as another account. With **only `id_gh` in an agent**, default-config `ssh -T git@github.com` says `Hi <owner>!`; the agent dies with the shell. Per-repo `core.sshCommand` with `id_gh` + `IdentitiesOnly=yes` is verified for `ls-remote` and `push --dry-run` (no ref created). Remote `gh` active account is also not the owner; prefer SSH `id_gh` |
| Clone | Shallow clone of `main` took 6.11 s, 111 MB, 3525 tracked files. `add-past-views` exists on origin at `9d4ae117` |
| Sandbox | `bwrap` 0.9.0 exists but fails: unprivileged user namespaces are restricted (`apparmor_restrict_unprivileged_userns=1`). DSH remote bash under Read-Only/Workspace-Write cannot work without an admin change; Full Access runs it |
| DSH Execution Host prerequisites | Host key already known locally and matches; Node 24.24.0 is the only local/remote Node satisfying the daemon range `^24.22.3 \|\| >=26.13.1`; `rg` 14.1.0 present; `~/.cache/dsh` absent |
| Network | Tailnet over a DERP relay, direct not established; fresh SSH command about 1 s; a 20 s command completed normally; keepalive unset (recommend `ServerAliveInterval 30`) |
| Shared box | Live GNOME/Chrome/Claude Desktop session, 4–5 users, other projects and `/tmp` state; `sudo` needs a password |

## The protocol, version 1

### 1. One machine, one identifier

- **Identifier** = the machine's ID in the `.env` list. It is kebab-case like `build-1`: `^[a-z][a-z0-9-]{1,31}$`, no dots, `@`, `_`, or slashes. Reserved: `local` and anything starting `ssh-`.
- **Address stays local.** The `user@host` lives in `.env` at the repository root, which is ignored by `.gitignore` and never committed or synced. The CLI reads the address from `.env` and uses it for SSH transport; the tracked `.env.example` holds invented placeholders only.
- **`ssh <id>` is generated, not hand-written.** `remote.py setup --apply` (also run by `bootstrap --apply`) regenerates a managed `~/.config/factkeep/remote-dev/ssh_config` with one concrete `Host <id>` block per machine: `HostName` and `User` parsed from the address, `ServerAliveInterval 30`, and `ServerAliveCountMax 4`, with no `IdentityFile`. Stale blocks are removed, so removing a machine from `.env` removes its alias on the next run. It ensures a top-level `Include` of that file in `~/.ssh/config` (inserted before the first `Host`/`Match` block or appended when there is none, one-time backup, idempotent, existing content preserved). So `ssh build-1` works without editing `~/.ssh/config` by hand.
- **DSH** discovers concrete `Host` aliases (including top-level `Include`) and derives the handle `ssh-<id>`; keep the default `handlePrefix`. An explicit provider row may use another handle, but then the shared identity is lost. The generated alias is what DSH sees; the CLI itself keeps using the `.env` address for transport.
- **Conflicts are reported, not shadowed.** If `~/.ssh/config` already defines `Host <id>` with a different host or user, `setup` compares effective settings with `ssh -G <id>`, reports a conflict (exit 1) and writes nothing; `machines list` shows each ID's alias state as `configured`, `missing`, or `conflict`.
- **The remote owns the same identifier.** Bootstrap records `factkeep.remoteId` (and `factkeep.githubLogin`, `factkeep.worktreeRoot`, `factkeep.baseBranch`, `factkeep.syncMode`, `factkeep.authMode`) in the remote bare repo's local config, so `--here` works without `.env`. `.env` is the laptop's view; the repository config is the machine's view; the generated SSH alias is the network's view.
- **Auto-selection.** With no `--machine`, the CLI chooses `FACTKEEP_REMOTE_DEFAULT` if set (probed; unreachable fails, never silently falls back), else the first reachable machine in `.env` list order, and prints the chosen ID; `--json` reports `machine` and `selected` (`auto`, `explicit`, or `here`). An explicit `--machine` is never silently switched; an unreachable explicit machine fails. `--here` bypasses selection and needs no `.env`.
- **Other names derive from the identifier:** branch `rd/<machine>/<task>`, tmux session `fk-<machine>-<task>`, log `logs/<machine>/<task>.log`.
- **Why not the hostname, user, or IP:** those are network/account facts that change and may be sensitive; the ID is the stable project-facing name.

**`.env` schema (local only).** `FACTKEEP_REMOTE_MACHINES` is a comma-separated list; each entry is either `<id>=<user>@<host>` (split on the first `=` and the first `@`) or a bare `<id>` whose address comes from `FACTKEEP_REMOTE_<ID>_ADDRESS`. In per-machine key names, `<ID>` is uppercase with `-` written as `_`, so `build-1` uses `FACTKEEP_REMOTE_BUILD_1_*`. Example values are invented:

```sh
# inline addresses
FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid,build-2=owner@build-2.example.invalid
FACTKEEP_REMOTE_DEFAULT=build-1
```

```sh
# bare IDs with separate address keys
FACTKEEP_REMOTE_MACHINES=build-1,build-2
FACTKEEP_REMOTE_BUILD_1_ADDRESS=owner@build-1.example.invalid
FACTKEEP_REMOTE_BUILD_2_ADDRESS=owner@build-2.example.invalid
```

```sh
# an ephemeral machine that syncs directly over SSH, without a GitHub key there
FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid,vps-1=owner@vps-1.example.invalid
FACTKEEP_REMOTE_VPS_1_SYNC=direct
# temporary GitHub access from the laptop's agent (trusted, ephemeral machines only)
# FACTKEEP_REMOTE_VPS_1_FORWARD_AGENT=1
```

| Key | Default |
| --- | --- |
| `FACTKEEP_REMOTE_MACHINES` | required |
| `FACTKEEP_REMOTE_DEFAULT` | none: first reachable machine |
| `FACTKEEP_REMOTE_<ID>_ADDRESS` | required unless inline |
| `FACTKEEP_REMOTE_<ID>_GIT_DIR` | `~/Projects/factkeep.git` |
| `FACTKEEP_REMOTE_<ID>_WORKTREE_ROOT` | `~/Projects/factkeep-wt` |
| `FACTKEEP_REMOTE_<ID>_GITHUB_LOGIN` | derived from the repository slug |
| `FACTKEEP_REMOTE_<ID>_KEY` | `~/.ssh/id_gh` |
| `FACTKEEP_REMOTE_<ID>_AGENT` | `claude` |
| `FACTKEEP_REMOTE_<ID>_NODE_BIN` | auto-detected Node 24.x; the binary or directory must already exist |
| `FACTKEEP_REMOTE_<ID>_SYNC` | unset: read remote `factkeep.syncMode`, else `github` (`github` or `direct`) |
| `FACTKEEP_REMOTE_<ID>_FORWARD_AGENT` | unset: read remote `factkeep.authMode`; `1` forwards the laptop's ssh-agent |
| `FACTKEEP_REMOTE_BASE_BRANCH` | `main`; fallback base, `--base` overrides |
| `FACTKEEP_REMOTE_REPO_SLUG` | derived from local `origin` |
| `FACTKEEP_REMOTE_DISK_FAIL_GIB` | `25` |
| `FACTKEEP_REMOTE_DISK_WARN_GIB` | `40` |
| `FACTKEEP_REMOTE_STATE_DIR` | `~/.local/state/factkeep/remote-dev` (local active state; from the environment or `.env`; never synced) |

`.env` is read from the repository root; `--env-file <path>` selects another file (before or after the command), and process environment variables starting with `FACTKEEP_REMOTE_` override it. The tracked [`.env.example`](../../../.env.example) holds invented placeholders and comments. There is no JSON registry and no `machines add/remove`; `machines list|show` read the list. `_SYNC=direct` or `bootstrap --from-local` selects direct sync; `_FORWARD_AGENT=1` or `--forward-agent` gives temporary GitHub access. `.env` holds addresses and settings only — no key material or tokens — and is never printed into reports or committed. Easiest onboarding is to write this file once with the owner; `setup --apply` then gives `ssh <id>` and DSH the aliases automatically.

### 2. What runs where

**Remote layout.**

```text
~/Projects/
  factkeep.git/                 # bare object store; shared config for every worktree
    config                      # core.sshCommand, user.name/email, remote.origin.fetch, factkeep.*
  factkeep-wt/
    <task>/                     # linked worktree; branch rd/<machine>/<task>
      AGENTS.md, CLAUDE.md, .agents/skills/remote-dev/, .claude/skills/remote-dev -> ...
~/.local/state/factkeep/remote-dev/
  logs/<machine>/<task>.log
```

A bare repo plus per-task worktrees means there is no canonical working directory to dirty accidentally, shared config covers every worktree, and removing a worktree keeps its branch. The layout is fixed: bare repository at `<git_dir>` and linked worktrees under `<worktree_root>`. Paths in `.env` use `~/...`; the remote helper expands them against the remote `$HOME`, which may contain unusual characters such as `@`. Every path is passed as data or quoted; never compose an unquoted `user@host:path`.

**Two sync modes.** `github` (default) uses GitHub as the hub. `direct` needs no GitHub account on the remote: `bootstrap --from-local [--ref <local-ref>]` pushes a local ref over SSH into the remote bare repo as `refs/heads/<base>` and `refs/remotes/origin/<base>`; `send` writes the remote's `refs/remotes/origin/<task-branch>` for the remote to `pull`; `bring` fetches the remote task branch into the local repo as `refs/remotes/<id>/<task-branch>` without merging or resetting a local branch. In `direct` mode `fetch` skips GitHub and `pull` fast-forwards from `origin/<task-branch>` if present, else reports no incoming updates. The remote repo records `factkeep.syncMode` and `factkeep.authMode`; `.env` `_SYNC` defaults to `github` and the CLI reads the remote value when `.env` does not set it. `push` remains the owner-gated GitHub push and works only when GitHub auth exists there — a remote `id_gh` or a forwarded local agent.

**Execution matrix.**

| Workflow | Model loop | File and shell tools | Push auth | Skill read from |
| --- | --- | --- | --- | --- |
| Local DSH (no Execution Host) | local | local; remote through CLI (active, auto-selected, or `--machine <id>`) | remote through CLI (`id_gh` or forwarded agent) | local `.agents/skills` |
| Local DSH + Execution Host | local | remote daemon: read/write/edit/patch/glob/grep/bash | remote bash with `--here` | remote `.agents/skills` |
| Remote Claude Code in tmux | remote | remote | repo-local `core.sshCommand`; CLI `--here` | remote `.claude/skills` symlink |
| Remote DSH (headless or web profile) | remote | remote | repo-local `core.sshCommand`; CLI `--here` | remote `.agents/skills` |
| Local Claude Code (no remote agent) | local | local; remote through CLI (active, auto-selected, or `--machine <id>`) | remote through CLI (`id_gh` or forwarded agent) | local `.claude/skills` symlink |

The CLI has two modes: from the laptop, `--machine <id>`, local active state, or the auto-selection from `.env` runs over SSH; `--here` runs the same checks on the current machine, inside a checkout. That is what makes DSH Execution Host (remote bash), remote Claude Code, and remote DSH use the same gates without putting `.env` on the remote. `--here` requires the checkout and no `.env` (and rejects `--env-file`), and ignores active state; the laptop mode requires `.env` (or `--env-file`); neither guesses silently. `setup` and `machines` are local-only; `bootstrap`, `activate`, `deactivate`, `send`, `bring`, and `cleanup` are laptop-side; `--here` is not accepted by `setup`, `machines`, `bootstrap`, `activate`, `deactivate`, `send`, `bring`, or `cleanup`, and `--json` reports `selected: "here"` for commands that accept it. Active state is preferred when `--machine` is omitted: `selected` can be `explicit`, `active`, or `auto`. Task-scoped commands (`pull`, `run`, `send`, `bring`, `agent start`/`attach`/`logs`, `push`) may omit `--task` while active state names a task; with no `--task` and no active task that is a usage error. `push` still requires its explicit `--branch`; `worktree create` and `worktree remove` keep an explicit `--task`.

**Why the agents differ, and why the protocol does not.**

- **Claude Code** loads project skills only from `.claude/skills`; the tracked symlink `.claude/skills/remote-dev -> ../../.agents/skills/remote-dev` is enough. It has no remote-execution plugin, so it runs on the remote inside tmux. Do not use `--bare` (it skips skills and `CLAUDE.md`); avoid `--dangerously-skip-permissions`; interactive or explicit permission policy only.
- **DSH** reads `.agents/skills` (ranked above `.dsh/skills` and user homes) at the nearest ancestor containing `.git`; linked worktrees are expected to work. DSH does not read `.claude/skills`. DSH Execution Host runs supported tool calls on the remote daemon, with the model loop and Web UI local. After `setup --apply`, the generated `Host <id>` aliases are discovered as `ssh-<id>`; keep the default `ssh-` handle prefix. Its limits are real: worktrees created by DSH's own plugin are unsupported on an execution host (a remote worktree folder opened as a workspace is fine); the local file tree, terminals, changes panel, `/` skill menu, and `@` file references show an empty local folder; one host per session; no host-key confirmation (the key must already be known or pinned); remote bash has no PTY/streaming. Remote DSH in this version has no shipped interactive TUI profile, so a remote DSH session is headless one-shot or a web profile; local DSH + Execution Host is the smoother interactive DSH path, and only DSH offers it.
- Both harnesses can run from the same checkout: Claude reads `.claude/skills` and `CLAUDE.md` (`@AGENTS.md`); DSH reads `.agents/skills` and `AGENTS.md`. The skill travels with git; no separate installation on the remote.

### 3. Bootstrap a machine

`remote.py bootstrap` (auto-selected, or `--machine <id>`; not `--here`) is check → plan → apply; nothing mutates without `--apply`, and repeat runs are safe. `--from-local [--ref <local-ref>] [--base <branch>]` sets up direct sync; `--forward-agent` or `_FORWARD_AGENT=1` gives temporary GitHub access. `remote.py setup --apply` runs the same alias sync on its own and never contacts the remote.

1. On `--apply`, run the alias sync first: regenerate `~/.config/factkeep/remote-dev/ssh_config` with a concrete `Host <id>` block per machine (stale blocks removed) and ensure the top-level `Include` in `~/.ssh/config` (see section 1). A conflicting hand-written `Host <id>` stops with a conflict and nothing is written. The alias is for humans, agents, and DSH; the CLI's own transport keeps using the `.env` address.
2. Verify the address answers, the host key is known and matches, and the remote is the host the owner expects. Stop on an unknown key; never auto-accept it. The only change the tool makes to `~/.ssh/config` is the managed `Include` from `setup --apply`.
3. Check disk and inodes before doing anything expensive. Default guard: fail below 25 GiB free, warn below 40 GiB; `FACTKEEP_REMOTE_DISK_FAIL_GIB` and `_WARN_GIB` override them. Report the shared-machine load.
4. Install Rust in user space only when asked: `rustup-init -y --default-toolchain none --profile minimal --no-modify-path`, add `~/.cargo/bin` to the helper's `PATH`; `rust-toolchain.toml` then selects the pinned toolchain with clippy and rustfmt. No sudo, no apt.
5. Put Node 24.x on the helper's `PATH` for every command (non-interactive SSH finds Node 18 otherwise). Node 24.x must already exist on the machine or be named by `_NODE_BIN` (binary or directory); bootstrap does not install it and stops with a blocker when it is missing. Install/activate pnpm 12.28.0 under that Node if needed (`npm install -g pnpm@12.28.0`, with a user-space fallback prefix); verify it before a build. An earlier `pnpm install` that ran under Node 18 can skip optional native bindings such as `@rolldown/binding-linux-x64-gnu`; run `pnpm install --force --frozen-lockfile` with Node 24 on `PATH` to reinstate them. Check `rg` and, for DSH Execution Host, report the Node path and the `bwrap` state.
6. Get the repository and GitHub identity according to the mode:
   - **`github` (default):** verify `id_gh` and a matching GitHub login before cloning; clone the bare repo at `~/Projects/factkeep.git` via `git@github.com:<slug>.git` with the pinned identity; set `remote.origin.fetch` to a normal remote-tracking refspec; discover the base branch with `ls-remote --symref`.
   - **`direct` (`--from-local [--ref <local-ref>] [--base <branch>]`):** require no GitHub auth on the remote. Initialize the bare repo and push the chosen local ref (default: the current local branch; `--ref` selects another) over SSH directly with `git push "<address>:<git_dir>"` as the remote's `refs/heads/<base>` and `refs/remotes/origin/<base>`. When the chosen ref is a local branch, `<base>` is that branch's name (so `main` stays `main` and a branch `remote-dev` gives base `remote-dev`); for a commit, tag, or `origin/<branch>` ref, `<base>` stays `FACTKEEP_REMOTE_BASE_BRANCH` (default `main`); `--base <branch>` overrides either way. Only the committed ref travels; uncommitted local changes stay local (warned). Record `factkeep.syncMode=direct` and `factkeep.baseBranch=<base>`. The remote `origin` URL and fetch refspec are still set to `git@github.com:<slug>.git` for later GitHub use, but bootstrap contacts no GitHub in direct mode. If `id_gh` exists on the remote, still pin `core.sshCommand` and the login; otherwise record `factkeep.authMode=none`, skip GitHub auth checks, and say how to add GitHub access later.
   - **forwarded agent (`--forward-agent` / `_FORWARD_AGENT=1`):** SSH adds `-A` and GitHub operations use the laptop's agent. Skip the remote `id_gh` requirement and `ssh-add`, record `factkeep.authMode=forward`, and do not pin `core.sshCommand` to `id_gh` (agent keys are offered before the remote default `IdentityFile`).
7. Set repo-local config: `core.sshCommand` (`ssh -i "$HOME/.ssh/id_gh" -o IdentitiesOnly=yes -o BatchMode=yes`, in `id_gh` mode), `user.name`, `user.email`, `factkeep.remoteId`, `factkeep.githubLogin`, `factkeep.worktreeRoot`, `factkeep.baseBranch`, `factkeep.syncMode`, `factkeep.authMode`. Never edit global SSH or git config.
8. Optionally seed secrets other than `.env` over SSH stdin, never git/argv/logs — a later feature, not MVP. `.env` is never synced. The remote DSH/Claude model credentials are a separate decision; local DSH + Execution Host uses the laptop's model credentials, so no remote key is needed for that mode.

### 4. The work loop

1. **Hand off an explicit ref.** The owner chooses a branch or commit that is already on GitHub (or, in `direct` mode, in the local repository); the laptop pushes it first if needed. Never assume `main`, and never let a dirty local tree silently differ from the remote's start point.
2. **Activate the task.** `remote.py activate --task <task> --apply` auto-selects a machine (or uses the active one), prints its ID, writes local active state, and creates `~/Projects/factkeep-wt/<task>` on `rd/<machine>/<task>` if it is missing. `worktree create --task <task> --apply` is the explicit alternative when you do not want active state. The start ref defaults to `origin/<base>` resolved from the remote repo's recorded `factkeep.baseBranch` first (fallback: the configured base), so a direct bootstrap from `main` gives `origin/main` and from a branch `remote-dev` gives `origin/remote-dev`; `--from origin/<base>` names it explicitly. Pin `--machine <id>` only when the owner asks or several machines need a specific one. With active state, task-scoped commands may omit `--task`; explicit `--machine`/`--task` override, and `--here` ignores active state.
3. **Start or attach the agent.** `remote.py activate --task <task> --agent claude --apply` starts or attaches Claude interactive in tmux `fk-<id>-<task>`; `--agent dsh --prompt "<prompt>"` starts a headless DSH one-shot (an existing session is attached, not restarted). `agent start`/`agent attach` do the same without changing active state. `--agent` defaults to the machine's `_AGENT` (`claude`), and DSH requires a prompt. `--shell` opens or attaches a remote tmux shell instead. Or open the remote worktree folder in DSH via **Add a folder on another machine** (Execution Host). Or use `run` for a human one-shot command. Non-TTY sessions print the attach/log command and return.
4. **Work remotely.** Read, edit, search, build, test, commit on the remote. One writer per branch; stage explicit paths only, never `git add -A`. Run `cargo xtask verify` there when the owner wants the full check; note whether the app comparison ran.
5. **Move the work back.** In `github` mode, commit on the remote and push the task branch only on the owner's word through the gate below; the owner integrates `rd/...`, and remote pushes to the base branch are refused. In `direct` mode, `bring --task <task>` fetches the remote branch into local `refs/remotes/<machine>/<task-branch>` for the owner to integrate, and `send --task <task>` / `pull --task <task>` carry local work to the remote; `push` works only when GitHub auth exists. On the remote, the same CLI runs with `--here`.
6. **Review on the laptop** with `git show`/diff or on GitHub. No local build and no local checkout of the branch by default.
7. **Leave and retire.** `deactivate [--stop]` clears the local active state (and with `--stop` stops only the active `fk-<id>-<task>` tmux session; worktree and branch stay). Remove the worktree with `worktree remove --task <task>` only when clean and idle: it removes the worktree without force and keeps the branch; branch deletion is never automatic.

**Ephemeral machine (hourly VPS).** Add `id=user@host` to the `.env` list, run `setup --apply`, `bootstrap --apply --from-local --install-rust` (it pushes the current local branch as the remote base; from `main` that gives `origin/main`, from another branch that branch's name; `--ref`/`--base` choose), `activate --task <task> --agent claude --apply` (writes active state, creates the worktree if missing from `origin/<base>`, and starts/attaches the agent), `bring --task <task> --apply`, `deactivate --stop`, then `cleanup --machine <id> --apply --remove-repo`. `cleanup --apply` also clears matching local active state (`active_cleared: true`). It kills only `fk-<id>-` tmux sessions, removes clean worktrees and its state directory, removes `worktree_root` only when empty, removes the bare repo only with `--remove-repo`, refuses dirty or locked worktrees unless `--discard-dirty` (on the owner's word; it force-removes dirty worktrees and loses uncommitted work), aborts before mutation on any blocker, and never touches other projects or the local `.env`. Removing the machine from `.env` and running `setup --apply` removes its alias.

### 5. Git sync rules

- **Modes and hub:** `github` (default) uses GitHub `origin` as the hub; `direct` uses the remote bare repo over SSH and needs no GitHub account there. `bootstrap --from-local` selects `direct`; the remote records `factkeep.syncMode` and the CLI reads it when `.env` has no `_SYNC`. Remote branches are `rd/<machine>/<task>`; the base branch is explicit (default `main`, or the owner's configured base). A task branch has one writer at a time.
- **Task selection:** with active state, task-scoped commands (`pull`, `run`, `send`, `bring`, `agent start`/`attach`/`logs`, `push`) may omit `--task` and use the active task; with no `--task` and no active task that is a usage error. `push` still requires its explicit `--branch`; `worktree create`/`remove` keep an explicit `--task`.
- **`fetch`** updates remote-tracking refs only: no prune, no tags, no submodules. In `direct` mode it skips GitHub and points at `send`/`bring` (no-op with `--apply`).
- **`send` / `bring` (direct):** `send --task <task> [--ref <local-ref>]` pushes the local ref (default: the current local branch) over SSH into the remote bare repo as `refs/remotes/origin/<task-branch>`; it never writes `refs/heads/<task-branch>`. The remote then runs `pull --task <task> --apply` to fast-forward. `bring --task <task>` fetches the remote `refs/heads/<task-branch>` into local `refs/remotes/<machine>/<task-branch>` and reports the SHA; it never merges or resets a local branch.
- **`pull --task`** requires a clean, attached, non-detached worktree with no merge/rebase/cherry-pick/revert/bisect in progress, then fast-forwards only: in `github` mode it fetches and follows the upstream (a missing upstream is a blocker); in `direct` mode it does not fetch GitHub and fast-forwards from `origin/<task-branch>` if present, else reports no incoming updates. Diverged stops with instructions; it never merges, rebases, stashes, or cleans.
- **`push`** is owner-gated on the GitHub push: `--apply`, explicit `--branch` (omitting it is a usage error, exit 2), nonblank `--reason` (missing or blank is a refusal, exit 1); the branch must be the task branch `rd/<machine>/<task>`, and any other branch — including the configured or recorded base — is refused; the worktree must be clean (or `--allow-dirty`, which says uncommitted work is **not** pushed); identity is verified; a dry-run push runs first; the real push uses an explicit full refspec and sets upstream. In `direct` mode with neither a remote `id_gh` nor forward auth, `push` stops with the next step pointing at `bring`/`send` or `--forward-agent`. Never `--force`, `--force-with-lease`, `--delete`, `--tags`, `--all`, `--mirror`, `--prune`, `+`, or a deleting `:`. A non-fast-forward stops.
- **Uncommitted work stays where it was made.** It is not visible on the other machine; commit it on a branch before handing over. There is no rsync and no shared working directory.
- **No destructive git:** no `clean` (especially `-fdx`), `reset --hard`, `checkout -f`, `branch -D`, or `worktree remove --force`. Remove a worktree only when clean; keep the branch; never delete branches in the MVP.
- **Task slug** `[a-z0-9][a-z0-9-]{0,31}`; paths must stay inside the worktree root; every string is validated before it becomes a path, branch, or tmux name.

### 6. Push auth: remote-local `id_gh`

The remote's default `Host github.com` block points at a second key and authenticates as another account. Two verified ways to make the right identity win, without touching global config:

**Durable wiring (bootstrap sets it in the bare repo's config, shared by all worktrees):**

```ini
[core]
    sshCommand = ssh -i "$HOME/.ssh/id_gh" -o IdentitiesOnly=yes -o BatchMode=yes
[user]
    name = <repo commit author>
    email = <repo commit email>
[remote "origin"]
    url = git@github.com:<owner>/<repo>.git
    fetch = +refs/heads/*:refs/remotes/origin/*
```

`core.sshCommand` is run by the shell, so `$HOME` expands even when the home path contains `@`. `-F /dev/null` may replace the identity options when the host key is already known and no proxy/jump config is needed; if the remote needs transport options, use a dedicated minimal config that contains only the `id_gh` identity. `IdentitiesOnly=yes` prevents other agent keys from being offered. Git pushes also need the repo-local commit identity, because the remote's global identity differs from the repository's author.

**The owner's stated flow (the push wrapper, and the manual equivalent):**

```sh
eval "$(ssh-agent -s)"
ssh-add ~/.ssh/id_gh
ssh -T git@github.com          # must print "Hi <owner>!"
git push origin HEAD:refs/heads/rd/<machine>/<task>
ssh-agent -k
```

With only `id_gh` in the agent, the agent's key is offered before the default config's `IdentityFile`, so default-config `ssh -T` authenticates as the owner. The agent does **not** survive across SSH calls: every agent, DSH bash call, or tmux command is a fresh process. That is why the wrapper starts the agent in the same shell as the git command, and why bootstrap pins `core.sshCommand` as the fallback that cannot pick the wrong account. The CLI push wrapper does: start agent → add `id_gh` → verify `Hi <login>!` equals the expected login (from `.env` or the remote repo config) → `push --dry-run` → push without force → report commit → kill agent.

**Temporary access: agent forwarding.** For a machine with no key, `--forward-agent` on `bootstrap`/`push` or `FACTKEEP_REMOTE_<ID>_FORWARD_AGENT=1` makes SSH add `-A`; the remote uses the laptop's agent, and the local agent must hold the owner's key. No remote `id_gh` is added and no `ssh-add` runs; bootstrap records `factkeep.authMode=forward` and does not pin `core.sshCommand` to `id_gh`. `push` verifies `ssh -T git@github.com` → `Hi <login>!` through the forwarded agent; if the remote records `authMode=forward`, `push` and `status` reconnect with `-A` automatically unless `_FORWARD_AGENT=0` is explicit. Use forwarding only on a trusted, ephemeral machine you control: never set `ForwardAgent` globally or for `Host *`, close the session or connection when done, and prefer `direct` mode or a real key on a long-lived machine.

By default do not forward the laptop's agent, do not copy private keys, and do not change the remote's global SSH config or `gh` login. The remote's `gh` HTTPS credential is another account, so use SSH `id_gh` (or the temporary forwarded agent) for this repository.

### 7. Safety gates and failure behaviour

| Gate | Rule |
| --- | --- |
| Owner's word | Never push, publish, or open a PR without the owner's explicit request in the current conversation. `push` requires `--apply`, explicit branch, nonblank `--reason`; the skill repeats the rule. Base-branch push is refused in the MVP. `cleanup --discard-dirty` also needs the owner's explicit word, because it can lose uncommitted work, commits, and branches. No tool can prove "the owner said so"; this is an audit gate, stated honestly. |
| Identity | Every push verifies the GitHub login from `ssh -T` against the expected login; every mutation verifies the remote host before changing anything. Fail closed. |
| Dirty / in-progress | Pull, remove, and cleanup refuse dirty, untracked, detached, or in-progress states. Push refuses dirty unless `--allow-dirty`, which warns that uncommitted work is not pushed; cleanup refuses dirty unless `--discard-dirty`. |
| No destruction | Fixed argv allowlist: fetch, fast-forward, add/remove worktree, explicit push, cleanup. No clean, hard reset, forced checkout, branch delete, or force push. |
| Disk | Refuse or warn before clone/rustup/run using free-space and inode thresholds; report usage; never delete caches automatically. The remote currently has 74 GiB free; Rust builds can consume tens of GB. |
| Shared box | No sudo, no apt, no global config changes in the default path; unique `fk-` names; stop only processes and sessions this tool started (never `pkill`/`killall` or a pattern); private `mktemp -d` scratch dirs; do not touch other projects, caches, or `/tmp` state; report load. Matches [Team.md](../../../knowledge/Team.md) "Sharing one computer". |
| Cleanup | `cleanup` kills only tmux sessions whose name starts `fk-<id>-`, removes only clean worktrees and its own state directory, removes the bare repo only with `--remove-repo`, and never deletes the local `.env` or other projects; `--discard-dirty` only on the owner's word. With `--apply` it clears local active state only when it matches the cleaned machine (`active_cleared: true`). |
| Active state | `activate` writes local state only with `--apply`; `active.json` holds machine ID, task, branch, worktree, agent, and time — no address or secret — and is never synced. `--shell` and `--agent` are mutually exclusive; `--agent dsh` needs a prompt when it starts a session. `deactivate` clears local state with no `--apply`, works offline, and is idempotent; `--stop` stops only the active `fk-<id>-<task>` tmux session and leaves worktrees and branches. `--here` ignores active state. |
| Temporary GitHub access | Forwarding (`_FORWARD_AGENT=1`/`--forward-agent`) only on a trusted, ephemeral machine; the local agent must hold the key; never `ForwardAgent` globally or for `Host *`; close the connection when done; prefer `direct` mode or a real key on a long-lived machine. |
| Secrets | `.env` holds machine addresses and settings only, is ignored by the repository's `.gitignore` (`.env` and `.env.*`, with `!.env.example`), and is never committed or synced by git. Never read or print `id_gh`; no secret in argv, logs, or errors; never `git add -f .env`. |
| Dry-run default | Mutating commands are plans without `--apply`; read-only commands never mutate. Repeat bootstrap and worktree creation are safe. |
| Agent permissions | No `--dangerously-skip-permissions` or `--bare` by default; Claude runs interactive or with explicit permissions; DSH remote bash under confined modes needs a working sandbox; Full Access only with the owner's approval. Stop and ask on ambiguity. |

**Failure responses.**

| Failure | Response |
| --- | --- |
| `ssh <id>` missing or conflicting, or `machines list` shows `missing`/`conflict` | Run `setup --apply`; resolve a conflict by choosing an unused ID in `.env` or removing your own `Host <id>` block. The tool never silently shadows an alias. |
| No machine reachable or no `.env` configured | Fail with the next step; check `machines list`, `status`, and the address. `--machine <id>` fails rather than switching when that machine is unreachable. |
| Host key unknown or wrong hostname | Stop; connect once by hand so the key is known; never auto-accept. The tool never edits your alias blocks. |
| Wrong GitHub account (`Hi <other>!`) | Abort before clone or push; point at `core.sshCommand`/the wrapper; do not touch global config. |
| `id_gh` missing or `ssh-add` fails | Stop with the exact next step; never print key material; never copy keys from the laptop. |
| Dirty / diverged / non-fast-forward | Stop with instructions; owner commits or reconciles; never force or clean. |
| Disk low or load high | Refuse or warn before heavy work; report; ask before deleting anything. |
| Wrong or missing Node 24.x, pnpm, or `rg` | Report the exact path and requirement. Bootstrap does not install Node: install Node 24.x or set `_NODE_BIN`. pnpm 12.28.0 is installed under Node 24 if needed; `rg` is checked. |
| A session uses the wrong machine or task | Active state is machine-wide; any session's CLI picks it up. `status` and `machines list` show the active machine and task; `deactivate` returns to auto-select, or pass `--machine`/`--task` explicitly. Never edit `active.json` by hand. |
| A task-scoped command complains about `--task` | No active state names a task: pass `--task <t>` or run `activate --task <t> --apply` first. |
| `activate --shell` or `--agent` printed a command and returned | Non-TTY stdin (an agent tool call or a pipe) prints the exact attach or log command instead of hanging; run that command in a terminal. |
| `deactivate --stop` could not reach the machine | The local state is still cleared and the warning names the machine (exit 0); stop the session later or let `cleanup` remove it. |
| `push` in `direct` mode has no GitHub auth | Stop with the next step: use `bring`/`send` and integrate locally, or give GitHub access with `--forward-agent`/`_FORWARD_AGENT=1` (trusted ephemeral machine) or a remote `id_gh`. |
| `--from-local` base ref missing | Pass `--ref <local-ref>` (for example `--ref main`); check `status` for the remote repository and `worktree create --from origin/<base>`. |
| `cleanup` refuses a dirty worktree | Commit and `bring` the work first. `--discard-dirty` loses uncommitted work, commits, and branches; use it only on the owner's word. |
| Forwarded agent refused | Load the owner's key into the laptop's agent first (`ssh-add ~/.ssh/id_gh`), use `--forward-agent` or `_FORWARD_AGENT=1`, and use only a trusted machine. |
| `bwrap` unusable under DSH Execution Host | Under Read-Only/Workspace-Write, fail as DSH does (`SANDBOX_UNAVAILABLE`); use Full Access only if the owner accepts, or use the remote-agent path; never run unconfined silently. |
| DSH Execution Host worktrees / empty local UI | Known limits: open a remote worktree folder as a workspace instead of using DSH's worktree plugin; document that local file tree/terminals/diffs are empty. |
| Remote reboot or network loss | tmux sessions die on reboot and uncommitted work may be lost; commit often; reattach or recreate; no automatic recovery promise in the MVP. |
| Wrong mode (`--machine` on the remote, `--here` on the laptop) | Fail with the next step; never guess silently. |
| `.env` or another secret in a diff | Stop; do not push; remove from the index and history as the owner directs; never print the value. |

### 8. The remote environment lifecycle: activate, work, deactivate, cleanup

The lifecycle is venv-like: `setup --apply` and `bootstrap --apply` prepare the environment,
`activate --task <t> --apply` enters it, work happens on the remote, `deactivate` leaves it
(nothing is deleted), and `cleanup` tears down the remote environment.

- **`setup --apply`** generates the local SSH aliases; **`bootstrap --apply`** creates and
  configures the remote environment. Neither rewrites your local checkout. Both print a short
  next-step hint pointing at `activate`.
- **`activate [--machine <id>] [--task <t>] [--agent claude|dsh] [--prompt <text>|--prompt-file
  <path>] [--shell] [--apply]`** is laptop-side (no `--here`); `--shell` and `--agent` are
  mutually exclusive (usage error).
  - Dry-run is the default: without `--apply` it validates (read-only) and prints the plan; a
    missing worktree is planned as "will create with `--apply`", not a blocker; a mismatched or
    other-branch worktree is a blocker.
  - With `--apply` it writes local active state at `~/.local/state/factkeep/remote-dev/active.json`
    (mode 0600, directory 0700; the state directory is overridden by `FACTKEEP_REMOTE_STATE_DIR`
    in the environment or `.env`). The file records `{machine, task, branch, worktree, agent,
    activated_at}` — no address or secret beyond the machine ID — and is never synced. It creates
    the task worktree if missing with the same safe worktree logic (from `origin/<recorded base>`
    or the configured base, `--no-track`, never force, never commit or push).
  - `--task` defaults to the current active task if there is one, otherwise `work`
    (`task_selected` is `explicit`, `active`, or `default`).
  - Machine choice is explicit `--machine`, then the active machine if it is still configured,
    then auto-select. An active machine that is configured but unreachable is an error (no silent
    switch); an active machine no longer in `.env` warns and auto-selects.
  - `--shell` opens or attaches the remote tmux shell session `fk-<id>-<task>` in the worktree;
    `--agent claude` starts `claude --name <task>` when no session exists; `--agent dsh` requires
    `--prompt`/`--prompt-file` to start a session. A non-TTY (an agent tool call or a pipe)
    ensures the detached session, prints the exact attach command (`ssh -t <id> tmux attach -t
    fk-<id>-<task>`) or log command, and returns 0 instead of hanging; a TTY attaches. An
    existing session is attached or printed, never restarted.
- **Active state is machine-wide, not per shell.** Any new Claude Code, DSH, or human session's
  CLI uses the active machine and, for task-scoped commands (`pull`, `run`, `send`, `bring`,
  `agent start`/`attach`/`logs`, `push`), the active task by default. It reports `selected:
  active` (and `task_selected: active` in `--json`). Explicit `--machine`/`--task` override;
  `--here` ignores active state. `status` and `machines list`/`machines show` report the active
  machine and task; `status` still reports local active state when it cannot reach the machine
  (exiting 1). With no `--task` and no active task, a task-scoped command is a usage error;
  `push` still requires its explicit `--branch`, and `worktree create`/`remove` keep an explicit
  `--task`.
- **`deactivate [--stop]`** clears the local active state and returns to auto-selection from
  `.env`. It needs no `--apply`, works offline, and is idempotent (no active state exits 0).
  `--stop` also stops only the active `fk-<id>-<task>` tmux session on the active machine using
  the `.env` address; if the machine is unreachable or no longer configured it still clears the
  state and warns (exit 0). It never removes worktrees, branches, or the repository.
- **`cleanup [--remove-repo] [--discard-dirty] --apply`** tears down the remote environment
  (section 5 and the safety gates): only `fk-<id>-` tmux sessions, clean worktrees, the remote
  state directory, and the bare repo only with `--remove-repo`. With `--apply` it also clears the
  local active state when it matches the cleaned machine (`active_cleared: true`); unrelated
  active state and the local `.env` are never touched.
- Activation does not rewrite your local checkout, change your shell or `PATH`, or sync files.
  The remote task worktree is the working copy.

## DSH Execution Host (optional, owner decision)

The installed DSH 0.4.0-rc.2 ships an experimental bundle, `@deepseek-ai/dsh-client-ui-exec-host`, which registers each concrete `Host` alias from the local SSH config (including a top-level `Include`) as an execution host and adds a workspace whose Sessions run tool calls on that machine. The managed aliases that `setup --apply` / `bootstrap --apply` generate are therefore discovered as `ssh-<id>` with no hand-written `Host` block. It is **not** enabled in the current Desktop profile (base, web-app, desktop-host, voice-input, auto-review), and it has no Plugins card. Enabling it is profile-only; the tool changes no profile:

1. Add `@deepseek-ai/dsh-client-ui-exec-host` to `dsh.profile.bundles` in the desktop profile's `package.json`.
2. Optionally patch the `exec-host-ssh-config` row in the profile's `cordis.patch.yml` to keep the host list short and name remote Node 24.x:

```yaml
- id: exec-host-ssh-config
  config:
    hosts: [build-1]
    ssh:
      node: <remote absolute path to Node 24.x>
```

3. Restart DSH; **Add a folder on another machine** appears next to **Add workspace**. Choose `build-1` (handle `ssh-build-1`) and the remote worktree folder (`~/Projects/factkeep-wt/<task>`); the host key must already be known (the audited box's key is). The first connection bootstraps DSH's daemon (and Node or ripgrep if missing) into the remote user's cache.
4. In that workspace, the Session's model loop and UI stay local; supported file/shell/search tools run on the remote; the model's skill catalog and instructions come from the remote checkout. Use the CLI with `--here` in remote bash.

**Known costs.** The bundle is experimental; the local file tree, terminals, changes panel, `/` menu, and `@` references show an empty local folder; DSH worktrees are refused on an execution host; one host per Session; remote bash without a PTY is killed on timeout and not auto-backgrounded; remote Read-Only/Workspace-Write needs `bwrap` on Linux, which is blocked on the audited box by AppArmor. So on that machine the DSH path is **Full Access** (owner approves) or an admin change, otherwise use a remote agent session. No profile change is made by this proposal; it is opt-in and owner-approved.

**Fully remote DSH.** The remote already has `dsh` 0.4.0-rc.2, profiles including `headless` and `web`, and a long-lived `dsh-web` tmux session in another project. This version ships no interactive TUI profile, so the remote-agent DSH option is headless one-shot in tmux (`agent start --agent dsh --prompt "<prompt>"`, appending its `--json` output to `~/.local/state/factkeep/remote-dev/logs/<machine>/<task>.log`) or a web profile reached through an SSH tunnel. Its model credentials come from the remote environment/`$DSH_HOME/.env`; GUI-saved credentials are ignored by headless. Whether to provision those is an open decision. For an interactive DSH session the recommended path is local DSH + Execution Host, not remote headless.

## Claude Code remote workflow

`remote.py agent start --task fix-123 --agent claude --apply` auto-selects a machine and prints its ID (for example `build-1`), ensures the worktree and branch, verifies `claude` on the remote, creates tmux session `fk-<id>-fix-123` in the worktree, and starts `claude --name fix-123` interactively. `--agent` is optional and defaults to the machine's `_AGENT`; pin `--machine build-2` only if the owner asks. `agent attach --task fix-123` attaches (or `--print` prints the SSH/Tmux command first); `agent list` and `agent logs --task fix-123` give read-only views. Claude reads `.claude/skills/remote-dev` and `CLAUDE.md` (`@AGENTS.md`) from the worktree. Resume with `--continue`/`--resume`; do not use `--bare`; never `--dangerously-skip-permissions` by default; an unattended run needs an explicit permission policy. The remote already has Claude Code 2.1.318 configured.

## What this pull request delivers

| Artifact | Home | Notes |
| --- | --- | --- |
| Proposal and evidence | `docs/research/remote-dev/README.md` + `raw/*.md` | This brief and the three raw notes. The raw notes keep the original audit; real account names and key fingerprints are replaced with placeholders or `<redacted>` for this public repository. |
| Shared skill | [`.agents/skills/remote-dev/SKILL.md`](../../../.agents/skills/remote-dev/SKILL.md) | Implemented. Canonical for DSH and the single source for Claude Code. Routes ordinary work to the active or auto-selected remote; a session pins `--machine`/`--task` only when needed and uses `activate`/`deactivate` for the venv-like lifecycle. |
| Claude Code link | `.claude/skills/remote-dev` → `../../.agents/skills/remote-dev` | Implemented tracked symlink, git mode 120000, matching the existing `factkeep-change`/`openspec*` pattern; do not copy the body. |
| CLI tool | `scripts/remote/remote.py`, `scripts/remote/factkeep_remote/`, `scripts/remote/tests/`, `scripts/remote/README.md`, `scripts/remote/.gitignore`, `.env.example` | Implemented. Python 3.9+ stdlib only; `.env` machine list + auto-selection; `setup` generates SSH aliases and the `Include`; `github` and `direct` sync (`bootstrap --from-local`, `send`, `bring`); temporary `--forward-agent`; venv-like active state (`activate`, `deactivate`, `FACTKEEP_REMOTE_STATE_DIR`); `cleanup`; dry-run default; `--apply`, `--json`; no shell for remote/local commands; repo root from script location; same safety style as the repository's earlier Python migration tool. Not an xtask command. |
| Operator guide | [`docs/remote-dev.md`](../../../docs/remote-dev.md) | Implemented: prerequisites, `.env` list and sync/auth/state keys, auto-selection and active state, the `setup` → `activate` → work → `deactivate`/`cleanup` lifecycle, `setup` aliases and `Include`, bootstrap (GitHub and direct), remote layout, Claude Code and DSH modes, DSH Execution Host enablement, sync modes, ephemeral VPS flow and cleanup, push auth and temporary forwarding, safety gates, troubleshooting, shared-box rules, limits. Not in `docs/manual/` or the user-guide index. |
| Pointers | one line in `README.md`'s "To work on it", one in `CONTRIBUTING.md`, and a short "Working on another machine" section in `AGENTS.md` | `AGENTS.md` is 71 lines (limit 100), so the `constitution` check stays green. |
| Later decision | `knowledge/decisions/D-remote-dev.md` | Only if the owner makes a durable rule; then `cargo xtask index`. Not part of this pull request. |

**CLI commands (implemented).** `setup` (local only), `machines list|show` (local only), `status`, `bootstrap` (`--from-local [--ref] [--base]`, `--install-rust`, `--forward-agent`), `activate` (`--machine`, `--task`, `--agent`, `--prompt`/`--prompt-file`, `--shell`, `--apply`), `deactivate [--stop]`, `fetch`, `worktree create/list/remove`, `pull [--task]`, `send [--task] [--ref]`, `bring [--task]`, `push [--task] --branch --reason [--allow-dirty] [--forward-agent]`, `run [--task] -- <argv>`, `agent start/attach/list/logs`, and `cleanup [--remove-repo] [--discard-dirty]`. Machine-capable commands take `--machine <id>`, or prefer active state, or auto-select from `.env`; task-scoped commands may omit `--task` while active state names one (`push` keeps its explicit `--branch`, `worktree create`/`remove` keep explicit `--task`); `--here` runs the same checks on the current remote and ignores active state; `--apply` is required for mutations and `--json` gives one document. Exit codes: 0 success, 1 blocker or failure (gate refusals, conflicts, unreachable, dirty, identity mismatch, non-fast-forward), 2 usage. `run` takes an explicit argv in the worktree, with bounded output and optional detach/timeout, and never interpolates a shell. The tool never commits, stashes, merges, rebases, cleans, deletes branches, or pushes on its own. Unit tests use a fake SSH backend and no network: `.env` list parsing and precedence, auto-selection (default, first healthy, none reachable, explicit unreachable fails), `setup` dry-run writes nothing and `--apply` writes the managed SSH config and `Include` idempotently in a temporary home with stale blocks removed, conflict detection, ID/task/branch/path validation, `@`/space quoting, dirty/in-progress parsing, push gates, identity mismatch, disk guard, no-force argv, redaction, direct-mode bootstrap (including base selection from a local branch, `--base`, and a non-local ref), `send`/`bring` command construction (no `refs/heads` push for `send`), direct `pull`/`fetch`, cleanup dry-run/apply (tmux prefix only, dirty refusal, repo kept unless `--remove-repo`), forward-agent adding `-A` and skipping `ssh-add`, activation state write/clear and mode 0600, active machine/task defaulting and explicit overrides, missing-worktree creation on `activate --apply`, non-TTY `--shell`/`--agent` printing the attach command, `deactivate --stop` stopping only `fk-<id>-<task>`, offline deactivate, cleanup clearing matching active state, and a private-literal guard.

## MVP vs later

**Implemented in this pull request.** `.env` machine list and auto-selection; generated SSH aliases and `Include` with conflict detection and stale-alias removal (`setup`); status; bootstrap (user-space Rust only with a flag, Node 24.x required and not installed, pnpm 12.28.0 installed under it if needed, bare repo from GitHub or from a local ref, repo-local identity, `core.sshCommand`, `factkeep.remoteId`, `.syncMode`, `.authMode`); `github` and `direct` sync (`bootstrap --from-local [--ref] [--base]`, `send`, `bring`, direct `pull`/`fetch`); bare repo + worktrees; fetch/pull/push with the gates; venv-like lifecycle and active state (`activate`, `deactivate`, `--shell`/`--agent` entry, remote tmux session `fk-<id>-<task>`, `FACTKEEP_REMOTE_STATE_DIR`); `cleanup` for ephemeral machines (`--remove-repo`, `--discard-dirty`, clearing matching active state); temporary GitHub access (`--forward-agent` / `_FORWARD_AGENT=1`); run; agent start/attach/list/logs for Claude and DSH; `--here`; the skill + symlink; the operator guide and CLI README; `.env.example`; tests with a fake SSH backend; DSH Execution Host documentation. No profile change by the tool.

**Later, on a second real use or owner request.** Secure secret provisioning over stdin; a local review worktree helper (likely avoid on the current disk); PR creation via `gh` only on the owner's word; DSH-native bundle or preset, profile-patch automation, interactive remote DSH profile; multi-machine scheduling and health; reboot resilience; Codex/other agent templates; Windows remote; a `git bundle` fallback for transports where scp-like push is unavailable; deploy keys/passphrases/hardware keys/GitHub App; automated cache or branch cleanup; Android/iOS toolchains.

## Handoff and validation

- This branch (`remote-dev`) is based on `origin/main` (`bfc3dc26`). Local `add-past-views` is at `origin/add-past-views` = `9d4ae117`, a different line. The remote clone of a branch does not reproduce the 148 dirty local entries (62 deletions and 62 untracked files under `crates/review/built`, 7 modified tracked files, untracked docs). **The owner must name the branch/SHA to hand off**; uncommitted work stays local unless committed and pushed on the owner's word.
- The implementation, tests, skill, docs, and redacted research notes are part of this branch. The change is developer tooling and documentation; the repo-integration audit found no OpenSpec change indicated.
- The CLI unit tests run with `PYTHONDONTWRITEBYTECODE=1 python3 -B -m unittest discover -s scripts/remote/tests` and use no network: a fake SSH backend, fake tmux/agents, local bare repositories for GitHub transport, and real local Git for command construction. The final suite is green at 110 tests (the owner's final run took 102.5 s; a re-run here took 93.5 s), with no `.pyc`/`__pycache__` left, no home-folder literals in `scripts/remote/` or `.env.example`, and all 26 Python files AST-parsing; 17 of the tests are the activation lifecycle in `test_lifecycle.py`. cli-core itself ran no real remote commands; its tests use fakes only.
- Real-machine smoke was run by the owner on the audited Ubuntu 24.04 remote (the real alias and home path are not written here):
  - `setup --apply` generated the managed SSH config, the `Include`, and the backup; `ssh <alias> 'hostname; whoami'` and `ssh -G <alias>` showed the expected host/user and keepalive 30/4.
  - `bootstrap --from-local --install-rust --apply` succeeded: bare repo initialized with repo-local config (`core.sshCommand`, user, `factkeep.*`), user-space rustup installed, pnpm 12.28.0 installed under Node 24, and the local `remote-dev` ref pushed directly as base `remote-dev`.
  - `worktree create --task <task> --apply` created the worktree from `origin/remote-dev`; `send --task <task> --ref remote-dev --apply` followed by `pull --task <task> --apply` pushed to the remote `refs/remotes/origin/rd/<id>/<task>` and fast-forwarded the worktree.
  - `run` exposed a Node/PATH bug, fixed in commit "Give remote run commands Node 24"; after that `node -v` was v24.24.0, `pnpm -v` was 12.28.0, and `pnpm install --frozen-lockfile` succeeded once the native binding was fixed (see below).
  - `activate --task <task> --apply` wrote the local active state; `machines list` showed the active machine/task; `activate --shell --apply` on a non-TTY printed the attach command and created the task tmux session `fk-<id>-<task>`; `deactivate --stop` cleared the state and killed only that session; reactivation worked, and offline `deactivate` cleared the state.
  - The first remote `cargo xtask verify` passed `== format`, `== lint`, all 16 checks (including `links`, `private`, and `constitution`), `== app types`, and view types; it failed at `== app tests` because an earlier install under Node 18 had skipped the optional native binding `@rolldown/binding-linux-x64-gnu`. After `pnpm install --force` fixed the binding, the second run was stopped at the owner's request to avoid overloading the shared machine, so the full verify did not complete; GitHub CI runs the full verify on the PR.
  - After the load settled, `cleanup --apply` was exercised for real: it removed the clean verification worktree and pruned the worktree metadata, kept the bare repository (no `--remove-repo`), and reported no remote state directory. Local active state is cleared; the verification worktree no longer remains.
  - Not exercised on the real machine: a real `agent start`/agent session (only `agent list` and `activate --shell`), a real `push` to GitHub from the remote, `bring`, and `--forward-agent`. These are covered by the fake-SSH unit tests.
- The repository's relative-link and home-path checks were validated over `docs/research/remote-dev/**`, the new docs, raw notes, `.env.example`, and the pointers: all relative links resolve and no home-path literal was found; the first remote `cargo xtask verify` run also passed the repository's `links`, `private`, and `constitution` checks. The full `cargo xtask verify` was not run on the laptop in this worktree: it builds the workspace, and the laptop disk is the reason this work exists.

## Decisions taken by the owner

- **Machines live in the untracked `.env` machine list**, not a private JSON registry and not hand-written SSH aliases. The tool reads the list, auto-selects `FACTKEEP_REMOTE_DEFAULT` or the first reachable machine, prints the chosen ID, and generates concrete SSH aliases plus the `Include` (`setup --apply`, also run by `bootstrap --apply`). `--machine <id>` overrides; `--here` runs on the current remote.
- **The tool is general for any SSH-reachable machine, including an hourly VPS, with one SSH connection.** Two sync modes: `github` (default) and `direct` (`bootstrap --from-local`, `send`, `bring`, direct `pull`/`fetch`); `cleanup` tears down only the tool's own tmux sessions, worktrees, state, and optionally the bare repo; temporary GitHub access is `--forward-agent`/`_FORWARD_AGENT=1`, limited to trusted ephemeral machines.
- **The feature is implemented in this pull request**: stdlib Python CLI (`scripts/remote/`), tracked skill and Claude Code symlink, operator guide, README/CONTRIBUTING/AGENTS pointers, and redacted research notes.
- **Any session routes ordinary work to the auto-selected remote** when `.env` lists a machine; the laptop does not build. The owner may say to stay local.
- **The lifecycle is venv-like: setup → activate → work → deactivate / cleanup.** Local active state at `~/.local/state/factkeep/remote-dev/active.json` (`FACTKEEP_REMOTE_STATE_DIR` override) is machine-wide, holds no address or secret, and is never synced; any new session's CLI uses the active machine and task by default, explicit `--machine`/`--task` override, `--here` ignores it, `deactivate` returns to auto-select, and `cleanup --apply` clears matching active state.
- **Public repository redaction**: tracked files use invented `build-1`, `build-2`, `owner@build-1.example.invalid`, and `owner`; real account names and fingerprints in the raw notes are placeholders or `<redacted>`.

## Open questions for the owner

1. **Handoff ref.** Which branch/SHA should the first remote checkout start from? `add-past-views` (`9d4ae117`) is on origin but differs from `main`; local dirty work is not. Commit/push it first, or start from `origin/main`?
2. **DSH mode.** Do you want local DSH + Execution Host (requires enabling the experimental bundle and, on this box, Full Access or a sudo/AppArmor fix for `bwrap`), fully remote DSH (headless one-shot or web profile), or both? Is Full Access on this machine acceptable?
3. **Remote model credentials.** Claude Code is configured remotely. Remote DSH headless needs its own model credentials; local DSH + Execution Host uses the laptop's. Is provisioning a remote DSH key in scope, and how should it be supplied (never via git)?
4. **Branch and push policy.** Are `rd/<machine>/<task>` branches on `origin` acceptable? Should the base branch get GitHub protection? Who integrates and how (PR or local merge)? Should remote agents ever push directly to an existing local WIP branch?
5. **Owner gate mechanics.** Is CLI `--apply --branch --reason` + the skill rule + branch protection enough, or should the tool require an out-of-band approval or disallow remote-agent pushes entirely (only a local human/agent pushes)?
6. **Toolchain and verify.** Approve user-space rustup and pnpm 12.28.0 under Node 24.x. Should a remote `cargo xtask verify` run the full `pnpm install` (downloads web packages, runs the app comparison) or the CI-style skip that explicitly says "NOT a pass"? What disk threshold should block a build (74 GiB free at audit time; the repo warns target can reach tens of GB)?
7. **Shared machine.** Long builds and long agent sessions compete with a live desktop. Any hours, load, CPU, or memory limits? Is tmux persistence across reboot needed (would need a supervisor)? The remote already has a `dsh-web` session in another project; the tool must not touch it.
8. **Other secrets and ignored files.** `.env` now holds machine addresses and settings and is ignored by the repository `.gitignore`; are mobile keystores or other ignored state needed remotely? Confirm they are never synced and say how they will be supplied.
9. **Decision note and wording.** Do you want a durable `knowledge/decisions/D-remote-dev.md` note? Should `knowledge/Team.md`'s "Claude sessions" wording and `kits/agent-team` become agent-neutral for Claude Code and DSH?
10. **Local review.** Given the laptop's disk, should review be GitHub-first, or do you want a local fetch-only diff/`git show` helper? Should a local checkout of a remote branch ever be allowed automatically? (Default: no.)
11. **Durability and cleanup.** Should task branches and worktrees ever be deleted automatically after integration (default: never; branch deletion needs a separate owner policy)? `cleanup` removes the remote state directory and its logs; should any logs outlive a teardown?
12. **Trusted machines for forwarding and cleanup.** Which machines are trusted for `--forward-agent` (only ephemeral VPS you control?)? Should `cleanup --remove-repo` be allowed on a shared workstation, or only on an ephemeral machine? Should `--discard-dirty` need anything beyond the owner's word?

## What was not verified

- Real-machine coverage is broad but not complete. `setup --apply`, `bootstrap --from-local --install-rust --apply`, `worktree create`, `send`/`pull`, `run`, the `activate`/`deactivate` lifecycle (including the non-TTY attach path and `--stop`), and `cleanup --apply` (clean worktree removed, bare repo kept) ran on the real remote. Not exercised there: a real `agent start`/agent session (only `agent list` and `activate --shell`), a real `push` to GitHub from the remote, `bring`, and `--forward-agent`; these are covered by the fake-SSH unit tests. Local active state is cleared and the verification worktree is removed.
- The full remote `cargo xtask verify` did not complete. Its first run passed `== format`, `== lint`, all 16 repository checks, `== app types`, and view types, then failed at `== app tests` because the first `pnpm install` ran under Node 18 and skipped the optional native binding `@rolldown/binding-linux-x64-gnu`. `pnpm install --force` fixed the binding; the second run was stopped at the owner's request to avoid overloading the shared machine. GitHub CI will run the full verify on the PR.
- Alias conflict handling, auto-selection, active state, cleanup, forwarding, and the push gates are unit-tested with a fake SSH backend and local bare repositories; cli-core ran no real remote commands. The scp-like `git push "<address>:<git_dir>"` path was validated against the real remote for a plain home path; an `@` in the home path is unit-tested for quoting.
- No separate hourly VPS was used. Direct sync was exercised on the real remote (`bootstrap --from-local`, `send`, `pull`), but `bring` was not; `cleanup` was not applied.
- No DSH Execution Host connection, no remote DSH headless one-shot or web profile, and no remote DSH/Claude skill discovery in a linked worktree were run. The DSH Execution Host bundle was not enabled; its limits are cited, not tested here.
- `openspec update` preserving the tracked `.claude/skills/remote-dev` symlink is unverified. Mobile/iOS and macOS desktop builds stay off the Linux remote; `cargo xtask verify` on Linux is supported by the repo's CI matrix, and GitHub CI runs it on the PR.

## Raw notes and references

- [Remote audit](raw/remote-audit.md): toolchain, network, Node/DSH prerequisites, git identity probes, clone timing, shared-machine constraints.
- [Prior art and design](raw/prior-art.md): remote-development models, git sync, auth, identifiers, DSH/Claude Code integration details, design tradeoffs, references.
- [Repo integration audit](raw/repo-integration.md): where the proposal, skill, CLI, and docs belong; verify checks; secrets and worktree topology; guardrails; open questions.
- [The skill note](proposed-skill.md): what changed from the reviewed draft to the installed skill.
- Repo rules: [AGENTS.md](../../../AGENTS.md), [Team.md](../../../knowledge/Team.md).
- External prior art (full list in the prior-art note): [VS Code Remote-SSH](https://code.visualstudio.com/docs/remote/ssh), [GitHub: using SSH agent forwarding](https://docs.github.com/en/authentication/connecting-to-github-with-ssh/using-ssh-agent-forwarding), [GitHub: managing deploy keys](https://docs.github.com/en/authentication/connecting-to-github-with-ssh/managing-deploy-keys), [`ssh-agent(1)`](https://man.openbsd.org/ssh-agent.1), [`git-worktree`](https://git-scm.com/docs/git-worktree), [`git-push`](https://git-scm.com/docs/git-push), [`git-clean`](https://git-scm.com/docs/git-clean), [Claude Code skills](https://code.claude.com/docs/en/skills), [Claude Code CLI](https://code.claude.com/docs/en/cli-reference), [Tailscale MagicDNS](https://tailscale.com/docs/features/magicdns).
