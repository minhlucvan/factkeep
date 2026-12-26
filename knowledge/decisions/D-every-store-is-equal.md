---
id: D-every-store-is-equal
type: decision
date: 2026-12-25
status: superseded
title: Every store is equal
---

# Every store is equal

## Decision

A store implements three calls: read many, list, commit. Every store passes the same suite in `crates/conformance`. No store is a special case, and a feature that only one store can offer does not enter the contract.

## Why

- The owner wants any storage behind one concept and one API, and wants to mix stores in one project.
- Three calls are few enough to write a driver in an afternoon, in any language.

## What would reverse it

A store people need cannot pass the suite, or passes it too slowly to be useful. Then split the contract openly. Do not weaken a behaviour.

## Updates

- 2026-12-25: replaced by [[D-one-store-contract]], which adds a fourth call.
