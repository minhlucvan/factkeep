# Design

## Context

The owner decided on 27 December 2026 to compare four structures and to build the best one. The lead compared them and chose the tree with a disposable copy of the addresses. This plan was written after an attempt to break that choice, with 300 invented spaces and random moves. What was found is in the rules below.

Facts about the code of today that decide most of this:

- `FactId::of` makes an id from the commit, the place among the new facts of that commit, and a mark of its time.
- `has_power` reads power from names: `handbook` and `agents` at the top, and `playbooks`, `tips`, `plugins` and `how-we-work` anywhere.
- An expectation of a write names a key and a version. If a page moves, the key notices it. If something above it moves, nothing would.
- Trash is a field of the content, `trashed`. A place that only has something below it has no content, so it can go nowhere.
- `words` in `index.db` holds the address beside the text of each page.

## Goals / Non-Goals

**Goals:** a move of anything is one entry and one commit, in every store. Nothing hangs on an address. The past stays as it was.

**Non-goals:** hiding, denying, merging two pages, an id in a file of a person.

## 1. The shapes

| Shape | Holds |
| --- | --- |
| Item | A permanent id. A page, a file or a shortcut. Each page can have others below it |
| Entry | Item, the item above it, the name, whether it is in the trash, the commit. Only added, never changed |
| Version | Content of an item, as now. A move adds none, and an entry adds none. An item without a version is a shortcut, or a page in which nobody has written yet |

The newest entry up to a commit says where an item stood then. Two items with the same item above never have the same name, unless one is in the trash. No item stands below itself.

`Key` stays the type of an address, and everybody still writes addresses. `Record.key` is worked out on reading, for the moment that was asked for. A page that nobody made by itself begins with the first item below it.

**The folder is the page.** The owner made this exact on 27 December 2026: as in Notion, there is no folder beside the page. So `teas` above `teas/green` is a page like any other. If nobody has written there yet, it opens with its title and what is below it. The first word gives it version 1, and nothing else about it changes: not its id, its place, its rights or the shortcuts to it. A table of what is below, with the type of those pages, stands on that page.

Two things follow that are different from today:

- **What happens to a page happens to all below it.** Today a page can move or go into the trash and leave the ones below where they are. Now they go along. The app and the dry run say how many before.
- **A page without words says nothing.** It is no fact, `check` does not count it, nothing can rest on it, and nobody can approve it. A yes in a place with power is asked for with its first word.

**Two words for two things:**

| Word | Means | Examples |
| --- | --- | --- |
| Page | An item. It can have pages below it, each with its own versions, yes and rights | `teas` above `teas/green` |
| File set | Several files that are the content of **one** item. One version and one yes cover all of them. None of them stands in the tree | An agent, a plugin |

"Folder" is only a folder on the disk of a computer. The stored form of a file set is called `folder` today, and stays so, because stored versions do not change. The words that people see and the Glossary change. An agent is a file set and can have pages below it, such as `agents/writer/notes`.

What is ours below `sys/` stays outside the tree: tasks, locks, logs and reviews. They have keys and do not move. The key of a comment holds the id of its page, so `sys/reviews/ID/c1` never has to follow.

**Rejected:** a type `Address` beside `Key`. It would change about 900 places and find no fault. **What would reverse it:** keys that people see must allow capitals or spaces.

## 2. The id

The id is the number of the first commit, and ten characters worked out from the time of that commit and the first address.

Today it holds the place among the new facts of the commit. If a setting of a vault makes one more note a fact, each place after it shifts by one, and each id then means the **next** page. As long as only a favourite hangs on it, that is a nuisance. With a right or a decision on it, it is a hole. With the first address in it, an id is right or it gives nothing.

- Who guesses an address can check the guess against an id. That says nothing new, because whoever has an id may read all of the space.
- If two addresses of one commit give the same ten characters, the commit is refused. The author tries again, and the time differs.
- A page keeps its id when somebody writes the first word there.

**Rejected:** a random id. A vault has no place for it outside the notes.

## 3. A commit

A commit holds writes, entries and what the author saw. All of it counts, or nothing.

- **Existing things are named as they stood before the commit, new ones as they stand after it.** So one commit can move `teas` to `drinks` and write a new `teas/list`, and two items can trade places. The rules of the tree are asked for the state after the commit, not for each step.
- **`Expected` gets a second form:** neither this item nor any item above it has another entry since commit N. The store looks at it in the same moment as at the versions. Every write through the team sends it, with the commit at which the rights were checked. A yes sends the commit that the person saw.
- **Two moves that would make a circle** cannot both arrive, because each store takes one commit after the other, and the second one finds the first.
- **What is missing above** begins as a page without words. A move never begins one at an address that is left in the same commit, else `a` could go below itself.
- **A page can leave a shortcut behind** at its old address, in the commit in which it moves. At an address that was left earlier, a shortcut needs `anew` like every new item.
- **A shortcut never makes the page that it leads to.** That page was there, or the commit names it.
- **The rule is one function**, `Tree::plan` in `crates/contract/src/tree/plan.rs`. Every store asks it under its lock.
- **The address below that gets longest** must fit into a key. The move reads the names below for that.

