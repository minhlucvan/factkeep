# The index is saved, and news comes by itself

## Why

The server keeps the words and properties of all pages in memory and reads every page again after each start. With 100,000 invented pages that was 861 MB, and 4.1 seconds until the first answer. Nobody can ask which pages link here, or what became stale through a change. And each tab waits for news on its own.

The owner accepted the architecture on 27 December 2026. Building waits for their word.

## What Changes

- **Each space gets a file `index.db`** with what follows from its pages: words, links, exact sources, and small lines for lists. It can be deleted at any time and is built again with the same answers.
- **Search finds more.** "duong" still finds "đường", and Chinese, Japanese, Thai and Hindi words are found.
- **A page says what links to it,** what rests on it, and through which chain it became stale.
- **One open line for each browser** says what is new. If a network holds it back, the browser asks and waits as today.
- **Whoever saves sees their own save** in the next list.
- **BREAKING for search:** signs such as `+` or `&` no longer count, and one or two letters are found only at the start of a word.

## Capabilities

### New Capabilities

- `saved-index`: what the index may answer, and what happens when it is behind, damaged or gone
- `page-search`: which pages words find, and in which order
- `links-and-sources`: links back, exact sources and stale chains
- `news`: the open line, and the way back

### Modified Capabilities

None. What `staleness`, `past-views` and `team-app` promise stays, and their tests must pass unchanged.

## Impact

- **Owner of the change:** `crates/server`. No new crate, no new import rule and no download: SQLite with its word search is in the program already. The store keeps its five calls
- **It needs** the id in `Record` from `keep-identity`, and the reads of `describe-one-interface`, which own all addresses and shapes. `build-the-app-on-a-client` uses the news
- **A backup** leaves the index out. The first start on a copy builds it

## Not in this change

- An index for the command line, a vault or `factkeep review`. They go on reading the store
- Links or lists as they were on an earlier day. A past view reads the store
- The task index of `crates/team`, which stays in memory
- Marks for unchanged answers, and places for people: `describe-one-interface`
- Search by meaning. More than one server for a space
