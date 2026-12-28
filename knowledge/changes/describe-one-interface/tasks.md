# Tasks

The owner said go on 27 December 2026. After 1, 2 and 6 the lead reviews and merges before 3 begins. Each task is one sitting, begins with its failing tests, and puts the red run into `verification.md`. "Files" names all that a task writes, besides that file.

`save-the-index` adds its reads to the table after 1.4, and changes `listing.rs` and `trash.rs` after 3.3, so that two never write the same file. The old addresses are removed here, in 4.3 and 7.1.

Waits: 1 for nothing. 3 for 1. 4.3, 5.2 and 5.3 for 3.1. The pages by `id` in 3.2 for the first part of `keep-identity`. 7 for the new app. 2 and 6 can go beside everything.

## 1. The description

- [x] 1.1 `schemars` as a direct dependency, and the shapes of the contract, with `Key`, `Version` and the dates by hand. Files: `Cargo.toml`, `crates/contract/Cargo.toml`, `crates/contract/src/*.rs`, `xtask/src/boundaries.rs`. Test: `cargo test -p factkeep-contract`, each shape against a value that serde wrote
- [x] 1.2 The shapes of the team. Files: `crates/team/Cargo.toml`, `crates/team/src/shapes.rs`, `crates/team/src/shapes/*`, `crates/team/src/artifact.rs`. Test: `cargo test -p factkeep-team`
- [x] 1.3 The number of the protocol, and which answers are read leniently. Files: `crates/contract/src/wire.rs`, `crates/store-remote/src/client.rs`, `crates/server/src/caller.rs`, `crates/cli/tests/server/protocol.rs`. Test: `cargo test -p factkeep --test server protocol::`
- [x] 1.4 The table of routes, first with the addresses that stay, and OpenAPI from it. Files: `crates/server/src/api/table.rs`, `crates/server/src/api/openapi.rs`, `crates/server/src/routes.rs`, `docs/openapi.json`, `xtask/src/main.rs`. Test: `cargo test -p factkeep-server api::`
- [x] 1.5 The checks: nothing beside the table, the list of old addresses, real answers against their shapes, and no break in silence. Files: `xtask/src/routes.rs`, `xtask/src/checks.rs`, `crates/cli/tests/server/main.rs`, `crates/cli/tests/server/described.rs`. Test: `cargo test -p xtask`, and `described::`

## 2. The tools

- [x] 2.1 The 14 tools from their types. First a test that holds the list of today, then the change. Files: `crates/mcp/src/tools.rs`, `crates/server/src/tools.rs`, `crates/mcp/Cargo.toml`, `crates/server/Cargo.toml`. Test: `cargo test -p factkeep --test server tools::`, and `--test mcp`

## 3. Reads and actions

- [x] 3.1 The way of an action: role, content, answer, refusal. With it the actions of tasks, runs and tools, which only call the team. Files: `crates/server/src/api/actions.rs`, `crates/server/src/api/actions/work.rs`, `crates/server/src/api/table.rs`. Test: `actions::`
- [x] 3.2 Reads of pages, tasks and people, with `ETag`, `id` and `key`. Files: `crates/server/src/api/reads.rs`, `crates/server/src/api/reads/*`, `crates/server/src/api/mark.rs`, `crates/server/src/api/table.rs`. Test: `reads::`. `id` stands beside the page that was read, in lists of pages, in what waits and in `sources`. A bare link in `rests_on` still has only key and version. A change by `id` comes with the actions of 3.5. `rows` and `ask/rows` are lists and come with 3.3
- [x] 3.3 `complete`, `next`, `upto` and `unreadable`, for every list. Files: `crates/server/src/api/lists.rs`, `crates/server/src/listing.rs`, `crates/server/src/trash.rs`, `crates/server/src/day.rs`. Test: `lists::`, with a change between any two parts
- [x] 3.4 The nearest right name. The rule itself, `nearest`, comes with `describe-properties`. Files: `crates/core/src/nearest.rs`, `crates/server/src/api/unknown.rs`, `crates/server/src/api/reads/named.rs`. Test: `names::`, with a second space. The older addresses say what they said.
- [x] 3.5 The other actions: pages, questions, views, keys, joining, members. Files: `crates/server/src/api/actions/pages.rs`, `crates/server/src/api/actions/questions.rs`, `crates/server/src/api/actions/people.rs`, `crates/team/src/shapes/pages.rs`, `crates/server/src/api/table.rs`. Test: `actions::`, `page_actions::`, `people_actions::`, the same change in four ways. Not here: `page.move` waits for 7.1 of `keep-identity`, and `anew` and `made` of `page.save` come with it. `suggestion.decide` is 5.4. `page.save` with `edits` still refuses a page that moved on, and 5.2 joins it
- [x] 3.6 What changed in a page, for Today and the journal. Files: `crates/server/src/api/reads/changed.rs`, `crates/server/src/api/reads/lists.rs`, `crates/server/src/holds.rs`, `crates/team/src/journal.rs`, `crates/team/src/shapes/spaces.rs`, `crates/cli/tests/server/changed.rs`. Test: `changed::`, and `changed::what_changed_among_1000_pages`, which only measures
- [ ] 3.7 Only the tasks that wait for a yes, for the page of tasks. Files: `crates/team/src/{shapes,team}.rs`, `crates/team/src/index/runs.rs`, `crates/server/src/api/reads/lists.rs`, `docs/openapi.json`, `crates/team/tests/placing.rs`, `crates/cli/tests/server/placing.rs`. Test: `cargo test -p factkeep-team --test placing`, and `placing::`