**What a reader gets.** The names may still change in the build, the content not without a word to those who follow.

```rust
struct Entry {
    item: FactId,
    shortcut: Option<FactId>,  // the item that it points to. The same in each entry of an item
    was: Option<Spot>,         // none: the item is new
    now: Spot,
    commit: CommitId, recorded_at: Timestamp, by: Author,
}
struct Spot { parent: Option<FactId>, name: Key, trashed: bool }  // a name is one part of a key

struct Changed { entries: Vec<Entry>, records: Vec<Record>, unreadable, upto, last }
```

- `changed` gives **every** entry after the commit, the oldest first, and the newest version of each fact that changed. A new page is an entry and a record. Something below `sys/` has records only. One entry counts as one towards the limit, and no commit is cut in two.
- A reader takes the entries first and then the records. It shows nothing before `upto` reaches `last`, because until then a new page can be there without its words.
- An entry holds no address. `Tree::take(entries)` takes **all entries of one commit at once** and gives for each the address before the commit and after it. One by one would be wrong: if `teas` becomes `drinks` and a page goes into it in the same commit, the first step alone gives `teas/page`, where the page never stood, and the news would name it. A commit has at most one entry for an item. One entry stays one piece of news.
- A tree can be built from a list of entries, and answers the address, `trashed` and `since` of **any** item, not only of one that changed. If `sales` moves into the handbook, no page below it is in `changed`, but its yes may count no more.
- `key`, `trashed` and `since` of a record in `changed` are of the commit `upto`. A reader in parts takes them from its tree, which says the same once it has taken the entries of that part.
- `Unreadable` names the item by its id too, where it has one. By the key alone a reader could take away the line of another page.
- What is below `sys/` has records and no entries. Its records have an id, as today, so every fact is found by its id.
- A shortcut is an entry only. It has no record and no version.
- `Record` gets `trashed`, and `since`: for each part of its key, the commit of the newest entry there. The rule for power and "nothing moved since" are both worked out from it. `addresses` and `before` are filled in by `history` only, so a record does not grow by moves.
- **Three fields follow what moves above:** `key`, `trashed` and `since`. A proof that an index belongs to a store must leave them out. It holds two things: the last record, read again by its id as of that commit, and the last entry, read again by `changed` from the commit before. So two histories that differ only in a move are told apart.
- `scan` gives the keys of pages, as now. `Page` can also ask for those without words, or for what is in the trash. In the trash two items can have the same address, so there it gives their ids as keys, `sys/ids/ID`.

**Rejected:** let the team check the rights again after the commit. Then something was written that nobody was allowed to write.

## 4. What an address means

1. The item that stands at exactly this address now.
2. Else the one that stood at exactly this address last, with everything above it at that time.
3. Else nothing.

Reading part by part is wrong. If `teas` became `drinks` and someone starts a new `teas`, each old address below it would end below the new one. In the model that was one in five of all old addresses. The search goes down over all that ever stood in each part, and keeps only the times at which all parts fit. In the model it looked at 16 entries at most. It stops at 10,000 and says that the address is not clear.

The tree says which of these it is: the item stands there now, it stood there and is at another address now, it is in the trash, or nobody ever stood there. It says too which **other** items stood there before, so that a word such as `type: product` or a link in a text does not change its meaning in silence.

A write to an address that was left is refused with the new one, as now. To make something new there, its author says so. That holds for the page above, too: else a slow save would bring back one that was just renamed.

**A link to a fact** holds the id, the version, and the address as it was written. The program that saves it fills in the id. If the writer gave none, and more than one item had this version at this address, the write is refused and both are named. So versions start at 1 everywhere, and an existing page may go to an address that another one left.

**A pointer to an item** is the same without a version: the id, if it is known, and the address as it was written. The id counts first. Types and relations use it. In a note of a vault only the address stands, because an id must not.

**A link in the words of a page** stays as it is, and names both if two are meant, as now.

## 5. The past

- **As of a date:** entries count up to the commit of that date. An item without one is not there.
- **Public by a date:** the same. But an item that was recorded later counts from its first entry, as its key does now. If two items get one address by that, the one that was there first has it, and the other is left out. The random spaces showed no circle in either view.
- The name of a page without words has no public date. A view gives it only as far as something below it is shown.

## 6. Trash

An entry can say that an item is in the trash. It keeps its place and its name, and the name is free for others. All below it is in the trash too, without an entry of its own. An entry brings it back. If its name is taken, or the page above it is in the trash, the program asks for another place.

