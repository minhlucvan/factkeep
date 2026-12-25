# Proposal

## Why

A test of an old decision is only fair if it sees what could be seen then. Today a store can be read as of a commit, but nobody thinks in commit numbers, and a commit says nothing about when the world knew something. A fact about 2025 may have been published in April 2026 and written down in December 2026. Each of those dates answers a different question.

## What Changes

- A fact can carry two dates from its author: when it was **valid** and when it became **public**. Both may be left out.
- The store stamps every commit with the date it was **recorded**. Nobody types it.
- **As of** a date: what we had recorded by then. Use it to review a past decision.
- **Public by** a date: what anyone could have known by then, even if we recorded it later. Use it to test a strategy without looking ahead.
- A store can return every version of a fact. This is a fourth store call.
- **BREAKING** for store authors: reads take a commit or a date, and a store is opened with a clock. Only the memory store exists.

## Needs the owner

Rule 3 in `AGENTS.md` is protected. It forbids showing a fact that was "recorded or made public later". Read strictly, it forbids both views: "as of" may show something we knew before it was published, and "public by" may show something we recorded later. The proposed wording is:

> 3. Never show a fact in a past view before its date in that view: the recorded date for "as of", the public date for "public by". If the public date is unknown, use the recorded date.

## Capabilities

### New Capabilities

- `past-views`: which facts were public by a date, and which version of each

### Modified Capabilities

- `store`: commits carry a recorded date, the past can be read by date, and every version of a fact can be read

## Impact

- `factkeep-contract` owns the new shapes and the store call.
- `factkeep-core` owns the "public by" rule, as a pure function over records.
- `factkeep-conformance` and `factkeep-store-memory` follow the contract.
- No new crate and no new import rule.

Out of scope:

- The command line options and the read-only server fixed to one date. They come with the command line, which will use these rules.
- Turning a day such as 24 December into a moment. The design states the rule the command line must follow.
- "Valid on": what was true on a day, as we understand it now. The valid date is stored now and read later.
- Proof that a public date is right. That comes with evidence.
- What a model remembers from its training. No store can hide that.
