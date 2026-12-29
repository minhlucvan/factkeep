# A page that a person understands at once

## Why

The owner said on 29 December 2026 that the first release is hard to use, and approved a new design: "I am ok with the new design, now please hand works to sub session to implement them all, fe and be if needed, make the new release to be ready with good quality."

A page today tells much that nobody asked for (the path of its file, the program behind it), and hides what a person asks first: is this approved, who wrote this value, who has a question about it. A new page begins empty, and nobody helps.

## What Changes

- **A new page begins in one window,** which knows where the page goes. The fast way opens an empty page at once.
- **The head of a page** has one line that says how the page stands, and what one can do about it.
- **Properties** say at the end of each line who wrote the value, and when. A small window says from what, and what stood there before.
- **A panel beside the page** has its contents, its comments, its links and its history. It replaces the list of versions.
- **A row of a table opens beside the table,** and then as a page.
- **Comments** stand below the properties and on marked words. One can answer them, resolve them and open them again.
- **A page is made of text and parts:** a table, tasks and pages, wherever they are needed in the text.

## Capabilities

### New Capabilities

None. The pages of the app are promised in `web-pages`, which the change `build-the-app-on-a-client` adds.

### Modified Capabilities

- `web-pages`: how a page begins, what its head says, what stands beside it, and what a text can hold

## Impact

- **Archive after** `build-the-app-on-a-client`, because this changes promises that it makes.
- **Owner of the code:** `web/app/page`, `web/app/folder` and `web/app/new-page*`. The server parts are changes of their own: comments and the brief, and kinds, parts and who wrote a value.
- **Sizes:** the window for a new page and the panel load later, so the first load stays below its limit.

## Not in this change

- The page of an agent and its space.
- A cover from a picture of one's own, until the server can keep one.
- Secrets, the tree of folders, and editing Office files.