Each item keeps its own mark. A page that was thrown away before the one above it stays in the trash when that one comes back.

The version stays, so the yes stays. In a place with power it was given before the item came back, so it is asked for again. The field `trashed` of the content goes away. An old version that has it counts as an entry at its commit.

**An agent and something that a person approved.** Today an agent can put an approved page in the trash: its new version waits for a yes, and what was approved works until then. An entry cannot wait. So an agent leaves a wish at `sys/reviews/ID/`, for a page that has a yes or something approved below it. It stands in Today like any other question. The yes of a person adds the entry in the same commit. An agent brings nothing back that has a yes, because that would undo what a person did.

Today the trash adds a version, so what rests on the page gets stale. That must stay, so staleness asks for the trash too. After the return the facts above are sound again, which they are not today.

**Rejected:** a place for the trash. Then the address of something in the trash is lost, and a view of the past shows it at a place where nobody put it.

## 7. Shortcuts

A shortcut is an item whose entries hold the id of another one. It has no content. Whether an item is one never changes, so no chain and no circle can come later. No address leads through a shortcut, and no list, no copy and no folder on a disk goes into one by itself. It gives no right. If its item is in the trash, it says so.

In a vault it is a small note of ours that names the address. A link in the file system would not work on every computer.

## 8. Power

A place has power by its name, as now. An item with content that has power counts only with a yes that is younger than each entry **from the item up to the highest place that gives power**. The rule is one function in `crates/core`. It takes the key, its `since` and the commit of the yes, and reads nothing from a store. The page, the lists and the index all ask it. So a folder that is renamed to `playbooks` asks for a yes for each page in it. If `sales` moves, `sales/tips` keeps its yeses, because what they are about moved along.

Three rules were compared on random moves (`power.py` in the shared notes), 438,868 questions:

| A yes ends with an entry of | Counts, but nobody saw it so | Asks again for nothing |
| --- | --- | --- |
| the item or anything above it | 0 | 16,988 |
| the item up to the **nearest** place with power | 11,786 | 6,536 |
| the item up to the **highest** place with power | 0 | 7,588 |

The nearest one is wrong: if `sales` moves into the handbook, `sales/tips` would keep its yeses there.

A yes in the commit in which its item began counts, because who said it knew the place. A yes in the commit of a move does not.

A move needs the right to approve if the item has power before or after it, or if something below it has. For the second, a list of the few names with power is enough.

`types/` at the top of a space is such a place too, because agents work by the words of a type. It is only at the top, like the handbook: a page `types` further down is an ordinary one.

**The files beside a page.** An item whose last name is `collection.views` counts in its newest version, wherever it stands. Everything else in a place with power needs its yes. Agreed with the author of the types.

| Address | Counts | Moves and the trash |
| --- | --- | --- |
| `…/collection.views` in a place with power | The newest version | As something with power. An agent does neither |
| `types/product`, and all else below `types/` | Only a version with a yes. Until then its words are shown as proposed | As something with power |
| `types` itself, `shop/types/product` | As every page | As every page |
| `…/collection.rules`, everywhere | Only a version with a yes. Which one that is, is a function of the plan for types, in `core/src/gates.rs`. This change only adds the name to `has_power`, for moves and the trash | As something with power, in every place |

- **Two questions, two functions.** `has_power` says what a move and the trash need, and is true for views too. Only the function that asks for a yes lets them through.
- **It is how the program works today.** It reads the newest version of `handbook/collection.views` and `agents/writer/collection.views`, asks nobody for a yes, and lets an agent write them, but not move them.
- **It is safe because an agent can only add to a description there.** What makes a value say something else is refused for it, by the plan for types. And views hold no words that agents work by: what a type means in words stands on its page.
- **Neither file moves by itself,** in no place and for nobody. Each place is a page now, so they go where their page goes. **An agent neither throws one away nor brings one back by itself,** in an ordinary place either, also over the calls of a store. Else it could take a whole description away with one entry. A person may, for example to remove a table, and the plan for types says before how many pages it is about. The case of today, views of a place without a page that move alone, goes away.
- **A wall does not fall by a move.** A page with an approved rule below it has something with power below, so an agent does not move it. Else it could move `shop` away and begin a new `shop` without the wall. And the check for `collection.rules` must not ask whether the yes is younger than a move above. Else the rule of `shop` would stop working when `shop` goes into the handbook, until somebody says yes.

## 9. Rights

The final design has rights in three places only, so the plan has no more: the members of a space, a page that is shared with a space, and a desk. A right on any page, as this plan had it before, is gone.

