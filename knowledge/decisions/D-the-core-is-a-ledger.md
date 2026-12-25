---
id: D-the-core-is-a-ledger
type: decision
date: 2026-12-25
status: active
title: The core is a ledger, and everything else is an adapter around it
---

# The core is a ledger, and everything else is an adapter around it

## Decision

All tracked information goes through one ledger: numbered commits that only add. Each entry says what changed, what it rests on, when, and who wrote it. Stores, connectors, processors, renderers, the command line, the MCP server and the review app are adapters. None keeps facts of its own, and none has a way around the rules.

| Part of a ledger | Now | Still to build |
| --- | --- | --- |
| Entries are only added | Every store, by the shared suite | |
| What an entry rests on, and its evidence | Built | |
| Who wrote it | What the writer says, from 0.1 | Proven by a sign-in, with accounts |
| Who may do what | | Roles in a space, enforced by a server |
| Decisions of people | | Entries too, with the review app |
| Changes to rights and sharing | | Entries too, with accounts |
| Proof that nobody changed the past | A vault has it from Git, if a copy is kept elsewhere | A hash of the entry before, in each entry, for the other stores |

## Limits

- **A chain of hashes shows a change. It does not prevent one.** Whoever owns the file can write the whole chain again. It helps only if someone else keeps the last hash.
- **Who read what is a log beside the ledger, not entries in it.** Reads are many more than writes, and say a lot about people.
- **Bulk data stays outside.** The ledger holds its hash and the results people rely on.
- **Legal deletion needs its own design before 1.0.** An entry that can never go and a duty to remove it are in conflict.

## Order

Nothing is added to 0.1 for this beyond the writer. Old entries can be given their hashes later, and proof starts from then. Rights and roles come with accounts, as the [roadmap](../Roadmap.md) says.

## Why

- The owner asked on 25 December 2026 for a core like a ledger, where all information is tracked and controlled, and adapters handle the rest.
- [[D-commits-add-versions]] and [[D-one-store-contract]] already give it this shape. Naming it keeps adapters from growing stores of their own.

## What would reverse it

A useful adapter cannot work through the four calls of a store, or tracking costs more than it saves people.
