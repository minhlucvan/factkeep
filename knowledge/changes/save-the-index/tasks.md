# Tasks

The owner said go on 27 December 2026. Each task is one sitting, begins with failing tests, and puts the red run into `verification.md`. "Files" names all that a task writes, besides that file.

**Order since 27 December:** 4 comes before 2, see the design. 2.1 then puts the ring behind the worker.

**Waits:** 1 for 1.1, 2.1 and 3.2 of `keep-identity`. 2.1 never beside 4.1 or 6.1 of `describe-one-interface`, which also write `workspace.rs`. 2.3 for 3.2 and 3.3 of `describe-one-interface`, and never beside 7.2 of `keep-identity`, which changes the same files. 3.4 and part 4 for its 1.4 and 3.2. 3 and 4 for 2. Each session builds in its own worktree.

## 1. The file

- [x] 1.1 The tables, opening, the format, the witness, and removing what does not fit. Files: `crates/server/src/index.rs`, `crates/server/src/index/file.rs`, `crates/server/src/index/schema.sql`. Test: `cargo test -p factkeep-server index::file`, with a copy of another space, an older and another history, a higher format, noise, half a file and a link
- [x] 1.2 What follows from a record: the small line, links, sources, words. Pure, no file. The held example that asks for a new format number. Files: `crates/server/src/index/derive.rs`, `crates/server/src/index/words.rs`, `crates/server/src/index/held.json`. Test: `cargo test -p factkeep-server index::derive index::words`, with 12 scripts

## 2. Following

- [x] 2.1 The worker: one transaction, whole or not, waiting, going on after a stop, and a move, whose record is older than the move. `damage(folder)` runs after each start, and the log says when an index was thrown away. The page that was missing when it changed during the first look is mended already, and `read_news` has the rule. Files: `crates/server/src/index/take.rs`, `crates/server/src/index/follow.rs`, `crates/server/src/index.rs`, `crates/server/src/index/file.rs`. Test: `cargo test -p factkeep-server index::take index::follow`
- [x] 2.2 The comparison with a fresh build (in `index/take/tests.rs`), and with the lists and the trash of today. Files: `crates/server/src/index/same.rs`. Test: `cargo test -p factkeep-server index::same`
- [x] 2.3 After 3.1, because the lists of before also held the words for the search. Each space starts its worker, each commit wakes it, the lines are in memory, and the news wait for the index. Lists, tables, the search with the signs that it left out, trash and the leads of links read the index. A test over HTTP that whoever may not see a page finds neither it nor its words nor a count of it: another space, a draft, the trash. `listing.rs` keeps only what an answer looks like. Files: `crates/server/src/index/lines.rs`, `crates/server/src/index/follow.rs`, `crates/server/src/index/take.rs`, `crates/server/src/index/same.rs`, `crates/server/src/workspace.rs`, `crates/server/src/news.rs`, `crates/server/src/news/ring.rs`, `crates/server/src/listing.rs`, `crates/server/src/trash.rs`, `crates/server/src/collection.rs`, `crates/server/src/properties.rs`, `crates/server/src/day.rs`, `crates/server/src/asking.rs`, `crates/server/src/editor.rs`, `crates/server/src/refused.rs`, `crates/server/src/api`, `docs/openapi.json`, `docs/server.md`, `crates/cli/tests/server/search.rs`. Test: `cargo test -p factkeep-server index:: news::`, `cargo test -p factkeep --test server`, all tests that exist, unchanged
- [x] 2.4 Against a real server: killed while it builds and while it follows, a full disk, a backup without the index, pages that open meanwhile, dates that never meet the index, two spaces. Files: `crates/cli/tests/server/index.rs`, `crates/cli/tests/server/main.rs`. Test: `cargo test -p factkeep --test server index::`
- [x] 2.5 Fewer searches and tables of agents at once than there are cores, for all spaces together, because the checker found that they slow down saving. Each space has a line of its own, and the shared place is taken last. Files: `crates/server/src/load.rs`, `crates/server/src/caller.rs`, `crates/server/src/listing.rs`, `crates/server/src/workspace.rs`, `crates/server/src/api/reads.rs`, `crates/server/src/api/reads/lists.rs`, `crates/server/src/web.rs`, `docs/server.md`, `crates/cli/tests/server/search.rs`. Test: `cargo test -p factkeep --test server search::`

**2.6 to 2.9 are a plan of 28 December. The lead reads it before anyone builds.** They run one after the other, and before 3.2.

