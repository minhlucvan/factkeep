# Remote machine audit for a remote-development protocol

**1 Jan 2027 · read-only audit · raw input for `task-1`**

Scope: what the remote Linux box has, what `cargo xtask verify` and Rust + pnpm work would need
there, whether a user-space install is feasible, network reachability, agent runtimes, git/GitHub
identity behavior, clone feasibility, and session constraints. No remote package was installed, no
remote configuration or repository was changed, nothing was pushed or committed, and no private key,
token or `.env` content was printed. Temporary directories used under `/tmp` on the remote were
removed (verified absent afterwards).

**Privacy / redaction.** `AGENTS.md` Never #4 and the `private` check forbid client names, private
numbers and home-folder paths in this repository, so real machine names, accounts, hostnames, home
paths and key-file suffixes are not written here. Placeholders used below:

| Placeholder | Meaning |
| --- | --- |
| `REMOTE` | the SSH target (host alias) used for every command |
| `REMOTE_HOME` | the remote `$HOME`; it contains an `@`, so quote it in shell commands |
| `owner` | the public GitHub account that owns this repository (its real name is in `Cargo.toml`; shown as `owner` here) |
| `other-account` | the second GitHub account named by the remote default SSH config (redacted) |
| `id_gh` | the owner's personal GitHub key (`~/.ssh/id_gh`); authenticates as `owner` |
| `id_gh_other` | the key the remote default `~/.ssh/config` maps `github.com` to; authenticates as `other-account` |
| `third-account` | the account currently active in remote `gh auth` (not `owner`) |

The real SSH target, hostname, domains, paths and account suffixes belong in the untracked machine
registry outside the repository, not here.

---

## 0. Snapshot at audit time

| Item | Value |
| --- | --- |
| OS / kernel | Ubuntu 24.04.5 LTS, `Linux 7.0.0-44-generic ... x86_64` |
| CPU / RAM | 6 cores; 31 GiB RAM, 8.2 GiB used, 23 GiB available |
| Load | `1.95, 3.55, 2.16` at 18:03; `2.20, 2.76, 2.12` at 18:07 (6 cores) |
| Users / uptime | 4-5 `who` entries (desktop seat + tty + existing tmux + this audit); up 22 days |
| Root disk | `/dev/sda1 218G 134G 74G 65% /`; `/tmp` and `$HOME` are the same filesystem |
| Inodes | 14,589,952 total, 4,229,088 used (29%), 10,360,864 free |
| Swap / pressure | not measured; 23 GiB available RAM, load moderate |
| `sudo -n true` | `sudo: a password is required` (exit 1); account is in the `sudo` group |
| Home usage | `~/.local` 17 G, `~/.cache` 1.5 G, `~/.nvm` 1.4 G, `~/Projects` 34 G (one project 28 G) |
| `/tmp` usage | 27 G: 22 G in `/tmp/claude-<uid>`, ~2.5 G in go/pre-commit caches, rest loose files |
| Interactive workload | GNOME desktop, Chrome, `claude-desktop`, `claude`, root `mount.ntfs-3g` (~9.7% CPU sample) |
| Existing persistent session | tmux `dsh-web` (created 31 Dec 18:54, still alive >23 h), plus `~/.dsh/web-ssh.log` |

The box is the owner's live daily workstation as well as an SSH target; it is not an idle build farm.

---

## 1. Remote toolchain and what `cargo xtask verify` needs

### 1.1 Present / missing native tools

Probe: `for t in gcc cc g++ clang make cmake pkg-config perl python3 git ...; do command -v $t; done`

```
gcc  /usr/bin/gcc  (Ubuntu 13.3.0-6ubuntu2~24.04.2) 13.3.0     cc /usr/bin/cc, g++ present
make /usr/bin/make (GNU Make 4.3)                             cmake /usr/bin/cmake 3.28.3
pkg-config /usr/bin/pkg-config 1.8.1                          perl, python3 3.12.3
ar /usr/bin/ar, ranlib, ld, as all present                    git 2.43.0
clang MISSING        ninja MISSING        java present (javac MISSING, gradle MISSING, adb MISSING)
swift MISSING        xvfb-run MISSING     google-chrome /usr/bin/google-chrome
```

Installed packages: `build-essential 12.10ubuntu1`, `libc6-dev 2.39`, `pkg-config` present.
Missing development packages / headers: no `/usr/include/openssl/ssl.h`, no
`/usr/include/sqlite3.h`, no `openssl.pc` or `sqlite3.pc`; zlib headers are present.

### 1.2 Do those missing dev packages matter for this repo?

No, based on `Cargo.lock` (219 packages) and the workspace manifests:

- No `openssl-sys` or `native-tls` in `Cargo.lock`. `ureq` 3.6 uses `rustls` + `aws-lc-rs`;
  `aws-lc-rs` 1.20 / `aws-lc-sys` 0.48 is a bundled C build.
- `rusqlite` is configured with `features = ["bundled"]`; `libsqlite3-sys` 0.41 compiles SQLite
  from bundled C sources. No system SQLite library or headers are needed.
