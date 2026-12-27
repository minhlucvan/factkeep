# One tree for pages, folders and files

## Why

Moving takes too much effort. Today each page holds its whole address, and what hangs on a page names that address too. So a move of a folder is one entry for each page in it, and comments, decisions, views and favourites must be carried along. With 10,000 pages that takes 20 commits and 1.7 seconds, and a list needs 0.9 seconds more. A folder with more than 500 pages cannot move over a server in one commit at all.

The owner asked for something like Linux: folders, links, rights on folders and moves that are easy. It has to come before 0.1, because the way that identity is stored is hard to change after a release.

## What Changes

- **A tree in the store.** An item has a permanent id. An entry says below which item it stands, and under which name. The address follows from the entries.
- **A move is one entry,** for a page and for a folder with everything in it.
- **What hangs on an item names its id:** comments, decisions, views, favourites, what was seen, links between facts, and scopes of tasks. Nothing is carried along any more.
- **Trash is an entry too,** so a folder can go there and come back.
- **Shortcuts:** an item that points to another one.
- **Rights on an item,** which hold for all below it.
- **BREAKING:** a SQLite file gets format 4, a vault with a moved folder gets `format = 2`, and the wire gets protocol 2. Ids are made in another way. Files and vaults of today still open, and no stored row changes.

## Capabilities

### New Capabilities

- `tree`: items, entries, addresses, moves, trash and shortcuts
- `access`: who may do what in which folder

### Modified Capabilities

- `identity`: the id, and what an old address means. This builds on `keep-identity`, which must be archived first
- `store`, `sqlite-store`, `vault-store`, `remote-store`: how each keeps entries
- `past-views`, `staleness`: links name an item
- `artifact-reviews`: the yes in a place with power, for a whole folder
- `trash` and `page-editing`, which stand in `bring-a-team-into-a-space` and are not archived yet: no new version, and a wish of an agent. Their words are changed there
- `edge-stores`: a copy keeps the ids
- `folder-sync`: a file or a folder that was renamed
- `changing-facts`: moving

## Impact

- **Owner of the change:** `crates/contract`. The rules of the tree are pure and stand there, as `moves.rs` does now. No new crate, no new import rule, no sixth call of a store.
- **Size:** see the table in the [design](design.md). In the end about 2,200 lines more than now, a quarter of them tests.
- **Other plans:** `save-the-index` keys its rows by id already, and needs one table more. `describe-one-interface` gets the actions. `build-the-app-on-a-client` gets the menu, the shortcut and the page about rights.

## Not in this change

- **Hiding.** Everyone in a space reads all of it. Private things get a space of their own.
- A rule that denies. Rights only add.
- A move from one space to another.
- Merging two folders by one move.
- Types, properties and relations. They have a change of their own. A type is an ordinary item below `types/` and needs nothing new in a store.
