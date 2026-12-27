---
id: D-a-wall-inside-a-workspace
type: decision
date: 2026-12-28
status: proposed
title: A space is a page with members, and who is no member gets nothing of it
---

# A space is a page with members, and who is no member gets nothing of it

## Decision

A workspace stays the wall between companies. Inside it, a page at the top can have members, and then it is a space with a wall for reading. The page `desk` of a person or an agent has one too. No other page has.

One function says what a reader sees. Everything that the server answers comes from a view that is bound to that answer. A route has no other way to the facts, the tasks, the search, the files and the news.

Once accepted, this takes the place of [[D-a-space-is-a-workspace]]. A workspace in which no page has members stays as it is: all of its people read all of it.

## Why

- The design has several spaces beside each other in one company, with one page shared among two of them. The older note names just that as the reason to turn it around.
- The older note rejected rights on parts, because each read would need a check and one forgotten place would leak. That stays true. So no route checks anything. A route that forgets the wall does not compile, because it cannot reach what lies behind it.
- A workspace for each space, with something above them that joins them, was the other way. A page could then not move between two spaces and keep its history, a value could not be tied to another space, and 100 agents with a desk each would be 100 stores.

## What it costs

- Whoever runs the server, holds a backup or gives out keys can read everything. The wall does not stand against them, and the docs say so.
- The number of a commit goes up for everybody. So one can tell that somebody wrote something, and never what, where or who.

## What would reverse it

An answer that the wall cannot cover, found by the test with two worlds, and not to be closed in the one place. Then a space becomes a store of its own.