## 4. Twice is once

- [ ] 4.1 The file of the numbers. Files: `crates/server/src/done.rs`, `crates/server/src/workspace.rs`. Test: `cargo test -p factkeep-server done::`
- [ ] 4.2 The number of an action: both at once, other content, a right that ended, a key that is shown once. Files: `crates/server/src/api/actions.rs`, `crates/cli/tests/server/twice.rs`. Test: `twice::`, and a server that is killed at each of the three steps
- [ ] 4.3 The command line uses the actions, sends a number and tries again. The 24 old addresses that no page uses go away. Files: `crates/store-remote/src/client.rs`, `crates/cli/src/team/office.rs`, `crates/cli/src/login.rs`, `crates/server/src/routes.rs`, `evals/swarm/*.py`, `evals/journey/*.py`, `evals/links/links.py`, `docs/server.md`. Test: `client::`, with a line that breaks after the change
- [ ] 4.4 Measure: how much an action costs with its number, and how large the file is after 100,000. The numbers go into the design. Files: `crates/cli/tests/measure`

`evals/` belongs to the checker, so 4.3 agrees with them first.

## 5. Saving and suggesting

- [ ] 5.1 The joining with random pages. Files: `crates/core/src/editing/tests.rs`, and `join.rs` if it finds a fault. Test: `cargo test -p factkeep-core editing`
- [ ] 5.2 One way to save for whole texts, parts and edits. Files: `crates/team/src/saving.rs`, `crates/team/src/editing.rs`, `crates/server/src/editor.rs`, `crates/server/src/api/actions/pages.rs`. Test: `cargo test -p factkeep-team saving`, and `small_edits::`, `editing::`
- [ ] 5.3 The suggestion: where it is stored, who gets one, and that the page stays. Files: `crates/contract/src/reserved.rs`, `crates/contract/src/suggestion.rs`, `crates/team/src/suggesting.rs`, `crates/team/src/pushing.rs`, `crates/team/src/writing.rs`. Test: `cargo test -p factkeep-team suggesting`
- [ ] 5.4 The yes and the no to a suggestion, also from a task, and what waits for a person. Files: `crates/team/src/suggesting.rs`, `crates/team/src/reviewing.rs`, `crates/server/src/api/actions/pages.rs`, `crates/cli/src/team/show.rs`. Test: `suggestions::`

## 6. People before agents

- [x] 6.1 The places in a space and for a person. Files: `crates/server/src/load.rs`, `crates/server/src/workspace.rs`, `crates/server/src/caller.rs`. Test: `cargo test -p factkeep-server load::`
- [x] 6.2 Against a real server: agents hold every place, and a person opens and saves. Files: `crates/cli/tests/server/people_first.rs`. Test: `people_first::`
- [ ] 6.3 Only if `measure-every-step` shows more than 250 ms for half of the saves of people: a small line for the writers of agents. Files: `crates/server/src/workspace.rs`

## 7. The end

- [ ] 7.1 With the new app: the other old addresses go away, also those of search, lists and trash, and the list is empty. Files: `crates/server/src/web.rs`, `crates/server/src/routes.rs`, `xtask/src/routes.rs`. Test: `cargo xtask check`
- [ ] 7.2 Breaks on purpose, each caught by a test: a mark that forgets the yes, a number that is not bound to the name, a first answer without a check of the right, a joined task, a suggestion that changes the page, a nearest name from another space, an agent in the places of people. Files: none stay changed
- [ ] 7.3 Guides: `docs/server.md` points to the description and copies none of it. `docs/for-agents.md` and `docs/agent-team.md` tell of joining and suggestions. Test: `cargo test -p factkeep --test documents`
- [ ] 7.4 Everything. `cargo xtask verify`
- [ ] 7.5 Before the release: no second door for a yes. `page.decide` refuses a yes from a browser that does not say what was on the screen, and `/v1/team/review` still takes one. The old pages `crates/server/page/team.js` and `crates/server/page/day.js` use it, so it stays until they are gone. Then the address goes with 7.1, or it asks for `shown` with a cookie too. 0.1 is not released with this open. Files: `crates/server/src/routes.rs`. Test: `page_actions::a_browser_says_what_was_on_the_screen`, for both addresses
