# A table, tasks or a list of pages stand in the text of a page

## Why

The owner on 29 December 2026: "I cannot write a text body for the page, and I cannot have an own page for the tasks". Today the list of a folder stands only below its text, and tasks cannot stand in a page at all. The owner approved the design in which every space is a page, with text above, between and below its parts.

## What Changes

- **A part is one line in the file:** `[All varieties](/varieties "part: table; kind: variety; view: Board")`. Other programs show a link.
- **Tabs are headings with a mark that nobody sees:** `## Selling <!-- tab -->`. Other programs show a heading.
- **The editor gets both as things of their own,** and gives them back without changing a byte that nobody touched.
- **A page of its own for a part** is a page with a part that says `whole`. It is no row of the table that it shows.

## Capabilities

### New Capabilities

- `page-parts`: how a part and a tab stand in the file, what the editor gets, and what taking one off does

### Modified Capabilities

None. A link with such a title was a link before, and goes on being one for every program that does not know parts.

## Impact

- **Owner of the change:** `crates/core/src/editing` reads and writes them, `crates/review/src/editor.rs` gives them to the editor. The app draws them in `web/app/page`.
- No new store, no new file and no new package.

## Not in this change

- The rows of a part come from the addresses for lists and tasks that are there.
- Text below tabs. Tabs go to the end of the page.
