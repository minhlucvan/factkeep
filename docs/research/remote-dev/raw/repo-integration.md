# Repo integration audit for a remote-development protocol

**1 Jan 2027 · Read-only audit of the local checkout · Branch `add-past-views` at `9d4ae117`**

Scope: where a remote-development proposal, agent skill, CLI tool and docs belong in this
repository; what checks apply; reusable patterns; secrets; git/worktree topology; what
`cargo xtask verify` runs on Linux and macOS; skill discovery for DSH and Claude Code; and the
guardrails the proposal must encode. No remote probe was made for this note (the remote facts
quoted here come from the team brief and belong to the remote audit). Nothing local was changed
except this file.

The checkout's absolute home folder path is deliberately not written here: the repository's
`private` check looks for that path shape in every file on disk. The same applies to the remote
machine's home folder, whose path contains an `@`. Use placeholders (`<repo>`, `<remote>`,
`REMOTE_HOME`) in committed notes.

## 0. Snapshot measured on this checkout

| Item | Value |
| --- | --- |
| Branch / HEAD | `add-past-views` / `9d4ae117` |
| Upstream | `origin/add-past-views`, 0 ahead / 0 behind; only 5 of 211 local branches have an upstream |
| Origin | `https://github.com/owner/factkeep.git`; remote refs: `main`, `add-past-views`, `release/0.3.0`, `release/0.4.0`, `HEAD`, tag `v0.4.0` |
| HEAD vs `origin/main` | `origin/main` has 557 commits not in HEAD; HEAD has 3 not in `origin/main`; local `main` is 2311 behind `origin/main` |
| Local-only commits | 193 commits on local branches reachable from no remote; 32 branches not merged to `origin/main` |
| Main tree status | 148 entries: 62 deleted + 62 untracked under `crates/review/built/`, 7 other modified tracked files, plus 79 untracked paths (many are directories collapsed by `git status`) |
| Worktrees | 45 entries: 1 main, 40 internal under `.claude/worktrees/` (11 GB on disk, 6 dirty), 4 external (`../factkeep-0.5` linked worktree on `release/0.5`; 3 missing prunable `/tmp` entries) |
| Untracked that is not generated | `scripts/migration/` (26 files), `docs/research/{agent-planning-canvas,repo-migration,space-as-code}` (13), `docs/plans/` (2), `desktop/` (13; whole directory), `space/` (178), `knowledge/changes/{add-canvas,open-in-a-window}` (18), 2 decision notes, `evals/webkit/`, `evals/speed/window.py`, `web/app/sharing/` (7) |
| Generated/untracked that must not travel | `.pnpm-store/` ~466 MB, `.claude/chrome-canvas/` ~169 MB, `.claude/pilot-canvas/` ~1.5 MB (contains plaintext `*.key` files), `node_modules/` ~419 MB, `mobile/out/` (ignored), per-workspace `target/` dirs |
| Local tools | `cargo`/`rustc` 1.99.0, `node` v24.21.0, `pnpm` 12.28.0, `python3` 3.14.8, `git` 2.56.0, `claude` 2.1.318 (on `PATH`), DSH Desktop 0.4.0-rc.2 (no `dsh` command on `PATH`; the npm pin in `kits/dsh/dsh/package.json` is `@deepseek-ai/dsh` 0.4.0-rc.1) |
| Free disk | ~5.7 GiB on `/`; `target/` is currently only ~60 MB, but AGENTS.md warns it can reach tens of GB after builds |

## 1. Recommended file layout (one home per fact)

| Artifact | Recommended home | Why / precedent |
| --- | --- | --- |
| Proposal / protocol / runbook | `docs/research/remote-dev/README.md` | Working notes and plans live under `docs/research/`; `docs/research/repo-migration/README.md` is the closest precedent (runbook + `baseline.md`, status line, goals/non-goals, preconditions, safety/rollback, open owner decisions). [AGENTS.md](../../../../AGENTS.md) says writing a proposal never starts implementation. |
| Raw evidence | `docs/research/remote-dev/raw/*.md` (this file and the other audits) | Fits `docs/research/`; the migration runbook expects new working notes there. Note: raw notes are scanned by the `links` and `private` checks (section 2), and untracked files under `docs/` block the pending migration's `preflight` until committed. |
| Skill | `.agents/skills/remote-dev/SKILL.md` (canonical) + `.claude/skills/remote-dev` symlink to `../../.agents/skills/remote-dev` | `.agents/skills` is the repo's committed skill home; DSH loads it directly; Claude Code needs the `.claude/skills` entry. Skill body should point to the protocol doc and CLI README instead of copying them. |
| CLI tool | `scripts/remote/` mirroring `scripts/migration/`: `remote.py` entry, `factkeep_remote/` package, `tests/`, `README.md`, `.gitignore` | Python 3.9+ standard library only, dry-run default, no shell, tests with `unittest`; the migration tool is the proven precedent. Do **not** put it in `xtask`: `D-rust-core` says xtask is the repository's checks, a remote-control tool must run on the laptop before/without cargo, and adding a crate needs a boundary rule and a second real use. A small xtask guard could be a later, owner-gated follow-up. |
| Tool docs | `scripts/remote/README.md` (safety model, prerequisites, command reference, sequence, rollback, out of scope, tests), like `scripts/migration/README.md` | Keeps the tool's user-facing contract beside the tool; the protocol doc links to it. |
| Durable developer doc (only after owner accepts) | `docs/remote-dev.md`, or keep the runbook under `docs/research/` | `docs/releasing.md` is an existing contributor/operator doc under `docs/` that is not in the user-guide index; do not add a contributor workflow to `docs/README.md` or `docs/manual/` (the manual is compiled into the binary with `include_str!`). |
| Decision note (only if the owner makes a durable rule) | `knowledge/decisions/D-<short-name>.md` from `knowledge/templates/decision.md`, status `proposed`/`active`, with `## What would reverse it`, plus `cargo xtask index` | `knowledge/decisions` is the home for why and what would reverse it. Not required for a research proposal; the repo-migration runbook adds one decision for its durable choice. |
| Lesson (when a correction arrives) | `knowledge/lessons/L-<short-name>.md`, then change a check/tool/skill step and set `## Step changed` | `knowledge/METHOD.md`; `cargo xtask check` enforces fields and the limit of 20 open lessons. |
| Rule for every agent (only if adopted) | One short line in `AGENTS.md` pointing at the skill/protocol, keeping it ≤100 lines | `AGENTS.md` is 76 lines today; `constitution` check enforces 100. `CLAUDE.md` must remain exactly `@AGENTS.md`. |
| Local/remote machine registry, SSH aliases, keys, `.env` | Outside the repo (user config dir on the laptop; remote home) | AGENTS.md rule 4 forbids client names, private numbers and home folder paths in the repo; the `private` check enforces the path part. Hostnames and account names are private infrastructure, so use stable machine IDs in tracked docs and keep the ID→host map untracked. |

