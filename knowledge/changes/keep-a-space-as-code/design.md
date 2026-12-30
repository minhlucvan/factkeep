# Design

## The folder

An invented shop:

```text
moss-nursery/
├── space.toml              name, version of the form
├── .factkeep/space.json    how it was got. Nobody edits it
├── types/
│   ├── variety/
│   │   ├── README.md       what it is
│   │   ├── begins.md       the text that a new page begins with
│   │   ├── kind.toml       title, properties, relations, limits, what is worked out
│   │   └── rules.toml      what it does, sentence and rule
│   └── order/ …
├── views/
│   ├── what-to-order/
│   │   ├── README.md
│   │   └── view.toml
│   └── seed-counter/ …     an app, in the next change
├── mandates/
│   └── small-orders/ …     as today
├── logic/                  in the next change
│   ├── runs-out.js
│   └── runs-out.cases.toml
└── pages/                  only if asked for
```

Kinds and rules are kept as data today. Here they get a form that people and agents can read. **It is a way to write the same thing, and no second truth:** reading a file and writing it again gives the same file, also the comments in it.

## The way of a change

```mermaid
flowchart LR
  get["get"] --> edit["An agent edits files"] --> check["check"] --> try["try, on a copy"] --> hand["hand in"] --> read["A person reads one change"]
  read -- yes --> all["All of it counts at once"]
  read -- no --> edit
```

```sh
factkeep space get moss-nursery
factkeep space check
factkeep space try
factkeep space hand-in "Orders, with a screen and a rule"
```

What a person reads in Today, and never as lines of a file:

> **Orders, with a screen and a rule.** From Penna.
> - A new kind: **Order**, with Supplier, Amount and Status
> - A new view: **Open orders**, on top of Suppliers
> - A new rule: when Stock falls below 100 g, make a task for Ana
> - **Look closely:** 3 Varieties have no Supplier, so no order can be begun for them
>
> See it with your pages · Yes · No · Send back

## Decisions

- **Suggestions, not writes.** What a kind has counts as soon as it stands there, so a hand-in does not write it. It is one fact of its own, below `sys/hand-ins/`, with everything that it would write and the version that each part was made from. A yes is for exactly one version of this fact. It writes all parts in one commit, together with the yes for each rule and each check that is new or another one.
- **The server works out what is handed in.** The folder sends its files and how they were got. A program that sees only a part could not put back what is closed to it, and must not see it in the answer. So nobody reads the fact below `sys/hand-ins/` as it is: a reader gets the differences, as far as they may read them.
- **No second copy of what is closed.** Else a second wall would have to hold in reading, history, search, export and sync. The fact holds what the files say, a mark for each closed place, and the version that each part was made from. All else is taken from the store at the yes. If that version moved, the hand-in is out of date.
- **The store of the server leaves hand-ins out, for every role.** Whoever hands in may see more than a later reader, and what they see stands in the fact in plain words. So the wall is not one check in each way to read, but in the one store that all of them read: opening, history, search, a copy and keeping in step. Only the team opens a hand-in, and gives each reader their part. A new way to read is closed before anyone thinks of it.
- **The title and what people said follow the whole hand-in.** They are free words, so only who may read all that it names gets them.
- **A yes ends the hand-in in the same commit.** So nobody says yes twice, and a rule never counts without its kind.
- **A person says yes only to what they can read.** What is closed to them stays as it is stored. If the hand-in changes it, somebody else must say yes.
- **Based on versions.** The folder knows from which versions it was got. If something was changed since then, `check` puts both together where different lines changed, and else asks the agent to look. Nothing is lost.
- **What gives power is named one by one.** A rule, a mandate or a script that decides stands on its own line with "Look closely". A mandate is never given by the one yes: it keeps its own question, as today.
- **`try` is a store in the memory of the program that runs it,** filled with what the agent may read. It sends nothing, starts no agent and makes no task.
- **Taking back is a new commit** with the content of before. If pages use what would go, such as a property that is filled, the answer says so first. Their values stay in the pages.
- **A file holds no ids.** It names a property by its word in the pages, and `was = ["old"]` says that a word is only new. So the same folder fits another space, also as a plugin.
- **Comments stay in the folder of whoever wrote them.** The store has no place for them, so another agent that gets the space does not see them. When something changes in the app, the comments in a folder that is there already stay.
- **What the reader may not read is closed.** In its place stands "something here is closed to you", whatever it is: a kind, a person, an agent or a whole sum. What is stored there stays. A hand-in that edits or drops such a line is refused, and names the line.
- **How a new page begins is a file of its own,** `begins.md`, because it is a page of its own in the space.
- **The title stands in `kind.toml`,** as it does in `view.toml`. `README.md` and `begins.md` are the text of their page, letter by letter, with its icon and its color.
- **The folder remembers how it was got,** in `.factkeep/space.json`: the store and the text of each file. So a file has three states: as it was got, as it is in the folder, and as the space says it now. They are put together line by line, as in a folder in step. `get` writes what came out, and `check` changes nothing.
- **A missing file is no wish.** An agent that got half of a folder would else throw the other half away. Rules go when their lines are taken out of `rules.toml`. Since 0.3 an agent cannot put a kind into the trash at all, and this is no way around that.
- **A view is two files, as they were written.** `views/NAME/README.md` and `views/NAME/view.toml` are stored byte by byte. Nothing writes the file again from what was read out of it, so its comments stay. The ids that its words stand for are beside it, and never in it.
- **A view is compared with what `space get` would write now.** After a rename the stored text has the old word and the file gets the new one. Compared with the stored text, a folder that nobody touched would be a change. If nothing differs, the ids stay. If something differs, they are made anew.
- **A word must still mean what it meant when it was got.** If a property was renamed since, and another one took its name, an old folder would quietly mean the wrong one. So a view is refused if a kind that it names got other names since.
- **Core puts the new words into the text of a view.** It may use `toml_edit` already, so `app` needs nothing new. If something that the view needs is gone, its words stay and the fault is told.
- **Work stays out.** Since 0.3 the page of a task is its order, and only a person makes a version of it the order. In a hand-in one yes would do that for many pages at once.
- **Files on the page of a kind stay where they are.** The text names them, and the folder holds no bytes.
- **No keys in these files.** The check that finds them in a folder in step is used here too.
- **A folder in step never writes these files by itself.** They give power, so they come only with `get`. This keeps the promise of [docs/folder.md](../../../docs/folder.md#what-is-never-written-from-a-page).

## Rejected

| Instead | Why not |
| --- | --- |
| Git holds the truth, and the server follows | A person who changes a kind in the app would need a commit in somebody's repository. Rights inside a repository are all or nothing. And a history can be rewritten there |
| The server holds a Git repository for each space | Two histories of the same thing. The edge store writes to Git already, for who wants to read it there |
| One large file for a space | Two agents would always be in each other's way |
| Code that describes kinds, such as TypeScript | To know what a kind is, one would have to run it |

## What would reverse it

- Agents use the single doors and not the folder in more than half of the changes that touch two things. Then the folder is not worth it.
- A person says yes to a change and is surprised afterwards by what it did, twice in the first month. Then what they read is wrong, and changes are split again.