- **A space** is a page at the top with members. A fact at `sys/access/ID` holds them: each name with a level. The levels are `read`, `work`, `approve` and `manage`, the words of the roles that we have. An agent gets no more than `work`.
- **In a space only its list counts.** The role in the workspace adds nothing there, else whoever may approve in the company could open each space.
- **A page without members above it is open.** The role in the workspace counts there, as today. So nothing changes in a workspace that exists, until someone gives a page members.
- **Sharing** is a fact at the page: with which spaces. Their members read it with all below it, and not more.
- **A desk** is `people/NAME/desk` or `agents/NAME/desk`. Its owner writes there, and for an agent also the person who looks after it. It needs no fact, because the address says whose it is. The page of the agent above it, with its handbook, stays open to all.
- A space does not lie inside another one, and a desk is not moved. So each page has one wall at most.
- Only who has `manage` in a space changes its members or shares a page of it. The last one is not taken away. If that person is let go, whoever runs the server names another one on the command line, and the history says so.
- **A new agent** sees nothing until a person lets it in. On trial it reads the spaces that it was given and the open pages, and writes on its desk only. Its drafts for a task go through the task, as today.

**A move over the edge of a space** changes who reads and writes. An agent never makes one. A person needs `manage` in the space that the page leaves, because that is the same as opening it, and `work` where it goes. Sharing ends with such a move. The dry run says who reads it then that did not before, who no longer does, and that its history and comments come along.

**A name is never given to somebody else.** Rights, desks, tasks, favourites and the author of each commit all name `people/ana`. The keys that ended are still in the list of keys, so the server knows each name that ever had one. Whoever makes a key for such a name must say that it is for the same person. Without that word it is refused, and the answer says to choose another name for somebody new.

**Rejected:** a permanent id for each person. Rights could name it, but the author of each commit of today is a name, and no commit is changed. So a second Ana would still get the first one's pages in every list by author. A name that belongs to one person for ever closes all of it, with one check where keys are made.

**Rejected:** a rule that denies. Then the order of rules counts, and a right cannot be read off one line.

**A move and types.** What a page is comes from its own word, else from the nearest page above it whose table names a type. So a move can change it, and the dry run says how many pages get another type or lose theirs, and names the first of them. The rule itself is a pure function of the change that plans types. The move only asks it before and after. The author of the types writes that call, after 3.4. It covers gates too: an approved page that does not fulfil the gate of its new place keeps its yes, and a person is told before what is missing. An agent is refused, else it could get a yes where nobody asks and then move the page in. This holds for all below the page that moves. Until that call is in, the program has no gates.

A move writes no type into a page. That would be a new version for each page below, and would end every yes in it. The offer to write it is a step of its own, which says this.

**Who writes which file.** Types and properties belong to the change of `mcp-server`, the tree to this one:

| This change | The change for types | Both |
| --- | --- | --- |
| `contract`: `tree.rs`, `access.rs`, `address.rs`, `moves.rs`, `changed.rs`, `store.rs`, `fact.rs`, `wire.rs`, `reserved.rs`, `artifact.rs` | `contract`: `property.rs`, `rules.rs`, `collection.rs`, new `types.rs` | `contract`: `lib.rs`, one line each, and `tests/shapes.rs`, each its own shapes |
| `core`: `power.rs`, `scopes.rs`, `sources.rs`, `staleness.rs`, `past.rs`, `surface.rs`, `artifact/standing.rs` | `core`: `fields.rs`, `hints.rs`, `shape.rs`, `collections.rs`, `nearest.rs`, `editing/links.rs`, new `types.rs`, `ties.rs` and `numbers.rs` | `core`: `lib.rs`, one line each |

Whoever needs a change in a file of the other one asks for it.

## 9b. The wall for reading

**It is possible as one place, but the store alone is not that place.** Four more things in the server keep a copy of what is in a workspace: the team in memory with tasks, runs and drafts, the index for lists and search, the files, and the ring of news. A store without the closed items would leave those four open. So one place *decides*, and one handle *gives*:

- **`Walls`** in `core`, a pure rule: from the tree and the facts of access it says for a reader which walls are closed. That is a `Sight`. `sight.sees(item)` goes up from the item to the first wall and looks there. There is no second function that decides this.
- **`View`** in the server is all that a route gets: `store`, `team`, `lists`, `files` and `news`, each bound to the same `Sight`. The fields of `Workspace` become private to the module of the view. **A route without the wall does not compile**, which is more than a check could do.
- What *counts* is asked of the whole store: whether something is approved, whether a rule holds, whether a name is free. What is *told* comes from the view. The few functions that read the whole say so in their name, and `cargo xtask check` has the list of files that may call them.

| Holds a copy | How the view closes it |
| --- | --- |
| Facts, also old versions, past views, `changed` and `scan` | A store around the store. It leaves out records, entries, keys and what cannot be read, and it asks for more until a part is full, so that nobody counts the gaps |
| The team in memory | Its public questions get a glimpse of the index and never the index. A task, a run or a draft that is not seen is in no list, no total and no line |
| Lists and search | The index asks the same `Sight` for each row, inside the question, before anything is counted or cut. No column of its own: it could be behind |
| Files | A file is given to who sees a version that names it, or who brought it. The index gets a table of which version names which file |
| News | Each listener gets only what they see. What they do not see wakes nobody |