OpenSpec: no change under `knowledge/changes/` is indicated for a dev-workflow tool/skill/docs,
because it changes no Factkeep promise (`D-small-core-many-outside`: a change in
`knowledge/changes` is for changed promises). If scope later includes product behaviour, follow
the `factkeep-change` skill and `pnpm exec openspec`; `cargo xtask archive` remains the only
writer of `knowledge/specs`. Do not create nested `docs/` or `knowledge/` trees (the pending
migration's `verify` rejects them).

Name choice: `remote-dev` is kebab-case and matches the skill-directory/name rule; avoid a
second skill such as `remote`.

## 2. What `cargo xtask verify` runs, and what applies to new files

`xtask/src/main.rs` `verify` runs, stopping at the first failure:

1. `cargo fmt --all --check`
2. `cargo clippy --quiet --workspace --all-targets --locked -- -D warnings`
3. `cargo xtask check` → the 14 checks in `xtask/src/checks.rs`: `boundaries`, `purity`,
   `routes`, `page links`, `web`, `web words`, `packages`, `scenarios`, `notes`, `evidence`,
   `links`, `index`, `constitution`, `private`
4. `app::compare` (builds the web app and compares it with `crates/review/built`)
5. `cargo test --quiet --workspace --locked`
6. `node_modules/.bin/openspec validate --all --strict --no-interactive`

It does **not** run the Python tests under `scripts/migration/tests`, a Markdown linter, a
Python linter, or any skill/symlink validator.

| Check | Scope in source | Effect on remote-dev artifacts |
| --- | --- | --- |
| `links` | `notes::documents` (`xtask/src/notes.rs:171`): root `*.md`, `docs/**/*.md`, `knowledge/**/*.md`, and `.agents/skills/factkeep-change/**/*.md`; excludes `knowledge/templates/` and `knowledge/schemas/`. Checks both `](...)` relative targets (minus `#fragment`, `%20` decoded; ignores `://` and `mailto:`) and `[[wikilinks]]` against knowledge file stems/relative names; fenced and inline code are stripped. | **All** files under `docs/research/remote-dev/`, including `raw/*.md`, are link-checked as soon as they exist on disk, even untracked. Every relative Markdown link must resolve from the file's folder, and every `[[...]]` must match a knowledge note. Inline code and fenced blocks are ignored. `.agents/skills/remote-dev/SKILL.md`, `.claude/skills/**`, and `scripts/remote/README.md` are **not** scanned by this rule (only `factkeep-change` under `.agents/skills` is). |
| `private` | `notes::private_paths` (`xtask/src/notes.rs:310`): walks the whole repo on disk except `target`, `node_modules`, `.git`, `.claude/worktrees`; reads every regular file (tracked, untracked and ignored) and flags lines containing the macOS or Linux home-folder prefix. Symlinks are skipped by the directory walk. | Docs, raw notes, scripts and skill files must never contain a literal home-folder path, including the remote machine's. Build a guard test like `scripts/migration/tests/test_private_literals.py`: keep the needles runtime-built so the test file itself stays clean. `.pyc` bytecode embeds absolute source paths (hence `sys.dont_write_bytecode`). A `.claude/skills/remote-dev` symlink is not followed; a real copied skill file is scanned. Known current failures from generated files (`.claude/chrome-canvas/`, `.claude/pilot-canvas/`, `.pnpm-store/`) also show why ignored/generated material must not be synced into a checkout that should verify. |
| `constitution` | `AGENTS.md` ≤100 lines; `CLAUDE.md` exactly `@AGENTS.md` | Any AGENTS.md pointer must fit the 24-line headroom; do not add detail there. |
| `notes`, `evidence`, `index` | Only `knowledge/{claims,decisions,lessons,questions}`, archived `verification.md`, and `knowledge/00 Index.md` | Unaffected unless a decision/lesson is added; then front matter, required sections and `cargo xtask index` apply. |
| `scenarios` | Living and open-change specs vs `/// Scenario:` markers in `crates/**/*.rs` and web tests | Unaffected unless specs are edited. |
| `boundaries`, `purity`, `routes`, `page links`, `web`, `web words`, `packages` | Rust imports, routes, web package list/lock, etc. | Unaffected unless crates, routes or `web/` change. |
| `app::compare` | Needs `web/node_modules/.bin/vite`; fails locally with "run `pnpm install`" when absent; when `CI` is set and web packages are absent it prints that the app was not compared and that this is **NOT a pass**, then returns Ok | On a remote dev box: full `pnpm install` makes this run (`tsc` twice, `vitest`, `vite build`, compare with `crates/review/built`); CI-mode install of only `factkeep-dev-tools` skips it. `crates/review/built/` is tracked, generated by `cargo xtask app`, and marked generated in `.gitattributes`. |
| `tests` | `cargo test --workspace --locked` | Browser-walk tests are `#[ignore = "it needs a browser"]`; Node demo test is `#[ignore = "it needs Node"]`. A few tests call `sh`, `bash`, `find`, `ps`, `kill`, `mkfifo`, `script`, and optionally `sqlite3`; the `sqlite3` one prints "skipped: there is no sqlite3 here" and returns if absent. |
| `specs` | `node_modules/.bin/openspec validate --all --strict --no-interactive` | Requires `pnpm install --frozen-lockfile` at least for `factkeep-dev-tools`; unaffected by new docs/skill/scripts. |

Consequences:

- A new skill gets **no format or symlink check** from `cargo xtask verify`. The `remote-dev`
  `SKILL.md` front matter, the `.claude/skills/remote-dev` symlink target and the skill's own
  links are review-only unless a new xtask check is added. The pending migration deliberately
  added no new check; suggest an owner-gated follow-up instead of smuggling one in.
- Python tooling gets no check in `verify`; its tests must be run explicitly
  (`python3 -m unittest discover -s scripts/remote/tests`). Bytecode and home-path literals are
  still caught by `private`.
- `scripts/remote/README.md` and skill links are not checked by `links`; keep them valid by
  review or extend `documents()` later.

How to pass:

1. Write docs/skill/README with only resolvable relative links and no home-folder literals.
2. Do not touch `AGENTS.md`, `knowledge/` or `web/` unless the owner accepts that part; if a
   decision note is added, satisfy `notes`, run `cargo xtask index`, and keep `knowledge/00 Index.md`
   in the commit.
3. Use scoped `git add -- <paths>`; never `git add -A` (see secrets).
4. Run `cargo xtask verify` on a machine with room (the remote box once bootstrapped; the local
   disk has ~5.7 GiB free and builds can need tens of GB) and paste its output as AGENTS.md
   requires. On the remote, either install full web dependencies to run `app::compare`, or use
   the CI-style `pnpm install --frozen-lockfile --filter factkeep-dev-tools` with `CI=1` and
   state that the app compare was skipped (matching the GitHub gate, which prints "NOT a pass").

## 3. Patterns to reuse from `scripts/migration/`

The migration tool is the template for a repo-run Python tool. Evidence in
`scripts/migration/README.md`, `migrate.py`, `factkeep_migrate/*.py`, `tests/`.

| Pattern | Detail | Reuse for `scripts/remote` |
| --- | --- | --- |
| Entry and package | `migrate.py` sets `sys.dont_write_bytecode = True` before importing `factkeep_migrate`; `cli.py` builds `argparse` subcommands; `main(argv, repo_root, stdout, stderr)` is testable | Same shape: `remote.py` + `factkeep_remote/{cli,common,...}.py`; root from script location (`Path(__file__).resolve().parents[2]`), runnable from any cwd |
| Python | 3.9+, standard library only, no third-party packages; `from __future__ import annotations`; tests are `unittest` (2482 lines across 11 files), no pytest dependency | Remote has `python3` on Ubuntu 24.04; local is 3.14.8; keep stdlib only so no venv/network is needed |
| Dry run is the default | Every mutating command prints a plan and writes nothing unless `--apply`; dry runs never call cargo; `all --apply` runs preflight, docs, optional verify gate, destructive phases, structural verify | Make `bootstrap`, `sync`, `push`, cleanup, etc. read-only by default with `--apply`; reuse the ordering "verify gate before destructive steps" |
| No shell | `subprocess.run(["git", "-C", str(repo), *args])`, `shell=True` never used; paths with spaces handled; errors say what failed and what to do next | For SSH, pass argv to `ssh` (no shell interpolation); validate host/machine-ID strings; same error style |
| Safety helpers | `git()`/`git_text()`/`git_z()`/`git_ok()`, `parse_status_z`, `git_state` (merge/rebase/cherry-pick/revert/bisect detection), `parse_worktree_porcelain`, `is_git_worktree_checkout`, `is_under`, `lexy_exist`, atomic writes, outside-repo archive resolution, name collision handling | Reuse or copy these for sync/dirty-tree/bootstrap checks; the pending migration README says the code is unreviewed/untracked today, so either factor shared helpers or duplicate small ones deliberately |
| Reports and exit codes | Human text by default, `--json` one document; 0 success, 1 blockers/failure, 2 argparse; reports to stdout, errors to stderr; deterministic sorted output | Same contract; useful for DSH/Claude tool calls (bounded output) |
| Idempotency and failure | Re-running `docs` is safe; skip already-done items; stop at first failure; report what was done and what remains; no automatic rollback; backups verified before removal; archive outside repo; never commits/pushes/deletes branches | Same for bootstrap/sync: preflight, stop on first failure, never auto-destroy; archive or bundle before destructive actions |
| Bytecode and private literals | `scripts/migration/.gitignore` has `__pycache__/` and `*.pyc`; `migrate.py` disables bytecode; `tests/support.py` removes caches on exit; `test_private_literals.py` builds forbidden needles at runtime and checks every file under `scripts/migration/` | Copy all three layers; otherwise `cargo xtask check` fails `private` on `.pyc` files |
| Tests | Fresh `TemporaryDirectory` (including spaces in paths), real `git init` repos with configured user, fake `cargo` on `PATH`, never the real repo, never cargo/network | Do the same with a fake `ssh`/fake `git` remote; test dry-run no-writes, idempotency, dirty-tree refusal, identity mismatch, JSON shape |

`pnpm`/OpenSpec: `pnpm install --frozen-lockfile --filter factkeep-dev-tools` is enough for
`cargo xtask verify`'s spec step; `packageManager` is `pnpm@12.28.0`; `pnpm-workspace.yaml` holds
supply-chain rules checked by `web::packages`. Do not run `openspec init` (lesson
`L-openspec-init-writes-to-home`: use `skillsScope: project`, keep skills committed in
`.agents/skills`).

## 4. Secrets and ignored files

### `.env`

- Contains one line, `DEEPSEEK_API_KEY` (value not reproduced).
- **Ignored only by the machine's global gitignore** (`core.excludesfile` points at a global
  file whose `.env` pattern matches); it is **not** in the repo `.gitignore`, and not tracked.
  `git check-ignore -v .env` names the global file, not `.gitignore`.
