# Proposal

## Why

Every later part reads and writes facts. If stores behave differently, or a fact can be lost or overwritten, nothing built on top can be trusted. The rule that finds stale facts is the reason the project exists, so it comes with the first store.

## What Changes

- A contract: the shapes of a fact and the three store calls.
- One suite of tests that every store must pass.
- A memory store that passes it.
- A rule that names the facts resting on something that has moved.

## Capabilities

### New Capabilities

- `store`: how facts are read, listed and committed, over any storage
- `staleness`: which facts can no longer be relied on, and why

## Impact

New crates: `factkeep-contract`, `factkeep-core`, `factkeep-conformance` and `factkeep-store-memory`, each with an import rule.

Out of scope: dates and past views by date, evidence, accounts, saved files, and the command line.
