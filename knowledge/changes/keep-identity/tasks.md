# Tasks

The owner said go on 27 December 2026. After 3 the lead reviews and merges before 4 begins. Each task is one sitting: the failing test first, breaks on purpose, then green. The red and green runs go into `verification.md`. The files of a task are named, so that two tasks at the same time never write the same one.

**Order:** 1 → 2 → 3 (four at the same time) → 4 → 5, 6, 7 and 8 at the same time → 9.

## 1. The contract

This starts from a branch that has 1.1 and 1.3 of `describe-one-interface`, because both write `wire.rs`. Every new type gets `JsonSchema`, the id by hand with a pattern of its own, as `Key` has. The new fields go into the samples of `crates/contract/tests/shapes.rs`, and the pattern into the checker in `crates/conformance/src/shapes.rs`.

- [x] 1.1 The id and the earlier addresses in `Record`, `from` and `anew` in `Write`, the refusals for an address that was left or given away, `before` in `Record`, and the functions that say which page a link means and who stands at an address. Files: `crates/contract/src/{fact,store,wire,lib}.rs`, new `crates/contract/src/{address,moves}.rs`. `cargo test -p factkeep-contract`
- [x] 1.2 The recipe and its limits. `Write` and `Record` get the field in 1.1, so this comes after it. File: new `crates/contract/src/recipe.rs`. `cargo test -p factkeep-contract`

## 2. The shared suite

- [x] 2.1 Behaviours for the id, the move, the old address, the address that was given away, a read before a move, news of a move, two movers at once, `before`, and the recipe. A place with 10,000 pages in one commit, with its time. Red in all four stores. Files: new `crates/conformance/src/moving.rs`, `crates/conformance/src/{lib,behaviours}.rs`. `cargo test -p factkeep-conformance`

## 3. The stores, each by itself

- [x] 3.1 Memory. File: `crates/store-memory/src/lib.rs`. `cargo test -p factkeep-store-memory`
- [x] 3.2 SQLite: the table with its triggers, format 3, the step from format 2, killed at any moment. Files: `crates/store-sqlite/src/{lib,file}.rs`, `schema.sql`, `crates/store-sqlite/tests`. `cargo test -p factkeep-store-sqlite`
- [x] 3.3 Vault: the rename, the line in the commit, the recipe, a move cut short, news. Files: `crates/store-vault/src/{store,history,git,journal,note}.rs`, `crates/store-vault/tests`. `cargo test -p factkeep-store-vault`
- [x] 3.4 Vault: `follow_renames_from`, and a vault that never asked for it gives every answer of today. After 3.3. Files: `crates/store-vault/src/{config,history}.rs`, `crates/store-vault/tests`. `cargo test -p factkeep-store-vault`
- [x] 3.5 Remote, and an older server that refuses a move. Files: `crates/store-remote/src`, `crates/store-remote/tests`. `cargo test -p factkeep-store-remote`

## 4. The rules

- [x] 4.1 Staleness and past views by page. Files: `crates/core/src/{staleness,past,surface,testing}.rs`, new `crates/core/src/sources.rs`. `cargo test -p factkeep-core`
- [x] 4.2 The yes after a move, and places with power. Files: `crates/core/src/artifact/standing.rs`, `crates/core/src/{review,scopes}.rs`, new `crates/core/src/power.rs`. `cargo test -p factkeep-core`
- [x] 4.3 A check that nobody compares the key of a link outside the contract, with the list of places that still do. The list gets shorter in 5 to 8 and is empty in 9. File: new `xtask/src/links.rs`, `xtask/src/main.rs`. `cargo xtask check`
- [ ] 4.4 A recipe that holds a login is refused wherever a writer hands one in, by the rule of `crates/core/src/folder/keys.rs`. A store itself checks only the form and the length. So the check also stands on the server for `/v1/store/commit` and the tool `write`, or a program with a key goes around it. A test sends a login over HTTP both ways, and looks for it in the answer, the log and the store. Files: `crates/core/src/{lib,scopes}.rs`, `crates/app/src/change.rs`, `crates/server/src/{routes,tools}.rs`, new `crates/cli/tests/server/recipes.rs`. After 5.1. `cargo test -p factkeep-core`, and `cargo test -p factkeep --test server recipes::`

