# Design

## Context

See the proposal for why. Three facts about the code of today decide most of this:

- A link is `Dependency`: a key and a version. Stored versions hold them and are never rewritten.
- `rename` in `crates/app` writes the fact at the new key as version 1, marks the old one `superseded`, and gives each fact above it a new version.
- The key of a decision and of a comment holds the key of the page, below `sys/reviews/`.

## Goals / Non-Goals

**Goals:** a moved page is the same page for everything that names it. A store that never sees a move behaves as before, byte for byte.

**Non-goals:** an id in any file of a person. An id that is the same in two stores.

## 1. A move adds no version

A move is an entry in the ordered log of its own: a commit that says "the page at `a` stands at `b` from here". The version stays.

| | A move adds a version | **A move adds none** |
| --- | --- | --- |
| The yes, comments, `rests_on` | Each place that compares versions must learn "this one says the same as that one" | They name a version that did not change |
| If one place is forgotten | A page looks stale, or an old yes looks lost | Nothing is lost |
| Someone saves while another moves | Conflict | The save arrives, if it names the new address |
| The price | One more kind of news | News, history and the vault must tell of a move without a version |

**Rejected:** a version for each move. **What would reverse it:** a store that people need cannot keep an entry without a version.

"Never overwrite a stored version" holds: a move writes no version and changes none. `D-commits-add-versions` holds: it is a commit, with date and writer.

## 2. The id

`Record` gets `id`, given by the store. It is **worked out, not drawn**: the number of the first commit of the fact, and ten characters from the time of that commit and the first address, such as `F1042-K9F2A7QX3M`. The capital at the start makes sure that it is never a key. In Rust it is `FactId`, in every answer `id`.

- **Facts that exist have one at once.** No migration, no new version, no write.
- **All four stores give the same id for the same log,** so the shared suite can test it.
- **It finds its page without a table,** because the commit is in it. The ten characters catch a number that came again after a server went back to a backup.
- **It says nothing** about the name, and it is no secret and no right. Whoever asks passes the same check as for the key.

**Changed on 28 December 2026, before the first release.** The id held the place of the fact in its commit, such as `F1042-3-K9F2`. If a setting of a vault made one more note a fact, each place after it shifted, and each id then named the next page, with all that hangs on it: the steps of a page, suggestions, the limit of a mandate. [One tree](../keep-one-tree/design.md) needs the other form, and after a release every stored id would have to be translated. **The earlier form is no id any more:** nobody outside has one, and a published pattern can take in more later, but never less.

Two addresses of one commit give the same ten characters about once in 10^15 pairs. This is not refused.

**Rejected:** a random id. It needs a write for each fact that exists, and a vault has no place for it outside the notes. **What would reverse it:** a page must keep its id in a second store, for example when a space is split.

An id can be read like a key, at `sys/ids/` and the id in small letters. So a link that must never break needs no sixth call. Nothing is stored there, and no list shows it.

**The limit:** if someone rewrites the history of a vault, or changes its settings so that a commit counts that did not before, commit numbers shift, and ids with them. Version numbers do that today. An edit in a vault that is not committed has no id yet.

## 3. How a move is written

`Write` gets two optional fields. `commit` keeps its form.

- `from`: the page at this address goes to `key`. If the fact is the same as before, no version is added. That is the rule for repeated writes that exists. If it differs, it is a move with an edit, and one version is added.
- `anew`: a new page takes an address that another page left.

The author names the version that they saw at `from`, and that `key` is free. So two moves at once cannot both succeed. A page may go back to an address of its own. A page that exists MUST NOT go to an address that another page held: see 5.

A server of an older version refuses a field that it does not know, so it can never read a move as a second page.

**What follows a page** is the work of the action in `crates/app`, in the same commit: the comments and decisions below `sys/reviews/` move along, and so do the pages below, if the author asks for a whole place. A store cannot know this and does not try. If someone moves a page with a bare commit, its yes is not found, and is asked for again.

**After an address was given away,** the key of its decision is one that was left, too. So the first yes and the first comment of the new page are written with `anew`. Until then, a read of that key finds the decision about the page that moved. It names a version of that page, so it does not count here. This is the most dangerous place of the plan, and has a scenario of its own.

**Rejected:** reviews at a key with the id. Every review that exists would need a second way to be found.

## 4. What a read gives

