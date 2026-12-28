# Tasks

No code before the lead has read this plan. Each task begins with its failing test, and puts the red run into `verification.md`. "New" files belong to this change alone. Of the shared ones only the named part is touched.

**Who else works there:** foundation (`keep-one-tree`) in `placing.rs`, `claiming.rs`, `pushing.rs`, `writing.rs`, `index.rs`. office-core (suggestions) in `reserved.rs`, `pushing.rs`, `writing.rs`. mcp-server in `api/table.rs`, `reads/work.rs`, `tools.rs`. loop in the index of the server. So 3.1 to 3.4 go in small commits, and each names its lines in shared files to the lead.

**Small builds:** 1 and 2. **A large slot:** 4 and 5.

## 1. The contract

- [x] 1.1 The value `_steps` at `sys/steps/PAGE_ID`, and that only a team writes there. Files: new `crates/contract/src/steps.rs`, one line each in `lib.rs` and three in `reserved.rs`, `crates/contract/tests/shapes.rs`. `cargo test -p factkeep-contract`
- [x] 1.2 Optional fields: in `Run` its page, its list and what was sent back. Its lead stands in the steps that it names. In `StepOf` whether it is a yes, and the place. In `Drafted` whether it stays. Runs, tasks and drafts of before are read as they were. Files: `crates/contract/src/{run,task}.rs`, `crates/contract/tests/shapes.rs`, and the lines in `crates/team` that build these shapes. `cargo test -p factkeep-contract`

## 2. The rules without storage

- [x] 2.1 Reading steps: each scenario of "Steps are read from the words of a page", the five steps of "How we release", and random pages. Files: new `crates/core/src/steps.rs`, new `crates/core/src/steps/{language,roles,sentences,tests}.rs`, one line in `lib.rs`, and `in_brackets` of `editing/links.rs` shared inside the crate, and `crates/core/tests/steps.rs` for a large page. `cargo test -p factkeep-core steps`
- [x] 2.2 Older than the text, which steps a return opens, the state of a run for the list, and where an older run is counted. File: new `crates/core/src/steps/standing.rs`. `cargo test -p factkeep-core steps`

## 3. The team

- [x] 3.1 Reading, the try, the yes and the no, with every way around them. Files: new `crates/team/src/following.rs`, new `crates/team/src/following/reading.rs`, new `crates/team/src/shapes/following.rs`, one line in `lib.rs` and `shapes.rs`, new `crates/team/tests/following.rs`. `cargo test -p factkeep-team --test following`
- [x] 3.2 Starting: the run, its page, its list and the tasks in one commit. A step for nobody, `give` and `done`. Files: new `crates/team/src/following/starting.rs`, new `crates/team/src/following/doing.rs`, `crates/team/src/steps.rs` (what a step reads). `cargo test -p factkeep-team --test following`
- [x] 3.3 Drafts of a step, the place that the text says, and signing many results in one commit. The part of `placed` that puts one draft in its place becomes a function that both use. Files: new `crates/team/src/following/signing.rs`, `crates/team/src/placing.rs` (`as_drafts`, `placed`). `cargo test -p factkeep-team --test following --test placing`
- [x] 3.4 Sending back, by a person and by an agent that holds the step. Files: new `crates/team/src/following/returning.rs`. `cargo test -p factkeep-team --test following`
- [x] 3.5 What people look at: the list, a run with what happened, the counts, and Today. Files: new `crates/team/src/index/following.rs`, `crates/team/src/day.rs` (the line for a step of a person; the one for steps came with 3.1). `cargo test -p factkeep-team --test following --test day`
- [x] 3.6 Random work: 20 runs with agents and people who hand in, sign, send back, give and stop, while steps are read anew. No result is lost, none is signed that was not named, and no run changes its steps. File: new `crates/team/tests/following_random.rs`. `cargo test -p factkeep-team --test following_random`
- [x] 3.7 Stop by a person who may write, for playbooks in a file too: the promise in `run-playbooks`, its scenario and the check. An agent of any role is refused. The role in the table of `/v1` follows with part 4. `cargo test -p factkeep-team --test playbooks --test following`
- [ ] 3.8 What `sys/steps` is about, in the list of foundation: the page and each page in "read from". Whoever may not see one gets no steps. And a result that goes to another space says who can read it there. Waits: the list is on `keep-one-tree` and not in the base, and the team does not ask the walls yet. `cargo test -p factkeep-team --test following`
- [x] 3.9 `Kind` and `Used in` when any draft goes to its place, only where the list has the property. File: new `crates/team/src/following/describing.rs`. `cargo test -p factkeep-team --test following --test placing`

## 4. The server, for the app and for agents

Design 6 says each route, its role and its words. Before anything is compiled, the join with the mandates is merged: it changes the list of what only people do, and the table.

