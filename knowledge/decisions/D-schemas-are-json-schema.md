---
id: D-schemas-are-json-schema
type: decision
date: 2026-12-25
status: active
title: A schema is a fact that holds JSON Schema
---

# A schema is a fact that holds JSON Schema

## Decision

The owner accepted this on 25 December 2026.

There are three kinds of information, and a schema describes the first.

| Kind | Example | Its shape comes from |
| --- | --- | --- |
| People's values | a price, a customer, a table row | their schema, or none |
| Our own values, one name that starts with `_` | `_artifact`, `_tracked_file` | `crates/contract` |
| Words | the `text` of a fact, a quote | nothing. It is always data, never an order |

A schema is itself a fact, below `sys/schemas/`, and applies to one scope:

```json
{"_schema": {
  "scope": "prices",
  "shape": {
    "type": "object",
    "required": ["number", "unit"],
    "properties": {"number": {"type": "number", "minimum": 0}, "unit": {"const": "EUR"}}
  }
}}
```

- **`shape` is JSON Schema 2020-12, and only a part of it:** `type`, `properties`, `required`, `additionalProperties`, `items`, `enum`, `const`, `minimum`, `maximum`, `pattern`, `title` and `description`. Another word is refused by name. No link to another file or address.
- **No schema means that every value is accepted,** as today.
- **A unit needs no new word.** `const` says it, as above.
- **It can give a table its columns.** Until a scope has a schema, a CSV file keeps an object as JSON text in one cell. New columns come only at the end.
- **Who owns it:** whoever may write the scope. The nearest schema above a fact counts, and only that one.

## How it changes without breaking what is stored

1. A schema gets a new version, like any fact. Stored facts are never rewritten.
2. A new write must fit the newest schema. If it does not, it is refused with the field and what to do.
3. Facts that no longer fit stay readable. `check` lists them with the reason "does not fit its schema".
4. A dry run of a schema change says how many facts would no longer fit.
5. A past view uses the schema of that date.

A fact does **not** rest on its schema. Else each small change to a schema would make every fact under it stale.

## Looked at instead

| Standard | Why not |
| --- | --- |
| [Open Knowledge Format](https://github.com/open-knowledge-format/open-knowledge-format) | It names a `type` for each note, but does not describe values. We read and write it: [[D-speak-open-knowledge-format]] |
| [PROV](https://www.w3.org/TR/prov-o/), W3C | It describes who made what from what, not shapes. Our records fit it: record, commit, author. Export it when someone asks |
| RDF with SHACL, Protocol Buffers, Avro, SQL tables | Not read again for this note. The first needs a new way of thinking, the others need generated code or one database |
| A language of our own | One more thing to learn, and no tool knows it |

JSON Schema is what MCP tools already use, and agents know it. [2020-12](https://json-schema.org/specification) is the current version. The IETF is working on [a standard from it](https://datatracker.ietf.org/doc/draft-ietf-jsonschema-json-schema/), so we name the version we mean.

## Smallest proof

One schema for one scope of a real project. An agent writes a wrong unit and is refused. The schema gets a new required field, and `check` lists exactly the old facts without it.

## What would reverse it

People need rules across several facts, such as "the parts add up to the total". That is a formula and a check, not a bigger schema.
