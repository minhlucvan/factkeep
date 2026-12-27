# Tasks

The owner's go covers the build, after the lead has reviewed this plan. Each task is one sitting: the failing test first, breaks on purpose, then green, all of it in `verification.md`. **Order:** 1 → 2 → 3 → 4 → 5, 6 and 7 at the same time → 8. After each part `evals/speed/speed.py compare` runs against the build before. If an ordinary read or save is slower, the work stops there.

## 1. The contract

- [ ] 1.1 `Tree` as a pure rule: entries, the address of an item at any moment, what an address means, no circle, one name, trash, the longest address below. Failing test first: random moves against a slow model, with old addresses, and views as of and public by any date. Files: new `crates/contract/src/tree.rs`. `cargo test -p factkeep-contract`
- [ ] 1.2 The id from commit, time and first address. Failing test: one more fact in the first commit changes no other id. File: `crates/contract/src/address.rs`. `cargo test -p factkeep-contract`
- [ ] 1.3 Whose a comment, a decision and a link of an earlier program is. Failing test: `plan` moved, and a new `plan` stands there. File: `crates/contract/src/tree.rs`. `cargo test -p factkeep-contract`
- [ ] 1.4 The shapes: entries in a commit and in news, the second form of `Expected`, the id in a link, ids from outside for a copy. Old forms stay until 3. Files: `crates/contract/src/{store,fact,wire,lib}.rs`, `crates/contract/tests/shapes.rs`. `cargo test -p factkeep-contract`

## 2. The shared suite and the stores

- [ ] 2.1 Behaviours, red in all four stores: each scenario of `tree` and `store`, a commit that moves and writes, two that would make a circle, a folder with 10,000 pages in one entry with its time, a yes and a write that come during a move. Files: new `crates/conformance/src/tree.rs`, `crates/conformance/src/behaviours.rs`. `cargo test -p factkeep-conformance`
- [ ] 2.2 Memory. File: `crates/store-memory/src/lib.rs`. `cargo test -p factkeep-store-memory`
- [ ] 2.3 SQLite: format 4, triggers, formats 2 and 3 taken over with every row as it was, killed at any moment. Files: `crates/store-sqlite/src/{lib,file}.rs`, new `tree.sql`, `crates/store-sqlite/tests`. `cargo test -p factkeep-store-sqlite`
- [ ] 2.4 Vault: a folder and its one line, a note with its own key, files that are not ours, a move cut short, `format = 2`. Files: `crates/store-vault/src/{store,history,git,journal,config,care}.rs`, `crates/store-vault/tests`. `cargo test -p factkeep-store-vault`
- [ ] 2.5 Vault: a folder that a person renamed, trash and return, and a vault of today with comments and old renames. After 2.4. Files: `crates/store-vault/src/{history,store}.rs`, `crates/store-vault/tests`. `cargo test -p factkeep-store-vault`
- [ ] 2.6 Remote with protocol 2, and an older program on each side. Files: `crates/store-remote/src/lib.rs`, `crates/store-remote/tests`. `cargo test -p factkeep-store-remote`

## 3. What hangs on an item names its id

- [ ] 3.1 Links, staleness and past views by id. The code that asks which page a link means goes away. Files: `crates/core/src/{sources,staleness,past,surface}.rs`. `cargo test -p factkeep-core`
- [ ] 3.2 Comments, decisions, seals and views by id. Nothing is carried along any more. Files: `crates/contract/src/{review,collection}.rs`, `crates/review/src/{desk,act,view,seal}.rs`, `crates/app/src/{moving,change,load}.rs`. `cargo test -p factkeep-review -p factkeep-app`
- [ ] 3.3 Tasks, locks and scopes by id, and one `Tree` in the team. Files: `crates/team/src/{index,index/names,moving,placing,claiming,pushing,writing}.rs`. `cargo test -p factkeep-team`
- [ ] 3.4 Favourites, what was seen, lists and the index. First the address leaves `words`. Files: `crates/server/src/{kept,listing,trash,holds,editor}.rs`, `crates/server/src/index`. `cargo test -p factkeep-server`
- [ ] 3.5 `moves.rs`, `Before`, `anew` with its versions, and the field `trashed` go away. The check `page links` becomes one that no code keeps an address. Files: `crates/contract/src/{moves,address,artifact}.rs`, `crates/conformance/src/moving.rs`, `xtask/src/links.rs`. `cargo xtask check`