- No repo code or doc reads `.env`: no `dotenv` dependency in `Cargo.toml`/`Cargo.lock`, and grep
  across `crates/`, `xtask/`, `scripts/`, `evals/`, `kits/`, `mobile/harness/` found no
  `DEEPSEEK_API_KEY`/dotenv reader. It is local tooling state, not a runtime requirement.
- Therefore: do not sync it, do not document its value, do not copy it into a shared remote
  checkout. Provision remote agent credentials separately (owner-controlled, file mode 600,
  outside the repo, remote home). On any machine without the global gitignore `.env` appears as
  an ordinary untracked file; on any machine `git clean -fdx` deletes it (and `git clean -fd`
  deletes it where it is not ignored), and `git add -A` would stage it.

### Other files that must not be synced or exposed

| Path | Rule | Risk |
| --- | --- | --- |
| `.env` | global gitignore only; untracked | key; see above |
| `.claude/pilot-canvas/researcher.key`, `.claude/pilot-canvas/ana.key` | untracked and **not ignored** (repo or global; `git check-ignore` prints nothing) | plaintext keys; `git add -A` / whole-tree copy would include them |
| `.claude/pilot-canvas/` | untracked; only `*.log` matched globally | logs, scripts, home-folder paths (known `private` check failures) |
| `.claude/chrome-canvas/` | untracked; logs matched only by global `*.log`; ~169 MB | generated Chrome profile: cookies, session storage, home-folder paths; do not archive as documentation |
| `.claude/settings.local.json` | ignored by repo `.gitignore` and global `**/.claude/settings.local.json` | Claude Code plugin config; `docs/your-agent.md` says it holds the machine's path — never share |
| `.claude/worktrees/` | ignored by repo `.gitignore` and `.git/info/exclude`; 11 GB | other agents' dirty worktrees; each `.git` file names its home; never sync, never prune outside the approved migration |
| `.pnpm-store/` | untracked, **not ignored**; ~466 MB | generated package store with home-folder paths; known `private` failure |
| `mobile/out/` | ignored by repo `.gitignore`; 335 MB evidence | historical evidence, not canonical docs; don't sync unless owner asks |
| `mobile/android/mvp/keystore.properties` | ignored by repo `.gitignore` | Android signing passwords |
| `mobile/android/mvp/local.properties` | ignored by `mobile/android/mvp/.gitignore` | SDK path of the lab machine |
| Android upload keystore / Play / Apple keys | outside repo per `mobile/android/mvp/RELEASE.md` | never commit; remote Android release work needs them provisioned separately |
| `mobile-port` lab key (`FACTKEEP_KEY` in a `/tmp` file on the lab machine, per the skill) | not in repo | do not copy to remote or into docs |
| `target/`, `mobile/*/target`, `mobile/uniffi/target/cargo-home`, `node_modules/`, `mobile/harness/node_modules/` | repo-local and/or global ignore | build caches; rebuild remotely; do not rsync |

