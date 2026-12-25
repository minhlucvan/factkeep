# Design

## Context

A store has four calls and no "read all of this at one moment". The core has the rules but reads nothing. The command line and the MCP server need the same operations.

## Goals / Non-Goals

**Goals:** one place for the operations, safe under many writers, that cannot leak a later fact. **Non-Goals:** speed on very large stores, and new rules about facts.

## Decisions

- **The view belongs to the handle, not to each call.** `Facts::at` returns a handle fixed to a view. A past handle refuses every write and cannot be turned into another view. Rejected: a view argument on every call, where one forgotten argument shows the present to a test of the past.
- **An answer is read twice.** Versions only grow, so if two readings in a row are equal, all of it was in the store together at the moment between them. If not, read again, and after ten readings refuse. Rejected: an empty commit to learn the last commit number, because a question would then take a write lock, and because a vault may hold edits that are in no commit yet. Reverse it if the contract gets a call that names the last commit.
- **Answers load everything below them.** A fact is stale because of its sources, so `get` and a scoped `find` also read those, and give the core the whole picture. Rejected: judging a scope alone, which reports every outside source as missing.
- **An explanation is a flat list with depths.** Rejected: nested objects, which overflow the stack on a long chain and are harder to read.
- **A move only repoints facts that used the current version.** The new key starts at version 1 with the current content. A fact built on older content stays stale. The change passes up the chain, or each repointed fact would make the next one stale.
- **The pointer after a move is in the text.** The contract has no field for it.
- **A missing file is an error, except for `init`.** Rejected: creating it on first use, which turns a typing mistake into an empty store that answers "nothing found".
- **No colour.** Rejected until someone misses it.

## Risks / Trade-offs

- [Every question reads at least twice, and `explain` reads all history] → measure on the first large vault.
- [A fact that starts to rest on the old key while it is being moved is not repointed] → the old key has a new version, so the review reports that fact as stale.
- [Accents are removed with a table of Latin letters] → other scripts match only as written.
