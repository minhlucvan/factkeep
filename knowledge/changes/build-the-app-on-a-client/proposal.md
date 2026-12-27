# The app stands on a client

## Why

The owner said on 27 December 2026 that the flow of the app is good and that it does not look like the approved design. The same day the owner accepted an architecture for it.

- **Asking and drawing are mixed.** Twelve scripts ask the server in about 94 places and draw in the same functions. What must be remembered stands in five places, and some of it only in the class of an element.
- **A page cannot be written in the app yet.** The server can open and save one part by part, but no editor uses it.
- **Each opening loads everything again:** 15 files, 375 kB, never kept by the browser.

## What Changes

- **A trial comes first.** One menu, one search box and one page in the editor, under our own safety rules. If it fails, we choose again before anything is built.
- **Four folders below `web/`, with one direction.** `client` asks, hears and remembers. `views` works out what a view shows. `design` draws parts. `app` has one folder for each feature. A check refuses every other direction.
- **One store in the browser** for what the server said, what is on its way, conflicts and words that were typed.
- **A page is written where it is read.** The safety rules for scripts and styles stay as strict as they are.
- **A theme is data:** an accent, a gray and a contrast. No free CSS.
- **Pages are replaced one group at a time.** At each step the whole app works, with old and new pages side by side.
- **`cargo build` needs no Node.** The built app is in the repository, and the gate builds it again and compares.

This ends "no framework and no build step" of the changes `add-review-app` and `add-team-app`. The note [[D-the-app-stands-on-a-client]] says why. It also takes over tasks 3.1 to 3.3 of `bring-a-team-into-a-space`.

## Capabilities

### New Capabilities

- `web-client`: what the browser knows, sends and forgets
- `web-editor`: writing in a page, pasting, and where one may comment
- `web-pages`: the page of an agent, the line that asks for a new look, and a page that moves
- `web-look`: themes, and parts that work for everyone
- `web-build`: packages, the built files, their size, and old beside new

### Modified Capabilities

None. What `team-app`, `review-app` and `page-editing` promise stays, and their walks decide whether a new page may replace an old one. `web-editor` does not repeat what `page-editing` says about opening, saving, someone who was faster and a lost connection.

## Impact

- **Owner of the change:** the new folder `web/`. `crates/review` holds the built files, because the server and the local app both send them. `crates/server` says which address gets the new app. No new crate, and no new import rule for crates. `xtask` gets one check and one command
- **It needs** `describe-one-interface` for the shapes and actions, `save-the-index` for the line of news, and `keep-identity` for the id of a page. The trial, the parts and the store can begin without them: [design.md](design.md) says how
- **Packages:** 30 that reach the browser and 42 for builders: [packages.md](packages.md)

## Not in this change

- Typing together letter by letter, work without a connection, panels and code of plugins
- Publishing `client` as a package of its own. It is written so that this is possible
- A new look that the design does not show. Only the owner calls a difference fine