- `aws-lc-sys` 0.48's build script on Linux x86_64: pregenerated bindings exist for
  `linux-x86_64` (`aws-lc/generated-src/linux-x86_64`), so `is_bindgen_required()` is false and
  the script selects `CcBuilder` when its dependency check passes. `CcBuilder::check_dependencies`
  only rejects dynamic builds / OpenHarmony / the `ssl` feature; it needs `cc`, `ar`, etc., which
  are present. `cmake` (a build-dependency in the lock) is only a fallback; 3.28.3 is installed and
  `make` is present, so even the fallback does not need `ninja`.
- `ring` 0.17.14 also builds with `cc`.

So `gcc`, `make`, `cmake`, `pkg-config`, `ar/ranlib/ld/as`, `perl`, `python3` already cover the
native build. **No apt install is required for `cargo xtask verify`.** (`cmake`, `pkg-config`,
`perl`, `python3` are useful insurance, not currently missing.)

### 1.3 What `cargo xtask verify` runs

Read from `xtask/src/main.rs`, `xtask/src/app.rs`, `xtask/src/checks.rs`, `Cargo.toml`,
`rust-toolchain.toml`, `package.json`, `pnpm-workspace.yaml`:

1. `cargo fmt --all --check` — needs `rustfmt`.
2. `cargo clippy --quiet --workspace --all-targets --locked -- -D warnings` — needs `clippy`.
3. `run_checks` — 14 repository checks implemented in Rust (file scans; no external tools).
4. `app::compare` — needs `web/node_modules/.bin/tsc`, `.../vitest`, `.../vite` and `node`:
   runs `tsc --noEmit --project web`, `tsc --noEmit --project web/views`,
   `vitest run --root web`, `vite build web`, then packs with Node's `zlib`, then compares with
   `crates/review/built`.
   - If `web/node_modules/.bin/vite` is missing and `CI` is unset, verify **fails**: "the packages
     below `web` are not installed ... run `pnpm install`".
   - If `CI` is set, it prints "This is known here, and it is NOT a pass" and continues.
   - GitHub CI sets `CI=true` implicitly and installs only `--filter factkeep-dev-tools`, so CI
     skips the app comparison. A real local/remote `verify` needs the full `pnpm install` (web
     packages) to get a genuine app check.
5. `cargo test --quiet --workspace --locked`.
6. `node_modules/.bin/openspec validate --all --strict --no-interactive` — needs the
   `@fission-ai/openspec` 2.4.2 binary from `pnpm install --frozen-lockfile --filter factkeep-dev-tools`
   (the globally installed `openspec` 1.4.1 on the remote is a different version and is not used).

Rust requirements: `rust-toolchain.toml` pins `channel = "1.99.0"`, components `clippy` and
`rustfmt`; `Cargo.toml` sets `edition = "2024"`, `rust-version = "1.99"`. Local Mac has
`cargo 1.99.0`, `rustc 1.99.0`, matching. Remote has no `cargo`/`rustc`/`rustup` (a login shell
suggests the snap/apt packages; do not use those — they are too old and need sudo anyway).

Node version requirements from the installed package metadata (local `node_modules`):

| Package | Engines / requirement |
| --- | --- |
| `vite` 8.4.4 | `node: ^20.19.0 \|\| >=22.12.0` |
| `vitest` 5.1.2 | `node: ^22.12.0 \|\| ^24.0.0 \|\| >=26.0.0` |
| `typescript` 7.1.2 | `node: >=16.20.0` |
| `@fission-ai/openspec` 2.4.2 | `node: >=22.20.0` |
| `pnpm` 12.8.1 (remote) | `node: >=18.*` (pnpm itself runs on Node 18, its tools do not) |

So a genuine `cargo xtask verify` (with app + specs) needs **Node 22.23.3 or Node 24.24.0** on
`PATH`; Node 18.19.1 fails `vite`, `vitest` and `openspec`. Web tests use no browser/Playwright/
jsdom (grep found none), so Chrome/WebKit system libraries are **not** needed for verify. Chrome
is installed anyway; `xvfb-run` is not.

---

## 2. Network reachability, user-space install and disk headroom

All probes were read-only `curl -I` / `git ls-remote` / `curl -o /dev/null`; no proxy env vars.

```
https://sh.rustup.rs                                                     200  0.11 s
https://static.rust-lang.org/rustup/dist/x86_64-unknown-linux-gnu/rustup-init  200  0.18 s
https://static.rust-lang.org/dist/channel-rust-1.99.0.toml               200  0.27 s
https://index.crates.io/config.json                                      200  0.20 s  {"dl":"https://static.crates.io/crates","api":"https://crates.io"}
https://static.crates.io/crates/serde/serde-1.0.0.crate                  200  0.29 s
https://registry.npmjs.org/vite                                          200  0.12 s
https://registry.npmjs.org/@fission-ai%2fopenspec                        200  0.25 s
https://github.com/owner/factkeep                                   200  1.00 s
https://codeload.github.com/owner/factkeep/tar.gz/refs/heads/main  200  0.41 s
```

Bandwidth samples from the remote: 10 MB from Cloudflare in 0.41 s (≈24.2 MB/s, ≈193 Mbit/s);
npm tarball (608 KB) in 0.16 s (≈3.7 MB/s). Good enough for rustup, crates.io and npm.

**User-space install is feasible, without sudo.** `~/.cargo` and `~/.rustup` do not exist yet;
rustup-init and the pinned 1.99.0 channel are reachable; no system package is needed (section 1.2).
On the local Mac the equivalents `~/.cargo` (1.0 G) and `~/.rustup` (1.1 G) total ≈2.1 G. Disk has
74 G free and inodes are 29% used. A typical plan:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
  | sh -s -- -y --default-toolchain none --profile minimal --no-modify-path
