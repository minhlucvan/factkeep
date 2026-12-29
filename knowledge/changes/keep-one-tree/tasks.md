# Tasks

Each task is one sitting: the failing test first and its red output kept, then green, then breaks on purpose, all of it in `verification.md`. No code before the lead has reviewed this plan.

**Order:** 0 → 1 → 2 → 3 and 4 → gate A → 5, 6 and 7 → gate B. Steps 1 to 4 come into the main branch together. After each step `evals/speed/speed.py compare` runs. If an ordinary read or save is slower and no cause is found in one sitting, the work stops there. It stops too if a vault cannot keep a promise that the others keep, or if step 3 does not make the code smaller.

## 0. The base

- [ ] 0.1 `c0cbeba` and the other finished branches are in the main branch, `keep-identity` is archived without 8.1, and the checker has measured this commit alone on the computer. By the lead

## 1. The contract

- [x] 1.1 `Tree` as a pure rule: entries, the address of an item at any moment, what an address means and who else stood there, no circle, one name, a page without words, trash with a mark for each item, shortcuts, the longest address below. Failing test first: `model.py` and `break.py` in Rust, 200 random worlds against a slow and simple one, with each past view and a tree built anew from a list of entries. All entries of a commit are taken at once. Files: new `crates/contract/src/{tree,tree/plan}.rs`, new `crates/contract/tests/tree.rs`. `cargo test -p factkeep-contract`
- [x] 1.2 The id from commit, time and first address. Failing test: one more fact in the first commit changes no other id. File: `crates/contract/src/address.rs`. `cargo test -p factkeep-contract`
- [x] 1.3 Whose a comment, a decision and a link of an earlier program is, and an old version with `trashed` as an entry. Failing test: `plan` moved, and a new `plan` stands there. Files: new `crates/contract/src/tree/earlier.rs`, new `crates/contract/tests/earlier.rs`. `cargo test -p factkeep-contract`
- [x] 1.4 The new shapes of design 3: `Entry`, `Spot`, `Change`, `Still` for "nothing moved since", and `Pointer` for an item without a version. Files: `crates/contract/src/{tree,lib}.rs`, `crates/contract/tests/shapes.rs`. `cargo test -p factkeep-contract`
- [x] 1.5 When a yes counts in a place with power, from a key, its `since` and the commit of the yes. Failing test: `power.py` in Rust, and each of the two other rules as a break. What is below `types/` at the top has power, and `collection.views` there counts without a yes. An agent still neither moves it nor throws it away. `collection.rules` has power for moves in every place, so an agent does not move `shop` away from its rule. One test with a row for each address of the table in design 8, and each row before and after a move into and out of `types/`, `handbook/` and `agents/`. `standing` asks it in 3.2, once a record has its `since`. Files: `crates/core/src/power.rs`, new `crates/core/tests/power.rs`. `cargo test -p factkeep-core`

## 2. The shared suite and the stores

- [x] 2.0 The new fields in old shapes, which touch every crate: entries in a commit and in `Changed`, `since` and `trashed` of a record, the id of what cannot be read, what `scan` can be asked for, the id in a link, ids from outside for a copy. Old forms stay until 3.6. Files: `crates/contract/src/{store,fact,wire,changed}.rs`, `crates/contract/tests/shapes.rs`, and each place that builds one of them. A store implements `apply`, which takes a whole `Commit`, and `commit` stays for whoever only writes. `Dependency::new`, `Unreadable::new`, `Page::first` and `Page::next` make the common form, so that the next field changes no other place. Until a store has its tree it refuses the new things. `cargo test -p factkeep-contract`
- [ ] 2.1 Behaviours, red in all four stores: each scenario of `tree` and `store`, a commit that moves and writes, two that would make a circle, a page with 10,000 below it in one entry with its time, the first word on a page without words, a yes and a write that come during a move, and a `Still` that names a commit which is not there: it is refused, for it would always hold. Files: new `crates/conformance/src/tree.rs`, `crates/conformance/src/behaviours.rs`. `cargo test -p factkeep-conformance`
- [ ] 2.2 Memory. File: `crates/store-memory/src/lib.rs`. `cargo test -p factkeep-store-memory`
- [ ] 2.3 SQLite: format 4, triggers, formats 2 and 3 taken over with every row as it was, killed at any moment. A folder with 50,000 pages, read in parts of 500, is measured against the store of before; if it is slower, a listing begins at `after` and not at the first name. Files: `crates/store-sqlite/src/{lib,file}.rs`, new `crates/store-sqlite/src/tree.sql`, `crates/store-sqlite/tests`. `cargo test -p factkeep-store-sqlite`
- [ ] 2.4 Vault: a note and the folder beside it with one line, a page without words, a note with its own key, files that are not ours, a move cut short, `format = 2`. Files: `crates/store-vault/src/{store,history,git,journal,config,care}.rs`, `crates/store-vault/tests`. `cargo test -p factkeep-store-vault`
- [ ] 2.5 Vault: what a person does by hand to both or to only one, each row of the table in design 10, trash and return, a shortcut, and a vault of today with comments and old renames. After 2.4. Files: `crates/store-vault/src/{history,store}.rs`, `crates/store-vault/tests`. `cargo test -p factkeep-store-vault`
- [ ] 2.6 Remote with protocol 2, and an older program on each side. Files: `crates/store-remote/src/lib.rs`, `crates/store-remote/tests`. `cargo test -p factkeep-store-remote`

