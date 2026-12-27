# Tasks

The lead read this plan and said go on 28 December 2026. Each task begins with its failing tests, and its red run goes into `verification.md`. 1.1 to 2.3 are small builds, one after the other. 3.1 to 3.4 and 4.3 need a slot.

## 1. The shape and the rule

- [x] 1.1 The value `_suggestion`, its place, its limits, and that only the team writes it. Files: new `crates/contract/src/suggestion.rs`, `crates/contract/src/{reserved,lib}.rs`. `cargo test -p factkeep-contract`
- [x] 1.2 The pure rule: good and sent back from decisions, when it asks, what can be done and why not, and the same words. Files: new `crates/core/src/trying.rs`, `crates/core/src/lib.rs`. `cargo test -p factkeep-core trying`

## 2. The team

- [ ] 2.1 Begin, name a result and withdraw, with each refusal, also for a file in a folder. Files: new `crates/team/src/suggesting.rs`, `crates/team/src/shapes/suggestions.rs`, `crates/team/src/index/suggestions.rs`, `crates/team/tests/suggesting.rs`, and lines in `lib.rs`, `shapes.rs`, `index.rs`, `editing.rs`. `cargo test -p factkeep-team --test suggesting`
- [ ] 2.2 Yes, longer, no and taking back. Two at once, a page that moved, was locked, thrown away or changed, and a judgement that changed between reading and yes. Files: `suggesting.rs`, `tests/suggesting.rs`. The same command
- [ ] 2.3 What waits, what is not new, the journal, and what comes with a claim. Files: `crates/team/src/index/day.rs`, `shapes/spaces.rs`, `journal.rs`, `claiming.rs`. The same command, and `--test day`

## 3. The ways in

- [ ] 3.1 The reads and the actions, who decides, and `shown`. Files: new `crates/server/src/api/actions/suggestions.rs`, `crates/server/src/api/reads/suggestions.rs`, lines in `actions.rs`, `reads.rs`, `table.rs`, and `docs/openapi.json`. `cargo test -p factkeep --test server suggestions::`
- [ ] 3.2 `suggest` and `tried` of the tool `push`, below the limit. Files: `crates/server/src/tools.rs`. `cargo test -p factkeep --test server tools::`
- [ ] 3.3 The commands. Files: new `crates/cli/src/team/suggestions.rs`, lines in `args.rs` and `mod.rs`. `cargo test -p factkeep --test server suggestions::`
- [ ] 3.4 Attacks: another space, another agent, a plain write, a yes of an agent, a browser without `shown`, and a result behind the wall. That last one waits for the wall of `keep-one-tree`. Files: `crates/cli/tests/server/suggestions.rs`. The same command

After 3.1 the app can be drawn against `docs/openapi.json`.

## 4. The end

- [ ] 4.1 Breaks on purpose, each noticed by a test: a yes with a result that nobody judged, a result counted twice, a page of someone else as a result, a judgement by an agent, a yes over a change that waits, a yes without `shown`, the same words after a no, a claim that mixes tried words with the handbook, a list that forgets who may read
- [ ] 4.2 Guides and words: `docs/for-agents.md`, `docs/commands.md`, and "Suggestion" and "Result of a try" in `knowledge/Glossary.md`
- [ ] 4.3 `cargo xtask verify`, in a slot