## 4. Power and moves

- [ ] 4.1 The yes in a place with power, for a folder that moved or got another name. Files: `crates/core/src/{power,scopes}.rs`, `crates/core/src/artifact/standing.rs`. `cargo test -p factkeep-core`
- [ ] 4.2 The rules for a move: both places, power on the way and below, a page that a task holds, and what a folder that moves at the same moment does to a write and to a yes. Try each moment, as `between.rs` does. Files: `crates/team/src/{moving,writing,reviewing}.rs`, `crates/team/tests/{moving,between}.rs`. `cargo test -p factkeep-team`
- [ ] 4.3 **Waits for the word of the owner.** An agent moves a page with a yes in an ordinary place, and a new page says which approved one stood there. Files: `crates/team/src/moving.rs`, `crates/review/src/view.rs`, `crates/cli/tests/server/attacks.rs`. `cargo test -p factkeep-team -p factkeep-review`

## 5. Rights

- [ ] 5.1 The fact of a right, and what someone may do at an address. Files: new `crates/contract/src/access.rs`, new `crates/team/src/access.rs`, `crates/team/src/team.rs`. `cargo test -p factkeep-team`
- [ ] 5.2 Each way to write asks for the right at the item, and a move says before what it changes. Attacks over HTTP, MCP and the calls of a store: a shortcut, an old address, an id, a move at the same moment, an agent that wants more. Files: `crates/team/src/{writing,moving}.rs`, `crates/server/src/{workspace,routes}.rs`, `crates/cli/tests/server/attacks.rs`. `cargo test -p factkeep --test server`

## 6. Folders on a computer, and copies

- [ ] 6.1 A renamed file and a renamed folder are one move: one that fits, two that fit, renamed and changed, killed at every call, and in the brakes. Files: `crates/sync/src/{moving,round,send,index}.rs`, `crates/sync/tests`. `cargo test -p factkeep-sync`
- [ ] 6.2 A folder that moved in the space moves on the disk. Files: `crates/sync/src/{moving,disk,round}.rs`. `cargo test -p factkeep-sync`
- [ ] 6.3 The copy of a scope keeps ids, follows a folder in, out and back, and the folders above. Files: `crates/app/src/{edge,replay}.rs`, `crates/app/tests/edge.rs`. `cargo test -p factkeep-app --test edge`

## 7. What people and agents use

- [ ] 7.1 The commands and the actions: move, trash, bring back, shortcut, give and take a right, each with a dry run. Files: `crates/cli/src/{args,show}.rs`, `crates/server/src/api`, `docs/commands.md`. `cargo test -p factkeep`
- [ ] 7.2 The app: a move by dragging and by the menu, a shortcut, and who may do what in a folder. After `build-the-app-on-a-client` has its lists. Files: `crates/server/web`. The walks

## 8. Prove it

- [ ] 8.1 The two spaces of `moved.rs` again, where whole folders moved, also there and back. Files: `crates/cli/tests/server/moved.rs`. `cargo test -p factkeep --test server moved::`
- [ ] 8.2 Speed: `speed.py compare` and `moved.py` against `c0cbeba`. A folder of 10,000 pages is one entry over a server. Files: `evals/speed`. `python3 evals/speed/moved.py --folders 10,1000,10000`
- [ ] 8.3 Words in the [Glossary](../../Glossary.md), the decision notes, and `cargo xtask verify`
