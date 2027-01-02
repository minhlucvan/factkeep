# Remote development: prior art, DSH/Claude Code integration, and recommended design

**Status:** raw research notes for `task-2`, 1 Jan 2027. Research only: this note starts no
implementation and changes no remote or local configuration. It is one of three raw inputs;
`repo-integration.md` (repo conventions, checks, secrets, worktree topology) became available
after drafting and is reconciled below; `remote-audit.md` (machine capabilities) was still in
progress when this was written, so anything that depends on remote facts is flagged as
pending or needs verification.

**Privacy:** this repository forbids client names, private numbers and home-folder paths
(AGENTS.md, Never #4). All machine ids, accounts, paths and branches below are therefore
invented placeholders (`build-1`, `owner`, `owner/factkeep`, `~/Projects/...`). The real
audit facts that matter are stated without names: the remote account's home path contains an
`@` character; the remote `~/.ssh/config` sends `github.com` to a different GitHub account
than the one in `~/.ssh/id_gh`; and on the research date the local `~/.ssh/config` had no
`Host` alias for the target tailnet host.

**Reconciliation with sibling notes:** after this note was drafted, `repo-integration.md`
became available and was read; this note follows its findings: the canonical skill home is
`.agents/skills/remote-dev/SKILL.md` with a tracked `.claude/skills/remote-dev` symlink;
the tool belongs in `scripts/remote/` (Python 3.9+ stdlib, dry-run default, tests with
`unittest`, `.gitignore` for bytecode, runtime-built private-literal guard); raw notes under
`docs/research/` are link-checked and scanned for home-folder literals; there is no OpenSpec
change indicated for a dev-workflow tool; the remote protocol must not push `main` (owner
integrates), and the local checkout's dirty state and local-only branches mean the handoff
must name an explicit branch/SHA rather than assume a clean `main`. `remote-audit.md` was
still pending at the time of writing; remote-version facts below are marked accordingly.

---

## 0. Recommendation in brief

**The protocol is agent-neutral: machine identity, registry, bootstrap, git sync, auth, safety
gates, skill, and docs are shared. Only the way an agent is started or attached differs.**

1. **Machine identity = a concrete local SSH config `Host` alias.** The alias (kebab-case,
   e.g. `build-1`) is the machine ID; DSH's execution-host discovery derives the handle
   `ssh-build-1` from it. SSH connection details stay in `~/.ssh/config` (one home for that
   fact); a small private CLI registry holds only project-specific facts (`git_dir`,
   `worktree_root`, GitHub login, default agent) and never lives in the repository.
2. **Work happens on the remote machine, not on the laptop.** The default is a remote
   checkout (bare repo + linked worktrees) with a remote agent session or a local agent's
   remote tool calls. The laptop only orchestrates, approves, and reviews.
3. **Sync through GitHub as the hub, branch-based, fast-forward only, never force.** Remote
   task branches are namespaced `rd/<machine>/<task>`. Pushes are owner-gated, explicit-ref
   only, identity-verified, dry-run first. No auto-commit, auto-stash, auto-merge/rebase,
   `--force`, `--delete`, `--tags`, `--all`, `--mirror`, `git clean`, or `reset --hard`.
4. **Auth is remote-local, not forwarded.** The remote key is `~/.ssh/id_gh`; pushes run
   through a wrapper that does `eval "$(ssh-agent -s)"` + `ssh-add ~/.ssh/id_gh` and kills the
   agent afterwards, **plus** a durable fallback: repo-local `core.sshCommand` (and
   `user.name`/`user.email`) in the remote repo's `.git/config`, with `-F /dev/null -i
   "$HOME/.ssh/id_gh" -o IdentitiesOnly=yes`, so a bare `git push` from any fresh tool shell
   cannot select the wrong default GitHub account and cannot be broken by tool-call shell
   state not persisting.
5. **Two execution front-ends, one protocol:**
   - **Claude Code** has no exec-host equivalent, so it runs **on the remote** in tmux, in the
     remote checkout, loading the shared skill through the tracked `.claude/skills/remote-dev`
     symlink.
   - **DSH** can either run **on the remote** in the same way (`.agents/skills/remote-dev`,
     headless one-shot in this version; no interactive TUI profile is shipped) **or** run
     **locally with the experimental Execution Host bundle** so local file/bash/search tools
     execute on the remote. In the exec-host case the shared skill comes from the remote
     checkout and the CLI runs in `--here` (on-machine) mode.
6. **No custom DSH bundle or plugin in the MVP.** A tracked project skill
   (`.agents/skills/remote-dev/SKILL.md`) plus a stdlib-only Python CLI under
   `scripts/remote/` works for DSH, Claude Code, and a human shell. The CLI is the portable
   enforcement point; the skill is the instructions both harnesses share. DSH's existing
   experimental Execution Host bundle is the only optional DSH profile change, and it is an
   owner decision.
7. **Safety gates are enforced in the CLI, not just asked for in prose**, because a skill
   cannot enforce anything and because a local DSH, remote Claude Code, and remote DSH must
   all produce the same behavior. The hard owner gate (explicit `--apply`, explicit branch,
   `--reason`, dry-run, no force, identity check) is supplemented by the AGENTS.md rule and,
   if the owner chooses, GitHub branch protection on the base branch.
8. **MVP:** add/list/status/bootstrap (dry-run then apply), worktree per task, GitHub
   fetch/pull/push (owner-gated) with remote-local `id_gh` auth, remote `run`, `agent
   start/attach/list/logs` for `claude` and `dsh`, `--here` on-machine mode, tests with a fake
   SSH backend, the shared skill, and one operator guide. **Later:** secrets provisioning,
   PR creation, DSH-native bundle/preset, automated profile patch, multi-machine scheduling,
   local review worktrees, deploy keys/hardware keys, offline bare-repo fallback, reboot
   resilience.

---

## 1. Prior art

### 1.1 Remote-development host models

- **VS Code Remote-SSH** keeps the UI local and installs VS Code Server on the remote host;
  commands, terminals and most extensions run there, while the extension host model is split
  between local (UI) and remote (workspace) sides. The docs explicitly say no source code
  needs to be on the local machine and that the remote server is independent of any local
  installation. See [Remote Development using SSH](https://code.visualstudio.com/docs/remote/ssh)
  and the [Remote Development overview](https://code.visualstudio.com/docs/remote/remote-overview).
- **VS Code does not sync source code.** Remote-SSH's own docs state that the extension
  "does not provide direct support for sync'ing source code or using local tools with content
  on a remote host", and offer SSHFS (slow for bulk operations) or rsync as workarounds.
  This is the gap our git-based handoff fills; rsync/SSHFS would also copy ignored build
  caches and secrets in ways git deliberately excludes. See the "Working with local tools"
  and "Common questions" sections of [Remote-SSH](https://code.visualstudio.com/docs/remote/ssh).
- **Dev Containers / Codespaces** make the remote environment reproducible and separate from
  the local OS, at the cost of container tooling and image management. The target remote has
  no passwordless sudo, so container/image work is not an MVP dependency. See
  [Remote Development overview](https://code.visualstudio.com/docs/remote/remote-overview).
- **DSH's own experimental Execution Host** follows the same split: a local DSH Session keeps
  its model and session log locally while supported tools run on a remote daemon. Details and
  limits are in §2.3–2.4 below. It is prior art *inside DSH* and covers file/bash/search
  remote execution, but it provides no git sync, no GitHub auth bootstrap, no toolchain
  bootstrap, no remote agent session, and no registry of project paths.

### 1.2 Git-based sync: laptop ↔ remote

Three patterns recur:

| Pattern | How it works | Strengths | Costs |
| --- | --- | --- | --- |
| **Hub via GitHub** (recommended) | Local commits and pushes a branch; remote fetches it; remote commits and pushes a task branch; local fetches. | Works from anywhere; one authoritative history; no laptop inbound access needed; PRs/checks available; branch protection possible; works with the owner's existing `id_gh` auth. | Requires owner's word to push, network and GitHub access; ignored files/secrets never travel; needs explicit handoff and non-FF handling. |
| **Direct git over SSH** (e.g. remote adds the laptop as a remote) | `git fetch/push` between the two checkouts over SSH. | No third party; works offline from GitHub; no PR requirement. | Laptop must be reachable and awake; SSH server/git on both sides; credentials between machines; adds a second sync path and more auth surface; handoff still needs commits; no shared protected branch. |
| **Intermediate bare repo** (on remote or third box) | Both sides push/fetch a bare repository over SSH. | Works without GitHub; no inbound access to the laptop; natural single-writer refs. | Unbacked history unless GitHub mirrors it; extra repo to maintain/back up; ACLs and credentials; not reachable from a second laptop away from the tailnet; risk of becoming a second "origin" with different history. |
| **`git bundle` / archive over SSH** (fallback only) | One side creates a bundle and copies it; other side fetches. | No server or firewall changes; easy sneakernet/offline. | Manual, whole-ref snapshots, not a live sync; easy to forget; poor for iterative work. See [`git bundle`](https://git-scm.com/docs/git-bundle). |

**Git worktrees** let one object store back several checkouts on different branches, which is
the natural way to isolate parallel remote tasks without cloning the whole repo per task.
`git worktree add` creates a linked worktree, refuses an already-checked-out branch unless
forced, and `git worktree remove` refuses unclean worktrees without `--force`; the Git docs
also warn that multiple checkout is still experimental and submodule support is incomplete.
Our design therefore never uses `worktree remove --force`, never edits a dirty worktree, and
keeps one task per worktree. See [`git worktree`](https://git-scm.com/docs/git-worktree).

**Force-push safety:** `git push` refuses non-fast-forward updates unless forced.
`--force-with-lease` is safer than `--force` when a rewrite is truly required, but the docs
warn that its no-explicit-value form interacts badly with background fetches; `--force`
"can cause the remote repository to lose commits". For this protocol the safe default is
simply **no force at all**: non-FF means fetch/merge/rebase by a human or a new branch. See
[`git push`](https://git-scm.com/docs/git-push) (`--force`, `--force-with-lease`).

**Why not rsync/SSHFS?** As VS Code notes, SSHFS is slow for bulk work and rsync copies
everything (or needs an exclude list per project), including untracked/ignored files; git
gives explicit commits, history, review, and a clean boundary for secrets. Git is also the
tool both agents already understand.

### 1.3 Machine identifiers and registries

- **Tailscale MagicDNS** registers a DNS name for each device from the machine name and lets
  devices use `ssh user@name`; names are editable and FQDNs are available. See
  [MagicDNS](https://tailscale.com/docs/features/magicdns) and [Tailscale SSH](https://tailscale.com/docs/features/tailscale-ssh).
  Tailnet names are a good source of a human-readable SSH `HostName`, but they are a network
  identity, not a project identity: a tailnet contains unrelated machines, and a host can be
  renamed.
- **SSH config aliases** are the long-standing convention for giving a destination a stable,
  human name (`Host build-1` with `HostName`, `User`, `IdentityFile`, `ProxyJump`, etc.).
  OpenSSH merges per-host configuration; `~/.ssh/config` is the local user's source of truth.
  DSH's execution-host discovery already treats concrete `Host` aliases as execution hosts
  and derives handles from them. This is why the recommended machine ID is the alias rather
  than a new invented ID.
- **Ansible inventory aliases** show the same separation: `inventory_hostname` (the alias you
  target) is distinct from `ansible_host` (the address actually dialled). The docs call out
  that the alias can be a short name while the real host/port live in variables. See
  [How to build your inventory](https://docs.ansible.com/ansible/latest/inventory_guide/intro_inventory.html#inventory-aliases).
- **DSH device hub** calls device IDs opaque identifiers and keeps display/platform as
  attributes; that validates "opaque stable ID + descriptive metadata" but is aimed at
  browser/device presence, not dev-machine registries, and its directory is in-memory.
- **Design consequence:** use one human-chosen alias as the opaque machine ID; keep
  connection details in `~/.ssh/config`; keep only repo-specific facts in a private registry;
  never derive the ID from an IP, username, hostname or home path.

### 1.4 SSH auth: remote-local agent vs agent forwarding vs deploy keys

- **Remote-local key/agent (recommended).** The key `id_gh` already exists on the remote and
  authenticates as the repo owner. Pushing with a short-lived remote agent
  (`eval "$(ssh-agent -s)"` + `ssh-add ~/.ssh/id_gh`) keeps the private key out of the
  connection to the laptop and avoids forwarding the laptop's agent. The agent process should
  be killed after the push; it is only there to make key selection deterministic and to keep
  the user's stated method.
- **SSH agent forwarding is rejected as the default.** GitHub's docs warn that forwarding via
  `Host *` would share local keys with every server, and that a server can use the forwarded
  agent *as you* while connected; they recommend limiting forwarding to trusted hosts. The
  `ssh-agent` man page also notes the socket is accessible to the same user and root, and is
  "easily abused". On a shared machine, a forwarded agent is a live credential usable by
  anyone who can reach the socket, and it disappears with the connection. GitHub's own
  deploy-key page lists the tradeoffs: forwarding needs a human SSH session and is hard to
  automate; deploy keys grant one repository, are usually without passphrases, and have no
  expiry. See [Using SSH agent forwarding](https://docs.github.com/en/authentication/connecting-to-github-with-ssh/using-ssh-agent-forwarding),
  [Managing deploy keys](https://docs.github.com/en/authentication/connecting-to-github-with-ssh/managing-deploy-keys),
  and [`ssh-agent(1)`](https://man.openbsd.org/ssh-agent.1).
- **Known risk of the recommended choice:** a no-passphrase key on a shared machine is a
  standing credential. The owner should accept that risk explicitly, or move later to a
  passphrase-protected key/hardware key, a repo-scoped deploy key, or a GitHub App. The
  protocol restricts the key's *use* per repo (`core.sshCommand`, `IdentitiesOnly`) and never
  prints or copies it, but it cannot make a shared box safe by itself.
- **Host keys:** OpenSSH `StrictHostKeyChecking` defaults to asking/refusing on unknown or
  changed keys; `accept-new` auto-adds new keys but still refuses changed ones. The CLI should
  use `BatchMode=yes` and fail closed on an unknown host key, instructing the owner to verify
  and connect once (or pin a fingerprint); DSH's SSH provider similarly requires a known or
  pinned host key. See [`ssh_config(5)`](https://man.openbsd.org/ssh_config); the DSH
  exec-host SSH provider behavior is summarized in §2.3.
- **Per-repo Git identity and transport:**
  - `core.sshCommand` (repo/global config) and `GIT_SSH_COMMAND` (environment) choose the SSH
    command; `GIT_SSH_COMMAND` overrides `core.sshCommand` and both are interpreted by the
    shell, allowing extra arguments. That is the hook for forcing `-i "$HOME/.ssh/id_gh"` and
    `IdentitiesOnly=yes` without touching global config. See
    [`git-config`](https://git-scm.com/docs/git-config) and [`git`](https://git-scm.com/docs/git)
    (`GIT_SSH_COMMAND`).
  - `includeIf "gitdir:..."` conditional includes allow path-based config files
    (e.g. different `user.email` or `core.sshCommand` per repository group), but for one
    repo inside another account's shared machine, **repo-local config** (`git config --local`)
    is simpler and does not alter the user's global files. See
    [`git-config` conditional includes](https://git-scm.com/docs/git-config#_conditional_includes).
  - Git worktrees share the common repository config (unless `extensions.worktreeConfig` is
    enabled), so setting `core.sshCommand`, `user.name` and `user.email` on the bare repo or
    main clone applies to every linked worktree. See [`git worktree`](https://git-scm.com/docs/git-worktree)
    ("CONFIGURATION FILE").
  - `user.name`/`user.email` are commit attribution; `core.sshCommand` is transport auth. A
    remote may have the wrong global identity for one even when the other is correct, so
    bootstrap checks both. On a shared box, set them repo-locally rather than globally.

### 1.5 Persistent agent sessions with tmux

- **tmux** provides detach/reattach so an agent, build, or test survives SSH drops, laptop
  sleep, and terminal close. `tmux new-session -d`, `tmux attach`, `tmux ls` are the portable
  primitives; tmux state does **not** survive a remote reboot unless the owner sets up a
  supervisor (systemd user units / tmux-resurrect). See the [tmux Getting Started wiki](https://github.com/tmux/tmux/wiki/Getting-Started)
  and [`tmux(1)`](https://man.openbsd.org/tmux.1).
- **Claude Code sessions are resumable by design.** `claude --continue` reopens the most
  recent session in the current directory; `claude --resume <name|id>` resumes a specific
  one; `claude -p` is non-interactive, supports `--output-format json`/`stream-json`, and can
  be continued with `claude -p --continue` or `--resume`. Transcripts are local JSONL files
  under `~/.claude/projects/<project>/`. Background sessions exist too (`claude --bg`,
  `claude attach <id>`, `claude logs <id>`, `claude agents --json`), which is useful prior
  art for "start in background, attach later" — our tmux wrapper offers the same shape
  without depending on Claude's own background supervisor. See
  [Manage sessions](https://code.claude.com/docs/en/sessions) and
  [CLI reference](https://code.claude.com/docs/en/cli-reference).
- **DSH** in this installed version (0.4.0-rc.2) ships no interactive terminal/TUI profile:
  `dsh --profile headless "task"` is a one-shot task that prints the final answer and exits,
  with `--json` event stream and `--session-id` to resume; there is no interactive follow-up.
  So a "persistent DSH agent session in tmux" is really a tmux window running a one-shot
  headless task (viewable/re-attachable, with later tasks resumed by session id), unless the
  owner has installed a terminal profile (e.g. a `tui` profile). See the installed DSH
  `dsh-headless` README and `dsh` CLI README (0.4.0-rc.2). This asymmetry matters for the
  agent-neutral design: Claude Code has a natural long-lived interactive Tmux session; DSH's
  shipped remote mode is task-oriented headless, while DSH's other remote mode is local DSH
  driving remote tools via the Execution Host bundle.
- **Agent tools run in fresh shells and do not carry exported environment across calls.**
  DSH's `bash` tool explicitly says each call uses a fresh shell, so `SSH_AUTH_SOCK` from an
  earlier `eval "$(ssh-agent -s)"` does not survive. Claude Code tool calls likewise cannot be
  assumed to share shell environment. Hence the durable `core.sshCommand` fallback and a
  self-contained push wrapper are required; relying on a single ambient agent is fragile.
  See the installed DSH `dsh-tool-bash` README.

### 1.6 Agent skills across harnesses

- **Agent Skills is an open standard** (`agentskills.io`) that Claude Code follows; Claude
  Code loads project skills from `.claude/skills/<name>/SKILL.md` in the start directory and
  parent directories up to the repo root, and reads `SKILL.md` from a symlinked skill folder
  (loading once even if several locations point at it). In a linked worktree, Claude Code
  searches up to the worktree root and, on v2.1.277+, can fall back to the main checkout's
  project skills when the worktree has no `.claude/skills`. See
  [Extend Claude with skills](https://code.claude.com/docs/en/skills).
- **DSH** discovers project skills from `<projectRoot>/.dsh/skills` and
  `<projectRoot>/.agents/skills` (project root = nearest ancestor containing `.git`), with
  flat `<name>.md` or directory `<name>/SKILL.md`; it does **not** scan `.claude/skills`.
  DSH supports symlinked skill directories and exposes resolved paths. See the installed
  `dsh-skill-filesystem` README (0.4.0-rc.2) and `docs/subsystems/skills.md`.
- **Repo convention already bridges them:** real skills live in `.agents/skills/<name>/` and
  `.claude/skills/<name>` symlinks point at `../../.agents/skills/<name>`. The new skill must
  follow that pattern so both harnesses discover the same `SKILL.md`. On the remote checkout
  the skill travels with git; no separate per-harness install is needed. The only extra
  requirement is that the tracked `.claude/skills/remote-dev` symlink is present in the
  remote worktree (and `.agents/skills/remote-dev/SKILL.md` is present for DSH).

### 1.7 Security and correctness pitfalls found in prior art

- **Force push / non-fast-forward:** can lose remote commits; never automatic. [`git push`](https://git-scm.com/docs/git-push).
- **Dirty trees and concurrent edits:** `pull`/checkout over local changes can overwrite or
  conflict; two agents writing one branch silently diverge; `worktree add` protects against
  checking out the same branch twice (unless forced), but only single-writer discipline and
  non-FF refusals protect the remote branch. [`git worktree`](https://git-scm.com/docs/git-worktree).
- **Destructive cleanup:** `git clean -fdx` removes untracked *and ignored* files; on a remote
  dev box those include `target/`, node_modules caches, and user files. Never use it in a
  sync/cleanup path; `git clean` is not needed by this protocol at all. [`git clean`](https://git-scm.com/docs/git-clean).
- **Secrets never travel via git:** `.env` and keystores are untracked/ignored; the remote
  cannot run agents or tests that need them until the owner provisions them deliberately.
  Copying `.env` by rsync/git would leak; provisioning is an explicit later feature.
- **Wrong GitHub account:** a remote `ssh_config` entry sending `github.com` to another
  identity means a naive `git push` can fail or, worse, push as the wrong account. Always
  verify the SSH login reported by GitHub before the first clone/push, and force the identity
  per repo. Do not edit the remote user's global `~/.ssh/config` (shared box, other repos).
- **Keys on shared boxes:** GitHub warns that deploy keys are often passphrase-less and
  unexpiring; agent forwarding lets a compromised server act as the user. See links above.
- **Disk exhaustion:** Rust `target/` caches can reach tens of GB; the local laptop is ~97%
  full and the remote has ~74 GB free. A remote worktree/build is the point; local clones,
  worktrees, and builds should be avoided. Disk guards belong in bootstrap and status, not
  just documentation.
- **Host-key prompts:** unattended `ssh` must never hang on a password/fingerprint prompt;
  use `BatchMode=yes`, `ConnectTimeout`, and server-alive keepalives.
- **Shared machine etiquette:** no sudo, no global package/config edits, no killing processes
  not owned by the tool, unique tmux session prefixes, load awareness. See the pending
  remote audit for concrete shared-box constraints.

---

## 2. DSH integration facts (installed Desktop, 0.4.0-rc.2)

### 2.1 What a DSH skill is and is not

- A skill is a Markdown instruction bundle with YAML frontmatter. Required: `name`
  (kebab-case) and `description`; optional DSH keys include `whenToUse`, `metadata`,
  `disable-model-invocation`, `user-invocable`. Directory bundles are `<name>/SKILL.md`;
  flat `<name>.md` is also accepted; nested `**/SKILL.md` is not discovered. Sources:
  `dsh-skill-filesystem` README and `docs/subsystems/skills.md` (installed 0.4.0-rc.2).
- Discovery roots, in rank order: `<projectRoot>/.dsh/skills` (100),
  `<projectRoot>/.agents/skills` (200), `customSkillDirs` (300), `<dshHome>/skills` (400),
  `<agentsHome>/skills` (500), optional `bundledSkillDir` (600). The project root is the
  nearest ancestor containing `.git`. Existing repo skills (`factkeep-change`, `mobile-port`)
  appear in the local DSH catalog from `.agents/skills`.
- The delivered skill body is instructions only. It cannot enforce a gate, cannot register a
  tool, cannot run code by itself, cannot change a DSH profile, and cannot carry a tool
  schema. A skill can reference resources relative to its base directory; the model must open
  them. So the CLI is the only place to *enforce* "no force push", "identity must match",
  "dry-run default", etc.; the skill only tells the agent to use it and when to stop.
- **DSH + non-local execution host:** when a lookup names an execution host, the filesystem
  provider reads both project skill roots from that host (and, while that host is the model's
  only machine, its `~/.dsh/skills` and `~/.agents/skills` instead of local home roots);
  remote roots are not watched and are re-read on every lookup. See `dsh-tool-skill` and
  `dsh-skill-filesystem` READMEs. This means the **remote checkout must contain
  `.agents/skills/remote-dev/SKILL.md`** for a local DSH session whose workspace is on the
  remote host; it is loaded from the remote, not from the laptop. Because the skill is
  tracked, git sync delivers it with the first task worktree.
- **Verification item:** a linked worktree's `.git` is a file, not a directory. DSH's project
  root rule says "nearest ancestor containing `.git`", and the repo-integration audit expects
  a linked worktree root (which has a `.git` entry) to load that root's `.agents/skills`.
  This was not exercised in this research session; verify on the remote before relying on
  DSH project-skill discovery inside a linked worktree. Run agents with cwd at the
  repo/worktree root; a DSH runtime started in a subfolder or outside Git (e.g. `space/`) may
  load a different project root and miss `remote-dev` (per `repo-integration.md`). If
  discovery fails in a worktree, start DSH in a normal clone directory or adjust.

### 2.2 What a DSH tool/plugin can do; whether a bundle is warranted

- Tools are registered by Host/preset plugins via `ctx.tools.register(defineTool(...))` with
  typed parameters/results; prompts via `ctx.systemPrompt.section()`; behavior can be gated
  with `ctx.tools.guard()` / `tools/pre-execute`, and approval via the approval service.
  Providers/presets are composed by bundles (`cordis.patch.yml`, `dsh.profile.bundles`).
  Installing a bundle executes plugin code in the DSH Host process and requires Full access or
  approval; package/engine compatibility is enforced. See installed `dsh-doc` references
  `tool-design.md`, `practices.md`, `compositions.md`, and `plugin-development.md`.
- **Not warranted for the MVP:** a custom DSH tool/bundle would (a) duplicate a CLI that
  Claude Code and a human shell need anyway, (b) require a DSH-only profile change and Host
  code install for every user, (c) be unusable from Claude Code, and (d) add settings/code
  without a second real use (AGENTS.md: "Add a crate, trait or setting only when a second
  real use needs it"). The repo already keeps cross-harness tools as scripts
  (`scripts/migration/migrate.py` is a Python dry-run-by-default tool with no shell and tests).
  Match that pattern with `scripts/remote/`.
- **Later, if a second real use appears:** a thin bundle could package the skill and a
  read-only status tool for DSH users, or a preset that enables the Execution Host bundle
  plus a project `--patch` overlay. That is a convenience over the same CLI, not the source of
  truth. Do not build it before the CLI is stable and used on more than one repo/machine.

### 2.3 Existing DSH primitives that overlap (and their limits)

Relevant installed packages: `dsh-exec-host`, `dsh-exec-host-ssh`, `dsh-exec-host-ssh-config`,
`dsh-exec-host-policy`, `dsh-client-ui-exec-host`, `dsh-fs-exec-host`, `dsh-experimental-worktree`,
`dsh-experimental-tool-worktree`, `dsh-tool-bash`, `dsh-tool-bash-persistent`,
`dsh-terminal`, `dsh-tool-terminal`, `dsh-tmux-context`, `dsh-experimental-terminal-bundle`,
`dsh-experimental-forge-bundle`.

**What the Execution Host bundle provides:**

- A local DSH Session whose workspace is a folder on a remote host; supported tools (`read`,
  `write`, `edit`, `apply_patch`, `glob`, `grep`, `bash`, etc.) execute on that host through a
  daemon. The session log, model, and Web UI stay on the local Host. The sidebar gets **Add a
  folder on another machine**; each concrete `Host` alias in `~/.ssh/config` becomes an
  execution host with default handle `ssh-<alias>` and display name `<alias>`. A workspace is
  a folder on that host; every Session of the workspace runs its tool calls there.
  See `dsh-client-ui-exec-host`, `dsh-exec-host-policy`, `dsh-exec-host-ssh-config` READMEs.
- **Bootstrap it does:** OpenSSH host-key verification (known_hosts or pinned fingerprints),
  SSH destination resolution, remote platform detection, Node runtime discovery/installation
  (daemon engine range `^24.22.3 || >=26.13.1`), daemon upload/install/upgrade at
  `~/.cache/dsh/daemon/daemon-1.js` by default, optional ripgrep 14+ on the destination, and
  file copies via the daemon or `scp`. See `dsh-exec-host-ssh` README.
- **Enabling in this installation:** shipped profiles leave it disabled. The current
  `~/.dsh/profiles/desktop/package.json` bundles are
  `@deepseek-ai/dsh-base`, `@deepseek-ai/dsh-web-app`, `@deepseek-ai/dsh-desktop-host`,
  `@deepseek-ai/dsh-experimental-voice-input-bundle`, `@deepseek-ai/dsh-experimental-auto-review`;
  the execution-host and terminal bundles are not present. Per the README, the configuration
  is the only switch: add `@deepseek-ai/dsh-client-ui-exec-host` to `dsh.profile.bundles` in
  the target profile's `package.json` (or use the equivalent profile patch); there is no
  Plugins-page card for it, even while enabled. The bundle inserts rows `exec-host`,
  `exec-host-ssh-config`, `exec-host-policy`, `client-ui-exec-host`; only the last carries
  configuration (`workspaces`). The owner's profile patch
  `~/.dsh/profiles/desktop/cordis.patch.yml` can override the `exec-host-ssh-config` row, e.g.:
  ```yaml
  - id: exec-host-ssh-config
    config:
      hosts: [build-1]
      ssh:
        node: <absolute-path-to-node>   # optional: Node outside non-interactive PATH
  ```
  Changes apply on recomposition (HMR row or next DSH start). **Enabling it is a DSH profile
  change only; it does not require an install into the repo, but it does change the running
  app for every session in that profile.** No such change was made during this research.
- **Handle/alias caveat for this environment:** the local `~/.ssh/config` observed on 1 Jan
  2027 had no concrete `Host` alias for the target tailnet machine (only unrelated aliases
  and an OrbStack `Include`). SSH discovery only turns concrete `Host` aliases into handles.
  Onboarding must add a concrete `Host build-1` block (or a top-level `Include` file that
  declares it) before the DSH bundle can see the target. Alternatively, an explicit
  `dsh-exec-host-ssh` provider row can name any OpenSSH destination as `host`, at the cost of
  no longer being discovered from `~/.ssh/config`. Alias-first is the recommended shared
  identity.

**Hard limits of the DSH Execution Host path (from the installed READMEs):**

- Only tools that support execution hosts run remotely; other tools fail with
  `HOST_UNSUPPORTED` while another host is selected. `list_host`/`change_host` are
  independent; `skill` is independent. `dsh-tool-bash-persistent`, `dsh-tool-pwsh`, and
  persistent-terminal tools stay local-only (`HOST_UNSUPPORTED`).
- **Worktrees are not supported on an execution host.** `enter_worktree`/`create`/`enter`
  reject with `WORKTREE_HOST_UNSUPPORTED`; a Session in a recorded worktree cannot select an
  execution host. Worktree tooling is local-only (default pool `.agents/worktrees/<name>`).
- **The local UI shows an empty folder:** the file tree, terminals, changes panel, open-in-app,
  `/` skill menu, and `@` file references read the workspace's empty local stand-in; they do
  not show the remote folder. Tool calls are unaffected. A workspace's host is fixed at Session
  creation; switching hosts is not exposed in the UI bundle (one host per Session; no
  `change_host` tool because the model sees only one machine).
- **Remote bash** runs without a PTY, returns output only after the command exits (no
  streaming), kills a timed-out foreground command rather than moving it to a job, and
  inherits the daemon's environment rather than managed `DSH_*` variables. Remote background
  jobs' output arrives only when the command exits.
- **Remote confinement:** under `read-only`/`workspace-write`, `bash` needs a usable sandbox
  runner on the remote (bubblewrap on Linux) or fails with `SANDBOX_UNAVAILABLE`; it never
  silently runs unconfined. `danger-full-access` runs normally. Read/edit/patch writes are
  fenced by the daemon's file guard regardless. No additional writable roots are sent.
- **Remote Node requirement:** daemon needs Node `^24.22.3 || >=26.13.1`. The remote's
  `/usr/bin/node` is v18 per the task context; an nvm v24 exists but non-interactive SSH
  `PATH` may not include it. Set `ssh.node` to a compatible absolute Node path or let the
  provider bootstrap a managed Node. Also note the remote's nvm Node must satisfy the engine
  range, not merely be "v24". The pending audit should confirm versions.
- **Host keys:** the UI bundle offers no host-key confirmation; an unknown key fails with a
  notice and asks the user to connect once with `ssh` or pin `ssh.hostKeys`. Execution-host
  provider also has no dedicated trust-settings page.
- **No remote process supervisor:** closing SSH ends remote runs only once the daemon sees
  closed input; a network failure may leave processes running; a SIGKILLed daemon leaves its
  `exec` groups. No heartbeat; callers supply cancellation. The transport is not replayed.
- **PTC `run_code` nuance:** the program's code runs in the PTC runtime on the *local* host;
  its nested tool calls inherit the selected host. A Session allowed to use an execution host
  but not the local machine can still run program code locally. Do not treat exec-host as a
  hard local-containment boundary.
- **No shipped surface gives a Session several machines** in the current UI bundle: each
  remote workspace's Session may use that one host only. Model-driven `change_host` is
  available only if a Host plugin records a longer allowed-hosts list.
- **Not a git workflow:** exec-host covers file/bash/search tools. It does not create remote
  worktrees, fetch/push branches, configure `core.sshCommand`, verify GitHub identity, start
  tmux/remote agents, or guard pushes. The CLI still owns all of that.
- **Other DSH overlap:** `dsh-tmux-context` only reports the tmux session/window/pane to an
  agent that is already running inside tmux; it is not remote control and is opt-in (not in
  shipped Web/headless profiles). The official plugin catalog in this Desktop profile shows
  **Persistent terminals** and **Change requests & worktrees** as disabled; change-request
  features read `gh`/local checkouts and worktrees are local-only. None replaces remote sync
  or remote agent orchestration.

**What DSH itself provides for the remote path, and what must be custom:**

| Capability | DSH already provides | Still custom |
| --- | --- | --- |
| Project skill catalog/tool | `.agents/skills`, skill tool, model catalog, remote project skills under exec-host | The `remote-dev` skill itself; remote-worktree `.git` verification |
| Run shell locally | `bash` tool | — |
| Run supported tools on remote | Experimental Execution Host bundle (file/bash/search; sandbox; daemon bootstrap) | Optional enablement; `--here` CLI execution inside the remote shell; alias onboarding; Node/bwrap checks |
| Machine selection | `~/.ssh/config` alias discovery + `ssh-<alias>` handle | Project-specific registry (`git_dir`, `worktree_root`, GitHub login, agent kind); alias existence check |
| Remote agent session | None (DSH headless can run on remote itself; no tmux/attach orchestration) | `agent start/attach/list/logs`, tmux naming, worktree creation, prompts/session IDs |
| Git sync / GitHub auth | None | Entire sync protocol, `core.sshCommand`, `id_gh` wrapper, identity preflight, push gates |
| Toolchain/bootstrap (Rust, pnpm, repo) | None | Remote bootstrap checks/apply, disk guards, no-sudo install plan |
| Safety gates | DSH sandbox/approval policies for its own tools | Git/push/disk/identity gates in the CLI; owner-word handling across both harnesses |
| Worktree isolation | Local-only worktree runtime/tool | Remote bare repo + linked worktrees; no DSH worktree use on remote |

### 2.4 DSH headless on the remote: an agent session option

- Installed `dsh-headless` runs one task and exits: `dsh --profile headless "<task>"`; task
  from a positional argument or stdin (`-`/omitted); final answer on stdout; exits 0/1;
  `--json` emits newline-delimited events; `--session-id` adopts an exact Session id to
  resume; `permissionMode` applies a configured preset; no interactive follow-up.
- Credentials in shipped headless profile: managed credential store, authorization, and
  DeepSeek account consumers are disabled; API-key routes read launch env, then
  `<invocation cwd>/.env`, then `$DSH_HOME/.env`; keys/sign-ins saved by the GUI are ignored.
  This means a remote DSH headless session likely needs an environment file/API key
  provisioned on the remote (a secret-provisioning question for the owner), or a patched
  profile that re-enables stored credentials. Do not copy `.env` via git.
- Shipped profiles in this version: `web`, `headless`, `acp`, `sdk`, `sdk-preset`,
  `sdk-minimal`, `cua-mcp` (plus Desktop's own profile). A `tui` profile is given only as an
  example `--resume` target "assuming the tui profile is installed"; it is not shipped.
- Hence for DSH there are two legitimate remote-development modes:
  1. **Local DSH + Execution Host** (local model, remote tools): best DSH UX for interactive
     work, no remote model key, but experimental and limited (no worktrees, no streaming/PTY,
     empty local file UI, bwrap/Node requirements).
  2. **Remote DSH headless** (task runs entirely remotely): unifies semantics with Claude
     Code, but is one-shot per invocation in this version, needs remote model credentials,
     and project-skill loading in headless mode should be verified during bootstrap.
- The agent-neutral skill should make clear which mode the agent is in and what that implies
  (especially: "in DSH exec-host mode, your bash already runs on the remote host; use
  `--here`; do not launch another agent").

### 2.5 DSH execution host config facts for the owner's profile

- Profile changes are outside this repo and were **not** made. The Desktop profile's
  `package.json` is the bundle switch; the profile `cordis.patch.yml` is the patch layer
  applied after bundles, a top-level YAML array of loader patches (id-targeted overrides,
  disables, inserts, `!!js` expressions allowed). Bundles resolve from the installation first,
  then profile `node_modules`.
- To enable the execution-host bundle later, the owner would add
  `@deepseek-ai/dsh-client-ui-exec-host` to `dsh.profile.bundles`, optionally add the
  allowlist/`ssh.node` override shown in §2.3, restart/recompose DSH, then use **Add a folder
  on another machine** and pick the remote worktree folder (not the bare git dir). Without a
  concrete SSH alias and host key, this fails early; bootstrap should therefore require the
  alias and tell the owner how to verify it (`ssh build-1 true`, host key, `ssh -G build-1`).
- The bundle has no plugin card; the plugin manager catalog is not the switch. Recomposition
  semantics: the profile can apply on HMR reload or next DSH start.

---

## 3. Claude Code integration facts and concrete remote workflow

### 3.1 Facts used

- Project skills: `.claude/skills/<name>/SKILL.md` (symlinked skill folders allowed; loaded
  once even if multiple locations point at the target). Discovery starts in the session's
  working directory and walks parents up to the repository root; in a linked worktree it walks
  up to the worktree root and (v2.1.277+) falls back to the main checkout's project skills if
  the worktree has no `.claude/skills`. See [Extend Claude with skills](https://code.claude.com/docs/en/skills).
- Claude Code has no documented equivalent of DSH's execution-host registry (local tools
  calling remote host functions); its remote options are terminal/SSH workflows, `--remote-control`,
  and cloud sessions. Therefore "work runs entirely on the remote machine" for Claude Code
  means **running Claude Code on the remote host** (normally inside tmux) with the repo
  checkout present, or driving it over SSH from a local shell/agent.
- Interactive session flags relevant here: `claude` (interactive), `claude "<query>"` (interactive
  with initial prompt), `-n/--name <name>`, `--continue/-c`, `--resume/-r <name|id>`,
  `--worktree/-w`, `--permission-mode`, `--allowedTools`, `--permission-prompts none` (unattended
  runs), `--bg`/`claude attach`/`claude logs`/`claude agents --json`, `claude auth status`,
  `claude doctor`. See [CLI reference](https://code.claude.com/docs/en/cli-reference).
- Non-interactive `claude -p` runs one prompt and exits; `--output-format json` returns
  `result`/session metadata; `--continue` / `--resume <session-id>` continue; sessions created
  with `claude -p` are excluded from the interactive session picker and from
  `claude --continue`, but can be resumed by ID. See [Manage sessions](https://code.claude.com/docs/en/sessions)
  and [Run Claude Code programmatically](https://code.claude.com/docs/en/headless).
- **Do not use `--bare` for remote-dev work**: bare mode skips auto-discovery of skills,
  custom commands, subagents, MCP servers, auto memory, and `CLAUDE.md` (and skips system
  reminders, including the list of available skills). That would defeat the shared skill and
  repository rules. Use normal interactive mode or `-p` without `--bare`.
- **Permissions:** an interactive Claude session in tmux lets the owner/attaching agent approve
  prompts. For unattended runs, prefer explicit `--allowedTools`/`--permission-mode` and
  `--permission-prompts none`; avoid `--dangerously-skip-permissions` on a shared machine.
  Claude Code's permission modes and `CLAUDE.md`/AGENTS rules do not replace the CLI's push
  gate.
- Session transcripts live under `~/.claude/projects/<project>/<session-id>.jsonl` on the
  remote; resuming by ID works from another directory, but start inside the same worktree so
  project skills/CLAUDE.md/AGENTS rules apply.
- Agent tool calls run as separate shell commands; do not rely on environment exported by a
  previous call (same conclusion as DSH's fresh-shell behavior). Use the repo-local
  `core.sshCommand` and the CLI push wrapper.

### 3.2 Concrete Claude Code remote workflow

1. **Owner adds a local SSH alias** (e.g. `Host build-1`, `HostName <tailnet-host>`,
   `User <remote-user>`, `IdentityFile <local key>`) and verifies `ssh build-1 true`; this
   alias is the machine ID and later the DSH handle `ssh-build-1`.
2. **Register and bootstrap:**
   `python3 scripts/remote/remote.py machines add --id build-1 --ssh build-1 --github-login owner --apply`
   then `bootstrap --machine build-1` (dry run) and `bootstrap --machine build-1 --apply`.
   Bootstrap clones the remote bare repo using `id_gh` (verified login must equal `owner`),
   sets repo-local `core.sshCommand`/`user.name`/`user.email`, checks Rust/pnpm/git/tmux/claude/
   dsh, and reports disk/Node/bwrap.
3. **Hand off a task:** owner/local agent commits and pushes the base branch to `origin`
   (plain git; owner's word required), then
   `python3 scripts/remote/remote.py agent start --machine build-1 --task fix-123 --agent claude --apply`.
   This fetches, creates worktree `~/Projects/factkeep-wt/fix-123` on new branch
   `rd/build-1/fix-123` from `origin/<base>`, and starts tmux session `fk-build-1-fix-123`
   running `claude --name fix-123` in that directory (or with an initial prompt if given).
4. **Attach and work:**
   `python3 scripts/remote/remote.py attach --machine build-1 --task fix-123` runs
   `ssh -t build-1 tmux attach -t fk-build-1-fix-123`. Claude Code sees
   `CLAUDE.md` → `@AGENTS.md`, and loads the shared skill through the tracked
   `.claude/skills/remote-dev` symlink in the worktree. (If an older Claude version or a
   weird worktree lacks the symlink, the main checkout fallback applies only on v2.1.277+;
   tracking the symlink is required for both harnesses.)
5. **Remote agent does the work:** edits, builds (`cargo xtask verify` as disk/toolchain
   allow), tests, commits. No local edits to the same task branch. The local agent/owner
   should not edit the branch while Claude works; single writer.
6. **Push (only after owner's explicit word):** the remote agent either runs
   `python3 scripts/remote/remote.py push --here --task fix-123 --branch rd/build-1/fix-123 --apply --reason "<owner's words>"`
   or the local agent runs the same with `--machine build-1` (the CLI SSHes and runs the
   wrapper on the remote). The wrapper starts a throwaway `ssh-agent`, adds `~/.ssh/id_gh`,
   verifies the GitHub login matches, runs `git push --dry-run`, then the real push with an
   explicit refspec, then kills the agent. If the owner did not explicitly ask for a push, the
   agent must stop and report instead.
7. **Review/integrate:** owner/local agent fetches the task branch (or opens a PR with `gh`
   only after the owner asks), reviews, merges/PRs. Remote push has no force; non-FF stops and
   asks the owner to resolve.
8. **One-shot Claude variant:** `claude -p "<prompt>" --output-format json` can be run via
   `remote run --machine build-1 --task fix-123 --apply -- claude -p ...` (with explicit
   permission policy) or `claude -p --continue`/`--resume <id>` for follow-ups. Sessions
   created with `-p` do not appear in `--continue`; resume by ID. For sustained work prefer
   the interactive tmux session.

---

## 4. Design options and tradeoffs

### 4.1 Agent execution models

| Option | What runs where | Strengths | Weaknesses / when not to use |
| --- | --- | --- | --- |
| **A. Remote agent session (recommended default)** | Remote agent process in tmux on the remote checkout; model calls and all file/build/push operations remote. Local agent/owner only orchestrates/attaches. | Meets "work entirely on remote"; survives SSH/laptop sleep; uses remote disk/CPU; remote-local `id_gh`; same UX for Claude Code and DSH; works without experimental DSH features; no local build caches. | Local harness cannot see the remote session's live context (git is the handoff); needs remote model credentials; needs remote machine availability; tmux dies on reboot; shared-box resource use; DSH in this version is headless one-shot, not interactive. |
| **B. Local DSH + Execution Host bundle** | Local DSH model/session; supported tools execute on remote daemon (files/bash/search). | Single DSH UI/session log; no remote model credentials; DSH-native sandbox/approval; remote file/bash tools directly. | Experimental, hidden bundle requires profile change; worktrees unsupported; local file tree/terminals/changes/`/` menu/@ refs empty; confined bash needs bwrap else `SANDBOX_UNAVAILABLE`; remote bash no streaming/PTY; skill catalog comes from remote (skill must be in remote checkout); no git sync/auth/bootstrap/agent orchestration. DSH-only. |
| **C. Local agent drives remote via CLI/SSH (one-shot / ad hoc)** | Local model; `remote run`/`push`/`pull`/`status` execute commands over SSH on remote. | Works for any harness; no profile change; good for short commands, builds, status; enforces gates in CLI; simple. | Chatty for iterative edits; no remote IDE/file context; local model must ship prompts/files; not the natural way for Claude Code (no exec-host); still remote execution for everything invoked via CLI. |
| **D. Hybrid (recommended)** | Default to A for substantial/remote-owned tasks; use C for status/small commands and for both harnesses; offer B as an optional DSH fallback when remote agent credentials/session are unavailable or when the owner wants local DSH tool calls on remote. | Agent-neutral; keeps "remote owns work" default; DSH users can choose native exec-host; Claude Code uses tmux; local model can coordinate via CLI. | Slightly more documentation; two DSH modes to explain; gates must be in CLI so both modes behave the same. |

**Recommendation:** **A/C hybrid default and B as optional DSH fallback.** Rationale: the
owner's stated requirement is that work runs entirely on the remote machine and that remote
pushes use remote `id_gh`; both harnesses need a shared protocol; DSH's exec-host path is
experimental and lacks worktrees, git identity/sync, remote agent sessions, and local file
UI, while fully remote agents are already available on the box (Claude Code, codex, DSH
headless). DSH's exec-host remains valuable and should be documented as an optional mode,
especially for interactive read/edit/bash where its limitations are acceptable. The shared
skill, bootstrap, sync protocol, auth rules and CLI are identical across modes.

### 4.2 Sync transport and branch model

| Choice | Recommendation | Reason |
| --- | --- | --- |
| Hub | **GitHub (`origin`)** | Existing project identity; PR/checks; no inbound access to laptop; remote already authenticates to GitHub via `id_gh`; owner-controlled branch protection is possible. |
| Direct SSH / intermediate bare repo | **Later/fallback** | Useful only when GitHub is unreachable or a no-third-party path is required; adds auth/backup complexity. Document `git bundle`/direct remote as a manual emergency fallback, not MVP. |
| Branch model | **Per-task branch `rd/<machine>/<task>` from `origin/<base>`**, pushed only when owner says so | Avoids two writers on one branch; clear provenance; base branch untouched; additive task branches are safe to push and stop on non-FF; owner integrates. Pushing the base branch from the remote is refused in the MVP. |
| Remote checkout | **Bare object store `~/Projects/factkeep.git` + linked worktrees `~/Projects/factkeep-wt/<task>`** | No accidental edits/dirty state in a canonical checkout; multiple tasks isolated; repo config shared by worktrees; disk-cheap. `git clone --bare` without mirror semantics; configure normal remote-tracking refspec; fallback: single non-bare clone if owner prefers, still with worktrees. |
| Fast-forward policy | **Fetch + ff-only merge**; never auto-merge/rebase/stash/clean | Non-FF is a human decision; preserves history; consistent with owner-gated push. |
| Dirty trees | **Refuse pull/checkout/remove/push-by-default when tracked or untracked changes would be touched/misrepresented**; warn and let human commit/stash; no `clean -fdx` | Uncommitted work must never disappear silently. |
| Worktree cleanup | `worktree remove` without force only when clean; branch retained; removal explicit, not automatic in MVP | Never delete unbacked work; branch refs stay. |

### 4.3 Auth choice

| Choice | Recommendation |
| --- | --- |
| Remote-local `id_gh` on remote | **Yes**, matches owner's stated method and existing auth; key already on remote; no forwarding. Accept the shared-box key risk explicitly. |
| Push wrapper | **Dedicated agent per push**: `eval "$(ssh-agent -s)"` + `ssh-add ~/.ssh/id_gh` + `trap 'ssh-agent -k'`; verify identity; no ambient agent dependence. |
| Durable fallback | **Repo-local `core.sshCommand`** with `-F /dev/null -i "$HOME/.ssh/id_gh" -o IdentitiesOnly=yes` (or a dedicated config file if GitHub needs proxy/jump settings), plus repo-local `user.name`/`user.email`; works even if agent env doesn't persist across tool calls. |
| Global config | **Do not modify** remote `~/.ssh/config` or global git config; shared box and other repos depend on them. |
| Deploy key / passphrase key | **Later/owner decision**; documented as the safer long-term option if the shared box risk is not acceptable. |
| Agent forwarding | **Do not enable** by default; if ever used, only to a trusted host, with `ForwardAgent` scoped to that alias (never `Host *`). |

### 4.4 Registry choice

| Choice | Recommendation |
| --- | --- |
| Only `~/.ssh/config` aliases | Aliases are the identity, but need project paths/identity/login/agent kind; not enough alone. |
| Repo-tracked config | Rejected: remote/home paths and personal account details cannot be committed (AGENTS Never #4), and registry is per-owner, not per-repo. |
| Private user registry | **Yes**: `$XDG_CONFIG_HOME/factkeep/remote-dev/machines.json` (default `~/.config/factkeep/remote-dev/machines.json`), 0700/0600, no secrets, `schema_version`; machine ID = SSH alias; paths use `~/...` placeholders. |

---

## 5. Recommended design

### 5.1 Principles

1. **One home for each fact:** SSH connection details → `~/.ssh/config`; Factkeep machine
   binding (`git_dir`, `worktree_root`, GitHub login, default agent) → private registry;
   workflow rules → repo skill/AGENTS; protocol/tool behavior → repo docs + CLI; task state →
   remote worktree/branch/tmux, not committed.
2. **Remote owns the work; git owns the handoff.** Local only orchestrates, approves, and
   reviews.
3. **Portable enforcement:** the CLI (not a harness plugin or prose) enforces gates; the same
   `SKILL.md` serves DSH and Claude Code.
4. **Boring, reversible operations:** dry-run default, explicit `--apply`, read-only status,
   no destructive git, no global config edits, no sudo.
5. **Explicit human decisions:** owner's word for push/publish/PR; non-FF, dirty trees,
   divergent branches, unknown host keys, low disk, and missing toolchain all stop with an
   actionable message rather than auto-fixing.
6. **No secrets in repository or logs:** only `~/.ssh/id_gh` is used, through `ssh-agent` and
   repo-local config; no key contents, tokens, `.env` values, or `gh` auth output in logs.

### 5.2 Machine identity and ID scheme

- **ID:** concrete SSH config `Host` alias. Regex `^[a-z][a-z0-9-]{1,31}$` (kebab-case,
  DNS-label-like); reserved: `local`, any value starting `ssh-` (to avoid DSH handle
  `ssh-ssh-...`); no dots/`@`/`_`/slashes; stable once registered. Examples: `build-1`,
  `build-2`, `ci-linux`.
- **Alias block (local `~/.ssh/config`, owner-managed, not written by this tool by default):**
  ```sshconfig
  Host build-1
      HostName <tailnet-host-or-name>
      User <remote-user>
      IdentityFile ~/.ssh/<local-key>
      # optional: Port, ProxyJump, ServerAliveInterval, etc.
  ```
  Add the block to `~/.ssh/config` or to a file included at top level (DSH discovery follows
  top-level `Include` and `Include` under exactly `Host *`; concrete `Host` names only).
- **DSH mapping:** with default `handlePrefix: ssh-`, alias `build-1` becomes handle
  `ssh-build-1`; display name `build-1`. An explicit provider row may set a different handle,
  but then the alias-first shared identity is lost; keep the default.
- **Registry key:** machine ID = alias; SSH target field is validated to equal the ID (or an
  explicit `ssh` override for unusual cases, with a warning that DSH discovery will not see
  it). Bootstrap and status run `ssh -G <alias>` to confirm the alias resolves and print
  effective host/user/port/identity (never keys) for the owner to compare; they do not
  rewrite `~/.ssh/config`.
- **Why not tailnet name/username/IP:** they are network/account facts that can change and
  may be sensitive; the alias is the stable project-facing name. Tailnet MagicDNS can supply
  the `HostName` behind the alias.

### 5.3 Registry schema and location

- **Location:** `$FACTKEEP_REMOTE_REGISTRY` if set; else `$XDG_CONFIG_HOME/factkeep/remote-dev/machines.json`
  (default `~/.config/factkeep/remote-dev/machines.json` on macOS and Linux for portability).
  Directory mode 0700, file mode 0600. Not tracked, not inside the repo. `--registry <path>`
  for tests/overrides. No secrets; key path is `~/.ssh/id_gh` (not key material).
- **State/logs:** local `~/.local/state/factkeep/remote-dev/` and remote
  `~/.local/state/factkeep/remote-dev/` (logs, locks, DSH session ids); never in the repo.
  Remote paths stored as `~/...`; actual home path may contain `@` and is never embedded in
  repo files; remote helper resolves relative to `$HOME` and quotes everything.
- **Schema v1 (JSON; stdlib-friendly; examples invented):**
  ```json
  {
    "schema_version": 1,
    "repo": {
      "slug": "owner/factkeep",
      "base_branch": "main"
    },
    "machines": {
      "build-1": {
        "ssh": "build-1",
        "dsh_handle": "ssh-build-1",
        "git_dir": "~/Projects/factkeep.git",
        "worktree_root": "~/Projects/factkeep-wt",
        "github": {
          "login": "owner",
          "key": "~/.ssh/id_gh"
        },
        "git_identity": {
          "name": "Owner Name",
          "email": "owner@example.invalid"
        },
        "agent": {
          "default": "claude"
        },
        "created_at": "2027-01-01T00:00:00Z"
      }
    }
  }
  ```
  - `repo.slug` is derived from the local checkout's `origin` URL on first `machines add`
    (handles HTTPS and SSH forms) and stored for reference; `base_branch` defaults to the
    repo's remote HEAD or owner-supplied `--base`.
  - `git_identity` is optional; if omitted, bootstrap reads/report the remote existing
    identity and only sets one when the owner passes `--set-identity`/provides values.
    Never overwrite an existing identity silently.
  - `agent.default` is `claude` or `dsh`; per-machine override. Other agent kinds can be
    added later without schema change.
  - `dsh_handle` is informational; computed as `ssh-<id>` by default.
  - No tokens, passphrases, `.env` contents, private key paths beyond `~/.ssh/id_gh`, or
    client/host secrets.
- **Validation:** `machines add` validates ID, non-duplicate; default is dry-run; `--apply`
  writes atomically (temp file + rename). It does not touch remote or SSH config. `machines
  remove --apply` removes only the registry entry (warns that remote branches/worktrees and
  DSH's discovered alias remain); never deletes remote work or branches.

### 5.4 Remote file layout

```text
~/Projects/
  factkeep.git/                 # bare object store; fetch/push refs; shared repo config
    config                      # core.sshCommand, user.name, user.email, remote.origin.url
  factkeep-wt/
    fix-123/                    # linked worktree for task fix-123; branch rd/build-1/fix-123
      AGENTS.md, CLAUDE.md, .agents/skills/remote-dev/, .claude/skills/remote-dev -> ...
      ...tracked project...
~/.local/state/factkeep/remote-dev/
  logs/build-1/fix-123.log      # optional agent/run logs
  locks/<task>.lock             # atomic lock for sync/agent start/remove
  sessions.json                 # optional DSH session id/agent kind per task/machine
```

- Bare repo: `git clone --bare` is **not** enough by itself for a clean `origin/<branch>`
  model if its fetch refspec is unusual. Bootstrap initializes the bare repo with a normal
  remote-tracking refspec (`remote.origin.fetch = +refs/heads/*:refs/remotes/origin/*`) and
  SSH URL `git@github.com:<slug>.git`. Do not use `--mirror` (avoids mirror-push semantics).
  Branch `origin/HEAD`/default branch is discovered with `git ls-remote --symref origin HEAD`
  or configured base.
- Worktree names and branch task slug: `[a-z0-9][a-z0-9-]{0,31}`; branch
  `rd/<machine>/<task>`; tmux session `fk-<machine>-<task>`; log/lock path same slug. All
  strings validated before use; path must resolve inside `worktree_root` (no `..`, no
  absolute user input).
- Why bare + worktrees: no canonical working directory to accidentally dirty; `git worktree
  add` from the bare repo creates each task; shared config in `factkeep.git/config` covers
  `core.sshCommand`, `user.name`, `user.email` for every worktree; task removal leaves branch
  refs. Fallback if the owner dislikes bare: non-bare clone `~/Projects/factkeep` as the
  canonical checkout (never worked in) plus `.git`-shared worktrees under
  `~/Projects/factkeep-wt/`. Keep one convention per repo; bootstrap records which.
- `~` and quoting: registry paths use `~/...`; remote helper expands `os.path.expanduser`
  against remote `$HOME` (contains `@`). All remote paths and arguments are passed as data
  (JSON/argv) or `shlex.quote`d; never compose unquoted `user@host:path` strings. Copying is
  avoided or done via stdin, not `scp` `host:path` parsing.

### 5.5 Git sync protocol

**Branch model**

- Base branch `B` (registry `base_branch`, e.g. `main`, or an explicitly supplied branch).
- Each task creates branch `rd/<machine>/<task>` at `origin/<B>` (or an explicit `--from`
  ref/commit the owner names) in its own worktree. No two tasks share a branch; a branch has
  one writer at a time (the remote agent or a human).
- Owner/agent integrates `rd/...` into `B` (PR/merge) only after review and owner's word.
- Pushing to `B` from the remote is refused in the MVP; the owner integrates `rd/...` into
  `B` by PR or local merge. This is a guardrail, not a substitute for GitHub branch
  protection.

**Commands and semantics**

- `fetch`: `git -C <git_dir> fetch --no-tags --no-recurse-submodules origin` (no `--prune` by
  default). Updates remote-tracking refs only; does not touch worktrees.
- `worktree create --task T [--from origin/<B>] [--branch rd/<m>/<T>]`: `git fetch origin`,
  verify branch/path unused, `git -C <git_dir> worktree add --track -b <branch> <wt> <from>`
  (exact flags per Git; creation refuses existing branch/path); ensure no force. Idempotent:
  existing worktree with matching branch and clean state returns success; mismatch/error
  otherwise.
- `pull --task T`: `fetch`, then require worktree clean (no tracked/untracked changes, not
  detached, no merge/rebase/cherry-pick/revert/bisect in progress), then `git -C <wt> merge
  --ff-only @{u}` (or `git merge --ff-only origin/<branch>`); if diverged, stop with
  instructions; never rebase/merge/stash/clean. Optional `--stash` is not MVP.
- `push --task T --branch <branch> --reason "<owner's words>"`:
  1. Require `--apply` and a nonblank `--reason`; skill/AGENTS require owner's explicit word.
  2. Validate branch (`git check-ref-format --branch`), worktree path, current branch ==
     requested branch; refuse detached/in-progress states; report dirty state; refuse if
     tracked/untracked changes exist unless `--allow-dirty` (uncommitted changes are not
     pushed; default refuse so "pushed" cannot be mistaken for "fully synced").
  3. Require branch matches `rd/<machine>/<task>`; pushing the base branch (`main` or the
     registry `base_branch`) is always refused in the MVP. Even if this is relaxed later it
     is never forced.
  4. Start a throwaway remote agent: `eval "$(ssh-agent -s)"`; `trap 'ssh-agent -k' EXIT`;
     `ssh-add -q "$HOME/.ssh/id_gh"`.
  5. Verify identity with `ssh -F /dev/null -i "$HOME/.ssh/id_gh" -o IdentitiesOnly=yes -T
     git@github.com` (or dedicated config) → parse `Hi <login>!`; must equal
     registry `github.login`; otherwise abort.
  6. Preflight `git -C <wt> push --dry-run --porcelain origin refs/heads/<branch>:refs/heads/<branch>`;
     non-FF/refusal aborts with explanation; then execute the same without `--force`.
  7. Record/return commit SHA; optionally `git ls-remote origin refs/heads/<branch>` and check
     equals local HEAD; report dirty warnings.
  8. Kill agent. Never pass `--force`, `--force-with-lease`, `--delete`, `--all`, `--tags`,
     `--mirror`, `--prune`, `+` refspec, or `:` deletion. Explicit full refspec avoids
     `push.default`/config surprises.
- `worktree remove --task T`: require clean, non-detached, no in-progress state; run
  `git -C <git_dir> worktree remove <wt>` (no force); keep branch; report retained branch.
  Never delete branches in MVP.
- `sync` naming: conceptually `fetch` + `pull` on the inbound side and `push` on the outbound
  side; the CLI may expose `sync pull` / `sync push` aliases or simply `pull`/`push`. Local ↔
  GitHub uses ordinary git on the laptop (AGENTS push rule still applies); remote only talks
  to `origin`.

**Remote push auth, exact wiring and fallback**

- **Durable per-repo config** (set by bootstrap into `<git_dir>/config`, shared by all
  worktrees):
  ```ini
  [core]
      sshCommand = ssh -F /dev/null -i "$HOME/.ssh/id_gh" -o IdentitiesOnly=yes
  [user]
      name = ...
      email = ...
  [remote "origin"]
      url = git@github.com:<owner>/<repo>.git
      fetch = +refs/heads/*:refs/remotes/origin/*
  ```
  `core.sshCommand` is interpreted by the shell, so `$HOME` expands; `-F /dev/null` ignores
  the remote user's `~/.ssh/config` (which would otherwise select the other GitHub account);
  `IdentitiesOnly=yes` prevents other agent keys from being tried. If GitHub SSH needs a
  proxy/jump host from that network, use a dedicated minimal config file (`-F
  ~/.config/factkeep/remote-dev/ssh_config`) containing the needed transport options but only
  the `id_gh` identity, instead of `/dev/null`; verify in bootstrap.
- **Explicit owner-stated method** (per push wrapper): start agent, `ssh-add ~/.ssh/id_gh`,
  verify, push, kill agent. Environment is not relied on across tool calls.
- **Manual fallback for any agent/human:** 
  ```sh
  eval "$(ssh-agent -s)"
  ssh-add ~/.ssh/id_gh
  # in the task worktree; core.sshCommand already pins id_gh, or use -c for one shot:
  git -c core.sshCommand='ssh -F /dev/null -i "$HOME/.ssh/id_gh" -o IdentitiesOnly=yes' \
    push --dry-run origin HEAD:refs/heads/rd/build-1/fix-123
  git push origin HEAD:refs/heads/rd/build-1/fix-123
  ssh-agent -k
  ```
  Do not use `--force`; stop if non-FF or identity mismatch.
- **Initial clone:** bootstrap verifies identity first, then
  `git -c core.sshCommand='ssh -F /dev/null -i "$HOME/.ssh/id_gh" -o IdentitiesOnly=yes' clone --bare git@github.com:<owner>/<repo>.git <git_dir>`
  (or init+remote+fetch) using the registry login; never rely on the remote's default
  `github.com` config. The local laptop's GitHub auth is separate and unchanged.
- **Why not agent forwarding:** GitHub docs warn; remote already has `id_gh`; forwarding
  exposes a live credential on a shared box and requires a held SSH session. Keep
  `ForwardAgent` unset; if ever added, scope to one host, never `Host *`.

### 5.6 Agent execution model (agent-neutral)

**Default (recommended): remote-owned work**

- A task = one remote worktree + one branch + one tmux session + one agent kind.
- **Claude Code:** interactive session in tmux (`claude --name <task>` or with initial
  prompt). It stays alive across SSH disconnects; the owner attaches, or a local agent
  attaches/captures logs. Sessions resumable with `--continue`/`--resume <name|id>`.
  Unattended runs only with explicit permission policy; never `--bare` (skips skills and
  CLAUDE.md); avoid `--dangerously-skip-permissions`.
- **DSH:** this installed version has no shipped interactive TUI profile, so the remote
  session runs `dsh --profile headless ...` in tmux. `agent start --agent dsh --prompt ...`
  launches a one-shot headless task with `--json` output and logs it; the tmux pane/session
  keeps the output viewable and survives disconnects; a follow-up uses `--session-id` if the
  session id was captured. There is no interactive follow-up in headless mode. If the owner
  has an interactive DSH profile installed remotely (e.g. tui), the registry/agent template may
  override the command; do not assume it. Remote DSH headless requires remote model
  credentials (env / worktree `.env` / `$DSH_HOME/.env`; GUI-stored credentials are ignored in
  the shipped headless profile) — a secret-provisioning decision.
- **Local orchestrator** (DSH without exec-host or Claude Code run locally): uses the CLI's
  `--machine` mode to start/attach/check remote work. It does not edit the remote branch
  locally; git sync is the handoff.
- **DSH Execution Host mode (optional fallback):** local DSH session with remote workspace;
  supported tools run on the remote daemon. In this mode the model itself sees the remote
  project skill (`.agents/skills/remote-dev` from the remote checkout); its `bash` tool
  executes on the remote, where `scripts/remote/remote.py` is present. It must use `--here`
  mode for status/fetch/pull/push/worktree/run (the local registry is not on the remote, and
  should not be duplicated there). The skill tells it not to launch a second remote agent;
  it performs edits/tests/push through the remote tools + CLI gates. Limitations in §2.3
  apply; this mode is DSH-only.
- **Built-in `--here` dual mode:** the same CLI is usable in two contexts:
  - `--machine <id>` (or registry default): resolves the machine, SSHes, runs the remote
    helper; used by local DSH/Claude/human.
  - `--here`: runs the same operation on the current machine (must be inside the repo or
    given `--repo-dir`); no registry needed; used by remote Claude Code/remote DSH/DSH
    exec-host bash and by humans already on the remote. It still enforces all gates.
  This is what makes the protocol work identically for DSH exec-host (remote bash) and
  Claude Code remote (remote tmux) without shipping the registry to the remote.
- **What runs where (quick matrix):**

| Workflow | Model / loop | File & bash tools | Git auth/push | Skill read from |
| --- | --- | --- | --- | --- |
| Local DSH, no exec-host | local | local; remote via `remote run` | remote via CLI `--machine` | local `.agents/skills` |
| Local DSH + Execution Host | local | remote daemon (supported tools) | `--here` via remote bash | remote `.agents/skills` |
| Remote Claude Code (tmux) | remote | remote shell | `--here` / repo-local core.sshCommand | remote `.claude/skills` symlink |
| Remote DSH headless (tmux/CLI) | remote | remote | `--here` / core.sshCommand | remote `.agents/skills` |
| Local Claude Code (no remote agent) | local | local; remote via `remote run` | remote via CLI `--machine` | local `.claude/skills` symlink |

- **No agent should assume environment from a previous tool call.** The skill and CLI wrapper
  are written for fresh shells.

### 5.7 Proposed CLI command surface

Entry: `python3 scripts/remote/remote.py` (repo root discovered from script location, like
`scripts/migration/migrate.py`; stdlib only; no repo writes except explicit `--apply`).
Statuses/read-only commands do not mutate; all mutating commands are dry-run by default and
require `--apply`; `--json` for machine output; exit codes `0` success, `1` blockers/failure,
`2` usage; errors say what is wrong and what to do next. `--here` vs `--machine` as in §5.6.
Dry-run never runs `cargo`, never writes files, creates no dirs/tmux/refs, and never touches
the network except read-only `ssh` checks as noted for `status` (and never remote-mutating
commands).

| Command | Mode | Applies? | Behavior / gates |
| --- | --- | --- | --- |
| `machines add --id <id> --ssh <alias> [--git-dir ~/...] [--worktree-root ~/...] [--github-login <login>] [--agent claude or dsh] [--base <branch>]` | local | `--apply` | Validate ID/alias; derive repo slug from local origin; dry-run prints entry and SSH `-G` summary; no remote/SSH-config change. |
| `machines list` / `show <id>` / `remove <id>` | local | remove `--apply` | List/show redacted registry; remove registry entry only; no remote/branch deletion. |
| `status [--machine <id>] [--json]` | local or `--here` | no (read-only) | SSH/alias, host key, OS/arch, disk/inodes, load, git repo/branch/HEAD, dirty/untracked counts, in-progress git state, worktrees, tmux sessions, rustc/cargo, node/pnpm/python/git/gh, `claude`/`dsh` presence/auth, `id_gh` presence/mode, GitHub login via id_gh, DSH profile/handle note; never prints secrets. |
| `bootstrap [--machine <id>] [--apply] [--install-rust] [--clone] [--set-identity]` | local or `--here` | `--apply` | Check → plan → apply. Verifies alias/host key; verifies id_gh login; disk guard; checks tools; optionally installs rustup in user space (no sudo) and missing prerequisites only with flags; clones bare repo via id_gh; sets repo-local core.sshCommand/user identity; configures remote fetch refspec; reports Node/bwrap for optional DSH exec-host; idempotent; never edits global SSH/git config. |
| `fetch [--machine <id>]` | local or `--here` | `--apply` | `git -C <git_dir> fetch` origin; no prune/tags; reports new refs/commits. |
| `worktree create --task <t> [--from origin/<b> or commit] [--branch rd/<m>/<t>]` | local or `--here` | `--apply` | Ensure fetched; create worktree + branch; refuse existing/force; idempotent reuse when clean/matching. |
| `worktree list` / `worktree remove --task <t>` | local or `--here` | remove `--apply` | List remote worktrees; remove only clean non-forced, keep branch; never delete branches. |
| `pull --task <t>` | local or `--here` | `--apply` | Fetch + ff-only update of task worktree; refuse dirty/detached/in-progress/diverged; no merge/rebase/stash/clean. |
| `push --task <t> --branch <branch> --reason "<owner words>"` | local or `--here` | `--apply` | Owner-gated; branch validation/namespace; dirty check; identity verification; id_gh agent wrapper; dry-run push then real push; no force/delete/tags; report commit; base-branch push refused in MVP; stop on non-FF. |
| `run --task <t> [--detach] [--timeout-s N] -- <argv...>` | local or `--here` | `--apply` | Execute explicit argv in task worktree (or bare repo for git-only commands); foreground output tail/timeout or detached tmux; no shell interpolation; disk/load warning; no PTY/streaming. |
| `agent start --task <t> --agent claude or dsh [--prompt <text> or --prompt-file <path>] [--branch ...]` | local only | `--apply` | Ensure worktree/branch; validate agent presence/auth; create tmux session `fk-<machine>-<task>` (refuse duplicate); claude: interactive `claude --name <task>` (or with initial prompt); dsh: `dsh --profile headless --json ...` in tmux, log/session-id capture; print session/attach/log commands; no push. |
| `attach --task <t>` | local | n/a (interactive) | `ssh -t <alias> tmux attach -t fk-<machine>-<task>` (or list/choose if omitted); connects interactively and changes no files/refs; `--print` prints the command only. |
| `agent list` / `agent logs --task <t> [--follow]` | local or `--here` | no (read-only) | List `fk-*` tmux sessions/worktrees; log tail via bounded capture; no secrets. |
| `agent ask` / `agent stop` | local | later | Resume DSH session by captured id / stop tmux session; require explicit target; no auto-kill; likely post-MVP. |
| `--json` on all non-interactive commands | — | — | One JSON document; dry-run describes planned actions and blockers. |

Placement is pending `repo-integration.md`, but `scripts/remote/` with `scripts/remote/README.md`
and tests mirrors `scripts/migration/` and is my recommendation.

### 5.8 Safety gates and failure modes

**Gates (enforced in CLI and/or skill/AGENTS):**

| Gate | Rule | Where enforced |
| --- | --- | --- |
| Owner's word | Never push/publish/open a PR without the owner's explicit request in the current conversation. `push` requires `--apply`, explicit `--branch`, nonblank `--reason`; the skill/AGENTS require the agent to stop if the owner did not say so. Base-branch (`main`/configured base) push is refused in the MVP; owner integrates `rd/...` branches. | CLI flags + skill + AGENTS.md; optionally GitHub branch protection (owner decision). No tool can cryptographically prove "owner's word"; this is an honor/audit gate, stated honestly. |
| Branch namespace | Task branches `rd/<machine>/<task>`; one writer per branch; no two tasks share a branch. | CLI validation; skill; worktree uniqueness. |
| No force/delete | No `--force`, `--force-with-lease`, `+refspec`, `--delete`, `--all`, `--tags`, `--mirror`, `--prune`; explicit full refspec; `push` dry-run first; non-FF stops. | CLI fixed argv; tests. |
| Identity | GitHub login from `ssh -T` must equal registry `github.login`; `core.sshCommand` pins `id_gh` and ignores the other default; SSH host key must be known/verified. | Bootstrap + every push; fail closed before clone/push. |
| Dirty/in-progress | Refuse pull/ff/remove on dirty/untracked; refuse push when dirty unless `--allow-dirty` (warning that uncommitted work is not pushed); refuse detached/in-progress states. | CLI checks via `git status --porcelain=v2` and git dir state. |
| No destructive git | Never `clean` (especially `-fdx`), `reset --hard`, `checkout -f`, `branch -D`, `worktree remove --force`, `push --force`; only fetch, ff-only, add/remove worktree, explicit push. | CLI allowlist; code review/tests. |
| Disk guard | Remote free-space/inode thresholds before clone/rustup/run (e.g. fail if free < 25 GiB, warn < 40 GiB; thresholds configurable). Local never builds; no local clone of build artifacts. Report disk in status. | Bootstrap/status/run; remote audit informs exact thresholds. |
| No secrets | Registry holds no keys/tokens; never read/print `id_gh` contents; `.env` never copied by git; never run `rsync`; redact URLs with credentials; no secret values in logs/errors. | CLI code; tests; docs. |
| Shared box | No sudo, no global git/ssh config changes, no `apt`; unique `fk-` tmux prefix; stop only PIDs/sessions created by this tool (never `pkill`/`killall`/a pattern), never kill other users' work; use a private `mktemp -d` scratch dir; check free space and clean only build caches with owner approval; report load; installs only via explicit bootstrap flags. | Bootstrap/agent/run; docs; skill. |
| Dry-run default & idempotency | Forward operations without `--apply` are read-only plans; repeat bootstrap/worktree/add safe; no auto-rollback; failure reports what was done/left. | CLI architecture; tests. |
| Agent permissions | No `--dangerously-skip-permissions` default; Claude interactive or explicit `--allowedTools`/`--permission-mode`; DSH configured permission mode; remote agent must stop before push without owner word. | Agent templates/skill; owner policy. |

**Failure modes and responses:**

| Failure | Detection | Response |
| --- | --- | --- |
| SSH alias missing/misresolved or host key unknown | `ssh -G`, BatchMode connect fails | Stop; print expected alias/host-key next step; do not auto-accept or edit `~/.ssh/config`; owner adds alias/verifies key. |
| Remote HOME contains `@`, path quoting bug | All remote ops via JSON/argv/`$HOME`; tests with `@` in home | Quote/expand via remote helper; never compose `user@host:path`; test explicitly. |
| Wrong GitHub account (default remote config `github.com` → other key) | `ssh -T` under pinned command returns `Hi <other>!`; `git push --dry-run` auth failure | Abort before push; point to `core.sshCommand`/wrapper; do not change global config; owner may fix repo-local config or key. |
| `id_gh` missing / wrong permissions / no agent | Bootstrap/status check; `ssh-add` failure | Stop with exact next step; never print key; do not copy keys from laptop. |
| Remote clone/worktree missing or branch mismatch | `git rev-parse`/branch/status checks | Bootstrap created? worktree create; never reset/overwrite; report. |
| Dirty remote tree | `git status --porcelain=v2` | Refuse pull/remove; push warns/refuses unless `--allow-dirty`; owner commits/stashes; never `clean -fdx`. |
| Non-fast-forward / divergent branch | `push --dry-run` fails non-FF | Stop; owner fetches/reconciles or creates new branch; no force. |
| Concurrent edits / two writers | worktree/branch uniqueness, locks, tmux session existence; non-FF push | Refuse duplicate start/worktree; single-writer rule; if pushed first, second non-FF stops; owner resolves. |
| Local dirty/commits not pushed | Local status; handoff instructions | Agent tells owner uncommitted work is not on remote; owner commits/pushes (owner's word) or explicitly accepts; tool never commits. |
| Remote toolchain missing (Rust/cargo/pnpm/Node) | `status`/bootstrap checks | Report; user-space rustup only with `--install-rust`; no sudo; apt-only blockers reported and owner decides. |
| Disk low / Rust target growth | `df`/inodes before/after; thresholds | Refuse/warn before clone/rustup/run; report free space; never delete caches automatically (owner decides). |
| Remote shared load/reboot | `status` load, tmux sessions; tmux not reboot-durable | Report; unique sessions; owner schedules; later supervisor/reboot-resilience work. |
| tmux session already exists / agent absent | `tmux has-session`, `--version`/auth checks | Refuse duplicate; print attach command; suggest different task; never kill existing session. |
| DSH exec-host Node incompatible / missing | `status` note; DSH provider errors `EXEC_HOST_SSH_NODE_NOT_FOUND`/`UNSUPPORTED`; `ssh.node` | Point to compatible Node or let DSH bootstrap; check nvm v24 satisfies engine range; not part of CLI requirement unless DSH mode chosen. |
| DSH exec-host bwrap missing under confined bash | `SANDBOX_UNAVAILABLE` | Use Full access only if owner accepts (approval prompt) or run remote agent mode instead; never run unconfined silently. |
| DSH exec-host worktrees unsupported / local UI empty | Known DSH limits | Use remote agent mode for worktrees; document empty local folder; don't file as bug in our tool. |
| DSH exec-host skill not visible | Remote `.agents/skills/remote-dev/SKILL.md` missing or `.git` file project-root issue | Sync/clone repo; verify headless/exec-host skill loading; fallback to local DSH without exec-host or remote mode. |
| Headless DSH missing model credentials | `dsh` failure / auth check; `.env` absent | Report; owner provisions env/API key on remote (not via git); or use local DSH exec-host mode; never copy `.env`. |
| Claude Code `--bare`/permission problems | Session lacks skill/CLAUDE.md or prompts denied | Never use `--bare`; interactive tmux or explicit allowed tools; owner approval; no bypass flag default. |
| Remote reboot / network loss | status unreachable; tmux sessions gone | Reattach/recreate; uncommitted remote work may be lost if never committed; instruct frequent commits; no automatic recovery promise. |
| Secret/credential accidentally in diff | `git status`/review; `.env` ignored check | Stop; never push; follow repo rules; do not print secrets. |
| Tool run in wrong mode (`--machine` on remote / `--here` on laptop) | Registry missing / repo root check / explicit target | Fail with clear next step; `--here` requires repo root and no registry; `--machine` requires registry; never guess silently. |

### 5.9 DSH integration recommendation

- **MVP:** no DSH bundle/plugin. Ship the skill + CLI + docs. DSH local uses the skill and
  `--machine` CLI; DSH users who want remote tools enable the existing Execution Host bundle
  per §2.3 (owner action, profile-only) and use `--here` in remote bash. DSH remote runs
  headless in tmux via the CLI.
- **Why not a DSH tool:** CLI is shared with Claude Code; no install/profile friction; repo
  rule of waiting for a second real use; the DSH execution-host bundle already covers
  remote tool execution natively, so a custom tool would duplicate it and still not cover
  git/push/bootstrap/agent sessions.
- **Later trigger for a bundle:** the protocol is used from more than one repo or by more
  than one person/harness setup; then package the skill (and possibly a typed `remote_dev`
  status/run tool) as a DSH bundle, or contribute a preset/documentation for enabling
  Execution Host. Reassess rather than pre-building.
- **DSH profile changes for the owner (optional, not done):** add
  `@deepseek-ai/dsh-client-ui-exec-host` to `~/.dsh/profiles/desktop/package.json`
  `dsh.profile.bundles`; optional `cordis.patch.yml` override of `exec-host-ssh-config` with
  `hosts: [build-1]` and `ssh.node` if needed; restart DSH; add the remote worktree folder via
  **Add a folder on another machine**. No repo change is needed for this; it is a user-level
  profile preference and may be experimental. Keep it opt-in.
- **Skill availability on remote:** no separate installation for either harness; it travels
  in the git checkout. Ensure `.agents/skills/remote-dev/SKILL.md` and the tracked
  `.claude/skills/remote-dev` symlink are committed before the first remote clone/sync, and
  start the remote agent in the worktree (or use `--add-dir`/project root) so discovery sees
  them. For DSH headless/exec-host, verify project skill discovery in the remote worktree
  during bootstrap/manual test.

### 5.10 Shared skill content outline (`.agents/skills/remote-dev/SKILL.md`)

Frontmatter: `name: remote-dev`, `description` that routes on "remote machine/build box/SSH
alias/remote push/Claude Code/DSH remote". Keep harness-specific frontmatter out (common
`name` + `description` only) so both harnesses accept the same file; references to detailed
docs/tool commands. Keep it concise; link to `docs/remote-dev.md` and `scripts/remote/README.md`.

Body outline:

1. **When to use / not use:** remote build/test work, starting/attaching a remote agent,
   syncing a branch, pushing from remote. Not for local-only changes or product decisions.
2. **Hard rules first (visible before actions):** read AGENTS.md; never push/publish/PR
   without the owner's explicit word in this conversation; never force/delete/mirror/tags;
   never `git clean -fdx`, `reset --hard`, `checkout -f`, `branch -D`; no secrets/`.env`/keys
   in git or logs; dry-run first; shared machine/no sudo; stop only your own PIDs and sessions
   (never `pkill`/`killall`/a pattern); stop and ask on ambiguity.
3. **Modes (harness reality):**
   - local shell / local DSH / local Claude: use `remote.py ... --machine <id>`;
   - DSH Execution Host mode (bash runs on remote): use `--here`; do not launch a second
     agent; limitations;
   - remote Claude Code: interactive in tmux, started by `agent start --agent claude`;
   - remote DSH: headless one-shot in tmux, `agent start --agent dsh`; no interactive
     follow-up in this version;
   - same skill, same gates in all modes.
4. **Quick command reference:** status, machines, bootstrap, worktree, agent start/attach,
   fetch/pull/push, run; `--apply`/`--json`/`--here`/`--machine`; where registry lives.
5. **New machine onboarding:** owner adds SSH alias; `machines add`; `bootstrap` dry-run then
   `--apply`; `status`; DSH optional bundle/alias requirement; never edit global config.
6. **Daily task loop:** local commit/push the chosen handoff branch/SHA (owner word; never
   assume `main`) → `agent start` → attach → remote edits/builds/tests (`cargo xtask verify` /
   disk guard) → stage explicit paths only, no `git add -A` → commit(s) → push only on owner's
   word via CLI/wrapper with identity check and dry-run → report branch/commits/tests; local
   fetch/review. Worktree isolation and branch naming; single writer; don't edit same branch
   locally.
7. **Push auth exact steps and fallback:** the `eval "$(ssh-agent -s)"` + `ssh-add
   ~/.ssh/id_gh` wrapper; repo-local `core.sshCommand` fallback; identity check; non-FF stop;
   never `--force`; never rely on env persisting between tool calls; do not change remote
   global config.
8. **Sync rules:** ff-only, dirty/diverged/in-progress stop, no stash/merge/rebase auto,
   worktree removal clean/no-force, branch retention, no branch deletion.
9. **Safety gates and escalation:** what to do when disk low, identity mismatch, host key
   unknown, dirty tree, non-FF, agent missing/auth missing, shared load; ask owner; never
   work around a gate.
10. **Reporting to the owner:** machine ID, task, branch, commit SHAs, what ran, pass/fail of
    checks, push status (or why not pushed), open questions; keep outputs bounded.
11. **Troubleshooting pointers:** `docs/remote-dev.md` sections, `scripts/remote/README.md`,
    `status --json`; DSH exec-host specifics only in a clearly marked DSH subsection.

Discovery requirements for both: `.agents/skills/remote-dev/SKILL.md` (DSH) and
`.claude/skills/remote-dev` symlink to `../../.agents/skills/remote-dev` (Claude Code; follow
existing repo pattern). Check that the symlink is committed and present in every worktree.

### 5.11 Documentation outline and homes

- `docs/research/remote-dev/README.md` — proposal/decision brief for the owner (problem,
  goals/non-goals, recommendation, DSH and Claude Code modes, MVP vs later, open questions,
  links to raw notes). Working note in `docs/research/`.
- `docs/research/remote-dev/raw/prior-art.md` — this note; siblings `remote-audit.md`,
  `repo-integration.md`.
- `docs/remote-dev.md` (or area-local equivalent chosen by `repo-integration.md`; an existing
  contributor/operator doc under `docs/`, like `docs/releasing.md`) — operator
  guide: prerequisites, SSH alias onboarding, registry, bootstrap, DSH modes (exec-host vs
  remote headless), Claude Code remote workflow (tmux, `--continue/--resume`, no `--bare`,
  permissions), sync/push auth, safety gates, troubleshooting, disk thresholds, shared-box
  rules, session/log locations. Per `repo-integration.md`, **do not** add this contributor
  workflow to `docs/README.md` (user-guide index) or `docs/manual/` (compiled into the
  binary); link it from the proposal, `CONTRIBUTING.md`/README dev section, or wherever the
  owner chooses once accepted.
- `scripts/remote/README.md` — CLI reference mirroring the safety-model style of
  `scripts/migration/README.md`: dry-run default, no shell, Python 3.9+ stdlib only, registry
  location/schema, command table, exit codes, tests, limitations.
- `.agents/skills/remote-dev/SKILL.md` (+ references if needed) and
  `.claude/skills/remote-dev` symlink (git mode `120000`, verified with
  `git ls-files -s`/`readlink`; do not duplicate the body — `mobile-port`'s real copy is a
  drift risk, not a pattern to copy). `cargo xtask verify` does not validate skill front
  matter or symlink targets; review is manual unless the owner later adds a guard.
- `knowledge/decisions/D-remote-dev.md` (optional; only if the owner makes a durable rule) —
  records the durable
  choices: machine ID = SSH alias; GitHub hub; remote-owned work; remote-local `id_gh`;
  no force; no custom DSH bundle in MVP; branch namespace. If this is treated as product
  behaviour, follow the repo's change process (OpenSpec/`factkeep-change`); the
  repo-integration audit found no OpenSpec change indicated for a dev-workflow tool.
  Research alone starts no implementation.
- No content in `docs/manual/` (compiled user guide) unless the owner wants the CLI documented
  in the product manual; keep developer/operator docs under `docs/` and research under
  `docs/research/`. Do not add home paths or real hostnames anywhere in the repo.

### 5.12 Testing approach (brief; `repo-integration.md` owns verify details)

- Python 3.9+ stdlib `unittest`; run with `python3 -m unittest discover -s scripts/remote/tests`.
  Pure unit tests for registry validation, ID/alias/task/branch validation, path containment,
  `@`/space quoting, remote-command construction, dirty/in-progress parsing, push gate
  decisions, and redaction.
- Fake SSH backend (PATH stub or injectable runner) for `machines`/`bootstrap`/`push`/
  `pull`/`agent` plans and argv assertions, modeled on `scripts/migration/tests`; no network
  in unit tests. Optional integration tests gated by an env var and a throwaway test machine,
  never in normal `cargo xtask verify`.
- Explicit negative tests: non-FF push refused, force flags never appear, base branch push
  refused, identity mismatch aborts before push, dirty tree refuses pull, `git clean` never
  invoked, disk guard blocks, missing alias fails closed, `--apply` required for every
  mutating command, no secret in logs.
- Follow `scripts/migration/`'s hygiene: `sys.dont_write_bytecode = True`, `.gitignore` for
  `__pycache__/`/`*.pyc`, caches removed in test teardown, and a private-literal guard test
  whose forbidden home-folder needles are built at runtime (so the test file itself stays
  clean). Raw notes and scripts must not contain literal home-folder prefixes (the `private`
  check scans all files on disk, including untracked and ignored ones).
- Manual smoke on remote once available (pending `remote-audit.md`): add alias → bootstrap →
  worktree → Claude Code/DSH headless start → push with id_gh → local fetch; DSH exec-host
  optional profile test separately.

---

## 6. MVP vs later

**MVP (first implementable increment; still subject to owner sign-off)**

- Private registry (`add/list/show/remove`) + `status` + `bootstrap` (dry-run then apply;
  checks first, user-space rustup only with flag, bare clone, repo-local git identity and
  `core.sshCommand`, disk/identity/tool checks; no sudo/global edits).
- Remote bare repo + per-task worktrees; `worktree create/list/remove` (no force, keep branch).
- `fetch`/`pull` (ff-only, dirty/diverged refusal), `push` (owner-gated, id_gh wrapper, repo
  config fallback, identity verify, dry-run, no force, base-branch refusal).
- `run` (one-shot/detached, `--apply`, bounded output) and `agent start/attach/list/logs` for
  `claude` and `dsh` (Claude interactive tmux; DSH headless one-shot tmux), `--here` dual mode.
- Shared skill + `.claude/skills/remote-dev` symlink; operator guide; CLI README; tests with
  fake SSH; optional DSH Execution Host documentation (no profile change by the tool).
- Explicit failure messages and gates from §5.8; no automatic commit/stash/merge/clean/push.

**Later (only with a second real use or owner request)**

- Secrets provisioning (`provision-secrets` over stdin/secure channel, never git/argv/logs;
  `.env` and provider keys; `.env` ignore verification).
- Local review helper: disk-aware local fetch/worktree for reviewing a remote branch, or PR
  creation via `gh` only after owner's word.
- DSH-native packaging: bundle/preset for the skill and/or status tool; optional profile
  patch automation for Execution Host enablement; interactive DSH TUI remote sessions if
  installed.
- Multi-machine scheduling/parallel tasks, per-machine concurrency limits, machine health
  alerts, session recovery after reboot (systemd linger/tmux-resurrect), log retention.
- Codex/other agent templates; Windows remote support; direct SSH/bare-repo offline fallback
  and `git bundle` export; deploy-key/passphrase/hardware-key/GitHub App auth; automated
  worktree/branch cleanup (branch deletion requires separate owner policy; default keep).
- Linux-vs-macOS `cargo xtask verify` policy; remote build cache pruning with owner approval.

---

## 7. Open questions for the owner

1. **GitHub identity and key risk:** confirm the intended GitHub login and that accepting a
   no-passphrase `~/.ssh/id_gh` on a shared remote box is acceptable; or prefer moving to a
   passphrase-protected key/deploy key/GitHub App (changes the push wrapper and auth design).
2. **Branch policy and handoff ref:** are `rd/<machine>/<task>` branches pushed to `origin`
   acceptable? Is the repository private? Should the base branch be protected (no force,
   required review)? Who merges and how (PR, local merge)? Should remote ever push directly
   to a local WIP branch? Which branch/SHA should the remote start from, given that the local
   branch (`add-past-views`) and `origin/main` are different lines, many commits/branches are
   local-only, and the local tree is dirty (per `repo-integration.md`)? The handoff must name
   an explicit ref; the owner decides whether to commit/push WIP or exclude it.
3. **SSH alias onboarding:** are you happy to add a concrete `Host build-1` (or another ID)
   alias to local `~/.ssh/config` (or a top-level Include) as the machine ID, so DSH discovery
   sees handle `ssh-build-1`? Choose the alias names.
4. **DSH mode:** do you want (a) fully remote agents for both harnesses as the default, with
   DSH Execution Host as an optional fallback, or (b) local DSH + Execution Host as the DSH
   default? Is enabling the experimental bundle in the Desktop profile acceptable? If so, is
   `bwrap` available / should Full access be used for remote bash? Which Node path satisfies
   DSH's engine range (nvm v24 vs `/usr/bin/node` v18)?
5. **Remote agent credentials:** how should Claude Code, DSH headless, and codex authenticate
   on the remote? The shipped DSH headless profile reads env/cwd `.env`/`$DSH_HOME/.env`
   (GUI-saved credentials are ignored); `.env` is untracked/ignored only via global gitignore
   locally. Is remote `DEEPSEEK_API_KEY`/Anthropic auth provisioning in scope? Should the tool
   provide secure provisioning later, or will the owner do it manually?
6. **Agent kinds/defaults:** default agent per machine (`claude` or `dsh`); is DSH headless
   one-shot acceptable for this version, or should we require an interactive DSH profile
   installed remotely? Should codex be included in MVP? Which `dsh` version is on the remote
   (local desktop is 0.4.0-rc.2; the kit pins 0.4.0-rc.1; the remote audit should report its
   version/profiles)?
7. **Remote toolchain:** approve user-space rustup and any needed system packages? Which
   packages need sudo (pending audit) and can they be avoided? Is Linux `cargo xtask verify`
   authoritative, or are macOS/iOS checks local-only? What disk threshold should block builds
   (74 GiB free; Rust target may consume tens of GB)? How should Node/pnpm be pinned (remote
   `/usr/bin/node` v18 and pnpm 12.8.1 vs repo `packageManager` 12.28.0 / Node 24 required for
   DSH exec-host and web tooling), and should remote verify run full `pnpm install` (which
   runs `app::compare`) or CI-mode (which skips it and must be reported as not a pass)?
8. **Shared machine:** are long builds and agents acceptable on the shared box given other
   users/load? Any time/load/CPU/memory limits? Is tmux-session persistence between reboots
   needed (would require a supervisor)?
9. **Secrets and ignored files:** besides `.env`, are mobile keystores/signing files or other
   ignored state needed remotely? Confirm they must never be synced by git and decide how
   they will be supplied.
10. **Owner gate mechanics:** is a CLI `--apply --branch --reason` gate + skill rule + branch
    protection enough, or should the tool also require an explicit out-of-band approval
    (e.g. a token) or disallow remote-agent pushes entirely (only local owner/agent runs
    `push`)? (Base-branch pushes are already refused in this proposal.)
11. **Tool placement/naming and durable docs:** `repo-integration.md` recommends
    `scripts/remote/` (stdlib Python, dry-run default) and finds no OpenSpec change indicated;
    is that accepted? Is a durable decision note wanted, and should `AGENTS.md`/`CONTRIBUTING.md`
    get a one-line pointer to the skill (AGENTS.md is 76/100 lines; any edit must keep
    `constitution` green)? The pending docs migration needs these untracked files committed
    before its preflight, and the `remote-dev` link under `.claude/skills` sits outside
    OpenSpec's own names — verify `pnpm exec openspec update` leaves it alone.
12. **Sync/review UX:** should the local side fetch remote branches automatically, or only on
    owner/agent request? Do you want a local review worktree helper (given 97% full disk—likely
    avoid), or PR-first review on GitHub? When should remote worktrees/branches be removed if
    ever (default: never delete branches)?
13. **DSH skill verification:** confirm remote DSH headless and exec-host modes discover
    `.agents/skills/remote-dev/SKILL.md` in a linked worktree (`.git` file) and that headless
    mode loads project skills; if not, which profile should remote DSH use? Also whether the
    author/team wording ("Claude sessions") and `kits/agent-team` should be generalized to
    both Claude Code and DSH (owner-visible wording decision per `repo-integration.md`).

---

## 8. References

**Web prior art**

- VS Code: [Remote Development using SSH](https://code.visualstudio.com/docs/remote/ssh),
  [Remote Development overview](https://code.visualstudio.com/docs/remote/remote-overview)
- GitHub Docs: [Using SSH agent forwarding](https://docs.github.com/en/authentication/connecting-to-github-with-ssh/using-ssh-agent-forwarding),
  [Managing deploy keys](https://docs.github.com/en/authentication/connecting-to-github-with-ssh/managing-deploy-keys)
- OpenBSD manual pages: [`ssh-agent(1)`](https://man.openbsd.org/ssh-agent.1),
  [`ssh_config(5)`](https://man.openbsd.org/ssh_config), [`tmux(1)`](https://man.openbsd.org/tmux.1)
- tmux: [Getting Started wiki](https://github.com/tmux/tmux/wiki/Getting-Started)
- Git: [`git-config`](https://git-scm.com/docs/git-config) (including
  [conditional includes](https://git-scm.com/docs/git-config#_conditional_includes) and
  `core.sshCommand`), [`git-worktree`](https://git-scm.com/docs/git-worktree),
  [`git-push`](https://git-scm.com/docs/git-push), [`git-clean`](https://git-scm.com/docs/git-clean),
  [`git-bundle`](https://git-scm.com/docs/git-bundle),
  [`git` (`GIT_SSH_COMMAND`)](https://git-scm.com/docs/git)
- Tailscale: [MagicDNS](https://tailscale.com/docs/features/magicdns),
  [Tailscale SSH](https://tailscale.com/docs/features/tailscale-ssh)
- Ansible: [How to build your inventory — inventory aliases](https://docs.ansible.com/ansible/latest/inventory_guide/intro_inventory.html#inventory-aliases)
- Claude Code: [Extend Claude with skills](https://code.claude.com/docs/en/skills),
  [Manage sessions](https://code.claude.com/docs/en/sessions),
  [CLI reference](https://code.claude.com/docs/en/cli-reference),
  [Run Claude Code programmatically (headless)](https://code.claude.com/docs/en/headless)

**Installed DSH 0.4.0-rc.2 package documentation** (paths under
`/Applications/DeepSeek Harness.app/Contents/Resources/app.asar/dsh/node_modules/@deepseek-ai/`):

- `dsh` (`README.md`), `dsh-headless` (`README.md`), `dsh-official-bundles` (`README.md`)
- `dsh-skill`, `dsh-skill-filesystem`, `dsh-tool-skill` READMEs; `dsh/docs/subsystems/skills.md`
- `dsh-exec-host`, `dsh-exec-host-ssh`, `dsh-exec-host-ssh-config`, `dsh-exec-host-policy`,
  `dsh-client-ui-exec-host`, `dsh-fs-exec-host` READMEs
- `dsh-experimental-worktree`, `dsh-experimental-tool-worktree`, `dsh-tool-bash`,
  `dsh-tool-bash-persistent`, `dsh-tmux-context`, `dsh-experimental-terminal-bundle`,
  `dsh-experimental-forge-bundle` READMEs
- `dsh-doc` references: `tool-design.md`, `practices.md`, `compositions.md`,
  `locate-docs.md`; installed profile inspection: `~/.dsh/profiles/desktop/package.json`,
  `cordis.patch.yml` (read-only; no changes made)
- `official-plugins` skill catalog read in this Desktop profile: Persistent terminals and
  Change requests & worktrees were disabled; execution-host bundle is not in the card list
  and is enabled only through profile configuration.

**Sibling raw notes:**
[repo-integration.md](repo-integration.md) (script/skill/docs placement, checks, worktree
topology, secrets/ignored files, Linux/macOS verify differences) was read and reconciled
above. `docs/research/remote-dev/raw/remote-audit.md` (remote versions, toolchain, build
prerequisites, id_gh behavior, load/disk) was still pending at the time of writing; the
remote-dependent facts in this note come from the team brief and must be confirmed there.