- [ ] 2.6 `find`, `check` and `explain` over MCP take the line and the places of 2.5. Red first: a hundred `find` over MCP in one space and one in another, and a person who opens a page. Files: `crates/server/src/mcp.rs`, `crates/cli/tests/server/search.rs`, `docs/server.md`. Test: `cargo test -p factkeep --test server search::`
- [ ] 2.7 The function that says what of a fact is searched, and the rows for some addresses as of a commit. Compared with `find` of today on random stores: moves, two facts that stood at one address, trash, approvals, refusals, sources that changed. Files: `crates/app/src/words.rs`, `crates/app/src/ask.rs`, `crates/app/src/load.rs`, `crates/app/tests`. Test: `cargo test -p factkeep-app`
- [ ] 2.8 The table `says`, a new format, and `find` over MCP from it, with the way of today if the index cannot answer. The comparison of 2.7 again, over HTTP and while others write. Measured: one `find` in 5,000 and 20,000 facts, the size of the file, the first building, and `check` and `explain` if they read as of one commit. Files: `crates/server/src/index/{schema.sql,derive.rs,take.rs,search.rs,held.json}`, `crates/server/src/{mcp,listing}.rs`, `crates/mcp/src/{lib,calls}.rs`, `crates/cli/tests/server/mcp_find.rs`, `crates/cli/tests/server/main.rs`. Test: `cargo test -p factkeep-server index::` and `cargo test -p factkeep --test server mcp_find::`
- [ ] 2.9 The table of the checker again, alone on the computer: a person who opens and saves, with 8 and 64 agents over MCP. Good is what 64 agents over HTTP cost today, 5 ms each. The numbers go into this design, also bad ones. By the checker

## 3. Search, links and sources

- [x] 3.1 Search with parts of words, the order and "not complete", compared with reading each page. Only the index: 2.3 lets `/v1/find` and the words of a table use it. Files: `crates/server/src/index/search.rs`, `crates/server/src/index/search.sql`, `crates/server/src/index/words.rs`, `crates/server/src/index/schema.sql`. Test: `cargo test -p factkeep-server index::search`
- [ ] 3.2 Links back and what rests on a page, also after a move and for a name that two pages have. Files: `crates/server/src/index/graph.rs`, `crates/server/src/index/same.rs`. Test: `cargo test -p factkeep-server index::graph`
- [ ] 3.3 What is stale and the way to the cause, compared with `crates/core/src/staleness.rs` on random chains. Files: `crates/server/src/index/graph.rs`, `crates/server/src/index/same.rs`. Test: `cargo test -p factkeep-server index::graph index::same`
- [ ] 3.4 The reads `links` (links, sources, and what rests on a page) and `stale`, by `id` or `key`, in the table of routes. Files: `crates/server/src/api/reads/links.rs`, `crates/server/src/api/table.rs`, `docs/openapi.json`, `crates/cli/tests/server/graph.rs`, `crates/cli/tests/server/main.rs`. Test: `cargo test -p factkeep --test server graph::`

## 4. News

- [x] 4.1 The ring, joining and marks as a part without HTTP, with a clock of its own. The way back, `ask/news`, uses it. Files: `crates/server/src/news.rs`, `crates/server/src/news/ring.rs`, `crates/server/src/lib.rs`, `crates/server/src/index/follow.rs`, `crates/server/src/api/reads/news.rs`, `crates/server/src/api/table.rs`, `docs/openapi.json`. Test: `cargo test -p factkeep-server news::`, with random breaks, moves and changes between the two ways
- [ ] 4.2 (built. Still to test: 100 lines of which 50 take nothing, and a proxy that holds everything back) The open line: `hello`, `beat`, going on, at most 8, stopping, a slow reader. Files: `crates/server/src/news/line.rs`, `crates/server/src/api/table.rs`, `docs/openapi.json`, `crates/cli/tests/server/news.rs`, `crates/cli/tests/server/main.rs`. Test: `cargo test -p factkeep --test server news::`, with 100 lines of which 50 take nothing, and a proxy that holds everything back
- [x] 4.3 Access: a key that ends here and by the command line, signing out, a changed role, one of two spaces. Files: `crates/server/src/news/line.rs`, `crates/server/src/news/access.rs`, `crates/server/src/page.rs`, `crates/cli/tests/server/news.rs`. Test: the same

3.4, 4.1 and 4.2 all write `table.rs` and `docs/openapi.json`, and 3.1, 3.4 and 4.2 write `main.rs` of the tests. So these run one after the other, in this order: 3.1, 3.4, 4.1, 4.2. 3.2 and 3.3 can go beside 4.

## 5. The end

- [ ] 5.1 Measure against the build before, with `evals/speed` of the checker: 1,000 to 100,000 pages, first building, first answer after a start, memory, table, search, save, 1,000 lines with 40 saves a second. The numbers go into `design.md`, also the bad ones. It fails if a table, a save or half of the news is slower than before. Files: `knowledge/changes/save-the-index/design.md`
- [ ] 5.2 Breaks on purpose, each caught by a test: `upto` saved apart from the lines, no witness, the commit of a record taken as the place in the log, a line found by its old address, `bm25` as the order, a yes read as "newest", a date that reaches the index, a draft in a count, a news message before the index, a line that never looks at the key. Files: none stay changed
- [ ] 5.3 Guides: `docs/server.md` says what `index.db` is, that it may be deleted, and what a proxy must let through. The word "index" in the glossary. Files: `docs/server.md`, `knowledge/Glossary.md`. Test: `cargo test -p factkeep --test documents`
- [ ] 5.4 Everything. `cargo xtask verify`
