# Design

## Context

Every store already calls `Write::check` for each write, and so does a dry run. The shared suite fails a store that forgets it.

## Goals / Non-Goals

**Goals:** one rule, one list, one check; an existing vault works from the first day.

**Non-Goals:** protection against someone who edits the storage itself. The rule keeps names free. It is not a right, and a seal still decides what a person approved.

## The rule

| What | Belongs to Factkeep | Ordinary data |
| --- | --- | --- |
| Value | `{"_artifact": ...}` | `{"_a": 1, "b": 2}`, `{"in": {"_a": 1}}`, `[{"_a": 1}]`, `{"artifact": 1}` |
| Key | `sys`, `sys/reviews/x`, `sys/anything` | `system/x`, `team/sys/x`, `reviews/x` |

The known names are two lists in `crates/contract/src/reserved.rs`. A new one is one more line there.

## Decisions

- **The key `sys` itself belongs to it too.** In a vault it would be the note beside our own folder. Freeing it later is easy, and taking it later is not.
- **The check is in `Write::check`.** Rejected: a check in the app, because the review app and other programs commit to a store without it.
- **A move has its own check**, in the contract and called by the app. A store sees a move as ordinary writes and cannot tell. Without it, `mv sys/reviews/a team/a` would pass, because that place is known.
- **Any value may be written below a known place.** The rule only asks whether the name is known. Whether something there is a real decision is for the seal.
- **An unchanged write is refused too.** A write is judged by what it holds, not by what the store holds, so every store gives the same answer.
- **Reading does not look at the rule at all.** So it cannot fail.

## Risks / Trade-offs

- A vault that already has a folder `sys` can be read, but Factkeep cannot write its notes. A fact cannot be moved either while such a note rests on its newest version, because the move would have to write that note. The way out is to rename the folder with Git.
- A person can write a reserved name into a note by hand, and a program can write it into an SQLite file. Factkeep reads both as ordinary data.
- Someone can copy a fact out of `sys/reviews` by adding it again under another key. That is a new fact, not a move, and its seal does not count there.

What would reverse it: many people who already keep facts in a folder `sys`, or data that often has one single name with `_`.