Also note the repo relies on the **global** gitignore for `.env`, `.env.local`, `*.pem`, `*.log`,
`node_modules/`, `__pycache__/`, `dist/`, `build/`, `target/`, `**/.claude/settings.local.json`
and `.claude/.cc-writes/`; the repo `.gitignore` itself covers only `/target`, `node_modules`,
mobile build paths, mobile keystore/local properties, `.DS_Store`, `.obsidian/workspace*`,
`.claude/settings.local.json`, and `/.claude/worktrees`. A fresh remote clone or contributor
without that global file can see different untracked sets. The bootstrap should not rely on
global ignores: use explicit exclusions, and consider proposing (owner-gated) repo ignore
entries for `.env`, `.claude/pilot-canvas/` and `.claude/chrome-canvas/` as a follow-up.

Tracked files checked with `git ls-files`: no `.env`, `.pem`, keystore or key file is tracked;
`web/design/secret.tsx` is product UI, not a secret. No secrets were found printed in docs.
`AGENTS.md` rule 4 also forbids client names and private numbers in the repo; remote hostnames,
account names and topology belong in untracked local config.

## 5. Git, worktree and dirty-state topology, and what it means for sync

- **Current line:** local `add-past-views` = `origin/add-past-views` = `9d4ae117` (pushed, 0
  ahead). It diverged from `origin/main`: `origin/main` has 557 commits not in HEAD; HEAD has 3
  not in `origin/main`; local `main` is 2311 behind. A fresh remote clone of `main` is therefore
  **not** the tree the laptop is working on. Checkout `add-past-views` explicitly at the same
  SHA, or push a feature branch with the owner's word.
- **Most local branches are not on GitHub:** 211 local branches, only 5 with upstreams; 193
  commits reachable from no remote; 32 branches unmerged to `origin/main`.
- **Worktrees:** 45 entries. 40 internal under `.claude/worktrees/` (11 GB; 6 dirty:
  `add-canvas` 339 status entries, `add-canvas-pilot` 282, detached `agent-a136acbd0c2b9c713` 4,
  `frame-people-can-use-736106` 16, `kinds-of-pages-51e19e` 7, `use-by-keyboard` 1). External:
  `../factkeep-0.5` is a linked worktree on `release/0.5` (~271 MB; active release line), plus 3
  missing prunable `/tmp/.../scratchpad/*` entries whose directories are gone. Branch refs stay
  in the shared repository; nothing about those refs travels through a fresh GitHub clone.
- **Dirty main tree:** 62 tracked deletions + 62 untracked files in `crates/review/built/`
  (generated by `cargo xtask app`; tracked and marked generated in `.gitattributes`), 7 modified
  tracked files (`evals/speed/README.md`, `knowledge/00 Index.md`, `knowledge/Foundation.md`,
  `knowledge/Vision.md`, `web/app/app.tsx`, `web/app/rest/index.tsx`, and the new
  `crates/review/built/list.rs`), and large untracked canonical work: whole `desktop/` and
  `space/` trees, `scripts/migration/`, `docs/plans/`, `docs/research/*`, `knowledge/changes/*`,
  2 decisions. Tracked counts: `desktop` 0, `scripts` 0, `space` 0, `docs` 107, `knowledge` 687,
  `mobile` 312, `crates` 892, `.agents` 15, `.claude` 9.
- **Sync implications:**
  1. A remote clone via GitHub gets only pushed commits. It would not have the untracked
     canonical work, the 193 local-only commits, or the dirty tracked state. Any git-based sync
     design must choose per artifact: commit+push a scoped branch (owner's word required by
     AGENTS.md rule 6), transfer a git bundle/patch for unpushed state, or leave it out. Never
     rsync the whole checkout: `.env`, pilot keys, `.pnpm-store`, Chrome profile, `target/`,
     `node_modules/`, `.claude/worktrees` and `mobile/out` would travel.
  2. The pending migration's preconditions require untracked canonical work (including
     `docs/plans/`, `space/`, `scripts/migration/`, the two decisions and two changes) to be
     committed first; `preflight` blocks untracked files under `docs/`, `knowledge/`, `space/`
     and `scripts/migration/`. Adding `docs/research/remote-dev/` and a skill before that
     increases that untracked set, so commit the remote-dev proposal/tool as part of (or
     before) the preparation commit, using scoped adds. The migration also expects the 40
     internal worktrees and 6 dirty ones to be handled by its own dry-run/apply flow: the
     remote-dev tool should not prune or remove worktrees in this repository without the
     owner; leave that to the migration runbook.
  3. Never use `git clean -fdx` or `git clean -fd` on the laptop or a shared remote checkout:
     untracked canonical work and `.env`/pilot keys are within reach, and other agents' work
     lives in untracked files. Never rewrite history (no force-push, squash or rebase) — the
     migration runbook states this as a non-goal and AGENTS.md requires the owner's word for
     pushes.
  4. Branch protection intent already exists: `docs/releasing.md` says to add a ruleset for
     `main` requiring `verify`, `windows` and `dependencies`, and a tag ruleset for the owner.
     The proposal should assume pushes go to a feature branch, never directly to `main`, and
     that CI `verify` is the gate.
  5. On a shared remote checkout, use a worktree/branch per task and a lock/ownership rule so
     two agents do not edit the same checkout; sync (fetch/merge or fast-forward) before
     editing, and push/transfer back before the remote is discarded. `knowledge/Team.md`
     already expects makers in their own worktree and branch, and the lead merges.

## 6. `cargo xtask verify` on Linux vs macOS

**Proven by CI:** `.github/workflows/verify.yml` runs `cargo xtask verify` on
`ubuntu-latest` and `macos-latest` (20 min timeout), with Node 24 and
`pnpm install --frozen-lockfile --filter factkeep-dev-tools`; the `windows` job runs only
`cargo test --workspace --locked --no-fail-fast` because Git checks out the `openspec` symlink as
a plain file (CONTRIBUTING says use WSL for the full check on Windows); `dependencies` runs
`cargo deny --locked check` on Ubuntu.

**On a Linux remote (Ubuntu 24.04) the main gate is feasible** once these exist:

- Rust 1.99.0 via rustup (from `rust-toolchain.toml`, with `clippy` and `rustfmt` components),
  user-space install if sudo is unavailable (remote audit: no cargo/rustc yet, sudo needs a
  password).
- Node 24 on `PATH` (the remote audit reports Node v18 on `/usr/bin` and nvm v24 available;
  `verify`/`openspec`/Vite need the Node 24 runtime). `pnpm` 12.28.0 is the `packageManager`
  pin; the audit reports 12.8.1 on the box — verify this mismatch during bootstrap.
- `pnpm install --frozen-lockfile`. At minimum filter `factkeep-dev-tools` so
  `node_modules/.bin/openspec` exists; full install also installs `web/` so `app::compare` runs.
  In CI, `web` packages are deliberately not downloaded ("the owner has not allowed" them in
  that system yet), so `app::compare` prints that it did not compare and "NOT a pass" when `CI`
  is set. A remote that installs `web` packages should know that policy; otherwise run in the
  CI-equivalent mode and report the skip.
