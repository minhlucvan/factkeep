---
id: D-the-index-is-only-a-copy
type: decision
date: 2026-12-27
status: proposed
title: The index is a copy that can be lost at any time
---

# The index is a copy that can be lost at any time

## Decision

The server keeps what follows from the pages of a space in a file of its own, `index.db`: words, links, sources and small lines for lists. The store stays the only truth. The index is never backed up, never repaired and never asked about the past. If anything about it is in doubt, it is removed and built again, and it must then give the same answers in the same order.

## Why

- Links back and stale chains need a question from the other end, which the five calls of a store do not have.
- What can be thrown away needs no careful upgrade of its format, and a fault in it loses nothing.
- An index inside the store would have to exist in every kind of store: see [[D-one-store-contract]].
- One rule for what is stale and one for what a view shows stay in `crates/core`. The index only finds faster.

## What would reverse it

Building it takes so long that people wait after an update, or something must be kept that does not follow from the store. The second would be a new truth and belongs into the store.
