# Tasks

The owner accepted the plan, the change to the Vision and leaving the desktop app for later on 26 December 2026.

## 1. Paste

- [x] 1.1 A failing test for each scenario of `first-steps`, with the red run in `verification.md`. `cargo test -p factkeep`
- [x] 1.2 Joining: the request, the code, the page that takes it, the limits. `cargo test -p factkeep-server -p factkeep`
- [x] 1.3 `factkeep start` with one order for everything and five for one thing each, and `init --skills`. `cargo test -p factkeep`
- [x] 1.4 The page "Start". `cargo test -p factkeep-review`, and a walk in a browser
- [ ] 1.5 One real run of each order in Claude Code, and one in Codex if it is on the computer. What was not run is named
- [x] 1.6 Guides: `docs/start.md` begins with the page. `cargo xtask verify`

## 2. Try it with people

- [ ] 2.1 Five people who never saw it, with the program installed. Counted is who has a first result in ten minutes, and where the others stopped. The owner asks them. Part 3 waits for this, unless the owner says otherwise

## 3. The runner for any task

Needs the runner of `run-plugin-bundles`, parts 1 and 2.

- [ ] 3.1 A failing test for each scenario of `agent-runner`. `cargo test -p factkeep`
- [ ] 3.2 `takes`, the limits, stopping with all that was started, giving back. `cargo test -p factkeep`
- [ ] 3.3 `runner install` and `remove` on macOS, Linux and Windows. The tests write to a folder of their own. A real install is tried once on each system that we have
- [ ] 3.4 The page "Runners". `cargo test -p factkeep-review`

## 4. Managers

- [ ] 4.1 A test that starts our side as a manager does. `cargo test -p factkeep`
- [ ] 4.2 The guide, with an example for a timer, the CI and Paperclip. The one for Paperclip is tried for real, or says that it was not
- [ ] 4.3 `docs/limits.md`, the glossary, and breaks on purpose for each limit. `cargo xtask verify`