- Native build prerequisites: `Cargo.toml` uses `rusqlite` with `bundled` (C compiler) and
  `rustls`/`aws-lc-rs`/`aws-lc-sys`, whose lock dependencies include `cc`, `cmake`, `pkg-config`,
  `dunce`; so `build-essential`/`gcc`, `cmake` and `pkg-config` are the likely Linux needs in
  addition to Rust. The Rust tests also call `sh`, `bash`, `find`, `ps`, `kill`, `mkfifo`,
  `script` (util-linux; `review.rs` uses its Linux `-qefc` form) and optionally `sqlite3`
  (self-skipping). Git must be installed and on `PATH`; tests configure their own git identity.
- No Xcode, Android SDK or browser is needed for `verify`: browser-walk tests are ignored, and a
  manual browser walk needs Chrome/Chromium/Edge only when invoked explicitly
  (`cargo test --release -p factkeep --test server walk:: -- --ignored ...`, `docs/releasing.md`).
- Disk: AGENTS.md warns `target/` can reach tens of GB; plus `node_modules` (~419 MB locally),
  pnpm store (~466 MB), `.git` (~232 MB). The audit reports ~74 GB free on the remote, enough
  for the main workspace but shared with other users; add a free-space guard and clean only
  build caches (`cargo clean`; never sources, `mobile/out` or other sessions' files).
- First build time: CI allows 20 minutes for verify on a warm/cached runner; expect a cold
  remote build to take longer (download crates + compile `aws-lc-sys`/SQLite + Rust workspace).
  The GPU-free 6-core box should handle it; measure during bootstrap and record it.

**Not covered by `cargo xtask verify` / macOS-only:**

- `mobile/` are separate workspaces (`mobile/core`, `mobile/live`, `mobile/uniffi`), not members
  of the root workspace; `.github/workflows/mobile.yml` runs Rust core/live/UniFFI tests and
  Android JVM tests on Ubuntu, and the SwiftUI host build on `macos-latest`. The `mobile-port`
  lab needs macOS `swiftc`, Chrome, and a bundled Python with Pillow/numpy; `mobile/out` is
  gitignored evidence. iOS/SwiftUI build needs a Mac; Android release signing needs the owner's
  keystore/local properties provisioned separately.
- `desktop/` is its own workspace (Tauri trial, macOS target); the desktop evaluation says
  `cargo xtask verify` with `desktop/` was NOT RUN and Windows/Linux decisions are not started.
- Factkeep as a product has only been used on macOS (`README.md` line 138, `docs/limits.md`
  line 233); CI verifies Linux, but a Linux dev box should not be presented as proof the product
  works on Linux. DeepAgent/`dsh` runner agents behind Factkeep's wall are macOS-only today
  (`docs/limits.md` line 190, `D-the-wall-is-ours`, no Docker).
- A manual browser walk (`walk::`) and real-browser mobile captures are not part of `verify`.

## 7. Existing decisions, specs and rules the proposal must respect or cite

No decision, spec or lesson in `knowledge/` or `docs/` is specifically about a remote development
machine, SSH dev box or developer-machine protocol (grep across `knowledge/decisions`,
`knowledge/specs`, `knowledge/lessons`, `knowledge/questions`, `knowledge/claims`, `docs/`).
The proposal introduces a new topic, so it does not contradict an existing note; but it must
respect these:

| Source | What it requires |
| --- | --- |
| [AGENTS.md](../../../../AGENTS.md) | Never push, publish a package or open a PR without the owner's word (rule 6); never weaken a check/scenario/protected section (rule 5); no client names, private numbers or home folder paths in the repo (rule 4); run `cargo xtask verify` and paste output before done; disk rule; proposal never starts implementation; one home per fact; rules a check cannot hold include: add a crate/trait/setting only when a second real use needs it, errors say what is wrong and what to do next, mark a shortcut `not a precedent` with the reason, when corrected change a check/tool/skill step or write a lesson, run OpenSpec as `pnpm exec openspec`. |
| `knowledge/Team.md` | Project built by Claude sessions in roles (Owner, Lead, Makers, Checker, Reviewers); makers work in their own worktree and branch; "Sharing one computer": keep each PID and stop only by it (never `pkill`/`killall`/a pattern), make your own scratch folder with `mktemp -d` and never write into an existing one, report breakage at once with the time. Extend wording to agents other than Claude if the protocol is adopted for both. |
| `knowledge/METHOD.md`, `L-stop-only-your-own-programs` | Learning loop: correction → open lesson → change check, tool or skill step in that order → absorbed with `## Step changed`; at most 20 open lessons. |
| `D-rust-core` | Rust 1.99.0 pinned, edition 2024; repository checks are a Rust `xtask`, so contributors need no extra task runner. Supports Python script outside xtask for an operator tool, not a new task runner. |
| `D-small-core-many-outside` | `cargo xtask verify` is the bar for people and agents; a change in a promise goes through a proposal in `knowledge/changes`; owner decides in writing; silence is not a yes. |
| `D-agent-teams-on-one-server` | Agents share one Factkeep server and need only a key; a workspace is one store with its files and keys; on an agent's computer, the workspace is the folder that holds a pulled task; the server listens on this computer only unless behind a TLS proxy. Do not conflate a remote **development** box with a Factkeep server or an agent workspace. |
| `D-a-runner-does-the-work`, `D-scripts-in-a-box` | The server and ledger start nothing; only a runner on a computer where someone turned it on runs bundle tools; code runs only with two words. |
| `D-the-wall-is-ours`, `docs/limits.md` | The Factkeep runner's wall is macOS `sandbox-exec`; no Docker; DeepAgent runs only on a Mac. A shared SSH box is not a wall; the remote-dev protocol must not rely on Factkeep's runner sandbox. |
| `D-a-space-is-a-folder-first`, `space/README.md` | One project space at `space/`; agent runtimes are generated outside Git (so DSH uses them as project root) and link to `knowledge/`/`docs/`; canonical `space/` holds real files and no symlinks. |
| `D-openspec-inside-the-vault`, `L-openspec-init-writes-to-home` | OpenSpec 2.4.2 root is `knowledge/` via `openspec` symlink; `skillsScope: project`, skills committed in `.agents/skills`; do not run `openspec init` in a way that installs skills in a home folder; Windows needs WSL for the symlink. |
| `docs/releasing.md`, `CONTRIBUTING.md`, `README.md` | Only the owner releases; ruleset for `main` requires `verify`, `windows`, `dependencies`; CI runs verify on Linux and macOS, tests on Windows; contributor setup is rustup, Node 24, pnpm 12, `pnpm install`, `cargo xtask verify`; README notes Factkeep has been used only on macOS. |
| `docs/research/repo-migration/README.md`, `baseline.md` | Pending migration is prepared, not run; non-goals: no history rewrite (no branch deletion, force-push, squash, rebase), never commits/pushes, do not delete unbacked work, archive before removal, keep branch refs, no new xtask check or AGENTS rule in that migration, worktrees are temporary. Coordinate commits/preconditions. |
| `docs/research/space-as-code/space-location-ux.md` finding 2 | DSH takes the nearest `.git` root as project root; an agent runtime inside a space or product repo can load the repo root's skills instead of the agent's; runtime workspaces should sit outside Git unless the harness sets the working directory and injects handbook/skills. |
| `docs/research/mobile/desktop-shell-evaluation.md` | Desktop Part 2 (including `cargo xtask verify` desktop checks, `docs/desktop.md`) is open and owner-gated; Windows/Linux desktop decisions not started. |
| `AGENTS.md` protected rules 1–3 | Product rules (account isolation, versions, past views) are not touched by dev tooling, but the proposal must state it adds no data path that violates them; remote tooling never edits the store. |

## 8. Skill discovery: DSH and Claude Code

### DSH

The running installation reports 0.4.0-rc.2. Its installed documentation
(`docs/subsystems/skills.md` inside the app bundle, read through the running runtime) states:

- The shipped local provider scans roots in rank order: `.dsh/skills` (100),
  `.agents/skills` (200), custom dirs (300), user `~/.dsh/skills` (400), user
  `~/.agents/skills` (500), bundled (600). **`.claude/skills` is not a DSH root.**
- The project root is the **nearest ancestor containing `.git`**; without one, the cwd. So a DSH
  session started anywhere in the main checkout, or in a linked worktree (whose root has a `.git`
  entry), loads that root's `.agents/skills`. This matches `space-location-ux.md` finding 2 and
  `space/README.md` ("runtime is outside Git so DSH treats it as the agent's project root").
- Accepted layout: bundle directory `<name>/SKILL.md` or flat `<name>.md`; **no recursive
  `**/SKILL.md` discovery**. Names are kebab-case (`^[a-z0-9]+(?:-[a-z0-9]+)*$`); front matter
  `name` and `description` feed the model-facing catalog (only name and description are shown
  until loaded). Omitted invocation keys default to model-invocable/user-invocable true; exact
  keys `disable-model-invocation` and `user-invocable` control that. Malformed candidates fail
  fast with `SKILL_INVALID_DEFINITION`, so a broken `SKILL.md` can disturb discovery for the
  project. The local provider watches existing roots and notices direct additions/removals.
- Evidence from this session: the available-skills catalog includes the project skills
  `factkeep-change`, `mobile-port` and `openspec*`, all under `.agents/skills`; `.dsh/skills`
  does not exist in this repo.

**What is needed for `remote-dev`:** only `.agents/skills/remote-dev/SKILL.md` (with
`name: remote-dev`, a routing `description`, and body content) committed in the repository.
DSH loads it in the main checkout and in every worktree once the directory exists; no install,
plugin or `.claude` entry is needed for DSH. Do not add a second root (`.dsh/skills`); keep the
one home. For a DSH runtime workspace generated outside Git (space agents), the runtime links
the product skills per `space/README.md`; if `remote-dev` must be available to such a runtime,
the runtime generator must link/copy it there too — that is outside this repo's tracked skill
home and should not create symlinks inside canonical `space/`.

### Claude Code

Local `claude` is 2.1.318, on `PATH` (installed under the user's local bin). The repository's
convention and docs:

- Project skills live under `.claude/skills/`. `docs/commands.md` line 716 says `factkeep init
  --skills` writes the skills into `.claude/skills` for Claude Code and `.agents/skills` for
  Codex; `docs/your-agent.md` describes the skills as agentskills.io format and says any agent
  program that reads that format can use them.
- Tracked `.claude/skills` entries: `factkeep-change`, `openspec`, `openspec-apply-change`,
  `openspec-archive-change`, `openspec-explore`, `openspec-propose`, `openspec-sync-specs`,
  `openspec-update-change` are symlinks to `../../.agents/skills/<name>` (git mode `120000`).
  `mobile-port` is a **real directory** with its own tracked `SKILL.md` (mode `100644`),
  byte-identical to `.agents/skills/mobile-port/SKILL.md`; both were added in the same commit
  (`a5949765`). No repo document explains the real copy; treat it as a manual duplicate/fallback,
  not the convention. The duplicate is a drift risk (two files to keep in step).
- `.agents/skills/.openspec-target` contains `claude own-files`. Installed OpenSpec 2.0's
  `shared-skill-target` implementation documents this marker: `.agents/skills/.openspec-target`
  lists the tools set up in the project, one id per line; `own-files` marks a tool OpenSpec gave
  files of its own (commands or links). So OpenSpec manages its own `.claude/skills` links; do
  not edit or delete that marker, and check `openspec update` behaviour before relying on it to
  preserve a hand-made link (the `remote-dev` link will be outside OpenSpec's own skill names;
  whether `openspec update` leaves it alone is not verified here).
- `packages/claude-code/` and `.claude-plugin/marketplace.json` are the **product** Claude Code
  plugin (user-facing `factkeep` skills and MCP), not the developer skill home. Do not add
  `remote-dev` there.

**What is needed for `remote-dev` in Claude Code:** create
`.claude/skills/remote-dev -> ../../.agents/skills/remote-dev` as a tracked symlink next to the
canonical `.agents/skills/remote-dev/SKILL.md`. Locally or in a remote Linux/macOS clone Git
recreates the link (`core.symlinks` default true); on Windows the full verify already needs WSL
because of the `openspec` symlink. Verify with
`git ls-files -s .claude/skills/remote-dev` (mode `120000`) and `readlink`. If some Claude Code
version refuses a symlinked skill directory, the `mobile-port` duplicate is the existing
fallback — but then add a guard (or a check) so the two copies cannot drift; prefer the symlink
first.

### Verification of skills and symlinks in `cargo xtask verify`

- No check validates skill front matter, kebab-case names, directory layout, or the existence/
  target of `.claude/skills` symlinks.
- `links` checks only `.agents/skills/factkeep-change/**/*.md` (not the new skill, not
  `.claude/skills`); `private` walks regular files and skips symlinked directories, so a symlink
  is not followed but the canonical `.agents/skills/remote-dev/SKILL.md` and any real file under
  `.claude/skills/mobile-port/` are scanned for home-folder paths.
- `AGENTS.md` and decisions state no symlink rule; the only tracked conventions are the symlinks
  above and the `openspec` symlink at the repo root.
- Optional owner-gated guard for a later change: an xtask check that `.claude/skills/remote-dev`
  is a symlink to `../../.agents/skills/remote-dev`, plus a `SKILL.md` front-matter/name check.
  Do not add it in the proposal alone; the pending migration explicitly deferred new checks.

### Running both agents from one checkout

Yes. Both read the same checkout and its instructions independently:

- Claude Code reads `CLAUDE.md` (which must remain exactly `@AGENTS.md`; the `constitution`
  check enforces it) and project skills under `.claude/skills`. Repo examples invoke it as
  `claude -p "..." --permission-mode acceptEdits --allowedTools ...` (`docs/agent-team.md`,
  `kits/agent-team/README.md`).
- DSH uses its own binary/profile; the repo's kit runs it as `dsh --profile acp` from the npm
  package pinned in `kits/dsh/dsh/package.json` (`@deepseek-ai/dsh` 0.4.0-rc.1). The running
  desktop is 0.4.0-rc.2 and has no `dsh` command on the laptop `PATH`; the remote audit reports
  `dsh`, `claude` and `codex` under the remote user's local bin. DSH loads `AGENTS.md` and
  `.agents/skills` from the nearest `.git` root.
- Each agent keeps its own state outside the repo (`~/.claude` and `.claude/settings.local.json`
  for Claude Code; DSH home/profile, `.dsh/sessions`, `.dsh/storages` for DSH). Nothing about
  those homes travels with git; the remote box needs its own agent installs and credentials.
- Ignored/untracked pieces that matter for sync:
  - `.claude/settings.local.json` — ignored; Claude Code plugin config with the local path;
    never sync, never commit; each machine writes its own if the plugin is installed.
  - `.claude/worktrees/` — ignored; Claude Code worktree storage, 11 GB of other agents' work;
    never sync; a remote Claude Code creates its own worktrees under its own checkout.
  - `.claude/chrome-canvas/`, `.claude/pilot-canvas/` — untracked generated/session material and
    keys; never sync.
  - `.dsh/` sessions/storages on a remote are remote-only; `.agents/skills` is tracked and does
    sync.
  - `.env` is not read by either the repo or agent discovery; provision remote agent auth
    separately.

### Agents other than DSH in AGENTS/decisions/docs

`AGENTS.md` names no agent program; `CLAUDE.md` only imports it. `knowledge/Team.md` says the
project is built by Claude sessions in roles, and `docs/README.md`/`docs/agent-team.md` describe
using Claude Code, Codex or another agent program (and `docs/your-agent.md` states the
agentskills.io format). Decisions `D-paste-first-manager-if-wanted` (Claude Code, Codex),
`D-agent-teams-on-one-server` (Claude Code sending a header key), `D-the-wall-is-ours` /
`D-a-runner-does-the-work` / `D-scripts-in-a-box` (DSH/DeepAgent as the product runner, macOS
wall, no Docker), and research notes explicitly consider Claude, Codex, Cursor and other MCP/CLI
agents. Nothing forbids using both Claude Code and DSH to build the repo; the Team page's
"Claude sessions" wording is the only place that would read as narrower than the new
requirement, and updating it (or adding a sentence that either Claude Code or DSH may be the
session) should be part of the proposal's owner decisions rather than an unrequested edit.

## 9. Guardrails to encode in the proposal

Git and sync:

- Never push, publish or open a PR without the owner's word (AGENTS.md rule 6); never push to
  `main`; branch protection/ruleset intent from `docs/releasing.md`.
- No force push, no history rewrite, no branch deletion, no squash/rebase of shared work (the
  migration runbook makes this explicit).
- No `git clean -fdx` or `git clean -fd`; no `git reset --hard`/`git checkout -- .` on a shared or
  dirty checkout; no `git add -A` (stage explicit paths only). `.env` is only globally ignored,
  pilot keys are not ignored, and untracked canonical work exists.
- Sync before editing remote work; never edit remote work directly without syncing it back;
  use one branch/worktree per task; stop on the first failed sync/verify; make bootstrap
  idempotent and dry-run by default with `--apply`; preflight checks identity, branch, dirty
  state, in-progress operations and disk.
- Verify the GitHub identity and account before any push/fetch: origin is HTTPS; the remote
  audit found two SSH identities there that authenticate as different GitHub accounts (see the
  remote audit for the exact key names, not repeated here). Set the identity per repository (for
  example a per-repo `core.sshCommand` or a Host alias) without changing global SSH/git config,
  and fail loudly on mismatch.
- Remote worktree/branch per task, separate checkout or tmux session per task; never remove
  another session's worktree/branch; archive or bundle before any destructive step; never
  auto-rollback.
- Keep machine registry, hostnames, account names, paths and SSH details outside the repo
  (untracked user config); tracked docs use stable IDs/placeholders only.
- Shared remote machine: stop only your own PIDs (never `pkill`/`killall`/a pattern); use your
  own `mktemp -d` scratch folder; report breakage immediately with the time; coordinate disk
  (check free space; clean only build caches with `cargo clean`, never sources, evidence or
  other users' files); respect existing user work/load; avoid cleaning sibling caches
  (`../factkeep-0.5/target` on the laptop) while builds run.

Secrets and ignored files:

- Never commit or sync `.env`, `.claude/pilot-canvas/*.key`, `.claude/chrome-canvas/`,
  `.claude/settings.local.json`, mobile `keystore.properties`/`local.properties`, keystores,
  upload keys, `FACTKEEP_KEY` or any key/token. Provide `.env`/credentials out of band with
  owner approval and file mode 600; prefer environment variables or files outside the repo;
  never paste secrets into docs, logs, tmux scrollback or agent output.
- Never sync `.pnpm-store/`, `target/`, `node_modules/`, `mobile/out/`, `.claude/worktrees/` or
  `mobile/**/target`; a whole-checkout rsync/tar is unsafe for this repo.
- Rely on explicit ignore rules, not the machine's global gitignore; the `private` check scans
  everything on disk (including ignored/untracked files), so caches and raw notes with home
  paths can fail verify even when git-ignored.

Tooling and checks:

- Run `cargo xtask verify` before calling work done and paste its output; state what did not
  run and why (AGENTS.md). Do not weaken checks or scenarios; ask the owner.
- If the remote runs CI-equivalent mode (no `web` packages, `CI=1`), say explicitly that
  `app::compare` was skipped and is "NOT a pass"; do not report it as a full pass.
- Keep Python bytecode disabled and caches cleaned; add the `.gitignore` and runtime-built
  private-literal guard test; keep scripts standard-library and dry-run by default; error
  messages say what is wrong and what to do next.
- Do not add new crates, traits, settings or xtask checks for one use; any new check or rule is
  an owner-gated follow-up, not part of this proposal. Mark any deliberate shortcut
  `not a precedent` where it stands, with the reason.
- Do not run `openspec init`; keep `pnpm exec openspec` and `knowledge/config.yaml`
  `skillsScope: project`; skills stay committed in `.agents/skills`.

Agents and skills:

- One canonical skill at `.agents/skills/remote-dev/SKILL.md`; Claude Code gets a tracked
  symlink at `.claude/skills/remote-dev -> ../../.agents/skills/remote-dev`; do not duplicate the
  body (mobile-port's duplicate is a drift risk, not a pattern to copy). Both agents discover it
  from a clone/worktree with no install.
- Skill front matter must keep `name: remote-dev` (kebab-case matching the folder) and a routing
  `description`; malformed front matter can fail DSH discovery for the project. Point to the
  protocol doc and CLI README; do not copy facts that have another home.
- Run agents with their cwd at the repo/worktree root so both use the right project root and
  skills; DSH inside a subfolder uses the nearest `.git` root, and a runtime inside `space/`
  loads the repo root's skills instead of the agent's (space research finding 2).
- Do not sync `.claude/settings.local.json`, `.claude/worktrees` or agent home dirs; remote
  agents authenticate and create their own state.
- A correction should change a check, a tool or a skill step, or become a lesson (METHOD.md);
  the remote-dev skill should carry the guardrails and the CLI should enforce the mechanical
  ones (identity, dirty tree, no force, no clean, disk, dry-run).

Proposal/process:

- Writing the proposal never starts implementation; the owner says when to go on. Keep the
  proposal in `docs/research/remote-dev/README.md`, status line (prepared/not run), goals/non-goals,
  preconditions/owner sign-off, command table, safety/rollback, open decisions.
- If a durable rule emerges, write a decision note and run `cargo xtask index`; if a product
  promise changes, follow `factkeep-change`; do not edit `knowledge/specs` by hand or archive
  without `cargo xtask archive`.
- Coordinate with the pending documentation migration: commit the proposal/tool/skill first,
  use scoped adds, do not run the migration's destructive phases or remove its worktrees as part
  of remote-dev.

## 10. Conflicts, risks and open questions

Conflicts/risks:

1. **Pending migration:** untracked files under `docs/`, `knowledge/`, `space/` and
   `scripts/migration/` block its `preflight`; the migration's inventory expects 40 worktrees and
   a fixed snapshot. Remote-dev files must be committed before the migration, and remote-dev
   worktree handling must not race the migration's dry-run/apply.
2. **Dirty local tree:** 62 tracked deletions + untracked generated files in `crates/review/built/`
   and 7 modified tracked files mean the remote cannot be made identical via a plain clone of
   the current branch unless the owner commits/pushes or the differences are deliberately
   regenerated (`cargo xtask app`) or excluded from scope.
3. **Local-only history and branches:** 193 commits on branches reachable from no remote and 32
   unmerged branches; only 5 branches have upstreams; `origin/main` is a different line from
   `add-past-views`. A remote clone of `main` would surprise; checkout the right branch/SHA.
4. **Local disk** (~5.7 GiB free) cannot hold a full verify build; the remote box is the
   intended build host, but it currently lacks Rust and sudo (per remote audit), and
   `aws-lc-sys`/`rusqlite` need a C compiler, cmake and pkg-config; the remote audit should
   confirm those exist or can be installed without sudo.
5. **Remote Node/pnpm versions:** Node v18 on `/usr/bin` vs required Node 24; pnpm 12.8.1 vs
   `packageManager` 12.28.0. Bootstrap must select/install the pinned versions and verify
   `openspec` runs.
6. **Policy on web packages:** CI deliberately does not download `web` packages ("owner has not
   allowed" them there); a remote full `pnpm install` would download them. Decide whether remote
   runs full (runs `app::compare` and catches the built-app mismatch) or CI-mode (skips and says
   so); record the owner's decision.
7. **Private information vs docs:** documenting remote host, SSH account and home path in
   tracked files violates AGENTS.md rule 4 and the `private` check (the remote HOME contains `@`
   and a home-like prefix); use IDs/placeholders and keep the registry untracked.
8. **DSH project root:** running DSH from a subfolder or a space runtime loads the nearest
   `.git` root's skills, not necessarily `remote-dev`; protocol must state the expected working
   directory or ensure the runtime links the skill.
9. **Generated `crates/review/built`:** if remote runs full verify, the tracked built files must
   match `web/`; after a merge `.gitattributes` says run `cargo xtask app` again. Exclude this
   churn from remote sync or regenerate deliberately.
10. **OpenSpec marker/update:** `.claude/skills` links for OpenSpec skills are owned by OpenSpec
    (`own-files`); whether `pnpm exec openspec update` preserves a hand-made `remote-dev` link
    was not tested. Keep `remote-dev` outside OpenSpec's names and verify before relying on it.
11. **Windows:** tracked symlinks need WSL for the full check; do not promise a native Windows
    workflow.

Open questions for the owner/lead:

- Is a durable decision note wanted (`knowledge/decisions/D-...`) for the remote-dev box/rule,
  or does the research runbook stay the only home until a second use?
- Should `AGENTS.md` get a one-line pointer to the `remote-dev` skill (76/100 lines used), or is
  `CONTRIBUTING.md`/README's dev section the better pointer? (Any AGENTS edit must keep
  `constitution` green.)
- Remote mode for `cargo xtask verify`: full `pnpm install` (runs `app::compare`) or CI-mode
  (`--filter factkeep-dev-tools` + `CI=1`, explicitly reporting the skipped compare)?
- Should the repo `.gitignore` be extended for `.env`, `.claude/pilot-canvas/` and
  `.claude/chrome-canvas/` (a tracked change; not done here)?
- Which local-only branches/worktrees, if any, move to the remote, and who handles the pending
  migration ordering? Does the remote get the untracked canonical work via a scoped commit/push
  (owner's word) or a transfer bundle?
- Does the tool need to run any Factkeep/runner code on the remote, or only git + cargo + agent
  CLIs? (This determines whether `.env`/keys are needed remotely at all; no repo code reads
  `.env` today.)
- Should the remote `dsh`/`claude` be installed by the bootstrap or assumed present? (Audit says
  present under the remote user's local bin; versions and profiles need checking.)
- Is the Team page ("Claude sessions") and `kits/agent-team` wording to be generalized to both
  Claude Code and DSH? No rule blocks it; it is an owner-visible wording decision.

## 11. Recommended integration sequence (concrete)

1. Owner reads the proposal and the raw audits; proposal lives at
   `docs/research/remote-dev/README.md` with links to `raw/`.
2. Land the skill and tool as a scoped commit on a feature branch (or the preparation commit for
   the migration): `scripts/remote/` (Python stdlib, dry-run default, tests + `.gitignore`),
   `.agents/skills/remote-dev/SKILL.md`, `.claude/skills/remote-dev` symlink, READMEs. Stage
   explicit paths only; never `git add -A`.
3. Run `python3 -m unittest discover -s scripts/remote/tests`; run `cargo xtask verify` on a
   machine with room (remote once bootstrapped) and paste output; if in CI-mode, say
   `app::compare` was skipped.
4. If the owner wants a durable rule: add the decision note (template, reverse section),
   `cargo xtask index`, and a one-line pointer in `AGENTS.md` or CONTRIBUTING; keep
   `CLAUDE.md` unchanged.
5. Remote bootstrap: read-only preflight first, verify GitHub identity, disk, Node/pnpm/Rust,
   native deps (cc/cmake/pkg-config), agent CLIs; dry-run then `--apply`; provision credentials
   out of band; never copy `.env` or `.claude` local state; record machine ID in untracked
   registry.
6. Run work on the remote in a branch/worktree; sync before/after; push only with the owner's
   word; never force, clean or rewrite. Review the final diff, run verify, and coordinate the
   pending migration's preconditions.

## 12. What this audit did not verify

- Any remote state (Rust/toolchain presence, cmake/pkg-config, agent versions, disk, identity):
  left to the remote audit; the quotes above are from the team brief.
- A real Claude Code skill listing from this checkout (no interactive Claude session was
  started; only the binary version and tracked files/symlinks were inspected).
- `pnpm exec openspec update` behaviour on hand-made `.claude/skills` links.
- An actual `cargo build` or `cargo xtask verify` on Linux (no build was run here; evidence is
  the xtask sources and CI configuration).
- Whether the remote `dsh` version matches the local desktop 0.4.0-rc.2 or the kit pin
  0.4.0-rc.1.
