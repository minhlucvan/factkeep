# Design

## Context

See the proposal. Later stores will sit over files, SQL and key-value servers, so the contract may ask only for what all of them can do.

## Goals / Non-Goals

**Goals:** a contract small enough to write a driver in an afternoon; no lost updates; the past stays readable.

**Non-Goals:** speed. The memory store looks at every key when it lists.

## Decisions

- **The author states the version they saw, for each key.** Rejected: a lock on a page or a whole store, which makes agents wait for work that does not clash. Recorded in [[D-commits-add-versions]].
- **A write without a stated version is refused.** Rejected: treating it as "overwrite anything", which hides the mistake until a fact is lost.
- **`scan` takes a scope that ends at a whole segment.** Rejected: a plain text prefix, where `team/4` would also list `team/42`.
- **Keys are lower case ASCII.** Rejected: any text. File systems disagree about case and accents, so two keys could become one file. Reverse this if people need keys in their own script; titles and values already take any text.
- **Store calls are async and need no particular runtime.** Rejected: blocking calls, which would tie up a server that waits on a network store.
- **Staleness is worked out from the latest records and returned.** Rejected: letting the store mark facts, which would put the rule in every store.

## Risks / Trade-offs

- [The contract has no dates, evidence or account yet] → listed in `knowledge/Architecture.md` as known gaps, and nothing is published before they are filled.
- [Finding stale facts reads every latest record] → fine for a vault in the thousands. Measure before 0.2.