## 5. Moving by command

- [x] 5.1 `rename` as one move, with comments, decisions and a whole place. What it says before a dry run. Files: `crates/app/src/{change,load,ask,shapes,error}.rs`, `crates/app/tests/changing_facts.rs`. `cargo test -p factkeep-app`
- [x] 5.2 The command, its help and its document. Files: `crates/cli/src/{args,show}.rs`, `docs/{commands,limits}.md`. `cargo test -p factkeep`
- [x] 5.3 `factkeep init` writes `follow_renames_from` with the day of today, only in a new vault. Files: `crates/app/src/project.rs`, `crates/cli/tests/command_line.rs`, `docs/{facts,existing-notes}.md`. `cargo test -p factkeep`

## 6. The yes and the seal

- [ ] 6.1 A decision and its seal after a move, and the recipe beside the yes. Files: `crates/review/src/{desk,act,view,seal}.rs`, `crates/review/tests`. `cargo test -p factkeep-review`

## 7. Teams and the server

- [ ] 7.1 Tasks, locks, drafts and places after a move. The rights at both addresses, over every way in. Files: `crates/team/src/{claiming,pushing,placing,reviewing,writing,under,index,index/runs,journal,members,plugins,triggering}.rs`, `crates/team/tests`. `cargo test -p factkeep-team`
- [ ] 7.2 Links in words, the list of a space, and favourites and what was seen after a move. Files: `crates/server/src/{listing,holds,editor,favourites,day,keys}.rs`, `crates/core/src/folder/names.rs`. `cargo test -p factkeep-server`. The kept list of `listing.rs` holds a page under its key, so when the news name a page at its new key, the line at the old one goes. A test for it, also for a page that moved twice between two looks. The place is `Follower`
- [ ] 7.3 A step of a playbook fills in the recipe, and so does a tool that ran a query. Files: `crates/team/src/{steps,querying}.rs`. `cargo test -p factkeep-team`
- [ ] 7.4 The copy of a scope to an edge takes a move along as a move: within the scope, into it, out of it, and with an address that was given away. Until then it refuses, which `a_page_that_moved_stops_the_copy` checks. **Before 7.1 takes away the refusal in `stays`.** Files: `crates/app/src/edge.rs`, `crates/app/tests/edge.rs`, `knowledge/changes/keep-identity/specs/edge-stores/spec.md` with its scenario first. `cargo test -p factkeep-app --test edge`

The address of the move in `/v1`, its number and its tool for agents belong to `describe-one-interface`. The menu in the page belongs to `build-the-app-on-a-client`.

## 8. The folder

- [ ] 8.1 A file that was renamed: one that fits, two that fit, renamed and changed, among the rules, killed at every call. Files: `crates/sync/src/{round,send,index}.rs`, `crates/sync/tests`. `cargo test -p factkeep-sync`
- [ ] 8.2 A page that moved takes its file along. After 8.1. Files: `crates/sync/src/{round,disk,page}.rs`, `crates/core/src/folder/keys.rs`. `cargo test -p factkeep-sync`

## 9. Prove it

- [ ] 9.1 Move every page of the example, then run all its tests and walks again. Attack: an agent takes a rule away, an address of another space, two movers, a page that takes the place of an approved one. The list of 4.3 is empty. `cargo xtask verify`
- [ ] 9.2 Before and after with the benchmark of `measure-every-step`: open, list, search and save with no move, and with 1,000
- [ ] 9.3 Words in the [Glossary](../../Glossary.md), and the state of the decision notes

## What the owner decides

Until then we build on the recommended answers: see 13 in the design.

1. **An agent may not move a page that has a yes.** It asks a person. Recommended.
2. **An existing page may not take the address of a page that left,** in 0.1. A new page may. Recommended, because the other way costs the yes of the page that comes.
3. **In a vault, a rename by hand counts only after a date in the settings.** Recommended, because older vaults would otherwise get other version numbers.
4. **An address of a page that left can be given to a new page, if someone says so.** Recommended. The other way is never.