**What was measured.** In a throwaway test with 50,000 pages, 40 spaces and 100 desks, `sees` took 0.6 µs for a page, and all 50,000 took 28 ms in one thread. With an address instead of an id it took 1.5 to 3.3 µs. The sights of 100 agents took 0.6 to 1.2 ms together. They are kept until a fact of access changes or a page moves over an edge. A search asks for hits only, so 28 ms is its worst case, and 8.7 measures the real one with 100 agents.

### What a fact of our own is about

Everything below `sys/` tells about pages. The places become one enum in `reserved.rs`, and a `match` says for each what it is about. So **a new place without an answer does not compile.** One rule holds for all of them:

> **A fact of ours is seen by who sees everything that it names.**

If it names several pages, one sees all of them or nothing. So no fact ever holds a name that its reader may not know, and nothing has to be cut out of a stored version, which would break its seal. If it names nothing, everybody in the workspace sees it. If it names something that cannot be found, only who has `manage` in the workspace sees it.

| Place | Names |
| --- | --- |
| `sys/reviews` | Its page: comments, decisions, seals, wishes |
| `sys/tasks` | Its scope, inputs, results, drafts, the page that it is a question about, and the tasks and the run that it hangs on |
| `sys/runs` | Its playbook, inputs and results |
| `sys/drafts` | Its task, and the place where the page is to stand |
| `sys/locks` | What is locked, and the task that holds it |
| `sys/triggers` | Its bundle, and the page that started it |
| `sys/folders` | The place that the folder is for |
| `sys/access` | The page that has the members |
| `sys/agents` | Nothing. All see who is in the team |
| `sys/edge`, `sys/ids` | Nothing in a server, and the item |
| `sys/suggestions` (planned) | Its page |
| `sys/today/people/NAME` (planned) | One person. Only that person sees it |

A tip lies in its scope as a page does. The journal is made from what the reader sees. A task with an input from a closed space therefore disappears for the others in the open one. Whoever asks for it is told so before.

### What the answers say

- **The same words for closed and for never there.** The view leaves out first, and the answer is made after that, by the code that answers for an address where nothing ever stood. So code, text and work are the same. The text of the page is never read. The test counts the calls to the store instead of a time, because a time in a test proves nothing.
- **Refusals** can name an address: `Left`, `InTrash`, `Taken`, a lock, a conflict. One function gives the names in an error. If the reader does not see one, the refusal becomes the one for nobody.
- **What finds a double** would tell too: a file that is already here, one reason that makes one task, a number added to a name. Each looks only at what the asker sees. Naming a file needs that one sees it or brought it. Else its hash alone would open it.
- **A name at the top.** Who may write anywhere at the top could try names, and a taken one would tell. So once a workspace has a wall, only a person with `approve` or more in the workspace chooses an address there. Everybody else gets the same refusal for every name. A new space is the exception, because every person who may write can make one: for them the server puts a short random ending behind the address, also if the name is free. People see the title anyway. Those persons can learn that a name is in use, and nothing else. This is the one gap that stays, besides the number of a commit.
- **The people at the top of the server.** Who gives out keys can make one in the name of a member. It is in the journal, and the owner of the name is told.

### An agent that sees more than the one who asks

A `Sight` can be made narrower and never wider. For work, the *home* is where its result will stand: the page of the question, the scope, and each place where a result or a draft goes. A task without one has the open pages as its home. The agent then sees a page only if **every reader of the home can read that page**. That is one comparison of two lists of readers for each wall, in the same function.

- It holds from the claim to the end of the claim, for the running program that claimed. A program with the same key that has claimed nothing sees what all open claims of that key allow. So asking under another name does not help.
- Results go to the home only. The agent cannot write elsewhere while it works.
- Its own desk is closed then, unless it works for its desk. What it wrote there can come from any space. Its page with the handbook, and what people corrected there, lies outside of the desk and stays open. Each line there follows the rule for what it names. The lead decided this on 28 December 2026.
- **A result can go to another space,** if a person chose that. Then this place belongs to the home from the start, as the approved steps name it. One function says for such a choice who can read the result there and who cannot. The dry run of a move uses the same one.
- What it read before, or has in its memory, nobody can hold back. The docs say that.

### Someone is taken out

It counts from the next question. A kept `Sight` has the number of the last change of a wall, and each question compares it. An open line of news compares it before each piece, and ends if its reader sees less. A claim that runs is worth nothing for a page that its holder no longer sees: the push is refused in the words for nobody, and the task is free again after its time.

