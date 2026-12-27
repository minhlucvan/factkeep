# Tasks

The owner accepted this plan on 28 December 2026 and said to start parts 1 and 2. Parts 3 and 4 wait for the owner. Each part ends with something that works.

## 1. Pass-through and built-in rules

- [x] 1.1 Contract: a mandate, its checks, and an acceptance, with their places below `sys/`. `cargo test -p factkeep-contract`
- [x] 1.2 A failing test for each scenario of this part, with the red run in `verification.md`. `cargo test -p factkeep-core -p factkeep-team`
- [x] 1.3 Core: what a mandate covers, what it never covers, the five rules, and when it pauses, as pure rules. `cargo test -p factkeep-core`
- [x] 1.4 Team: accept in the same commit, wait with a reason, count for the day. `cargo test -p factkeep-team`
- [x] 1.5 Review and answers: accepted beside approved, in every place that shows a decision today. `cargo test -p factkeep-core -p factkeep-mcp -p factkeep`
- [x] 1.6 Attacks: an acceptance by `write`, by a push, by a store over HTTP and by a folder in step; a mandate that covers itself. `cargo test -p factkeep`

## 2. Control

- [x] 2.1 `mandate list`, `pause`, `--all`, and the pause after corrections. `cargo test -p factkeep-team -p factkeep`
- [x] 2.2 `mandate undo`, with a kill in the middle: all or nothing. `cargo test -p factkeep`
- [x] 2.3 The whole way of a fact in `explain`. `cargo test -p factkeep`
- [x] 2.4 `mandate try` on the past. `cargo test -p factkeep`
- [x] 2.5 "Today": exceptions first, one line for each mandate, the sample. `cargo test -p factkeep --test server`
- [ ] 2.6 The answer names every mandate that left a change to a person. Built. It stays open for one test, a reader who may not see one of them: that waits for the wall. See "Decided by the lead" in `verification.md`. `cargo test -p factkeep-contract -p factkeep-team -p factkeep`

## 3. Scripts and judges

- [ ] 3.1 A check as a question to a tool of an approved bundle, with its time limit. `cargo test -p factkeep-team -p factkeep`
- [ ] 3.2 A judge that is another agent, with its three answers. A test uses a stand-in. `cargo test -p factkeep`
- [ ] 3.3 The trial: 100 changes, 20 of them with a planted mistake, through rules only, rules with a judge, and a person. Count what each let through and what it stopped for nothing. The rules and a limit for the cost are written first, and the owner says yes to both before a paid run. The numbers go into `verification.md`, also if they are bad

## 4. Suggestions, and the end

- [ ] 4.1 The offer after 20 approvals. `cargo test -p factkeep-core -p factkeep --test server`
- [ ] 4.2 A guide `docs/mandates.md`, `docs/limits.md`, and the words mandate, accepted, judge and check in the glossary. `cargo test -p factkeep --test documents`
- [ ] 4.3 Breaks on purpose, each caught by a test: no last day, no limit for a day, the author as judge, a doubt that counts as yes, a fact of a person that is passed over, and "approved" on an accepted version. The runs go into `verification.md`
- [ ] 4.4 Everything. `cargo xtask verify`

## Workflow follow-up

- After the owner accepts: `D-approve-ahead-of-time` becomes active, and `D-agents-share-the-ledger` and `D-agent-teams-on-one-server` link to it where they say that a person must approve.
