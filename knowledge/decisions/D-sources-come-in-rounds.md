---
id: D-sources-come-in-rounds
type: decision
date: 2026-12-27
status: proposed
title: Information from outside comes in rounds, and its raw content stays out of the store
---

# Information from outside comes in rounds, and its raw content stays out of the store

## Decision

Proposed on 27 December 2026 with the change `add-sources`. The owner has not accepted it yet.

- **A connector runs, brings what is new, and ends.** A runner may start it every few minutes. This holds for connectors only, and we stay no general scheduler: [[D-a-runner-does-the-work]].
- **The raw content stays in a tray** on the computer of the runner, where it can be deleted. The store gets an entry for each round, and one for each item that a fact rests on.
- **A reader proposes, and the runner checks its quotes.** The reader has no login, so nothing gets in without the check.
- **One yes can cover a source and its facts,** through a mandate: [[D-approve-ahead-of-time]].
- **A private source works only in a space of one person,** until there is a way to share a single sentence from it.

## Why

- The owner asked for a component that keeps taking in feeds, drives, APIs, Git and Claude sessions.
- A stored version is never deleted. A password or a private talk in the store would stay for good.
- [[D-the-core-is-a-ledger]] already says that bulk data stays outside, and that the ledger holds its hash and the results that people rely on.
- A round that ends can be repeated. After a crash there is one round to do again, and nothing to repair.

## What would reverse it

- Someone needs items within seconds, and rounds cannot give them.
- Legal deletion gets a design that lets the store forget. Then items could lie in the store.
- Of 100 facts of a real reader that a mandate would accept, more than 3 are wrong. Then each fact of a reader waits for a person. If people refuse most of them, the readers go, and the connectors stay.
