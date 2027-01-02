# Tasks

The owner approved the design and asked for it by the next release on 26 December 2026. Parts 1 to 4 run at the same time after 0. Each part is reviewed and merged by itself. For each: failing test first, breaks on purpose, limits named, `cargo xtask verify` from an empty build folder.

## 0. Shared shapes

- [x] 0.1 In `crates/contract` and the shapes of `crates/team`: the rule of a folder, the origin of a page (folder and path), a question and its answer, a task that needs a yes, the place and trial of an agent. Written and read, not yet used. The routes of parts 2 and 4 in `docs/server.md`, so that the app can start. `cargo test -p factkeep-contract -p factkeep-team`

## 1. The folder

- [x] 1.1 The rule, what never leaves, what never comes back, as pure rules. `cargo test -p factkeep-core`
- [x] 1.2 `crates/sync`: one round in both directions, over an invented folder. `cargo test -p factkeep-sync`
- [x] 1.3 Both changed, gone, many gone, killed at every call, two programs at once. `cargo test -p factkeep-sync`
- [x] 1.4 Commands, `--watch`, and a round of 5,000 files with its time. `cargo test -p factkeep`
- [x] 1.5 Attacks: names, links, orders for agents, keys in text. The runs go into `verification.md`

## 2. Questions, the yes, places and the day

- [x] 2.1 A question under a page and its answer. `cargo test -p factkeep-team -p factkeep-server`
- [x] 2.2 A task that needs a yes, by the rule that steps have. `cargo test -p factkeep-team`
- [x] 2.3 The place of an agent, held over every way in, and the trial. `cargo test -p factkeep-team -p factkeep --test server`
- [x] 2.4 Last heard from, Today, what was seen, the journal, with 10,000 tasks and 5,000 pages. `cargo test -p factkeep-team -p factkeep-server`
- [x] 2.5 A result finds its place in the space with the yes. It comes last in this part, because the video does not need it. `cargo test -p factkeep-team -p factkeep-server`

## 3. The app

- [ ] 3.1 Tiptap in the repository from a fixed list, with its licences and a check of its hash. No page loads anything from elsewhere. `cargo xtask verify`
- [ ] 3.2 The text stays the same: open and save over a large set of pages. `cargo test -p factkeep-server`
- [ ] 3.3 The shell with spaces, pages, search and history. A page as the editor, saving, someone was faster. A walk in a browser
- [x] 3.4 Collections with their five views and properties. A walk with 5,000 pages
- [x] 3.5 Marks of values that changed, and the new look at an approved page. A walk
- [x] 3.6 Questions, work, the page of an agent, setting up a space, Today and the journal, over the routes of 1, 2 and 4. A walk at 375 pixels and one with keys only
- [x] 3.7 Attacks with stored text. The runs go into `verification.md`
- [x] 3.8 Links between pages by name and by path, and hidden notes that are counted. A walk with keys only at 375 pixels, and the time with 5,000 pages
- [x] 3.9 The yes on the page itself, also for a handbook and the rule of a folder. "Still right" takes the marks away, and one's own change asks only others. A walk with keys only at 375 pixels

## 4. The beginning and the agents