## 3. What hangs on an item names its id

- [ ] 3.1 Links, staleness and past views by id. The code that asks which page a link means goes away. Files: `crates/core/src/{sources,staleness,past,surface}.rs`. `cargo test -p factkeep-core`
- [ ] 3.2 Comments, decisions, seals and views by id. Nothing is carried along any more. Files: `crates/contract/src/artifact.rs`, `crates/core/src/{power,scopes}.rs`, `crates/core/src/artifact/standing.rs`, `crates/review/src/{desk,act,view,seal}.rs`, `crates/app/src/{moving,change,load}.rs`. `cargo test -p factkeep-review -p factkeep-app`
- [ ] 3.3 Tasks, locks and scopes by id, and one `Tree` in the team. Whether a folder still has something is one question to the tree, not a walk over every page (`is_left` in `crates/server/src/kept.rs`). Files: `crates/team/src/{index,index/names,moving,placing,claiming,pushing,writing}.rs`. `cargo test -p factkeep-team`
- [ ] 3.4 A move goes around no rule, with the roles of today: both places, power on the way and below, a page that a task holds, the files beside a page that nobody moves alone and no agent throws away or brings back, and a move above in the same moment as a write or a yes. It must be there at gate A, else renaming a page to `playbooks` makes rules of all below it. Files: `crates/team/src/{moving,writing,reviewing}.rs`, `crates/team/tests/{moving,between}.rs`. `cargo test -p factkeep-team`
- [ ] 3.5 The wish of an agent to put something approved into the trash, and what an agent does not bring back. Files: `crates/contract/src/{artifact,reserved}.rs`, `crates/review/src/{act,view}.rs`, `crates/team/src/{editing,journal}.rs`, `crates/server/src/trash.rs`. `cargo test -p factkeep-review -p factkeep-team`
- [ ] 3.6 The copy of a scope keeps ids, follows a page in, out and back with all below it, and the names above. It reads the shapes that go away in 3.8. Files: `crates/app/src/{edge,replay}.rs`, `crates/app/tests/edge.rs`. `cargo test -p factkeep-app --test edge`
- [ ] 3.7 A round never puts a page into the trash that has something below it because its own file is gone. Failing test: `teas.md` deleted, three rounds, and `teas/` is whole. It must be there at gate A, because the trash takes all below along from then on. Files: `crates/sync/src/{round,moving}.rs`, `crates/sync/tests/round.rs`. `cargo test -p factkeep-sync`
- [ ] 3.8 `moves.rs`, `anew` with its versions, and the field `trashed` go away. Files of a folder on a computer still follow a page that moved. The check `page links` becomes one that no code keeps an address. Files: `crates/contract/src/{moves,address,artifact}.rs`, `crates/conformance/src/moving.rs`, `crates/sync/src/moving.rs`, `xtask/src/links.rs`. `cargo xtask check`

## 4. The index and the news

By the owner of `save-the-index`, with the forms of 1.4. Details in `one-tree/INDEX.md` of the shared notes.

