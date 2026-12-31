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

- [x] 3.1 `cargo xtask verify` also checks `desktop/`: its tests, and that no setting gives a page a right. A computer without the packages of Tauri says "not run", and never "passed" Verified on 31 December 2026: `cargo xtask check` prints `ok desktop`, its 2 unit tests pass, and the fmt/clippy/test steps for `desktop/` pass with `--locked --offline`. The full `cargo xtask verify` ran with the desktop steps and passed at `e6ed4350` (8 desktop tests passed, 13 packed-app tests ignored); the "not run" branch was observed earlier when the Tauri crates were missing; see [verification](verification.md)
- [ ] 3.2 `docs/desktop.md`, `docs/limits.md`, and [[D-paste-first-manager-if-wanted]] with the owner's decision. `cargo xtask verify` Written, and not run yet

- [ ] 3.3 Two hours of use of the finished app: each limit again, and memory each minute. `python3 evals/speed/window.py --bin PROGRAM --app PATH --soak 120`

## 4. Each needs a word of its own

- Signing with an Apple account, and giving the app to others
- Updates over the network. The key for them must never be lost, or nobody who has the app gets an update
- A copy of a team's pages on the disk
- Windows, then Linux
- A key that brings the window from any program, and an icon in the menu bar: both need packages that are not on this computer
