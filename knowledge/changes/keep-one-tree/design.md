# Design

## Context

The owner decided on 27 December 2026 to compare four structures and to build the best one. The lead compared them and chose the tree with a disposable copy of the addresses. This plan was written after an attempt to break that choice, with 300 invented spaces and random moves. What was found is in the rules below.

Facts about the code of today that decide most of this:

- `FactId::of` makes an id from the commit, the place among the new facts of that commit, and a mark of its time.
- `has_power` reads power from names: `handbook` and `agents` at the top, and `playbooks`, `tips`, `plugins` and `how-we-work` anywhere.
- An expectation of a write names a key and a version. If a page moves, the key notices it. If a folder above it moves, nothing would.
- Trash is a field of the content, `trashed`. A folder has no content.
- `words` in `index.db` holds the address beside the text of each page.

## Goals / Non-Goals

**Goals:** a move of anything is one entry and one commit, in every store. Nothing hangs on an address. The past stays as it was.

**Non-goals:** hiding, denying, merging folders, an id in a file of a person.

## 1. The shapes

| Shape | Holds |
| --- | --- |
| Item | A permanent id. It has content, or none, and then it is a folder. Either can have items below |
| Entry | Item, the item above it, the name, whether it is in the trash, the commit. Only added, never changed |
| Version | Content of an item, as now. A move adds none, and an entry adds none |

The newest entry up to a commit says where an item stood then. Two items with the same item above never have the same name, unless one is in the trash. No item stands below itself.

`Key` stays the type of an address, and everybody still writes addresses. `Record.key` is worked out on reading, for the moment that was asked for. A folder that nobody made by itself begins with the first item below it.

What is ours below `sys/` stays outside the tree: tasks, locks, logs and reviews. They have keys and do not move. The key of a comment holds the id of its page, so `sys/reviews/ID/c1` never has to follow.

**Rejected:** a type `Address` beside `Key`. It would change about 900 places and find no fault. **What would reverse it:** keys that people see must allow capitals or spaces.

## 2. The id

The id is the number of the first commit, and ten characters worked out from the time of that commit and the first address.

Today it holds the place among the new facts of the commit. If a setting of a vault makes one more note a fact, each place after it shifts by one, and each id then means the **next** page. As long as only a favourite hangs on it, that is a nuisance. With a right or a decision on it, it is a hole. With the first address in it, an id is right or it gives nothing.

- Who guesses an address can check the guess against an id. That says nothing new, because whoever has an id may read all of the space.
- If two addresses of one commit give the same ten characters, the commit is refused. The author tries again, and the time differs.
- A folder that existed before the page at its address keeps its id when it gets content.

**Rejected:** a random id. A vault has no place for it outside the notes.

## 3. A commit

A commit holds writes, entries and what the author saw. All of it counts, or nothing.

- **Existing things are named as they stood before the commit, new ones as they stand after it.** So one commit can move `teas` to `drinks` and write a new `teas/list`, and two items can trade places. The rules of the tree are asked for the state after the commit, not for each step.
- **`Expected` gets a second form:** neither this item nor any item above it has another entry since commit N. The store looks at it in the same moment as at the versions. Every write through the team sends it, with the commit at which the rights were checked. A yes sends the commit that the person saw.
- **Two moves that would make a circle** cannot both arrive, because each store takes one commit after the other, and the second one finds the first.
- **The address below that gets longest** must fit into a key. The move reads the names below for that.

**Rejected:** let the team check the rights again after the commit. Then something was written that nobody was allowed to write.

## 4. What an address means

1. The item that stands at exactly this address now.
2. Else the one that stood at exactly this address last, with everything above it at that time.
3. Else nothing.

Reading part by part is wrong. If `teas` became `drinks` and someone starts a new `teas`, each old address below it would end in the new folder. In the model that was one in five of all old addresses. The search goes down over all that ever stood in each part, and keeps only the times at which all parts fit. In the model it looked at 16 entries at most. It stops at 10,000 and says that the address is not clear.

A write to an address that was left is refused with the new one, as now. To make something new there, its author says so. That holds for the folder above, too: else a slow save would bring back a folder that was just renamed.

**A link to a fact** holds the id, the version, and the address as it was written. The program that saves it fills in the id. If the writer gave none, and more than one item had this version at this address, the write is refused and both are named. So versions start at 1 everywhere, and an existing page may go to an address that another one left.