export PATH="$REMOTE_HOME/.cargo/bin:$PATH"
cd "$REMOTE_HOME/Projects/factkeep"   # rust-toolchain.toml then installs 1.99.0 + clippy + rustfmt
cargo --version
```

`--no-modify-path` keeps the install from editing `~/.profile`/`~/.bashrc`; the caller exports
PATH explicitly. If PATH must persist for agents, that is a deliberate config change, not part of
this audit. (Not executed: audit was read-only.)

---

## 3. Agent runtimes, Node selector, DSH profile/config, sandbox

### 3.1 PATH differs by how the command is run

| Invocation | `node` | `pnpm` | `dsh` / `claude` / `codex` | notes |
| --- | --- | --- | --- | --- |
| non-interactive `ssh REMOTE 'cmd'` | `/usr/bin/node` v18.19.1 | not found | not found | PATH = `/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin:/usr/games:/usr/local/games:/snap/bin`; no `~/.local/bin`, no nvm |
| login shell `bash -lc 'cmd'` | `/usr/bin/node` v18.19.1 | `~/.local/bin/pnpm` 12.8.1 | `~/.local/bin/*` found | `~/.profile` adds `~/.local/bin`; nvm is loaded from `~/.bashrc`, which `bash -lc` does not read |
| interactive `bash -ic 'cmd'` | nvm default `v22.23.3` | 12.8.1 | found | also npm 10.9.9, global `openspec` 1.4.1; fnm multishell in PATH |

Absolute-path invocation over plain non-interactive SSH works for all three agents and for Node 24:

```
$HOME/.local/bin/dsh --version      -> 0.4.0-rc.2
$HOME/.local/bin/claude --version   -> 2.1.318 (Claude Code)
$HOME/.local/bin/codex --version    -> codex-cli 0.145.0
$HOME/.nvm/versions/node/v24.24.0/bin/node --version -> v24.24.0
```

`~/.local/bin/dsh` is a small shell wrapper: it sets `NODE_DIR="$HOME/.nvm/versions/node/v24.24.0"`
and runs `$NODE_DIR/bin/node $NODE_DIR/lib/node_modules/@deepseek-ai/dsh/lib/bin.js "$@"`. Because
it calls the node binary by absolute path, `dsh` works without PATH changes; do not copy the
wrapper's approach for `npm`/`pnpm`, whose scripts use `#!/usr/bin/env node` and pick up Node 18
unless PATH is prefixed (observed: running the nvm v24 `npm` with node 18 first on PATH printed a
"does not support Node.js v18.19.1" warning).

### 3.2 Node installations and the DSH daemon requirement

| Location | Version | Usable non-interactively? |
| --- | --- | --- |
| `/usr/bin/node` | v18.19.1 | yes, but fails vite/vitest/openspec |
| `$HOME/.nvm/versions/node/v22.23.3/bin/node` | v22.23.3 (nvm default) | yes, executable; satisfies all verify tooling |
| `$HOME/.nvm/versions/node/v24.24.0/bin/node` | v24.24.0 | yes, executable; satisfies verify and DSH |
| `$HOME/.local/share/fnm/node-versions/v22.14.0/.../node` | v22.14.0 | too old (openspec needs ≥22.20) |
| `$HOME/.local/share/fnm/node-versions/v24.16.0/.../node` | v24.16.0 | too old for DSH requirement |
| `$HOME/.local/share/fnm/node-versions/v24.21.0/.../node` | v24.21.0 | too old for DSH requirement (needs ^24.22.3) |

DSH's daemon requirement `^24.22.3 || >=26.13.1` is met by **exactly one installed Node**:

```
$HOME/.nvm/versions/node/v24.24.0/bin/node
```

It is executable over non-interactive SSH (verified `--version -> v24.24.0`); the actual `$HOME`
contains `@`, so always quote it. It is also what the existing `~/.local/bin/dsh` wrapper uses.
No Node ≥26 is installed.

For `cargo xtask verify` / pnpm work, prefix PATH with either nvm Node. Recommendation:

```sh
export PATH="$HOME/.nvm/versions/node/v24.24.0/bin:$HOME/.local/bin:$PATH"
# or v22.23.3; both satisfy vite/vitest/openspec; Node 18 on PATH does not.
```

pnpm specifics: `~/.local/bin/pnpm` is `exec node "$HOME/.cache/node/corepack/v1/pnpm/12.8.1/bin/pnpm.mjs" "$@"`
(actually a 59 MB native `pnpm-native` sits beside it); `pnpm 12.8.1` is installed, while the repo's
`package.json` says `packageManager: pnpm@12.28.0` and `pnpm-lock.yaml` pins
`packageManagerDependencies: pnpm 12.28.0` (header `lockfileVersion: '9.0'`). `corepack` is absent
on the remote; the local Mac has pnpm 12.28.0. `pnpm config get manage-package-manager-versions`
returned `undefined` (unset), registry is `https://registry.npmjs.org/`, store path is
`~/.local/share/pnpm/store/v11`. A real `pnpm install` was not run (would write the repo/home), so
whether 12.8.1 auto-manages/downloads 12.28.0 or merely warns is unverified; either way it needs
network, which works. Treat the version gap as low-risk-but-unverified, not as facts.

### 3.3 DSH configuration and profiles on the remote

- `DSH_HOME` is `~/.dsh` (exists, mode 700). No `~/.config/dsh`, `~/.cache/dsh`,
  `~/.local/share/dsh` or `~/.deepseek-harness`; `~/.cache/dsh` does **not** exist (`~/.dsh/cache`
  does). `~/.dsh` contains `profiles/`, `sessions/`, `cache/`, `dsh-runtimes/`, `state/`, and
  `.credentials.yaml` / `.env` (mode 600; not read, not printed).
- Profiles present: `web`, `headless`, `desktop`, `report`, plus a few project-named ones. Each
  has `cordis.yml`, `cordis.patch.yml`, `package.json`, `pnpm-workspace.yaml`; no `ssh` or
  `execution` mention was found in the profile YAML/JSON files.
- `dsh --help` documents `dsh headless "run the tests"` ("answer one task, print the result, and
  exit"), `dsh web`, `dsh tui --resume`, `--dump-config`, `--profile`. The `headless` profile
  directory exists. A new agent session was **not** started by this audit (would write
  `~/.dsh/sessions` and may consume a model call); the evidence for non-interactive/tmux use is
  the documented CLI plus the live session below.
- Live tmux session `dsh-web` (tmux 3.4, only session, 1 window) has been running since
  31 Dec 18:54: `~/.local/bin/dsh web --no-open` in another project checkout, redirected to
  `~/.dsh/web-ssh.log`; it serves a localhost URL (`127.0.0.1:3080`) with an access token. The
  token was redacted and is deliberately not reproduced. This proves remote DSH can run
  persistently over SSH via tmux; it is not a factkeep session.
- Installed package `@deepseek-ai/dsh` 0.4.0-rc.2 (Node 24.24.0 global). Its dependencies include
  `dsh-exec-host`, `dsh-exec-host-policy`, `dsh-exec-host-ssh`, `dsh-exec-host-ssh-config`,
  `dsh-client-ui-exec-host`, plus several `dsh-experimental-*-bundle` packages — i.e. the SSH
  Execution Host building blocks are installed, but are not enabled in the inspected profiles.
- `rg` is present at `/usr/bin/rg` (ripgrep 14.1.0). `~/.cache/dsh` absent (see above).

### 3.4 Sandbox prerequisites (`bwrap`, `unshare`)

```
/usr/bin/bwrap    bubblewrap 0.9.0
/usr/bin/unshare  unshare from util-linux 2.39.3
/proc/sys/kernel/apparmor_restrict_unprivileged_userns = 1
/proc/sys/kernel/unprivileged_userns_clone = 1
unshare --user --map-root-user true  -> unshare: write failed /proc/self/uid_map: Operation not permitted (exit 1)
bwrap --ro-bind / / --dev /dev --proc /proc true -> bwrap: setting up uid map: Permission denied (exit 1)
```

Both binaries exist, but unprivileged user namespaces are blocked by Ubuntu's AppArmor
restriction, so **bubblewrap cannot create a sandbox**. If the SSH Execution Host's
Read-Only / Workspace-Write modes rely on `bwrap`, they will fail on this box as-is; the fallback
is Full-Access mode, or an admin change (AppArmor profile for bwrap / sysctl
`kernel.apparmor_restrict_unprivileged_userns=0` + reload), which needs the sudo password. This
was a pure read-only probe; nothing was changed. `unshare` exists for other uses but user-namespace
unsharing is equally blocked.

---

## 4. Git / GitHub identity behavior

### 4.1 The two keys

Public key fingerprints only (values redacted; no private material; comments omitted where
they identify an org):

```
id_gh       4096 RSA  <redacted>   (owner's personal key)
id_gh_other 4096 RSA  <redacted>   (second account's key)
```

Cross-check against GitHub's public key API: `/users/owner/keys` listed the owner's public
key, and the second account's public keys listed its key; each fingerprint matched the
corresponding public key (values redacted). So `id_gh` belongs to `owner` and the key named by
the default config belongs to `other-account`.

Default remote `~/.ssh/config` (first `Host github.com` block, so it wins):

```
Host github.com
  HostName github.com
  User git
  IdentityFile ~/.ssh/id_gh_other
```

`ssh -G git@github.com` confirms: `user git`, `hostname github.com`, `identityfile ~/.ssh/id_gh_other`,
`identitiesonly no`, `serveraliveinterval 0`. `~/.ssh` also contains ~20 other key files; default
ssh with no agent tried only what was needed and succeeded.

### 4.2 What actually authenticates

| Scenario | Command | Result |
| --- | --- | --- |
| Fresh non-interactive SSH, no agent | `ssh -T git@github.com` | `Hi other-account! You've successfully authenticated, but GitHub does not provide shell access.` |
| Same, `git ls-remote` on `owner/factkeep` | `git ls-remote git@github.com:owner/factkeep.git HEAD refs/heads/main` | works (`bfc3dc26...`) because the repo is public; the SSH identity is `other-account` |
| Same bash: start agent, add `id_gh`, then default-config ssh | `eval "$(ssh-agent -s)" >/dev/null && ssh-add "$HOME/.ssh/id_gh" && ssh -T git@github.com` | `Identity added: $HOME/.ssh/id_gh`; `Hi owner! ...` — the agent key is offered before the config's `IdentityFile`, so even the default config authenticates as the owner |
| Same bash, `git ls-remote` with agent + default config | `git ls-remote git@github.com:owner/factkeep.git HEAD` | works (`bfc3dc26...`) |
| Fresh next SSH command | `echo "[$SSH_AUTH_SOCK]"; ssh-add -l; ssh -T git@github.com` | `[]`, `Could not open a connection to your authentication agent.`, `Hi other-account! ...` — the agent does **not** survive across SSH calls |
| Explicit key, no agent | `GIT_SSH_COMMAND="ssh -i $HOME/.ssh/id_gh -o IdentitiesOnly=yes" git ls-remote git@github.com:owner/factkeep.git HEAD` | works as `owner` |
| Write permission check, dry-run only | in a temp shallow clone: `GIT_SSH_COMMAND="ssh -i $HOME/.ssh/id_gh -o IdentitiesOnly=yes" git push --dry-run git@github.com:owner/factkeep.git HEAD:refs/heads/fk-audit-dryrun` | `To github.com:owner/factkeep.git` / ` * [new branch] HEAD -> fk-audit-dryrun`, exit 0; afterwards remote heads were still the same 4 (`add-past-views`, `main`, `release/0.3.0`, `release/0.4.0`) and no `fk-audit*` ref existed. `--dry-run` does not update the remote; no push was made. |

Also: the local Mac's ssh-agent currently reports `The agent has no identities.` and the remote's
`SSH_AUTH_SOCK` is empty in fresh non-interactive commands (the remote `~/.ssh/config` has
`ForwardAgent` unset and `ssh -G` shows `forwardagent no`). So "only `id_gh` in ssh-agent" is not
the default state here; it only holds inside one bash process that explicitly does
`eval "$(ssh-agent -s)"` + `ssh-add` (or if the caller sets up agent forwarding with `ssh -A`,
which would change the default-config outcome to the owner because agent keys take precedence).
The login shell also has no agent in practice: the non-interactive fresh command had
`SSH_AUTH_SOCK` empty.

### 4.3 Exact working push identity setup (without changing global config)

The robust, agentless setup is a per-repository `core.sshCommand` pointing at `id_gh` and turning
off default identity discovery, plus repository-local commit identity (the remote global identity
is not the repo's commit author):

```sh
cd "$REMOTE_HOME/Projects/factkeep"
git config core.sshCommand 'ssh -i "$HOME/.ssh/id_gh" -o IdentitiesOnly=yes -o BatchMode=yes'
git config user.name  '<repo commit author name>'   # e.g. the Factkeep Lead identity, not the remote global user
git config user.email '<repo commit author email>'
git remote set-url origin git@github.com:owner/factkeep.git
```

`core.sshCommand` is run by the shell, so `"$HOME/..."` expands correctly even though `$HOME`
contains `@`. Equivalent one-shot: `GIT_SSH_COMMAND='ssh -i "$HOME/.ssh/id_gh" -o IdentitiesOnly=yes' git ...`.
If a durable alias outside the repo is preferred instead of per-repo config, add to `~/.ssh/config`:

```
Host github.com-owner
  HostName github.com
  User git
  IdentityFile ~/.ssh/id_gh
  IdentitiesOnly yes
```

and use remote URL `git@github.com-owner:owner/factkeep.git`. A third option is
`ssh -F /dev/null -i "$HOME/.ssh/id_gh" -o IdentitiesOnly=yes` in `GIT_SSH_COMMAND`, which ignores
`~/.ssh/config` entirely (host key checking still uses the default `known_hosts`; note
`BatchMode=yes` would require the host to be known). With agent approach only:
`eval "$(ssh-agent -s)" >/dev/null && ssh-add "$HOME/.ssh/id_gh"` must be in the same shell as the
git command, and `kill "$SSH_AGENT_PID"` at the end; a fresh SSH/bash call loses it.

Git global state on the remote (read-only): `user.name` set to a personal name, `user.email` to a
work email (both differ from the repo's commit author "Factkeep Lead"), `init.defaultBranch main`,
`core.sshCommand` unset, no `url.*.insteadOf`, and HTTPS `github.com` credential helper is
`!/usr/bin/gh auth git-credential`. `gh auth status` shows two logged-in accounts, active account
is `third-account` (not `owner`); scopes include `repo` and `workflow`. HTTPS `git ls-remote`
works for public read, but an HTTPS push would use `third-account`'s token, which is not the repo
owner — so use SSH with `id_gh` (or deliberately switch `gh auth`). No tokens were printed.

---

## 5. Clone feasibility

Command (temp dir under `/tmp`, cleaned afterwards):

```
$ D=/tmp/fk-audit-$$; time git clone --quiet --depth 1 --branch main https://github.com/owner/factkeep.git "$D"
clone_elapsed=6.11 s
$ du -sh "$D" "$D/.git"   -> 111M total, .git part of it; git count-objects -vH: in-pack 4139, size-pack 36.19 MiB
$ git -C "$D" log -1 --format='%H %ad %s' --date=iso
bfc3dc267282699d0e8c49d0e41e5b38dcefa18c 2027-01-01 04:43:15 +0700 Keep the sync save race test to Unix, and say what Windows cannot do
$ git -C "$D" ls-files | wc -l   -> 3525
```

- Remote refs (`git ls-remote`): `main` `bfc3dc26`, `add-past-views` `9d4ae117`, `release/0.3.0`,
  `release/0.4.0` (4 heads; no tag probe in the heads-only call). `add-past-views` is the local
  checkout's branch and commit (`HEAD = 9d4ae117`).
- The local full `.git` is 232 MB (many branches/worktrees), so a full clone is in the same order
  (~0.2 GB); a shallow clone is 111 MB and took ~6 s over HTTPS (SSH with `id_gh` also works, per
  the dry-run and `ls-remote` probes).
- Local working tree currently has 148 `git status` entries (62 deleted + 62 untracked under
  `crates/review/built`, 7 other modified tracked files plus untracked docs), so a clean clone of
  the branch does **not** reproduce uncommitted local state. Any remote work must either start from
  pushed commits or copy the dirty files deliberately. Local HEAD (`add-past-views`) has 2884
  tracked files vs 3525 on `origin/main`; branch contents differ.
- Temp dir removed and verified absent (`ls -d /tmp/fk-audit*` → no such file).

Disk budget: 74 G free is ample for a shallow/full clone, ~2.1 G of rustup/cargo home, a few GB of
`target/` (AGENTS.md warns builds can grow to tens of GB when not cleaned), and pnpm store. Keep
`cargo clean`/cache hygiene in mind, especially since this is the owner's live box.

---

## 6. Session ergonomics, load and shared-machine constraints

- **Path/latency**: the SSH connection runs over the tailnet (`SSH_CONNECTION` on both ends showed
  tailnet addresses). From the remote, `tailscale ping` to the Mac returned
  `pong ... via DERP(<relay>) in 475 ms` and `in 101 ms`, with `direct connection not established`.
  Fresh `ssh ... true` commands took **0.95-1.14 s** each (5 runs: 1.14, 0.99, 0.95, 1.10, 1.11 s),
  so each new SSH command pays ~1 s of relay/handshake latency. A persistent interactive shell or
  tmux avoids that per-command cost.
- **Long-running commands**: `ssh ... 'sleep 20; echo long-ok'` returned `long-ok` after
  `elapsed=20.00 s` — no premature disconnect observed over 20 s. Very long idle disconnects were
  not tested. Remote `~/.ssh/config` has no `ServerAliveInterval` for github.com; remote `sshd_config`
  shows only `X11Forwarding yes` and `AcceptEnv LANG LC_*` overrides (no explicit `ClientAlive*`, so
  OpenSSH defaults: TCPKeepAlive on, ClientAliveInterval 0). Local `~/.ssh/config` has no alias or
  keepalive block for the target. Recommend `ServerAliveInterval 30`, `ServerAliveCountMax 4`
  (client-side, outside the repo) and tmux for long agent sessions.
- **Bandwidth**: ~24 MB/s from Cloudflare, ~3.7 MB/s npm tarball. Clone 6 s; crates downloads
  should be fast. No proxy env.
- **Shared/loaded**: load average 1.95-3.55 on 6 cores (23 GiB available RAM); the owner's desktop
  is logged in (GNOME, Chrome, Claude Desktop), `mount.ntfs-3g` was taking ~9.7% CPU at one sample,
  and tmux `dsh-web` has been running for >23 h in another project. Heavy `cargo`/`pnpm` builds will
  compete with interactive work; use nice/limited jobs, avoid killing other sessions, and do not
  touch `/tmp/claude-<uid>` (22 G) or `~/Projects` (34 G). Disk is currently 65% used / 74 G free,
  so cleanup is not required for setup; if ever needed, `/tmp` go/pre-commit caches (~2.5 G) and
  old caches are candidates but belong to the owner's work — ask first.
- **tmux**: version 3.4; one existing session `dsh-web` with pane pid 4093012, cwd another project.
  `tmux` is callable over non-interactive SSH. `TTY`-less `ssh` commands work; a full interactive
  agent UI would need `ssh -t` + tmux or the remote DSH web/headless modes.

---

## 7. Additional checks requested by the Lead (answers)

1. **DSH daemon Node path**: best and only qualifying absolute path is
   `$HOME/.nvm/versions/node/v24.24.0/bin/node` (actual home contains `@`, quote it). It is
   executable over non-interactive SSH; `--version` gives `v24.24.0`, satisfying
   `^24.22.3 || >=26.13.1`. nvm `v22.23.3` and fnm `v24.21.0`/`v24.16.0`/`v22.14.0` are too old;
   `/usr/bin/node` is v18.19.1.
2. **rg / `~/.cache/dsh`**: `/usr/bin/rg` is ripgrep 14.1.0 (`rg` on login PATH too). `~/.cache/dsh`
   does **not** exist; DSH's own cache lives under `~/.dsh/cache`.
3. **bwrap / unshare**: `/usr/bin/bwrap` 0.9.0 and `/usr/bin/unshare` 2.39.3 exist, but both fail
   (`bwrap: setting up uid map: Permission denied`; `unshare --user --map-root-user true`:
   `write failed /proc/self/uid_map: Operation not permitted`) because
   `kernel.apparmor_restrict_unprivileged_userns=1`. No unprivileged sandbox without admin/sudo.
4. **known_hosts / host key**: local `ssh-keygen -F <target> -l` → line 6, `ED25519
   <redacted>`; remote `ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub` → the same
   fingerprint (value redacted). The two matched (2 entries for the target in local
   known_hosts).
5. **id_gh agent probe**: in the same non-interactive bash,
   `eval "$(ssh-agent -s)" >/dev/null && ssh-add "$HOME/.ssh/id_gh" && git ls-remote
   git@github.com:owner/factkeep.git HEAD` works and authenticates as `owner` (plain
   `ssh -T git@github.com` then says `Hi owner!`); a fresh bash call has `SSH_AUTH_SOCK` empty,
   `ssh-add -l` fails, and default config authenticates as `other-account` (`Hi other-account!`).
   So `eval`+`ssh-add` works only inside the same shell process; for fresh non-interactive calls
   use `core.sshCommand`/`GIT_SSH_COMMAND` with `-i ~/.ssh/id_gh -o IdentitiesOnly=yes` (verified
   for `ls-remote` and `push --dry-run`).
6. **Remote DSH profile/config**: `~/.dsh` exists with profiles `web`, `headless`, `desktop`,
   `report` and project-specific ones; `headless` profile dir is present; `dsh --help` documents
   `dsh headless "run the tests"`. Existing tmux `dsh-web` runs `dsh web --no-open` in another
   project. No `~/.config/dsh` or `~/.cache/dsh`; no ssh/execution config found in profile YAML.

---

## Decision-relevant facts

1. Remote is Ubuntu 24.04.5 x86_64, 6 cores, 31 GiB RAM (23 GiB available), 74 G free on `/`,
   inodes 29% used; load 2-3.5; shared with the owner's live GNOME/Chrome/Claude Desktop session.
2. `sudo` needs a password (tested); the account is in the `sudo` group, so admin changes are
   possible only interactively or via a non-interactive rule — none were made.
3. Native build deps for this Rust workspace are **already installed**: gcc 13.3, cc/g++, make 4.3,
   cmake 3.28.3, pkg-config 1.8.1, ar/ranlib/ld/as, perl, python3, git 2.43, tmux 3.4, curl/wget.
4. `libssl-dev`, `libsqlite3-dev` and `sqlite3` CLI are **not** installed, and are **not needed**:
   `Cargo.lock` has no `openssl-sys`/`native-tls`; `ureq` uses rustls+aws-lc-rs; `rusqlite` is
   `bundled`; `aws-lc-sys` 0.48 has pregenerated linux-x86_64 bindings and uses `cc` on this
   platform (cmake fallback present). `clang`/`ninja` absent, not needed.
5. `cargo xtask verify` needs rustup toolchain **1.99.0** + `clippy` + `rustfmt` (from
   `rust-toolchain.toml`; edition 2024), `pnpm`-installed `node_modules/.bin/openspec` (2.4.2), and
   for a genuine app comparison full `web/node_modules` (`tsc` 7.1.2, `vitest` 5.1.2, `vite` 8.4.4);
   setting `CI` skips the app check and explicitly prints "NOT a pass". Web tests need no browser.
6. Node needs **≥22.20** for openspec (vitest needs ≥22.12, vite ≥20.19). Remote interactive shell
   defaults to nvm **v22.23.3** (comfortable), non-interactive/login shell defaults to `/usr/bin/node`
   **v18.19.1** (fails vite/vitest/openspec). Prefix PATH with
   `$HOME/.nvm/versions/node/v24.24.0/bin` (or v22.23.3) for all pnpm/verify work.
7. pnpm is installed at `~/.local/bin/pnpm` **12.8.1** (native binary in corepack cache), while the
   repo pins `pnpm@12.28.0` and `corepack` is absent; local Mac has 12.28.0. First real install may
   auto-manage/download the pinned version or warn; not tested (home writes avoided). Registry
   `registry.npmjs.org` reachable.
8. Network is open and fast: rustup-init, `channel-rust-1.99.0.toml`, crates.io index/download,
   npm registry, GitHub and codeload all returned 200 (0.1-1.0 s); no proxy; ~24 MB/s from
   Cloudflare, ~3.7 MB/s npm tarball. User-space rustup install is feasible with no sudo (74 G free,
   rustup+cargo home ≈2.1 G on the Mac; `~/.cargo`/`~/.rustup` absent remotely).
9. Agent runtimes are installed under `~/.local/bin` and work when called by absolute path over
   non-interactive SSH: **dsh 0.4.0-rc.2**, **claude 2.1.318**, **codex-cli 0.145.0**. They are on
   PATH only for login/interactive shells; `dsh` wrapper hardcodes Node 24.24.0. DSH home is
   `~/.dsh` with profiles incl. `headless`; tmux `dsh-web` has been running DSH web since 31 Dec.
10. DSH's daemon Node requirement (`^24.22.3 || >=26.13.1`) is met only by
    `$HOME/.nvm/versions/node/v24.24.0/bin/node` (nvm v22.23.3 and fnm v24.21.0/v24.16.0 too old;
    `/usr/bin/node` v18). `rg` is `/usr/bin/rg` 14.1.0; `~/.cache/dsh` does not exist.
11. **bwrap/userns blocked**: bwrap 0.9.0 and unshare exist but unprivileged user namespaces are
    restricted (`kernel.apparmor_restrict_unprivileged_userns=1`); both failure probes fail with
    permission denied. DSH remote sandbox Read-Only/Workspace-Write cannot work without admin
    changes; Full-Access or sudo fix is required.
12. Git identity: default remote `~/.ssh/config` maps `github.com` to `id_gh_other` → authenticates
    as `other-account`; `id_gh` (fingerprint `<redacted>`) authenticates as `owner`. With **only
    `id_gh` in an agent**, plain `ssh -T`/git over default config authenticates as `owner`
    (agent key tried before the config IdentityFile), but the agent dies with the bash process;
    fresh SSH calls revert to `other-account`. Reliable agentless setup: per-repo `core.sshCommand`
    = `ssh -i "$HOME/.ssh/id_gh" -o IdentitiesOnly=yes` (or `GIT_SSH_COMMAND`, or a Host alias) and
    repo-local `user.name`/`user.email`; verified with `ls-remote` and `push --dry-run` (write
    permission OK, no ref created).
13. Remote `gh auth` active account is `third-account` (not `owner`); HTTPS push would use
    that token, so prefer SSH `id_gh`. Remote git global identity differs from the repo's commit
    author; set repo-local identity before committing.
14. Clone is fully feasible: shallow clone of `main` took **6.11 s**, **111 MB** (36.19 MiB pack,
    3525 tracked files), HEAD `bfc3dc26`; `add-past-views` exists on origin at `9d4ae117` (local
    HEAD). Full local `.git` is 232 MB; local worktree is dirty (148 entries), not reproduced by a
    clone.
15. Connection runs over tailnet via a DERP relay (region redacted): tailscale ping 101-475 ms, fresh SSH
    commands ~1.0-1.1 s; a 20 s command completed normally. tmux is available and in use; keepalive
    is unset (recommend client `ServerAliveInterval 30`). Remote `/tmp` is 27 G (22 G Claude temp),
    home 17 G `.local`, 34 G Projects — cleanup not needed for a 10-15 G setup but only owner should
    touch it.

---

## Blockers / risks

- **No sudo without password** → nothing that needs apt is possible unattended (`libssl-dev` not
  needed for this repo; DSH sandbox fix and Android/iOS toolchains would need admin).
- **Unprivileged sandbox blocked**: `bwrap` and `unshare --user` both fail due to AppArmor
  `apparmor_restrict_unprivileged_userns=1`. If the SSH Execution Host requires bwrap for
  Read-Only/Workspace-Write, it will fail here; only Full-Access works until the owner changes the
  AppArmor/sysctl setting (or installs a suitable bwrap profile) with sudo. Not tested by running
  DSH itself.
- **Node/PATH pitfalls**: non-interactive and login shells resolve `node` to v18.19.1 and lack
  `~/.local/bin`; any automation must set an explicit PATH (Node 24.24.0 for DSH; Node 22.23.3 or
  24.24.0 for verify). `npm`/`pnpm` shebangs pick up the wrong node if PATH is wrong; a fresh bash
  loses any ssh-agent.
- **pnpm version mismatch**: remote 12.8.1 vs pinned `packageManager` 12.28.0, corepack absent;
  auto-managed version download is unverified (would write home). Low risk with network access, but
  validate a real `pnpm install --frozen-lockfile` before committing to the protocol.
- **App-comparison gap**: without full `pnpm install` (web packages), verify either fails or must
  be run with `CI` set, which explicitly is "NOT a pass". CI itself only checks specs, not the web
  app (owner has not allowed those downloads there). Decide whether remote setup may download web
  packages.
- **Shared live workstation**: owner's desktop, Chrome, Claude Desktop, tmux `dsh-web` in another
  project, 22 G `/tmp/claude-*`, 34 G Projects. Heavy parallel Rust builds will slow interactive
  work; never delete other sessions' files/caches; `cargo clean` only affects repo target caches.
- **Git identity traps**: default config authenticates as `other-account`; `gh` HTTPS credential is
  `third-account`; local Mac agent has no identities and remote non-interactive SSH has no agent.
  Use per-repo `core.sshCommand` with `id_gh` + `IdentitiesOnly=yes` and repo-local commit identity.
- **Dirty local worktree**: 148 local changes/deletions are not in origin; a remote clone of
  `add-past-views` starts from `9d4ae117` without them. Remote development must start from pushed
  commits or an explicit sync step.
- **Platform limits**: this is Linux — iOS/SwiftUI/Xcode cannot run here (`swift` missing); Android
  toolchain (JDK/javac/gradle/adb/Android SDK) is absent and would need sudo/user-space installs.
  `cargo xtask verify` does not cover mobile, so this does not block verify but does bound remote
  coverage. Chrome is installed; `xvfb-run` is missing (not needed for verify).
- **Latency/relay**: all traffic went via a DERP relay (relay region redacted; direct connection not established), so ~1 s
  per new SSH command; interactive work should use a persistent tmux/session, and keepalive is
  unset. 20 s long command survived; multi-hour idle stability untested.
- **Audit side effects**: none intended; the only remote temp paths (shallow clone, ssh-agent
  socket dir) were removed and verified gone. `/tmp` and home were otherwise untouched (no installs,
  no config edits, no pushes/commits; `git push --dry-run` does not modify remote refs and was
  confirmed to leave the 4 heads unchanged).
