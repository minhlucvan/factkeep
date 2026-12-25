---
id: D-names-of-our-own
type: decision
date: 2026-12-25
status: active
title: One rule says which names belong to Factkeep
---

# One rule says which names belong to Factkeep

## Decision

A value that is an object with one single name starting with `_`, the key `sys` and every key below it belong to Factkeep. A store refuses to write one that it does not know, and reads all of them. The known names are in `crates/contract/src/reserved.rs`.

## Why

- A name that people already use cannot be taken back after a release. One rule now is cheaper than one warning for each later name.
- Refusing the unknown ones keeps them free. If they were only discouraged, a later version could find old data under its new name.
- Reading must not depend on it, because a vault holds notes that people wrote before they knew Factkeep.

## What would reverse it

Many people who already keep facts in a folder `sys`, or whose data often has one single name with `_`. A wider rule would need a new major version. A narrower one can come at any time.
