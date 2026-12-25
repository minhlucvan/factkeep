# Proposal

## Why

Agents write reports, tables and pages, and copy numbers into them. When a number's source moves, the copies stay wrong and nobody is told. A person who must review the result cannot see where a number came from. Journey 3 in `knowledge/Journeys.md` needs artifacts that rest on facts, and reviews that agents can read.

## What Changes

- An **artifact** is a fact whose value holds a document, a page, a table, data or a file. It has a key, versions and sources like any fact, so it becomes stale by the rule we already have.
- A **citation** ties one place in an artifact, such as a table cell, to one fact the artifact rests on.
- A **place** is found again in a later version by exact words or by row and column name. If it is not there, that is said. It is never guessed.
- **Comments, approvals and refusals** are facts too. A decision rests on the exact version it is about, so it lapses by the same stale rule.
- An approved proposal no longer asks for a decision in the review list.

No store call is added, and no existing shape changes.

## Capabilities

### New Capabilities

- `artifacts`: what an artifact holds, how a place in it names its source, and how a place is found again
- `artifact-reviews`: how comments and decisions are recorded, and what they mean after a change

### Modified Capabilities

- `review`: a proposal that a person approved is not listed as waiting for a decision

## Impact

- `factkeep-contract` owns the shapes: `Artifact`, `Body`, `Place`, `Cite` and `Review`.
- `factkeep-core` owns the rules, as pure functions. It gains one outside crate, `pulldown-cmark`, which needs an import rule and [[D-markdown-in-the-core]].
- `factkeep-app` and the command line can use both later. This change does not touch them.

Out of scope:

- The page where people review. That is `add-review-app`.
- Commands and tools that make artifacts, and reading CSV files into tables.
- Citing one cell of another table as a source. An artifact cites whole facts for now.
- Editing an artifact in the browser, and several people deciding together.