| Asked | Answer |
| --- | --- |
| The address of now | The record. If it ever moved, `addresses` lists the earlier ones: key, last version there, the commit, the date and the writer of the move |
| An earlier address, or `sys/ids/ID` | The same record, whose `key` is the address of now |
| An address as of a day before the move | The old address gives the page under its old key. The new one gives nothing |
| The history | All versions, each with the key it was written at, and the moves between them |
| A list | Only addresses of the moment asked for |
| `changed` | A move brings the newest record again, although its version is not new |

**Why the new address gives nothing in the past:** Never 3. An answer there would tell a test of June that a page was moved in July, and perhaps to `archive/failed`. For the same reason `addresses` ends at the moment that was asked for. "Public by" shows the address of that date, or the first one if the fact was recorded later.

The app has a page open and wants its past. It takes the key from the history, so it needs no answer at the new address.

**A write to an earlier address is refused** and names the new one. A write that names the page by its id is refused too: rights, locks and places go by the address, so a write has to say it. Only a move names both, the id or key and the address that was seen, so that two moves cannot both succeed. Rejected: let it lead on like a read. The server decides by the key what a writer may do. A write that lands elsewhere would go around the handbook, the scope of a task or a lock.

## 5. What a link means when an address was given away

`plan` moved to `archive/plan` at version 5. Someone makes a new `plan`. Which one does `plan@3` mean?

**The new page starts its versions above the last one that stood there,** here at 6. So a key and a version name one page for ever, without looking at dates. A vault does this today when a note is deleted and written again.

- Up to 5, `plan` means the page that moved. From 6 it means the new one, or nothing as long as there is none. So whoever writes a link writes the address of now, and the commands do that by themselves.
- It is a pure rule over records, in one function of `crates/contract`. All code that compares links uses it.
- So a page that exists cannot take such an address: its versions could be too low. In 0.1 this is refused, with the way out: move its text into a new page there. This is a decision for the owner.

**The other page is named.** Whoever reads `plan` for the link `plan@3` gets the new page, and must be able to find the old one. So a record has `before`: for each address of the page, the pages that stood there earlier, each with its id and its last version there. The old page is read by its id, also after it moved again.

- `before` ends at the moment that was asked for, like `addresses`. "Public by" leaves out a page that was not public by then.
- An id in it gives no right. Reading that page passes the same check as any other.
- A page that exists never takes such an address, so only the address where a page began can have a page before it.

Rejected: never give an address away. People move `plan` to the archive **because** they want a new `plan`. Rejected: decide by the date of the link. A link that is written again without a change would then change its meaning in silence.

**Links in a text,** such as `[[plan]]`, name no version. If the address was only left, they lead on. If it was given away, the page says that two pages are meant, and names both. It never chooses.

## 6. The yes

The yes stays, because the version is the same. Two things need care:

- **The seal** covers the key. It is checked with the key that stands in the decision, not with the address of now.
- **Places with power:** the handbook, `how-we-work` of any scope, a playbook, a tip, a plugin, an agent. One function in `crates/core` says so. A decision made before the page came to such an address does not count there. Until the new yes, agents get what they get from a page that nobody approved. The app says this before the move.

A rule of a folder cannot move, because its pages name it.

An agent MUST NOT move a page that has a yes, or that lies in a place with power. Otherwise it could take a page out of the handbook without asking. It says in words what it wants to move, and a person does it.

## 7. Tasks, locks and drafts

- A page that a task holds cannot move until the task ends. The refusal is the one for a change.
- What a task takes in, and where its result shall go, lead on.
- If the place of a result moved into a place with power, or was given away, the yes asks for a place, as it does today when something stands there.
- A page that leaves the scope of a task is outside it from then on.

**Favourites** stand in `keys.db` by address, one list for each person. A page is kept there by its id from now on, because an address could lead to a new page. When the server starts, each stored address of a page gets the id of the page that stands there, once, before anything can move. A folder has no id. So the move of a whole folder also changes its address in these lists, after the commit. If the server stops between the two, the folder is missing from the list, and nothing else is wrong. How far a person has looked at a page (`seen`) stands there by address too, and gets the id in the same way.

## 8. The stores

