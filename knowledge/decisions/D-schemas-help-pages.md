---
id: D-schemas-help-pages
type: decision
date: 2026-12-27
status: proposed
title: A schema helps with pages and is a wall only for facts
---

# A schema helps with pages and is a wall only for facts

## Decision

This changes three points of [[D-schemas-are-json-schema]], and keeps the rest of it.

| Then | Now |
| --- | --- |
| A write that does not fit its schema is refused | A page is always saved, and the answer has hints. Only a value that is no page is refused, and only where a person made the place strict |
| A schema stands below `sys/schemas/` and names its scope | It stands in the place that it is about, in `collection.rules`. Only a version that a person approved counts |
| `pattern` is one of the allowed words | **For now it is refused by name,** like every word that we do not know |

A yes can wait for required properties. JSON Schema 2020-12, the other allowed words, and how a schema changes stay as they were decided.

## Why

- The owner accepted the direction on 27 December 2026.
- A person in the middle of a sentence cannot be stopped by a type. They would write it somewhere else.
- A program that reads prices needs the wall all the same.
- A rule beside its pages is found by whoever looks at them. It moves with the place.
- `pattern` needs regular expressions. No part of the program has them, and a new package needs a real use first. Refusing the word is honest: a schema that is accepted and not checked would look like a wall and be none.

## What would reverse it

Teams make most of their places strict for pages too, or wrong values reach programs through pages that nobody checked.

**`pattern` comes back** when a real place needs it, such as article numbers of one form that `enum` cannot list. Then the owner decides about the package `regex`. Schemas that are stored by then stay valid, because none of them can hold the word.
