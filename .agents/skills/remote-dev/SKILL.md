---
name: remote-dev
description: Use for ordinary work in this repository — edit, search, build, test, run an agent, or push — so it runs on the remote machine `.env` lists instead of the laptop; the CLI auto-selects a reachable machine and prints its ID. Also use to add any SSH-reachable machine (including an hourly VPS), sync through GitHub or directly over SSH, push from a remote with id_gh or a forwarded agent, and clean up an ephemeral machine. Works from Claude Code, DSH, and a human shell.
---

# Remote development

Read [AGENTS.md](../../../AGENTS.md) first. This skill says where Factkeep work runs and how it
moves between machines; it never relaxes the rules there. The operator guide is
[docs/remote-dev.md](../../../docs/remote-dev.md) and the CLI reference is
[scripts/remote/README.md](../../../scripts/remote/README.md).

## Hard rules (before anything else)

- Never push, publish, open a pull request, or create a remote branch without the owner's
  explicit word in the current conversation. A task is not finished by pushing by itself.
- Never force-push, delete a remote branch, mirror, push tags, or rewrite history.
- Never run `git clean -fdx`, `git clean -fd`, `git reset --hard`, `git checkout -f`,
  `git branch -D`, or `git worktree remove --force`.
- Never put secrets, `.env`, private keys, or tokens in git, argv, logs, or reports. Never
  read or print `~/.ssh/id_gh`; check only that it is present and which account it
  authenticates as.
- `.env` is local only. Never commit it, put its real addresses in tracked files, or print
  them in reports. Use invented values such as `build-1` and `owner@build-1.example.invalid`
  in anything that may be committed.
- The remote is shared. No `sudo`, no `apt`, no global SSH or git config change. Stop only
  processes and tmux sessions you started; never `pkill`, `killall`, or kill by pattern. Use a
  private `mktemp -d` for scratch. Do not touch other projects, caches, or `/tmp` state.
- Clean up only what this tool created. `cleanup --discard-dirty` can lose uncommitted work,
  commits, and branches: use it only on the owner's explicit word. Never delete the local
  `.env` or another project's work.
- Agent forwarding (`--forward-agent` / `_FORWARD_AGENT=1`) is for a trusted, ephemeral machine
  only. Never set `ForwardAgent` globally or for `Host *`; close the connection when done.
- Active state is local. Use `activate` and `deactivate`; never edit
  `~/.local/state/factkeep/remote-dev/active.json` by hand. `deactivate --stop` stops only the
  active `fk-<id>-<task>` tmux session and never removes worktrees or branches.
- Mutations are plans until `--apply`. Stop and ask when a gate fails; do not work around it.

## Which machine, and where am I?

- **Daily default: if active state exists, omit `--machine` and `--task`.** The CLI uses the
  active machine and, for task-scoped commands, the active task, and reports the active
  selection. If there is no active state, it reads the machine list in `.env`, picks
  `FACTKEEP_REMOTE_DEFAULT` if set and otherwise the first reachable machine, and **prints the ID
  it chose** (for example `build-1`). Use that ID in branch names, session names, and your
  report. Active state is machine-wide (any new Claude Code, DSH, or human session picks it up),
  so this is the default for every session: do not ask which machine or task unless the owner
  raises it.
- `activate --task <t> --apply` writes the active state (and creates the worktree if missing);
  `deactivate` clears it and returns to auto-selection from `.env`. Explicit `--machine <id>` or
  `--task <t>` always overrides the active state; `--here` ignores it.
- An active machine that is configured but unreachable fails rather than switching; an active
  machine no longer in `.env` warns and auto-selects. The CLI reports `selected: active` (and
  `task_selected: active` in `--json`) when active state supplied the choice.
- **Pin `--machine <id>` or `--task <t>` only when needed:** the owner names another machine or
  task, or several are configured and the work belongs to one. An explicit choice is never
  silently switched; an unreachable explicit machine fails.
