# Tasks

**On 30 December 2026 the owner said: "join desktop release in v0.4".** So parts 1 to 3 are for 0.4. Part 1 is done but for two hours of use and what a screen reader is told: see [verification](verification.md). 2.0 is in 0.3 already. **The owner read the table of the trial the same day, with the two hours missing and 527 MB during fast work, and said: "Build it".** Part 4 still needs a word of its own for each line. Each task begins with a failing test, and puts the red run into `verification.md`.

## 1. The trial: may fail, and is thrown away then

- [x] 1.1 Bring the measuring script into `evals/speed`: the same steps in the Mac's web view and in Chrome, with a server near and 100 ms away. Every wait has a limit, and the window stays in front, because a hidden one draws nothing. `python3 evals/speed/window.py`
- [x] 1.2 A packed Tauri app that starts `factkeep`, signs in and shows a space. It answers three questions: does a packed app load plain HTTP from this computer, does the cookie stay, is every command refused to a page. `cargo test --manifest-path desktop/Cargo.toml`
- [x] 1.3 The walks of the app in Safari's engine: menus, writing, pasting, moving, approving. Each difference is noted, with what it would cost to mend. `FACTKEEP_TEST_BROWSER=target/webkit cargo test -p factkeep --test server walk:: -- --ignored`
- [x] 1.4 A table of the limits in the design beside what the packed app does, also after two hours of use. The owner reads it. The two hours are 3.3 now, on the finished app. `python3 evals/speed/window.py --app "PATH/Factkeep Trial.app"`

**It fails if** a rule for scripts must be made weaker, a limit is missed by more than a half, or writing in a page has a fault that we cannot mend. Then 1.2 to 1.4 are done again with Electron.

## 2. The app for macOS

- [x] 2.0 First: more than 100 changes of the history in 10 seconds leave the page as it is, and opening a page writes only what is new. `pnpm --dir web test`, and the walks in Safari's engine
- [x] 2.1 Signing in the window: a link that works once, for a short time, from this computer. `cargo test -p factkeep-server window::` (1 passed) and `cargo test -p factkeep --test server window::` (6 passed). Compiled and green on 31 December 2026 at `ee8e6619`; see [verification](verification.md)
- [ ] 2.2 Starting, watching and stopping the server: the port, one app at a time, a server that already runs, a shell that was killed. `cargo test --manifest-path desktop/Cargo.toml server` Compiled on 31 December 2026: the workspace builds and its 2 `server::tests` pass; the packed-app tests now run and pass on 31 December 2026 (`desktop/tests/packed.rs`: 13 passed, 0 failed). **Not run:** a real server of 0.3.0 on the same folder, in both orders.
- [ ] 2.3 The window: other addresses, no rights for pages, its place and size after a new start. `cargo test --manifest-path desktop/Cargo.toml window` Compiled on 31 December 2026: its 3 `window::tests` pass (own-server addresses, a saved place on a screen, a folder name in the link). The packed-app tests for other addresses and page rights pass on 31 December 2026; the place and size across a real restart is covered by the unit test, not a packed run.
- [ ] 2.4 The menu, the question before quitting, and notices. A closed window leaves the app in the Dock, and a click there brings the window back. `cargo test --manifest-path desktop/Cargo.toml notices` Compiled on 31 December 2026: the workspace builds and its 2 `news::tests` pass. The packed-app tests for the quit question, notices and a closed window pass on 31 December 2026 (13 passed in all); **not run:** the menu and a click on the Dock icon.
- [ ] 2.5 The first start: choose a folder in the window of the system, and go on with the steps that a new space has. `cargo test --manifest-path desktop/Cargo.toml first` Compiled on 31 December 2026; its packed-app test passes on 31 December 2026 with the trial's folder answer. **Not run:** the system folder chooser itself.
- [x] 2.6 Asking for a page before the click, without counting it as seen. `pnpm --dir web test`

## 3. Guard

- [x] 3.1 `cargo xtask verify` also checks `desktop/`: its tests, and that no setting gives a page a right. A computer without the packages of Tauri says "not run", and never "passed" Verified on 31 December 2026: `cargo xtask check` prints `ok desktop`, its 2 unit tests pass, and the fmt/clippy/test steps for `desktop/` pass with `--locked --offline`. The full `cargo xtask verify` ran with the desktop steps and passed at `a275a94b` (8 desktop tests passed, 13 packed-app tests ignored); the "not run" branch was observed earlier when the Tauri crates were missing; see [verification](verification.md)
- [ ] 3.2 `docs/desktop.md`, `docs/limits.md`, and [[D-paste-first-manager-if-wanted]] with the owner's decision. `cargo xtask verify` Written, and not run yet

- [ ] 3.3 Two hours of use of the finished app: each limit again, and memory each minute. `python3 evals/speed/window.py --bin PROGRAM --app PATH --soak 120`

## 4. Each needs a word of its own

- Signing with an Apple account, and giving the app to others
- Updates over the network. The key for them must never be lost, or nobody who has the app gets an update
- A copy of a team's pages on the disk
- Windows, then Linux
- A key that brings the window from any program, and an icon in the menu bar: both need packages that are not on this computer

## 5. Stage 2 — one click (C4 + C6)

Stage 2 of [one-agent-page-one-click-setup](../archive/2027-01-02-one-agent-page-one-click-setup/proposal.md): the runner, the bundled CLI and
the desktop watcher. The server and the page are in their own changes; this part prepares the runner with no terminal
and carries out the fixed requests of the desktop app.

- [x] 5.1 A non-interactive runner setup for the click: `factkeep runner setup <agent> <address> --click` asks nothing in a terminal (no privacy, download, key or limit question), takes the login of this computer from the app (or a stored one) and never a person's key, resolves the key from the agent's model in Vault, keeps the default limit of 5,000,000 tokens a day, tries the walls, writes `runner.toml` and the LaunchAgent, and reports one plain sentence on a failure. The advanced `factkeep runner setup` keeps its questions. `cargo test -p factkeep --test server set_up::` (the four click tests passed, including one that a person's own key is never kept; the module's pre-existing runner test hit the disk wall at 3.5 GB free in the last run, see verification) and the desktop flow in `one_click_desktop.rs` (3 passed). See [verification](verification.md#stage-2--one-click).
- [x] 5.2 The desktop watcher: with its own window session the app polls `/s/<space>/v1/desktop/next` every second, carries out only `runner-start` (the bundled `factkeep`; a login of this computer minted with the window session through `/v1/do/login.computer` and given in `FACTKEEP_KEY`, never in the words) and `open` for Claude Code (`claude-cli://open?q=`, fixed program), Cowork (prompt on the clipboard and the Claude app forward) and Codex (prompt on the clipboard and the Codex app forward), and reports `/v1/do/desktop.done`; no other program or kind is carried out, and no page calls the shell. `cargo test --manifest-path desktop/Cargo.toml errand` (8 passed), `cargo test --manifest-path desktop/Cargo.toml` (35 passed, 21 packed ignored), `cargo check --manifest-path desktop/Cargo.toml --features trial` (ok). Scenario test markers for `desktop-app` in `knowledge/changes/open-in-a-window/specs/desktop-app/spec.md`.
- [ ] 5.3 The packed-app tests for the one-click start and for opening Claude Code and Cowork with a stand-in program are written in `desktop/tests/packed.rs` (`a_packed_app_starts_a_runner_with_one_click`, `a_packed_app_opens_claude_code_and_cowork_with_the_prompt`) and are ignored: they need the trial app packed again from this tree and a rebuild of the embedded web. Not run here (the lead runs `cargo xtask verify` and the packed walks).

