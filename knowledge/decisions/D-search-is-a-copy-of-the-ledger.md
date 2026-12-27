---
id: D-search-is-a-copy-of-the-ledger
type: decision
date: 2026-12-28
status: proposed
title: Every way to find something is a copy of the ledger, and only the ledger says what can be trusted
---

# Every way to find something is a copy of the ledger, and only the ledger says what can be trusted

## Decision

Proposed on 28 December 2026 with the change `find-and-explore`. The owner has not accepted it yet.

- **SQLite stays** for the ledger and the index. No vector database, Postgres or cache server is added now.
- **Words, properties, links, passages and vectors are copies.** Each can be thrown away and built again.
- **The state of a hit comes from the ledger:** approved or not, stale or not, who wrote it, from which source. Never from its content, and never from how well it fits.
- **Approved hits stand apart from the others.** Relevance and trust are never mixed into one number.
- **Search by meaning waits for a test,** and for the owner, because the Vision says that Factkeep calls no model by itself.

## Why

- Much of a space will come from connectors and agents. A search that shows only what fits best would show an unapproved copy as gladly as the policy.
- What is found gets better by a map, types and good words before it gets better by another database.
- [[D-the-index-is-only-a-copy]] already works this way for words and links.

## What would reverse it

- Two servers must serve one space, or one writer is not enough in real use. Then the ledger moves to a store on Postgres: [[D-one-store-contract]].
- In a real space, half of the searches by meaning take more than 50 ms. Then an approximate index comes.
- In the test, agents do better with one mixed list than with two groups, and rely on nothing unapproved more often.