- **On the remote, use `--here`.** It reads the machine ID from
  `git config factkeep.remoteId` and needs no `.env`. Never pass `--machine` while on the
  remote, and never pass `--here` on the laptop; if the mode and location disagree, stop.
- **`ssh <id>` works like local.** `remote.py setup --apply` (also run by `bootstrap --apply`)
  writes one SSH alias per machine and includes it from `~/.ssh/config`; do not hand-write
  aliases or edit `~/.ssh/config`. Removing a machine from `.env` and running `setup --apply`
  removes its alias.
- `status` reports the active machine/task and the machine's sync mode (`github` or `direct`)
  and auth mode; `machines list` shows the active machine, each alias as `configured`, `missing`,
  or `conflict`, and the default marker.
- In anything that may enter the repository, write `build-1` or `<id>`, never a real machine
  name, address, or home path.

## Commands

Run from the repository root on the laptop. Without `--machine` the tool uses active state if
there is one, otherwise auto-selects and prints the machine (`machine: <id> (selected: auto)`);
without `--task` a task-scoped command uses the active task if there is one. Every mutation is a
plan until `--apply`; `--json` gives one document for scripts, errors included. Exit codes: 0
success, 1 blocker (gate, conflict, unreachable, dirty, identity, non-fast-forward), 2 usage
(bad syntax, both flags, `--here` with `--env-file`).

