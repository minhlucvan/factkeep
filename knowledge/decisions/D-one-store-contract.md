---
id: D-one-store-contract
type: decision
date: 2026-12-25
status: active
title: Every store is equal and implements five calls
---

# Every store is equal and implements five calls

## Decision

A store implements `get_many`, `history`, `scan`, `commit` and `changed`, and passes the suite in `crates/conformance`. No store is a special case, and a feature that only one store can offer does not enter the contract. This replaces [[D-every-store-is-equal]].

## Why

- The owner wants any storage behind one concept and one API, and wants to mix stores in one project.
- "Public by" needs older versions of a fact. Without `history` it would take one request for each version.
- The owner agreed to the fourth call on 25 December 2026.
- `changed` came with the tasks on 26 December 2026. Without it, everyone who watches would read the whole store each time. It is written once in the contract over the other calls, and a store replaces it if it can answer faster.

## What would reverse it

A store people need cannot list versions, or cannot pass the suite. Then split the contract openly. Do not weaken a behaviour.
