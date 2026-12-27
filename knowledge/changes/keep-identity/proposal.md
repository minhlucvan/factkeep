# A page keeps its identity when it moves

## Why

A key is the name of a page and its place at once. `factkeep move` exists, and it makes a second page: the history starts again at version 1, the comments and the yes stay behind at the old key, and every page that rests on the moved one gets a new version, so each of those loses its yes too. The app offers no move at all.

People move pages all the time. This has to be right before 0.1, because identity is hard to change after a release.

## What Changes

- **Every fact has an id.** The store gives it with the first version. Facts that exist have one too, and nothing is rewritten for it.
- **A move is one commit and adds no version.** The key is the address now. History, comments, the yes and the links stay whole, because they name a version, and that version is the same.
- **An old address leads on.** Nobody gets it for another page in silence.
- **A move into a place that gives power needs a new yes,** such as the handbook, a playbook or an agent.
- **A renamed file is recognized** in a folder that is in step, if its content is the same.
- **A version can say how it was made:** by a formula, a query, a script or a step of a playbook.
- **BREAKING:** `factkeep move` no longer makes a second fact, and a move no longer reads the whole store. The file of a SQLite store gets format 3.

## Capabilities

### New Capabilities

- `identity`: the id, the address, the move, and what follows a page
- `recipes`: how a version was made

### Modified Capabilities

- `store`: a read finds a moved fact, a retired address is safe, and news tells of a move
- `staleness`, `past-views`, `artifact-reviews`: a link means the page, also after a move
- `changing-facts`: moving keeps every link, without new versions above it
- `sqlite-store`, `vault-store`: how each keeps a move
- `folder-sync`: a renamed file, and a page that moved

## Impact

- **Owner of the change:** `crates/contract`. The rules are in `crates/core`, the behaviours in `crates/conformance`. Then the four stores, `app`, `review`, `team`, `sync`. No new import rule, no new package, and no sixth call of a store
- **It changes** what `D-one-store-contract` says about `get_many`: an old address gives the page at its new one
- **Other plans:** `save-the-index` keys its rows by the id. `describe-one-interface` gives the move its number and its address. `describe-properties` is the second half of this plan and can be built beside it

## Not in this change

- Properties, views, hints and strict places: see `describe-properties`
- A move from one space to another. That is a copy, with a history of its own
- Rights for one page
- Making a recipe run again by itself