- [ ] 4.1 Lines by item, with the address as a copy and its words in a table of their own. An entry, the yeses and `upto` in one transaction. The proof holds a record and an entry. Files: `crates/server/src/index`. `cargo test -p factkeep-server`
- [ ] 4.2 Lists, search, counts and trash follow an entry, pages without words are in the lists, and the search finds them by their address only, and an old address in a link leads on. Files: `crates/server/src/{listing,trash,holds,editor}.rs`. `cargo test -p factkeep-server`
- [ ] 4.3 One entry is one piece of news with both addresses, for the app and each program that listens. Favourites and what was seen by id. Files: `crates/server/src/{kept,workspace,routes}.rs`, `crates/server/page`, `web/client`. `cargo test -p factkeep --test server`

**Gate A.** Step 8 without 8.8, with 10,000 random worlds. The lead looks first at the two other rules for power as breaks (1.5), a slow save against a move above it (2.1, 3.4), an old SQLite file and an old vault (2.3, 2.5), and the lines of step 3 before and after, counted without tests. Then the lead merges 1 to 4.

## 5. Rights

Design 9 and 9b. The lead reads them before anything of this step is built. Steps 1 to 4 do not change by it.

- [ ] 5.1 Names, first and by itself: a key for a name that had one before needs the word that it is the same person. Files: `crates/server/src/{keys,members,join}.rs`, `crates/cli/src/args.rs`. `cargo test -p factkeep --test server`
- [x] 5.2 **Before steps 3 and 4, as a commit of its own, because three other changes wait for it.** `Walls` and `Sight` as a pure rule: members, sharing, desks, the narrower view for work, and what a move over an edge changes. The fact of access. Failing test first: random worlds against a slow rule. Files: new `crates/contract/src/access.rs`, new `crates/core/src/walls.rs`, new `crates/core/tests/walls.rs`. `cargo test -p factkeep-core`
- [ ] 5.3 The places below `sys/` as one enum, and what each is about. Failing test: a task with one closed input. Who plans a new place adds its line: `sys/suggestions`, `sys/today`, runs. Files: `crates/contract/src/reserved.rs`, new `crates/core/src/about.rs`. `cargo test -p factkeep-core`
- [ ] 5.4 The test with two worlds, red over every route, tool, command and call. It comes before the doors, and it takes its questions from the tables, so that a new route without one fails. The red output over every route stays in `verification.md`, for it says how much is open today. Files: new `crates/cli/tests/server/walls.rs`, `crates/server/src/api/table.rs`. `cargo test -p factkeep --test server walls::`
- [ ] 5.4b **Before the first closed page: two readers and the worked-out values of a kind, over the server.** In 0.3 `Caller::may_see` answers yes to all, so only the function itself has this test, `nothing_differs_because_of_a_page_that_is_hidden` in `crates/core/src/formula/pages_tests.rs`. Here two people ask for the same page and the same view, in both orders, with a hidden batch that has a weight, none, and one that nobody can read, also two sums below: a value, a count or a reason never differs from a space that never had those pages. Files: `crates/cli/tests/server/computed.rs`, `crates/server/src/kinds.rs`. `cargo test -p factkeep --test server computed::`
- [ ] 5.5 The view, and behind it the store, `changed` with its new field, and the files. `Workspace` gives its fields to nobody else. Files: new `crates/server/src/view.rs`, `crates/server/src/{workspace,caller,routes,files}.rs`, `crates/contract/src/store.rs`, `xtask/src/boundaries.rs`. `cargo test -p factkeep-server`
- [ ] 5.6 The team: its public questions get a glimpse, what finds a double looks only at what the asker sees, and a refusal names nothing that is not seen. Files: new `crates/team/src/glimpse.rs`, `crates/team/src/{team,index,claiming,error}.rs`. `cargo test -p factkeep-team`
- [ ] 5.7 Lists, search, the table of files, and the news. A line of news that is open and a claim that runs, when someone is taken out. With the author of the index, who calls `Sight` and writes no rule of their own. Files: `crates/server/src/index`, `crates/server/src/{listing,news}.rs`. `cargo test -p factkeep-server`
- [ ] 5.8 Writing: the level in a space, a move over an edge, a name at the top, a new space with its ending, the home of a task with each place that its result goes to, and one function that says who can read there. The server adds its own `Still` from the commit at which it asked for the rights, and never takes the one of the client for it. Which pages get another type is said there too, but the author of the types writes that call. Files: `crates/team/src/{writing,moving,claiming}.rs`, `crates/server/src/workspace.rs`. `cargo test -p factkeep-team`
- [ ] 5.9 A copy and a folder in step after someone sees more or less. Failing test: taken out, three rounds, and each file is whole. Files: `crates/app/src/edge.rs`, `crates/sync/src/round.rs`. `cargo test -p factkeep-sync -p factkeep-app`
- [ ] 5.10 Attacks from the list of functions of the design: 42 that must leave something out, 12 that change who sees, 9 that could carry words over. Each door opened once on purpose. File: `crates/cli/tests/server/attacks.rs`. `cargo test -p factkeep --test server attacks::`
- [ ] 5.11 **The last of this step, in a commit of its own that can be left out. After a yes of the owner in words, see the open question.** Nothing waits for it. An agent moves a page with a yes in an ordinary place, and a new page says which approved one stood there. Files: `crates/team/src/moving.rs`, `crates/review/src/view.rs`, `crates/cli/tests/server/attacks.rs`. `cargo test -p factkeep-team -p factkeep-review`