### Links from an open page to a closed one

A link by id would hide the address, but not the words of the link, and mostly those say the same. It would cost much: files on a disk would have links that no other program can follow. So **we only warn**. Saving gives back which links lead to a page that not all readers of this one can read. The app shows it, and an agent gets it with the answer. Who has written an address into an open page has told it. The same holds for a value that is taken over from a closed page.

### The questions of the lead

1. **A past view counts by the wall of today**, for all versions of a page. Else one would need the walls of each date, and a page that was closed yesterday would stay open in every past view. A page that moves out takes along its history, its comments and the names of its older places. The dry run says that, and offers the other way: a new page with the words of today, and nothing else.
2. **Who may move a page out:** see 9. A link into a closed space looks like one to a page that never was, a source as well. What rests on it stays approved or stale as before, because that is asked of the whole.
3. **Outside of the server** nobody can be kept from reading what lies on their disk. *We refuse:* a copy, a folder in step and the calls of a store come through the server with a key, so they get what this key sees. *We only say so:* in the docs, and where someone closes a space: whoever has the file of the server, its backup or a vault reads all, and what someone already copied stays with them. A vault has no wall at all: the server keeps its facts in SQLite, and who opens a vault has its files anyway.
4. **What exists** has no members on any page, so all see all, as before. Closing a page says how many people will no longer read it.
5. **100 agents:** see the measurement above.

### Whoever follows from a commit on

A copy, a folder in step and the app ask what changed after a commit. If a person becomes a member at commit 900, the pages from commit 100 are new to them, and no change tells it. If they are taken out, nothing tells that either. So `Changed` gets one more optional field, the newest commit that changed what this reader sees. Who followed from before it starts again. **A folder in step deletes nothing because of it:** pages that are not seen any more are not pages that were thrown away. It stops for them, leaves the files and says so.

**What this changes for steps 1 to 4:** nothing in an item, an entry or a store. The field in `Changed` is optional, and a store never fills it. So step 2 does not have to wait.

### How we know that it is closed

**Two worlds.** One server gets a list of work. Another one gets the same list, and between it work in a closed space with a page, its versions, a move, the trash, comments, a task, a run, a file and a lock. A reader who is no member asks both of them everything. **Each answer must be the same, byte by byte,** apart from numbers of commits. They also ask for the closed names, ids and hashes, which in the first world never were. A member must get different answers, else the test sees nothing.

- The questions come from the table of routes, the list of MCP tools, the commands and the five calls of a store. A route or a tool without a question in the test fails it.
- The same with an agent that works for an open page and is a member of the closed space.
- Random worlds with moves over the edge, sharing and members who come and go, each compared with a slow and simple rule.
- Each of the five doors is opened once on purpose.

## 10. The stores

| Store | How it keeps an entry |
| --- | --- |
| Memory | A list, and the newest by the item above and the name |
| SQLite | Tables `items` and `entries` with triggers that refuse a change. Format 4. Formats 2 and 3 are taken over in one transaction, and no stored row changes |
| Vault in Git | The note and the folder beside it are renamed. The commit has one line, `Factkeep-Moved: teas/ drinks/`, with the slashes if something is below. Trash and return have a line each |
| Remote | Protocol 2. An older program is told to update, as now |

**A vault stays a folder of a person.**

- Git writes a line for each file anyway. A folder of 10,000 notes took 0.9 s and 20,000 lines in the log. One entry makes it simpler there, not faster.
- A note that names its own key gets that one line changed.
- **A page is `teas.md`, and what is below it lies in `teas/` beside it.** Either can be missing. That is how notes lie today, so no vault has to change. `teas/teas.md`, `teas/index.md` and `teas/README.md` are pages below, as today.
- A note that names its own key can lie elsewhere. Then the folder is the one at the key.
- If `teas.md` is a note that is no fact, it goes along with `teas/`, because it is the note of that page. The dry run names it.
- **A page without words and with nothing below it** is kept by an empty file `teas/.gitkeep`, because Git keeps no empty folder and our commits count only if they touch a file. It goes away with the first note. So a vault gives the same tree as the other stores.
- **In the trash** both are taken out of the folder in one commit with its line. The bytes stay in Git and come back from there. If `teas/` holds a file that Git does not have, it is refused, because that one could not come back.
- **If a person touches only one of the two by hand** (tried in `beside.py` in the shared notes, with real Git):

| By hand | What it means |
| --- | --- |
| Both renamed in one commit, unchanged | One move of the page with all below |
| Only `teas.md` deleted | The page stays with id, rights and all below, and has no words now. Its versions can be read. **It never goes into the trash, because that would take everything below along** |
| Only `teas.md` renamed to `drinks.md` | The same, and `drinks` is a new page. The yes does not go there |
| Only `teas/` deleted | Each note below is gone, as a deleted note is today. The page stays |
| Only `teas/` renamed to `drinks/` | The page stays with its words. Each note below moves by itself and keeps its id. `drinks` is a page without words |
| Both renamed, and the words changed | `teas` is gone. The notes below move by themselves. A right on `teas` does not go along, so nobody gets one by it |

  Renames count only from the date in `follow_renames_from`, as now. Without it such a note is a new one. `check` names each case in which only one of the two was touched.