| Command | What it does |
| --- | --- |
| `setup [--apply]` | Local only: regenerate the managed SSH aliases and `Include` from `.env`; stale `Host` blocks are removed; a conflict stops (exit 1) without writing. |
| `machines list` / `machines show <id>` | Local only: IDs, address (local output), alias state, default marker, paths. |
| `status [--json]` | Read-only: active machine/task, host, disk, tools, sync/auth mode, expected vs actual GitHub login; exit 1 when unreachable. |
| `bootstrap [--from-local [--ref <r>] [--base <b>]] [--install-rust] [--forward-agent] [--apply]` | Check → plan → apply. `--from-local` sets up `direct` sync from a local ref; `--base` names the remote base. Node 24.x must already exist (or `_NODE_BIN`); bootstrap does not install Node. |
| `activate [--machine <id>] [--task <t>] [--agent claude\|dsh] [--prompt <text>\|--prompt-file <path>] [--shell] [--apply]` | Write local active state, create the task worktree if missing, and optionally open/attach the remote tmux shell or agent. `--apply` required; `--task` defaults to the active task, else `work`; `--shell`/`--agent` are mutually exclusive; `--here` is not accepted. Non-TTY ensures the session and prints the attach/log command. |
| `deactivate [--stop]` | Clear local active state (no `--apply`, works offline); `--stop` also stops only the active `fk-<id>-<task>` tmux session; worktree and branch stay. |
| `fetch [--apply]` | GitHub fetch in `github` mode; `direct` mode skips it and points at `send`/`bring`. |
| `worktree create --task <t> [--from origin/<base>] [--branch <b>] [--apply]` | Create task worktree on `rd/<id>/<t>` (or another valid `--branch`); `--from` defaults to `origin/<base>` from the remote's recorded `factkeep.baseBranch` (fallback `FACTKEEP_REMOTE_BASE_BRANCH`). |
| `worktree list` / `worktree remove --task <t> [--apply]` | List; remove a clean worktree only; keeps the branch. |
| `pull [--task <t>] [--apply]` | Fast-forward only: GitHub fetch and upstream in `github` mode; `origin/<task-branch>` in `direct` mode. |
| `send [--task <t>] [--ref <local-ref>] [--apply]` | Laptop-side only. Direct: push local work (default: current local branch) to the remote's `refs/remotes/origin/<task-branch>` for the remote to `pull`; never `refs/heads`. |
| `bring [--task <t>] [--apply]` | Laptop-side only. Fetch the remote task branch into local `refs/remotes/<id>/<task-branch>`; never merges or resets local branches. |
| `push [--task <t>] --branch rd/<id>/<t> --reason "<owner's words>" [--forward-agent] [--allow-dirty] [--apply]` | Owner-gated GitHub push from the remote; needs remote `id_gh` or a forwarded local agent. `--branch` stays explicit. |
| `run [--task <t>] [--detach] [--timeout-s N] --apply -- <argv...>` | Run an explicit argv in the task worktree; `--apply` is required to execute; never interpolates a shell. |
| `agent start [--task <t>] [--agent claude\|dsh] [--prompt <text>\|--prompt-file <path>] [--apply]` | Start Claude Code in tmux or a headless DSH one-shot (DSH requires a prompt; `--agent` defaults to the machine's `_AGENT`). |
| `agent attach [--task <t>] [--print]` / `agent list` / `agent logs [--task <t>] [--follow]` | Reattach, list, or read agent sessions and logs. |
| `cleanup [--apply] [--remove-repo] [--discard-dirty]` | Ephemeral teardown (auto/active/`--machine`): only `fk-<id>-` tmux sessions, clean worktrees, our state dir; `--remove-repo` removes the bare repo; refuses dirty unless `--discard-dirty`; `--apply` clears matching local active state; never touches local `.env` or other projects. |

`--task` may be omitted on the task-scoped commands above only while active state names a task;
otherwise it is a usage error. `worktree create` and `worktree remove` keep an explicit `--task`.

On the remote — an SSH shell, a remote agent session, or DSH Execution Host bash — use the
same remote-side commands with `--here`, for example `python3 scripts/remote/remote.py status
--here` or `... worktree create --here --task <t> --from origin/<base> --apply`. `--here` reports
`selected: "here"` in `--json`. `setup`, `machines`, `bootstrap`, `send`, `bring`, and `cleanup`
are laptop-side commands; `send`, `bring`, and `cleanup` reject `--here`. `activate` is laptop-side
(auto-selected or `--machine`); `deactivate` reads local state and takes no machine flag.

`worktree create` opens `rd/<id>/<task>` in `<worktree_root>/<task>` from the given ref; the
default ref is `origin/<base>`, where `<base>` is the remote's recorded `factkeep.baseBranch`
(falling back to `FACTKEEP_REMOTE_BASE_BRANCH`). Ask the owner which branch or commit to start
from.

## Entering and leaving the remote environment

The lifecycle is venv-like: `setup --apply` and `bootstrap --apply` prepare the environment,
`activate --task <t> --apply` enters it, work happens on the remote, `deactivate` leaves it
(nothing is deleted), and `cleanup` tears down the remote environment.

- **`activate [--machine <id>] [--task <t>] [--agent claude|dsh] [--prompt <text>|--prompt-file
  <path>] [--shell] [--apply]`** — laptop-side (no `--here`); `--shell` and `--agent` are
  mutually exclusive. Without `--apply` it validates (read-only) and prints the plan only; a
  missing worktree is planned, not a blocker. With `--apply` it writes the local active state at
  `~/.local/state/factkeep/remote-dev/active.json` (machine ID, task, branch, worktree, agent,
  time; state directory overridden by `FACTKEEP_REMOTE_STATE_DIR`), creates the task worktree if
  it is missing (same safe worktree logic; never force), and starts or attaches the requested
  session. Machine choice is explicit `--machine`, then the active machine if it is still
  configured, then auto-select; an active machine that is configured but unreachable is an
  error, and one no longer in `.env` warns and auto-selects. `--task` defaults to the current
  active task if there is one, otherwise `work`. `--shell` opens or attaches the remote tmux
  shell session `fk-<id>-<task>` in the worktree; `--agent claude` starts `claude --name <task>`
  when no session exists; `--agent dsh` needs a prompt to start (usage error without one).
  Existing sessions are attached or printed, never restarted. On a non-TTY (an agent tool call
  or a pipe), the command ensures the detached session, prints the exact attach command (`ssh -t
  <id> tmux attach -t fk-<id>-<task>`) or log command, and returns 0 instead of hanging. Without
  `--shell`/`--agent`, it prints the machine, task, worktree, and the next commands.
- **Use it from any session.** After activation, omit `--machine` and `--task`: the CLI uses the
  active machine and, for task-scoped commands (`pull`, `run`, `send`, `bring`, `agent
  start`/`attach`/`logs`, `push`), the active task, and reports the active selection (`selected:
  active`, `task_selected: active` in `--json`). `push` still requires its explicit `--branch`.
  Explicit `--machine`/`--task` always override; `--here` ignores active state. With no
  `--task` and no active task, a task-scoped command is a usage error (exit 2).
- **`deactivate [--stop]`** — clears the local active state and returns to auto-selection from
  `.env`. It needs no `--apply`, works offline, and is idempotent (no active state exits 0).
  `--stop` also stops only the active `fk-<id>-<task>` tmux session (never another); if the
  machine is unreachable or no longer configured, the state is still cleared with a warning.
  The worktree and branch stay.
- **`cleanup [--remove-repo] [--discard-dirty] --apply`** — removes the remote environment itself
  (only `fk-<id>-` tmux sessions, clean worktrees, our remote state directory, and the bare repo
  only with `--remove-repo`). With `--apply` it also clears the local active state when it
  matches the cleaned machine (`active_cleared: true`). Deactivate first is still the clearest
  sequence.
- Activation does not rewrite your local checkout, change your shell or `PATH`, or sync files.
  The remote task worktree is the working copy; `status` and `machines list` show the active
  machine and task.

## Sync modes: `github` and `direct`

- **`github` (default)** — the remote has `~/.ssh/id_gh`; GitHub is the hub. `fetch`, `pull`,
  and `push` use `origin` on GitHub.
- **`direct`** — the remote needs no GitHub account or key. Local refs are pushed to the remote
  bare repo over SSH:
  - `bootstrap --from-local [--ref <local-ref>] [--base <branch>]` sets up the remote bare repo
    in direct mode and pushes the chosen local ref (default: the current local branch) over SSH
    as the remote's `refs/heads/<base>` and `refs/remotes/origin/<base>`. `<base>` is the chosen
    ref's branch name when it is a local branch (for example the current branch `main` or
    `remote-dev`); with a commit, tag, or `origin/<branch>` ref it stays
    `FACTKEEP_REMOTE_BASE_BRANCH` (default `main`), and `--base <branch>` overrides it. The
    remote records `factkeep.baseBranch=<base>` and `factkeep.syncMode=direct`. Only the
    committed ref travels; uncommitted local changes stay local. No GitHub auth is required on
    the remote.
  - `send --task <t> [--ref <local-ref>]` pushes local work to the remote's
    `refs/remotes/origin/<task-branch>` (default ref: current local branch); the remote then runs
    `pull --task <t> --apply` to fast-forward. It never pushes to `refs/heads/<task-branch>`.
  - `bring --task <t>` fetches the remote task branch into the local repo as
    `refs/remotes/<id>/<task-branch>` and reports the SHA; it never merges or resets a local
    branch. The owner integrates on the laptop or on GitHub.
  - `pull --task <t>` fast-forwards from `origin/<task-branch>` without fetching GitHub; `fetch`
    skips GitHub and says so (no-op with `--apply`). `push` is still the owner-gated GitHub push
    and only works when GitHub auth exists on the remote (a remote `id_gh` or `--forward-agent`);
    otherwise it stops with the next step, and you use `bring` and integrate locally.