- [x] 4.0 The role of each action with a rule is the one that the rule names. Red first, because of `run.stop`, then `run.stop` needs `work`. File: `crates/server/src/api/table.rs`. `cargo test -p factkeep-server table::`
- [x] 4.0b In the team: the refusal of a yes to steps has the words of `Decide`, and that of a wrong return names the earlier steps. Files: `crates/team/src/following/reading.rs`, `returning.rs`, `crates/team/tests/following.rs`. `cargo test -p factkeep-team --test following`
- [x] 4.1 The reads and actions of design 5, and the description. The session of the app gets the shapes before this is built. Files: new `crates/server/src/api/reads/following.rs`, new `crates/server/src/api/actions/following.rs`, `crates/server/src/api/table.rs` (its rows), `docs/openapi.json`, new `crates/cli/tests/server/following.rs`. `cargo test -p factkeep --test server following::`
- [x] 4.2 MCP: a start from a page, and `send_back`, within the 10,000 characters. With mcp-server, who owns the file. Files: `crates/server/src/tools.rs`, `crates/cli/tests/server/tools.json`. `cargo test -p factkeep --test server tools::`
- [x] 4.3 The server is killed while it writes a start, a signature and a return. File: `crates/cli/tests/server/following.rs`. `cargo test -p factkeep --test server following::`
- [ ] 4.4 What a second reader found: a login of a computer does no step of its person and sends nothing back without a claim, one rule for the yes of a step and one for a step that is over, parts, places with power, a choice while someone signs. And whole tests for "It is stopped", "The line pretends to be an order" and "Someone who may not approve". Files: `crates/core/src/steps/standing.rs`, `crates/core/src/fixed.rs`, `crates/team/src/following/`, `crates/team/src/index/following.rs`, `crates/server/src/api/actions/following.rs`, `crates/cli/tests/server/following.rs`. `cargo test -p factkeep-team`, `cargo test -p factkeep --test server following::`
- [x] 4.5 With the seventh join: a yes to come goes before a mandate, a mandate gets a yes of its own, and a signed plugin or a draft of one hands in its mandates. Files: `crates/team/src/index/mandates.rs`, `crates/team/src/index/following.rs`, `crates/team/src/following/signing.rs`, `crates/team/src/placing.rs`, `crates/team/src/mandates/bringing.rs`. `cargo test -p factkeep-team --test following --test handing_in`
- [x] 4.6 What the screens need: which step is a yes, work in the trash, who did a step in the order of time, the sign of the pages of work, how a page to follow looks, reasons in words for people, what happened as news on Today, and a no to steps without words. Files: `crates/core/src/steps.rs`, `crates/team/src/following/telling.rs`, `describing.rs`, `starting.rs`, `crates/team/src/index/following.rs`, `crates/team/src/day.rs`, `crates/team/src/reviewing.rs`, `crates/server/src/api/reads/following.rs`, `lists.rs`, `web/client/shapes.ts`, `web/app/today/rows.ts`. `cargo test -p factkeep-team --test following` and `cargo test -p factkeep --test server following::`
- [x] 4.7 What an agent hands in together with sending the work back is no result: it stands at that entry, without a yes, until it is handed in again or a result rests on it. Files: `crates/contract/src/run.rs`, `task.rs`, `crates/team/src/following/returning.rs`, `signing.rs`, `telling.rs`, `crates/team/src/placing.rs`, `pushing.rs`, `crates/team/src/index/following.rs`, `web/app/work/run.tsx`. `cargo test -p factkeep-team --test following`
- [ ] 4.8 What the design shows in lists: the first sentence of a work in its list, the sign of a document for a signed result, and results without a place in a search, with their work. Files: `crates/team/src/following/describing.rs`, `telling.rs`, `crates/team/src/index/following.rs`, `crates/server/src/listing.rs`, `docs/openapi.json`. `cargo test -p factkeep-team --test following` and `cargo test -p factkeep --test server following::`

## 5. The end

- [ ] 5.1 Breaks on purpose, each caught by a test: a yes from an agent, a signature that names too little, a place that an agent chose, a run that takes the newest steps, a return that forgets a step, code read as a step, a list below `handbook`, another person in a role of a linked page that leaves the steps young or changes a run, a name of a person and an agent that gives one of them
- [ ] 5.2 "Older" and the list with 1,000 pages with steps and 10,000 runs. Only measured, and nothing is read from the store for each run. File: `crates/cli/tests/measure`
- [ ] 5.3 The words "in a file" in `bring-a-team-into-a-space`, 3.1 to 3.3 of `run-playbooks` marked as replaced, the Glossary, `docs/for-agents.md`, `docs/limits.md`: English words only. `cargo test -p factkeep --test documents`
- [ ] 5.4 Everything. `cargo xtask verify`

Drawing it, with walks in a real browser, is a task of `build-the-app-on-a-client`.