- The same danger is in a round between a folder on a computer and the space. There a missing file puts its page into the trash today. If something lies below the page, the round leaves it alone and says what to do.
- What lies in the folder and is not ours goes along, as in Finder. If something lies at the new place already, the move is refused.
- `factkeep.toml` gets `format = 2` with the first such line. An older program refuses a field that it does not know. Else it would take each page for a new one.
- A move on a side branch comes in with a merge and is not seen, as now. Then the pages are new, and rights and yeses are asked for again. Nothing is given by mistake.

**An edge keeps the ids of its ledger.** Decisions name ids, and a seal covers them, so a translation would break each yes. Only an empty store that becomes a copy takes ids from outside. It also gets the entries of the pages above its scope, with their names and nothing else.

**What an earlier program wrote stays as it is.** A Git history cannot be made anew, and the promise of SQLite is that no stored row changes. So:

- A comment or a decision at `sys/reviews/ADDRESS/…` belongs to the item that this address meant at the commit that stored it. One function in the contract says so, for old keys and new ones. New ones hold the id.
- A link without an id means the item at its address at the commit that stored it, by the version.
- The items and entries of an old store are worked out: from the first version of each fact, and from the moves of format 3. A favourite of a test space, which holds an id of the old form, is given the new one when the space is opened.

- **An earlier program moved a page alone, and threw it away alone.** What was below stayed. So a page without words takes its place, and each page directly below gets an entry with the same address. A page without words that has nothing below any more goes into the trash, so no list grows. The price: if such a page stood in a place with power, what was below it is asked for a yes once more. That is the safe side.

This is the price that keep-identity did not want to pay: a second way to find old reviews. It is paid once, in one place, and no page carries its reviews along any more.

## 11. The copy of the addresses

`index.db` holds the address of each item, for lists, counts and search. It may be lost at any time. It follows one entry in one statement, however much is below. For that the address leaves the table `words`: today a new address would write all words of the page again. The team holds one `Tree` in memory, from `crates/contract`. The index holds another one, because the address and the lines of a list must be of one moment, and the two can be at different commits. That costs memory twice, and 8.7 measures it. The index keeps the entries in `index.db`, so a start does not read all of them from the store. No address stands anywhere else.

The owner of the index measured it in plain SQLite on a busy computer: about 75 ms for 10,000 moved pages with a table of their own for the words of the address, and about 4 s as it is today. Words of pages in the trash stay in the index, and the search leaves the pages out by their mark. Not in the 75 ms: what rests on a page below something that went into the trash gets stale, and yeses are counted anew after a move into a place with power. The owner of the index measures both. A link with a path is worked out anew for a page that moved, from the link as it is written. An old address in a link leads on, so the index asks the tree for it.

## 12. How large

Lines without empty ones, estimated from the files of today. They are a plan and not a promise.

| Where | Goes | Comes | Files |
| --- | --- | --- | --- |
| `contract` | 500 | 950 | `moves.rs` and most of `address.rs` go. New `tree.rs`, `access.rs`. `store.rs`, `fact.rs`, `wire.rs` |
| `conformance` | 450 | 700 | `moving.rs` becomes `tree.rs` |
| Four stores | 150 | 850 | `store-memory/lib.rs`, `store-sqlite/{lib,file}.rs`, new `tree.sql`, `store-vault/{store,history,git,config,care}.rs`, `store-remote/lib.rs` |
| `core` | 180 | 200 | `sources.rs`, `power.rs`, `past.rs`, `artifact/standing.rs`, `scopes.rs` |
| `app` | 350 | 300 | `moving.rs`, `change.rs`, `load.rs`, `edge.rs`, `replay.rs` |
| `review` | 120 | 150 | `desk.rs`, `act.rs`, `view.rs`, `seal.rs` |
| `team` | 350 | 550 | `moving.rs`, `writing.rs`, `placing.rs`, `index.rs`, `index/names.rs`, `claiming.rs`. New `access.rs` |
| `server`, `sync`, `cli` | 300 | 600 | `listing.rs`, `trash.rs`, `holds.rs`, `kept.rs`, `index/`, `sync/{moving,round,send}.rs`, `cli/{args,edge}.rs` |
| The wall for reading, in `contract`, `core`, `team`, `server`, `sync` and `app` | 100 | 1,300 | New `access.rs`, `walls.rs`, `about.rs`, `glimpse.rs`, `view.rs` |
| Its tests | 0 | 1,200 | New `walls.rs` twice |
| `xtask` | 160 | 60 | `links.rs` becomes a check that no code keeps an address |
| Tests | 1,500 | 2,000 | |