## 6. What people and agents use

- [ ] 6.1 The commands and the actions: move, trash, bring back, shortcut, give and take a right, each with a dry run. Files: `crates/cli/src/{args,show}.rs`, `crates/server/src/api`, `docs/commands.md`. `cargo test -p factkeep`
- [ ] 6.2 The app: a move by dragging and by the menu, a shortcut, a page without words, the trash with all below, who may do what, how many are below before a move or the trash, and one yes for all below after showing them. After `build-the-app-on-a-client` has its lists. Files: `web`. The walks

## 7. Folders on a computer

- [ ] 7.1 A renamed file, and a renamed file with its folder, are one move each: one that fits, two that fit, renamed and changed, killed at every call, and in the brakes. Files: `crates/sync/src/{moving,round,send,index}.rs`, `crates/sync/tests`. `cargo test -p factkeep-sync`
- [ ] 7.2 A page that moved in the space moves on the disk, its file and its folder. Files: `crates/sync/src/{moving,disk,round}.rs`. `cargo test -p factkeep-sync`

## 8. The retest, before each gate

- [ ] 8.1 The model with 10,000 worlds, now with rights at gate B. `cargo test --release -p factkeep-contract -- --ignored worlds`
- [ ] 8.2 One random work on all four stores, killed at every call, and two programs at once: a circle, a move and a save, a move and a yes. File: `crates/conformance/src/tree.rs`. `cargo test -p factkeep-conformance`
- [ ] 8.3 The two spaces of `moved.rs`, where pages with many below them moved, also there and back. This is the main test. File: `crates/cli/tests/server/moved.rs`. `cargo test -p factkeep --test server moved::`
- [ ] 8.4 Attacks over four ways in: a right by a move, a shortcut or a rename to `playbooks`, a rule taken out, a yes for a page that has just moved, an address of another space, a page of an agent where an approved one stood. File: `crates/cli/tests/server/attacks.rs`. `cargo test -p factkeep --test server attacks::`
- [ ] 8.5 Past views name no later place, also in `history`, `since` and the news. Files: `crates/conformance/src/tree.rs`, `crates/app/tests/moving.rs`. `cargo test -p factkeep-app --test moving`
- [ ] 8.6 What exists: SQLite of format 2 and 3, a vault that never moved anything, a copy of a real vault that is only read and of which nothing is written down, an older program with each new format, and the way back from the copy. Files: `crates/store-sqlite/tests/before.rs`, `crates/store-vault/tests/before.rs`
- [ ] 8.7 Speed against 0.1, by the checker, alone on the computer: open, save, list and search with one person and 64 agents. A move of a page with 10, 1,000 and 10,000 below it in under 0.5 s on SQLite, until lists and search show it. A vault is only measured. Memory with two trees, what gets stale by the trash, and yeses counted anew are measured too. `python3 evals/speed/moved.py --folders 10,1000,10000`
- [ ] 8.8 All walks, and new ones: move a page while someone writes below it, bring one back, give a right to one, by keyboard alone. At gate B
- [ ] 8.9 Each rule broken once on purpose. A break that no test notices is a missing test, or is named in `verification.md` with the reason why it changes no answer
- [ ] 8.10 Words in the [Glossary](../../Glossary.md): page and file set, and folder only for a disk. The decision notes, and `cargo xtask verify`