- The mode is `FACTKEEP_REMOTE_<ID>_SYNC=github|direct` in `.env`. When `.env` does not set
  `_SYNC`, the CLI reads the remote repository's `factkeep.syncMode` (else `github`).
  `bootstrap --from-local` selects `direct` for that run.

## An ephemeral machine (hourly VPS) in one SSH connection

Any SSH-reachable Linux machine works: it needs `bash`, `git`, `python3`, and `tmux`; no GitHub
key is required on it.

1. The owner adds `vps-1=owner@vps-1.example.invalid` to `FACTKEEP_REMOTE_MACHINES` in `.env`.
2. `setup --apply` (owner says go first) generates the `vps-1` SSH alias.
3. `bootstrap --apply --from-local --install-rust` sets up direct sync: it pushes the current
   local branch as the remote's `refs/heads/<base>` and `refs/remotes/origin/<base>`, where
   `<base>` is that branch's name (from `main` it is `main`; `--ref`/`--base` choose another),
   and installs Rust in user space. Only the committed ref travels.
4. `activate --task <t> --agent claude --apply` writes the local active state, creates the task
   worktree if it is missing (default start `origin/<base>` from the recorded base; pass `--from`
   to choose), and starts or attaches Claude Code. `activate --task <t> --apply` or `worktree
   create --task <t> --apply` are the same first step without the agent.
