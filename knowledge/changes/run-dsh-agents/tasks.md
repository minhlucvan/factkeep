# Tasks

The owner accepted the plan and the two changed rules on 28 December 2026. On the same day, after the trial, the owner said to start building. That is now, on a branch of its own, and nothing of it goes into 0.1. Each part ends with something that works, and part 1 can end the change.

## 1. The trial

- [x] 1.1 The ten tasks, the marks and the limit for the cost, written before any run. The owner says yes to them, to the download of `dsh` in one named version, and to the key. They stand in `evals/dsh/RULES.md`
- [x] 1.2 A container and a closed network by hand, on macOS (done) and on Linux (not done, so it moves to 2.7): can the agent work, and do the walls hold? What was not tried is named in `verification.md`
- [x] 1.3 The ten tasks with `dsh --profile acp`, the way that the runner will use, and with Claude Code. Both did 10 of 10. Results, tokens, minutes, memory and disk go into `verification.md`, also if they are bad
- [x] 1.4 One session over the protocol: a prompt, a cancel, an end and a return, and the settings that switch off reports and its own sandbox. The numbers in `design.md` are replaced by measured ones
- [x] 1.5 **Stop.** The owner read the result and said to start building, on 28 December 2026

## 2. The wall and the proxy

- [x] 2.1 Contract: `harness` in a bundle, and the settings of an agent with one. `cargo test -p factkeep-contract`
- [ ] 2.2 A failing test for each scenario of `agent-wall`, with a stand-in that speaks the protocol and tries to get out. The red run goes into `verification.md`. `cargo test -p factkeep`
- [x] 2.3 Core: which host is allowed, and whether a call fits into the limit of the day, as pure rules. `cargo test -p factkeep-core`
- [x] 2.4 The proxy: hosts, private addresses, the key, the login, the count. `cargo test -p factkeep`
- [ ] 2.5 The wall: start, limits, the disk, the end with all that it started. `cargo test -p factkeep`. First built with containers, and built anew with the wall of macOS on 29 December 2026. Open: what `verification.md` names under "Not run"
- [x] 2.6 `runner allow` shows the harness, its hosts and its limits, and `runner check` tries the walls. `cargo test -p factkeep`
- [ ] 2.7 `dsh` itself behind the wall of macOS: one small task with a stand-in for the model. It needs a download, so the owner says yes first. `python3 evals/dsh/whole.py --programs DSH NODE`

## 3. Sessions

- [ ] 3.1 A failing test for each scenario of `agent-sessions`, with the stand-in. `cargo test -p factkeep` Built for all but two. Open: a server that is away when a session begins, and a runner on another computer, which is 6.1
- [x] 3.2 The protocol, one task from claim to result, the renewed claim, the limit of hours. `cargo test -p factkeep`.
- [x] 3.3 The folder that stays, the instructions and skills, and the return after a new start. `cargo test -p factkeep`
- [ ] 3.4 Kill the runner after each step, 100 times. No task is lost or done twice, and no program is left. The numbers go into `verification.md`. `cargo test -p factkeep`
- [ ] 3.5 The kit `kits/dsh` (built, and tried with a stand-in for the model), tried with the real program on three long tasks in a real repository, of an hour or so each, with a hand-in over MCP. The trial had only short ones. The owner names the limit of the cost first. `cargo test -p factkeep --test documents`

## 4. Messages and Stop

- [x] 4.1 Contract: a message, its state, and the reserved names. `cargo test -p factkeep-contract`
- [x] 4.2 A failing test for each scenario of `agent-messages`. `cargo test -p factkeep-team -p factkeep-server -p factkeep` Two parts wait for the page: that it offers to send a lost message again, and that it says when a runner was last seen, which `agent talk` says already
- [x] 4.3 Team and server: writing, reading, the marks, Stop, and the live work in memory. `cargo test -p factkeep-team -p factkeep-server`
- [x] 4.4 The runner takes messages, answers, stops and sends the live work. `cargo test -p factkeep`

## 5. Pages

- [x] 5.1 A drawing of the list, of the page of an agent and of its space. The owner said "Build it, Files later" on 29 December 2026
- [x] 5.2 A failing test for each scenario of `bundle-pages`. `cargo test -p factkeep-server -p factkeep-review`
- [x] 5.3 Pages from a bundle, DeepAgent, Inbox and Outbox, the space as a folder, knowledge from a person, and Today. `cargo test -p factkeep-review`, and a walk in a browser

## 6. A computer far away, and the end

- [ ] 6.1 A runner on another computer, with a network that is cut in the middle of work and of a Stop. `cargo test -p factkeep`, and once for real
- [ ] 6.2 A guide `docs/agents-that-run.md`, `docs/limits.md`, and the words harness, wall, proxy, session, message and live work in the glossary. `cargo test -p factkeep --test documents`
- [ ] 6.3 Breaks on purpose, each caught by a test: a local address behind a public name, a call that is not counted, a key in the environment, a message given before it is marked, live work that is stored, a claim that ended while the agent goes on, and a page of a bundle that nobody approved. The runs go into `verification.md`
- [ ] 6.4 Everything. `cargo xtask verify`

## Workflow follow-up

- Done on 28 December 2026: `D-the-wall-is-ours` is active, and the Vision and `D-paste-first-manager-if-wanted` have the words from `proposal.md`.
- If the trial ends the change, all three are taken back in the same step.

## 7. Stage 2 — one click (C4 + C6), sessions and the wall

Stage 2 of [one-agent-page-one-click-setup](../archive/2027-01-02-one-agent-page-one-click-setup/proposal.md), the part about a start request and the prompt.

- [x] 7.1 `agent-sessions`: a start request is not a run — a start request claims no task, makes no login and no session reports work until the runner itself asks. File: `crates/cli/tests/server/one_click.rs`. `cargo test -p factkeep --test server one_click::`
- [x] 7.2 `agent-wall`: the prompt holds no key — with a DeepSeek key saved in Vault, the prompt, the fixed requests and the server log hold no FactKeep key, no provider key and no secret-looking token. Same test file
- [x] 7.3 Scenarios in `specs/agent-sessions/spec.md` and `specs/agent-wall/spec.md`, and `pnpm exec openspec validate run-dsh-agents --strict`
- [ ] 7.4 The gate: `cargo xtask verify` in a slot