**A link in the words of a page** stays as it is, and names both if two are meant, as now.

## 5. The past

- **As of a date:** entries count up to the commit of that date. An item without one is not there.
- **Public by a date:** the same. But an item that was recorded later counts from its first entry, as its key does now. If two items get one address by that, the one that was there first has it, and the other is left out. The random spaces showed no circle in either view.
- The name of a folder has no public date of its own. A view gives it only as far as something below it is shown.

## 6. Trash

An entry can say that an item is in the trash. It keeps its place and its name, and the name is free for others. All below it is in the trash too, without an entry of its own. An entry brings it back. If its name is taken, or its folder is in the trash, the program asks for another place.

The version stays, so the yes stays. In a place with power it was given before the item came back, so it is asked for again. The field `trashed` of the content goes away.

Today the trash adds a version, so what rests on the page gets stale. That must stay, so staleness asks for the trash too. After the return the facts above are sound again, which they are not today.

**Rejected:** a folder for the trash. Then the address of something in the trash is lost, and a view of the past shows it at a place where nobody put it.

## 7. Shortcuts

A shortcut is an item whose content is the id of another one. Whether an item is one never changes, so no chain and no circle can come later. No address leads through a shortcut, and no list, copy or folder on a disk goes into one by itself. It gives no right. If its item is in the trash, it says so.

In a vault it is a small note of ours that names the address. A link in the file system would not work on every computer.

## 8. Power

A place has power by its name, as now. An item with content that has power counts only with a yes that is younger than each entry **from the item up to the folder that gives the power**. So a folder that is renamed to `playbooks` asks for a yes for each page in it. If `sales` moves, `sales/tips` keeps its yeses, because what they are about moved along.

A move needs the right to approve if the item has power before or after it, or if something below it has. For the second, a list of the few names with power is enough.

## 9. Rights

A right is a fact at `sys/access/ID`: who, and `work`, `approve` or `manage`, the words of the roles we have. So it has versions, a date and an author, and no store learns anything new. It holds for the item and all below.

- Rights only add. What someone may do is the most that the role in the space and the rights on the way up give.
- Only who may manage an item gives rights on it. Nobody gives more than they have. An agent never gets `approve` or `manage`.
- **A move that changes who may write** is told before. An agent does not make it: it could give a folder away, or take it from those who have a right only there.
- One check at a folder is enough for all below, except for power and for a page that a task holds. Both are few and are looked up.

**Rejected:** a rule that denies. Then the order of rules counts, and a right cannot be read off one line.

## 10. The stores

| Store | How it keeps an entry |
| --- | --- |
| Memory | A list, and the newest by the item above and the name |
| SQLite | Tables `items` and `entries` with triggers that refuse a change. Format 4. Formats 2 and 3 are taken over in one transaction, and no stored row changes |
| Vault in Git | The folder or file is renamed. The commit has one line, `Factkeep-Moved: teas/ drinks/`. Trash and return have a line each |
| Remote | Protocol 2. An older program is told to update, as now |

**A vault stays a folder of a person.**

- Git writes a line for each file anyway. A folder of 10,000 notes took 0.9 s and 20,000 lines in the log. One entry makes it simpler there, not faster.
- A note that names its own key gets that one line changed.
- Git keeps no empty folder, and our commits count only if they touch a file. So in a vault a folder begins with its first page, and an empty one is refused with that reason.
- A folder that a person renames by hand is one move if all that it held stands unchanged in the new place and nothing is left. Else each note counts for itself. Both only from the date in `follow_renames_from`.
- What of a person lies in the folder and is not ours goes along, as in Finder. If something lies at the new place already, the move is refused.
- `factkeep.toml` gets `format = 2` with the first line for a folder. An older program refuses a field that it does not know. Else it would take each page for a new one.
- A move on a side branch comes in with a merge and is not seen, as now. Then the pages are new, and rights and yeses are asked for again. Nothing is given by mistake.

**An edge keeps the ids of its ledger.** Decisions name ids, and a seal covers them, so a translation would break each yes. Only an empty store that becomes a copy takes ids from outside. It also gets the entries of the folders above its scope, with their names and nothing else.

**What an earlier program wrote stays as it is.** A Git history cannot be made anew, and the promise of SQLite is that no stored row changes. So:

- A comment or a decision at `sys/reviews/ADDRESS/…` belongs to the item that this address meant at the commit that stored it. One function in the contract says so, for old keys and new ones. New ones hold the id.
- A link without an id means the item at its address at the commit that stored it, by the version.
- The items and entries of an old store are worked out: from the first version of each fact, and from the moves of format 3. A favourite of a test space, which holds an id of the old form, is given the new one when the space is opened.

This is the price that keep-identity did not want to pay: a second way to find old reviews. It is paid once, in one place, and no page carries its reviews along any more.

## 11. The copy of the addresses

`index.db` holds the address of each item, for lists, counts and search. It may be lost at any time. It follows an entry of a folder in one statement. For that the address leaves the table `words`: today a new address would write all words of the page again. The team and the server hold one `Tree` in memory, from `crates/contract`, and no address anywhere else.

## 12. How large

Lines without empty ones, estimated from the files of today. They are a plan and not a promise.

| Where | Goes | Comes | Files |
| --- | --- | --- | --- |
| `contract` | 500 | 900 | `moves.rs` and most of `address.rs` go. New `tree.rs`, `access.rs`. `store.rs`, `fact.rs`, `wire.rs` |
| `conformance` | 450 | 700 | `moving.rs` becomes `tree.rs` |
| Four stores | 150 | 800 | `store-memory/lib.rs`, `store-sqlite/{lib,file}.rs`, new `tree.sql`, `store-vault/{store,history,git,config,care}.rs`, `store-remote/lib.rs` |
| `core` | 180 | 200 | `sources.rs`, `power.rs`, `past.rs`, `artifact/standing.rs`, `scopes.rs` |
| `app` | 350 | 300 | `moving.rs`, `change.rs`, `load.rs`, `edge.rs`, `replay.rs` |
| `review` | 120 | 80 | `desk.rs`, `act.rs`, `view.rs`, `seal.rs` |
| `team` | 350 | 500 | `moving.rs`, `writing.rs`, `placing.rs`, `index.rs`, `index/names.rs`, `claiming.rs`. New `access.rs` |
| `server`, `sync`, `cli` | 300 | 600 | `listing.rs`, `trash.rs`, `holds.rs`, `kept.rs`, `index/`, `sync/{moving,round,send}.rs`, `cli/{args,edge}.rs` |
| `xtask` | 160 | 60 | `links.rs` becomes a check that no code keeps an address |
| Tests | 1,500 | 2,000 | |

Together about 4,100 go and 6,100 come.

## 13. What this replaces in keep-identity

| Promise there | Here |
| --- | --- |
| Every fact has an id | Stays. It is made in another way, and folders have one |
| A move changes the address and nothing else | Stays, and one entry is enough for a folder |
| An old address leads on | Stays, and is told for a whole address |
| An address is not given away in silence | Stays for a new page. An existing page may now go there, and versions no longer start above |
| A page names the ones before it | Goes. A link holds the id |
| What belongs to a page goes with it | Holds without any work. A page that a task holds still does not move |
| Links in words lead on, what a person keeps stays | Stay |
| Nobody moves around a rule | **Changes, and waits for the owner:** a yes no longer stops an agent in an ordinary place |
| A renamed file is the same page (8.1, not built) | Is built here |

## Risks / Trade-offs

- **An ordinary read or save gets slower.** → The benchmark after each part. If it is clearly slower, we stop and talk.
- **Code keeps an address and does not follow.** → No address stands anywhere but in `Tree` and `index.db`, and a check says so. The test that compares a moved space with one that never moved stays, and gets folders.
- **An agent puts its own page where an approved one stood.** → The page says so and leads to the approved one.
- **It is a big change late.** → Each part leaves everything passing. Until part 3 nothing that people see changes.

## Migration Plan

1. `keep-identity` is merged and archived, without 8.1.
2. The parts in the order of the tasks, each merged by itself.
3. Going back: until part 2 the old code is there. After that, a copy of the file from before. A vault goes back as long as no folder moved and nobody commented with the new program.

## Open Questions

1. **For the owner:** may an agent move a page that has a yes, in an ordinary place? Recommended: yes, with the two guards in 9 and in the risks. Task 4.3 waits for it.
2. **For the lead:** is a move that changes who may write refused to agents only, or does it need `manage` for people too? Recommended: agents only. A person is told before, and can take it back.