5. Work and commit on the remote; later commands may omit `--task` while active.
6. `bring --task <t> --apply` on the laptop; review and let the owner integrate.
7. `deactivate --stop` clears the active state and stops only the active `fk-<vps-1>-<t>` tmux
   session; the worktree and branch stay on the machine.
8. `cleanup --machine vps-1 --apply --remove-repo` tears down what the tool made. Remove the
   machine from `.env` and run `setup --apply` to drop its alias.

`cleanup` kills only `fk-<id>-` tmux sessions, removes clean worktrees without force, prunes
worktrees, and removes the remote state dir `~/.local/state/factkeep/remote-dev`; with
`--remove-repo` it also removes the remote bare repo. It refuses a dirty worktree unless
`--discard-dirty`, which force-removes dirty worktrees and can lose uncommitted work, commits,
and branches — only on the owner's word. It never touches other projects, caches, or the local
`.env`. Any blocker aborts before anything is changed.

## Temporary GitHub access (agent forwarding)

When the remote must push to GitHub but has no key, `FACTKEEP_REMOTE_<ID>_FORWARD_AGENT=1` or
`--forward-agent` (on `bootstrap` and `push`) makes SSH use `-A` and the local ssh-agent:

- The local agent must hold the owner's key before the session (for example `ssh-add
  ~/.ssh/id_gh` on the laptop). No remote `id_gh` is added, and bootstrap does not pin
  `core.sshCommand` to `id_gh`; it records `factkeep.authMode=forward`.
- `push` still requires `--apply`, the task branch, `--reason`, and the owner's word; its
  identity check runs `ssh -T git@github.com` and compares `Hi <login>!`.
- When the remote records `factkeep.authMode=forward`, `push` uses the forwarded agent;
  `--forward-agent` turns forwarding on for that run, and an explicit `_FORWARD_AGENT=0` turns it
  off.
- **Security:** use forwarding only on a trusted, ephemeral machine you control. Do not set
  `ForwardAgent` globally or for `Host *`; the remote can use every key in your local agent
  while connected. Close the session/connection when done. For a long-lived machine, prefer
  `direct` mode or a real key there.

## First-time setup (owner present)

1. **The owner puts the machine in `.env`** at the repository root: the list
   `FACTKEEP_REMOTE_MACHINES` (each entry `<id>=<user>@<host>` or a bare `<id>` with
   `FACTKEEP_REMOTE_<ID>_ADDRESS`), optionally `FACTKEEP_REMOTE_DEFAULT=<id>` and per-machine
   `_SYNC`, `_FORWARD_AGENT`, `_AGENT`, and paths. `.env` is ignored by git; never commit it.
   You never read it or copy addresses out of it.
2. `setup` to see the plan, then `setup --apply` after the owner says go. This regenerates
   `~/.config/factkeep/remote-dev/ssh_config` with a `Host <id>` block per machine and ensures a
   top-level `Include` in `~/.ssh/config`. `machines list` shows each alias as `configured`,
   `missing`, or `conflict`; a conflict with an existing hand-written `Host <id>` stops (exit 1)
   and writes nothing.
3. `bootstrap` to see the plan; report anything that needs the owner (missing Node 24.x —
   bootstrap does not install Node — pnpm, `rg`, low disk, wrong GitHub identity, or no GitHub key
   on the remote). `bootstrap --apply` only after the owner says go; Rust installs in user space
   only and only with `--install-rust`. Use `--from-local` for a machine without GitHub access,
   and `--forward-agent` for temporary GitHub access. On `--apply`, bootstrap runs the alias sync,
   so `ssh <id>` works afterwards.
4. `status` to confirm toolchain, sync/auth mode, expected and actual GitHub login, disk, and load.
5. `activate --task <t> --apply` enters the remote environment when the owner is ready to work
   (writes active state, creates the worktree); `--shell` or `--agent` opens or attaches the
   remote session. `setup` and `bootstrap` print a next-step hint pointing at `activate`.
6. DSH Execution Host is opt-in: after `setup --apply`, DSH sees the `ssh-<id>` alias.
   Opening the remote worktree folder via **Add a folder on another machine** is the owner's
   choice; never change the DSH profile yourself.

## Daily task loop

1. Start from an explicit ref already on GitHub (or local, in `direct` mode). Never assume
   `main`; the laptop's dirty tree is not handed off. Ask the owner which branch or commit to
   use.
2. `activate --task <t> --apply` (or `worktree create --task <t> --apply`) writes the local active
   state and creates the task worktree if it is missing; the start ref defaults to
   `origin/<base>` from the remote's recorded base. Note the machine ID the CLI printed and the
   branch `rd/<id>/<t>`.
3. Start or attach an agent: `activate --task <t> --agent claude --apply` (or `agent start
   --agent claude`), `--agent dsh --prompt "<prompt>"` for a headless DSH one-shot, `--shell` for
   a remote tmux shell, or open the remote worktree folder through DSH Execution Host. `--agent`
   defaults to the machine's `_AGENT` (`claude`). One writer per branch.
4. Work only in the task worktree: edit, search, build, test, and run `cargo xtask verify`
   when the owner wants the full check. Report whether the app comparison ran or was skipped.
   With active state, `run --apply -- <argv...>` uses the active task; `run` puts the remote's
   Node 24.x on `PATH`. If a build reports a missing optional native binding (for example
   `@rolldown/binding-linux-x64-gnu`), an earlier `pnpm install` ran under Node 18: run
   `pnpm install --force --frozen-lockfile` with Node 24 on `PATH`, then retry.
5. Stage explicit paths only. Never `git add -A` or `git add -f .env`. Commit with the
   repository's identity. Uncommitted work stays on this machine and is not visible on the
   other side.
6. Move the work back. In `github` mode, push only on the owner's explicit word through the gate
   below and review with `git fetch`; in `direct` mode, `bring --task <t>` fetches the remote
   branch for the owner to integrate, and `send`/`pull` carry the other direction. Never merge,
   rebase, or reset automatically.
7. Review on the laptop with `git show`/diff or on GitHub. Do not build locally.
8. `deactivate` clears the active state (`--stop` also stops the active tmux session). Remove the
   worktree only when clean and idle with `worktree remove --task <t>`; removal is non-force and
   keeps the branch. On an ephemeral machine, finish with `cleanup` above and never delete
   branches automatically in this workflow.

## Push from the remote

The remote's default `github.com` mapping may authenticate as another account. In `github`
mode bootstrap pins repo-local `core.sshCommand` to `~/.ssh/id_gh` with `IdentitiesOnly=yes`, so
a plain push from a fresh shell is safe. In forward mode the local agent is used instead. The
owner's stated flow is the documented manual equivalent:

```sh
eval "$(ssh-agent -s)"
ssh-add ~/.ssh/id_gh
ssh -T git@github.com        # must print "Hi <owner>!"; anything else: stop
git push origin HEAD:refs/heads/rd/<id>/<t>
ssh-agent -k
```

The agent dies with the shell; start it in the same shell as the git command. Prefer the CLI
`push`, which checks `--apply`, the task branch, and a nonblank `--reason` with the owner's
words (`--branch` is required; a missing one is a usage error), refuses a dirty tree unless
`--allow-dirty` (which says uncommitted work is **not** pushed), verifies the account, runs
`push --dry-run`, pushes without force, reports the commit, and kills the agent. A
non-fast-forward stops the push; never force. In forward mode the local
agent must already hold the owner's key, and `--forward-agent` or the remote's
`factkeep.authMode=forward` switches it on. Do not forward the laptop's agent outside that
trusted-machine flow, and do not change the remote's global SSH config or `gh` login. `push` is
the owner-gated GitHub push; it is not available in `direct` mode without GitHub auth. With
active state, `--task` defaults to the active task; `--branch` and `--reason` stay explicit.

## The sync rules

- `fetch` updates remote-tracking refs only: no prune, no tags, no submodules. In `direct` mode
  it skips GitHub and points at `send`/`bring`.
- `pull --task` fetches (`github` mode) or reads `origin/<task-branch>` (`direct` mode) and
  fast-forwards only, on a clean attached worktree with no merge, rebase, cherry-pick, revert,
  or bisect in progress. Diverged stops for the owner. A missing upstream in `github` mode is a
  blocker; no incoming updates in `direct` mode is reported.
- `send` writes the remote's `refs/remotes/origin/<task-branch>`, never `refs/heads/<task-branch>`.
  `bring` writes local `refs/remotes/<id>/<task-branch>`, never a local branch.
- `push` requires the task branch `rd/<id>/<t>` and refuses any other branch, including the
  configured or recorded base, and uses an explicit full refspec.
- Never stash, merge, rebase, or clean automatically. Never rsync; git is the only road between
  machines. Build outputs, `node_modules`, `target/`, `.env`, and agent homes stay per machine.

## Agent modes

- **Claude Code**: runs on the remote inside tmux (`claude --name <t>`), started by
  `agent start --agent claude` (or no `--agent` when `_AGENT` is `claude`). It loads
  `.claude/skills` and `CLAUDE.md` from the worktree.
  Do not use `--bare`; avoid `--dangerously-skip-permissions`; unattended runs need the
  owner's explicit permission policy. `agent attach` reattaches; `--continue`/`--resume`
  resumes.
- **DSH with Execution Host**: the model loop and UI stay local, and supported tools run on
  the remote. DSH reads `.agents/skills` from the remote checkout, and `setup --apply` gives
  it the `ssh-<id>` host. Bash already runs on the remote, so use the CLI with `--here`. Do
  not launch a second agent inside a remote agent session. Known limits: the local file tree,
  terminals, changes panel, `/` menu, and `@` references show an empty local folder; DSH
  worktrees are refused on an execution host (open a remote worktree folder as a workspace);
  one host per session; no host-key confirmation (the key must already be known); remote bash
  has no PTY. Confined remote bash needs a working `bwrap`; where it is blocked, only Full
  Access works and only with the owner's approval — never switch silently.
- **DSH fully remote**: headless one-shot or a web profile, started by
  `agent start --agent dsh --prompt "<prompt>" --apply` (logged under
  `~/.local/state/factkeep/remote-dev/logs/<id>/<task>.log`) or by the owner. Its model
  credentials live on the remote; never copy `.env` with git.
- Both harnesses run from the same checkout: Claude reads `.claude/skills` and `CLAUDE.md`,
  DSH reads `.agents/skills` and `AGENTS.md`. The skill travels with git; nothing separate is
  installed on the remote.
- A skill cannot enforce anything. The CLI gates, and the rules above, make the three paths
  behave the same. If a gate refuses, report it and ask; do not bypass it.

## Report to the owner

State the machine ID and task the CLI selected (active, auto-selected, or pinned), the branch,
commit SHA(s), the sync mode (`github` or `direct`), what ran, whether `cargo xtask verify`
passed and whether the app comparison ran, whether the push or `bring` happened (or why not),
any cleanup or deactivation done, and any open question. Keep output bounded.
