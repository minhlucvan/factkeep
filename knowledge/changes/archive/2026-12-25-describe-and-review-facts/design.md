# Design

## Context

`stale` returns names only. People and agents ask "why?" next.

## Goals / Non-Goals

**Goals:** one rule used by the command line, the MCP server and later the review app. **Non-Goals:** ranking the list.

## Decisions

- **Text belongs to the fact.** Rejected: letting only the vault store keep prose. [[D-every-store-is-equal]] forbids a feature that only one store has.
- **The review returns reasons as data.** Rejected: ready sentences, which an agent would have to take apart.
- **A moment is written as RFC 3339 text.** Rejected: a bare number, which agents misread. The `jiff` crate parses it, because date rules are easy to get wrong by hand.

- **A repeated fact adds no version.** Rejected: a version for every write, which would mark everything above a recomputed but unchanged number as stale. An author who wants to show that they looked again changes the evidence or the date to look again.

## Risks / Trade-offs

- [Evidence is a source and a quote, and nobody checks the quote yet] → the review says "unsupported" only when both are absent, and the documents say so.