Together about 4,200 go and 8,900 come. Up to gate A, without rights and the app, about 4,000 go and 5,300 come. The code that carries things along has to get smaller in step 3. If it does not, the reason for this change is wrong, and we stop.

## 13. What this replaces in keep-identity

| Promise there | Here |
| --- | --- |
| Every fact has an id | Stays. It is made in another way, and a page has one before its first word |
| A move changes the address and nothing else | Stays, and one entry is enough for all below |
| An old address leads on | Stays, and is told for a whole address |
| An address is not given away in silence | Stays for a new page. An existing page may now go there, and versions no longer start above |
| A page names the ones before it | Goes. A link holds the id |
| What belongs to a page goes with it | Holds without any work. A page that a task holds still does not move |
| Links in words lead on, what a person keeps stays | Stay |
| Nobody moves around a rule | Changes in 5.11 only: a yes no longer stops an agent in an ordinary place |
| A renamed file is the same page (8.1, not built) | Is built here |

**A test goes only with its promise.** These are all, and every other test of keep-identity stays and is only told the new shapes:

| Promise that goes | Its tests | What comes instead |
| --- | --- | --- |
| Versions at an address that was left start above the last one there | `starts_a_new_fact_above_the_one_that_left` in `conformance/src/moving.rs`, the numbers in `an_address_is_given_away_only_by_word` in `app/tests/moving.rs` | They start at 1, and a link that could mean two pages is refused |
| A page that exists never goes to an address that another one left | `refuses_to_give_a_left_address_to_an_old_fact` in `conformance/src/moving.rs`, `a_taken_address_is_refused_before_and_after` in `app/tests/moving.rs` | It goes there with its id, and old links still mean the other page |
| A record names the pages before it | `names_every_fact_before_this_one` and `follows_a_link_to_a_fact_that_moved_again` in `conformance/src/moving.rs` | The history names them, and the link holds the id |
| `changed` gives a fact that only moved as a record | `says_that_a_fact_only_moved` in `conformance/src/moving.rs` | One entry |
| A page whose number does not fit is refused at an edge | `a_page_with_a_number_that_does_not_fit_is_refused_before_anything_is_written` in `app/tests/edge.rs` | It comes in with its versions from 1 |
| An agent moves nothing that has a yes, **only with 5.11** | A part of `an_agent_moves_nothing_that_a_person_approved` in `app/tests/moving.rs` and of `an_agent_moves_only_its_own_proposals` in `team/tests/moving.rs`. In a place with power both stay | Two guards |

Three promises of `bring-a-team-into-a-space` change with the trash. A page gets no version when it goes there or comes back (`trash`: "A page is in the trash", `page-editing`: "The trash loses nothing" and "A page is moved to the trash by hand"). Their tests are `a_page_in_the_trash_is_in_no_list` in `app/tests/asking.rs`, `the_trash_lists_what_is_in_it` in `cli/tests/server/trash.rs` and the walk `a_person_finds_and_reads_pages`. That a yes of a person is needed for an approved page stays. That change is not archived, so its words are changed there, when this plan is accepted.

## Risks / Trade-offs

- **Someone throws a page away and does not see that others are below it.** → The app and the dry run say how many. One entry brings all of it back.
- **An ordinary read or save gets slower.** → The benchmark after each step. If it is clearly slower, we stop and talk.
- **Code keeps an address and does not follow.** → No address stands anywhere but in `Tree` and `index.db`, and a check says so. The test that compares a moved space with one that never moved stays, and gets folders.
- **An agent puts its own page where an approved one stood.** → The page says so and leads to the approved one.
- **It is a big change late.** → Two gates, with the whole retest before each. Until gate A nothing that people see changes.

## Migration Plan

1. `keep-identity` is merged and archived, without 8.1.
2. Steps 1 to 4 come into the main branch together, at gate A. Between them a move would lose yeses in the lists. Steps 5 and 6 come in at gate B.
3. Going back: until gate A nothing has changed. After that, a copy of the file from before. A vault goes back as long as no page with others below it moved and nobody commented with the new program.

## Open Questions

1. **For the owner:** may an agent move a page that has a yes, in an ordinary place? The lead takes "compare and do what best" as a yes to it. That answer was to a wider question, and this loosens a MUST NOT, for which AGENTS.md wants the word of the owner. So it is a task of its own (5.11), the last of its step, and begins after a yes to this question in words. Until then the words about it in `specs/identity` are a proposal. Without a yes they get the promise of today back, and nothing else changes. Recommended: yes, with two guards. A new page at such an address says that an approved one stood there and where it is. And an agent makes no move that changes who may write.