- [x] 4.1 `server new`, the link, the first space, and a browser with two spaces. `cargo test -p factkeep-server -p factkeep`
- [x] 4.1b The members of a space in one list, changing a role, and the last person who looks after it stays. `cargo test -p factkeep --test server`
- [x] 4.2 admin with its handbook, `start admin` and `start agent NAME`. `cargo test -p factkeep`
- [x] 4.2a A trial in real Claude Code windows, with a settings folder of its own: does a waiting hook wake an idle window, for how long can it wait, can the person type meanwhile, and does a refusal hold in every mode. The answers go into `verification.md`, also if they are bad
- [x] 4.2b The plugin with its hooks, laid out by our program, silent in every window without an agent. `cargo test -p factkeep`
- [x] 4.3 No login before a yes, and an agent beside admin. `cargo test -p factkeep --test server`
- [x] 4.4 An invented company folder of about 300 files, with three agents that already work in it, a key in a note and orders for agents. It is in the repository
- [x] 4.5 The undo of a decision about an agent. By the word of the lead, on 28 December 2026. `SetMember` takes `undo`, the version of the decision to take back, instead of `stands`, and `AgentLine` tells the version of the newest one. If it is still the newest, the server writes the decision before it once more as a new version, with its beginning (`at`), so the count goes on by itself. The caller sends no number, no date and no name, and who undid it stands in the version. Failing test first. Files: `crates/team/src/{members.rs,shapes/spaces.rs}`, `docs/openapi.json`, `crates/team/tests/members.rs`, `crates/cli/tests/server/place.rs`. `cargo test -p factkeep-team --test members`
- [x] 4.6 Which pages are in step, by a round that ended. By the word of the lead, on 28 December 2026, after 4.5. The lead approved the plan on the same day, with ids in place of addresses. It is built after 13.3 of `describe-properties` and 4.5. Failing tests first, in this order: a round that fails or tries tells nothing, a held file is `apart`, a page that was apart and moves, another page at its old address, a page that the round made, each wrong teller gets the same refusal, the ledger has the same last commit before and after, an old program and an old server
  - The list and `upto` in the round. Files: `crates/sync/src/round.rs`. `cargo test -p factkeep-sync`
  - The action, the line for each folder, and `round` on a page. Files: `crates/team/src/folders.rs`, `crates/team/src/shapes/spaces.rs`, `crates/server/src/{keys,editor}.rs`, new `crates/server/src/in_step.rs`, `crates/server/src/api/table.rs`, `docs/openapi.json`, `crates/cli/tests/server/folders.rs`. `cargo test -p factkeep --test server folders::`
  - The program tells it. File: `crates/cli/src/folder.rs`
- [ ] 4.7 "Undo" in the app, once and right after a decision about an agent, as in `design.md`. By the session of the app. Test: the message after an undo has no "Undo", and neither has a line that was only opened

## 5. The whole journey

- [x] 5.1 A walk in a browser that plays the journey from the first command to the journal, with stand-ins for the agents that use only the command line
- [ ] 5.2 The same with real agents on the invented company. What went wrong, how long it took and what it cost goes into `verification.md`
- [x] 5.3 On a copy of a real folder of the owner, outside this repository. Only numbers without names come back
- [x] 5.4 Guides, limits, glossary, and the start page of the documents. `cargo xtask verify`

## 6. Stage 2 — one click (C4 + C6), the click and the prompt

Stage 2 of [one-agent-page-one-click-setup](../archive/2027-01-02-one-agent-page-one-click-setup/proposal.md). The click is the yes and the prompt carries the work; the advanced paste text and `/start` stay.

- [x] 6.1 The prompt of a window agent: space title and address, `agents/<name>`, `factkeep login <address> --as agents/<name>` with what to do if a code is shown, its handbook first, and the waiting work — the words of "Set up this space" cut to 1200 characters and its files' titles and names, the other tasks' titles. No key, no provider key, no person's name, no secret-looking token. File: `crates/server/src/start.rs`. `cargo test -p factkeep --test server one_click::`
- [x] 6.2 The click is the yes (the version that was read; refused when stale), and `POST /v1/do/agent.prompt` records one fixed `open` request for Claude Code, Claude Cowork or Codex when a desktop app is there; `another` keeps the prompt to copy; a built-in agent has no prompt. Files: `crates/server/src/{offered.rs,desktop.rs,api/actions/offers.rs,api/actions/desktop.rs,api/table.rs}`. Same tests
- [x] 6.3 Scenarios in `specs/agent-onboarding/spec.md`: "The click is the yes and the prompt takes the work" (four scenarios); "The start is one text" now says the advanced text and `/start` stay and the page offers the one-click action. `pnpm exec openspec validate bring-a-team-into-a-space --strict`
- [x] 6.4 Markers in `one_click.rs`: `The click is the yes`, `The prompt joins the space and takes the work`, `Open Claude Code`, `A program that Factkeep does not open`
- [ ] 6.5 The gate: `cargo xtask verify` in a slot; the browser walks for the old three-step flow move to the one page in the lead's part
