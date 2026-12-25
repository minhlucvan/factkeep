---
id: D-everything-is-a-fact
type: decision
date: 2026-12-25
status: proposed
title: A few concepts, and everything stored is a fact
---

# A few concepts, and everything stored is a fact

## Decision

The core knows five things. Everything else is made from them.

| Concept | In one line | State |
| --- | --- | --- |
| Fact | A value with versions, evidence, status and what it rests on | built |
| Rests on | The link from one fact to the exact version of another | built |
| Store | A place that keeps facts, behind four calls | built: memory, vault, SQLite |
| Schema | The shape that facts in a scope should have | planned |
| Plugin | A separate program that gives us files, proposals or scores | planned |

**What people call by other names is a fact with a marked value.** So it gets versions, history, past views, review and every store for free.

| Name | What it is | State |
| --- | --- | --- |
| Source | A fact that says what a file held when we looked, `_tracked_file` | being built |
| Work | A document, table, page or file that rests on facts, `_work` | being built |
| Comment, decision | A fact about one version of another, `_review` | being built |
| Insight | A fact that someone worked out from others. No mark of its own | built |
| Task | Something to do, that one agent claims, `_task` | planned |

**These words are only for talk. They get no type, no command and no code:**

| Word | Why not |
| --- | --- |
| Pipeline | The links between facts are the pipeline. See [[D-links-are-the-pipeline]] |
| Projection | It is what is rendered from a work. We say surface |
| Surface | Any way to show or use facts: a report, the review app, an export, an index |
| Agent | The author of a version. It becomes more when there is a sign-in |
| Knowledge | All the facts together |
| Kit | An example project that people copy |

A **space** is planned. Until a sign-in exists it is only a scope that keeps things tidy, and we must say so.

## The test for a new concept

Add one only if two real uses need it **and** a marked value cannot do it. A new mark needs one real use, a shape in `crates/contract` and a behaviour in the shared suite.

## Why

- [[D-the-core-is-a-ledger]] says that no adapter keeps facts of its own. This says how: new things are new values, not new tables.
- Works, reviews and tracked files were each built this way without a change to `Fact` or `Store`. That is three real uses.
- A contributor who understands one record understands the whole system.

## What would reverse it

A needed thing changes far more often than facts do, or must not be kept for ever, such as who is online or who read what. That belongs beside the ledger, not in it.