| Store | How it keeps a move |
| --- | --- |
| Memory | A list of moves beside the versions |
| SQLite | A table `moves` with triggers that refuse a change, like the other two. Format 3. A file of format 2 gets the table when it is opened, in one transaction, and no stored row changes. An older program then refuses the file, because it would show a moved page as still there |
| Vault in Git | The file is renamed, and the commit message has a line `Factkeep-Moved: OLD NEW`, like the lines for the writer. If a note names its own key, only that line of it changes, and a file that was never called by its key stays where it is |
| Remote | The two fields of `Write` and those of `Record` on the wire. The server checks the rights at both addresses |

**A vault whose title is the file name:** a new last part is a new title. So this move has an edit, adds a version, and needs a new yes. The answer says so.

## 9. A file that was renamed outside

**In a folder that is in step:** one path is gone, one is new, and the bytes are those that both sides had last. If exactly one file and one path fit, it is a move by the login that keeps the folder. Else it is what it is today: one page in the trash and one new page. A rename counts in the brakes for many changes.

**When the app moves such a page,** its file moves on that computer inside the same part of the folder, and keeps its name. A file is never written over, and a file that agents take as an order does not move. A page cannot leave its part, because the next round would bring the file in again.

**A move that was made on a side branch** comes to the main line inside a merge, and the store reads only the main line. There it is a deleted note and a new one, unless the setting below is there and the note was only renamed.

**In a vault,** a rename without the line counts only from the date in the setting `follow_renames_from`. `factkeep init` writes it for a new vault. Without it, a vault that exists would get other version numbers, and links in its notes would mean something else.

## 10. A vault that never adopts this

No setting, no line in a commit: the same keys, versions, dates and links as before. The notes get no field. The suite runs on such a vault and compares every answer with the one of today, except for the id.

Facts that the old `move` made stay two facts. Nobody can tell for sure that they were one.

## 11. The recipe

`Write` and `Record` get `made`, beside `by` and not inside `Fact`:

| `how` | Holds |
| --- | --- |
| `formula` | The formula in words. Its inputs are in `rests_on` |
| `query` | The words of the query, and the commit at which it ran, or the date for a source outside |
| `script` | The fact that holds the script with its version, or a path with its SHA-256 |
| `step` | The playbook with its version, the step and the run |

- **Outside `Fact`,** because the same result from a second run must add no version. Else everything above would be stale each time.
- **It is a claim,** like the names of a writer. Nothing runs when someone reads it.
- **A newer script makes nothing stale.** The page says that there is a newer one. Who wants more puts the script into `rests_on`.
- **It never brings a key along.** Text that looks like a login is refused, by the rule that the folder has. It has at most 4,000 characters.
- The yes tells it beside the button, because the text of the page does not show it.
- A vault keeps it as a line `Factkeep-Made` in the commit.

**Rejected:** a field of `Fact`, for the reason above. **What would reverse it:** people approve the recipe and not the result.

## 12. One set of rules for three stores

Who stands at an address, which versions belong to one page and what `before` names is worked out from the list of moves. Memory, SQLite and the vault need the same answer, so the rule is one function in `crates/contract/src/moves.rs`. A store only says which moves and versions it has. The remote store gets the answers over the wire.

## 13. Decided for now

The team decided these on 27 December 2026, as recommended below in the tasks. The owner has been told and may still change them. They are not answers of the owner.

1. An agent moves no page that has a yes.
2. A page that exists does not take an address that another page left, in 0.1.
3. A rename by hand in a vault counts only from the date in the settings.
4. An address that a page left can go to a new page, if its author says so.

## Risks / Trade-offs

- **A place in the code compares keys and is forgotten.** → One function in the contract says which page a link means. A check in `xtask` refuses to compare the key of a `Dependency` anywhere else, and the suite moves every page of the example before it runs the tests again.
- **Moving a large place is slow.** → One commit for up to 10,000 pages is a behaviour of the suite with a time limit. The server works out the writes, so nobody sends the pages.
- **The first read after a move costs more.** → Only for keys with an entry in `moves`. `measure-every-step` compares before and after.
- **The plan asks a store for more.** → Everything is a behaviour of the shared suite, first red in all four.

## Migration Plan

1. The contract and the suite. Then the memory store, SQLite, vault and remote, each by itself.
2. `Record` has the id everywhere before anything can move.
3. The command `move` and the app change last, when all four stores pass.

Going back: until the first move, a vault is as before. A SQLite file of format 3 needs the program that knows it, so the copy that an upgrade asks for today stays the way back.
