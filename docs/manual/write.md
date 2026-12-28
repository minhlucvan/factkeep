# write

Adds facts or changes them, all or nothing.

If you hold a task, give your facts to `push` instead.

## Fields

| Field | What it is |
| --- | --- |
| `changes` | The facts. Each needs a `key` |
| `changes.key` | Lower case words joined by `-` and `/`, such as `sales/may` |
| `changes.saw` | The version that you read. A new fact has none |
| `changes.value` | The value alone, as any JSON: 20, not "20 EUR a month". A new fact needs it |
| `changes.text` | What it is, such as the unit |
| `changes.kind` | `observed`: read from a live system. `extracted`: quoted from a document. `derived`: worked out from other facts. `asserted`: a person told you. A new fact needs it |
| `changes.status` | Leave it out, unless you were told to set it or the fact is wrong |
| `changes.rests_on` | The keys that it was worked out from. `sales/may@3` is version 3. Without a number, the version now |
| `changes.evidence` | Where it was read |
| `changes.evidence.source` | An address or the name of a document |
| `changes.evidence.quote` | The exact words |
| `changes.valid` | The time for which it holds |
| `changes.valid.from` | The first day |
| `changes.valid.until` | The day on which it ends |
| `changes.public_at` | When anyone could have known it, such as `2026-12-25`, if the source says so. Never guess |
| `changes.due` | When to look again, such as `2027-01-31` |
| `changes.made` | How it was made, such as `{"how": "formula", "words": "spend / days"}`. Never put a login in |
| `dry_run` | `true` checks everything and writes nothing |

## Example

```json write
{"changes": [{
  "key": "price/hosting", "value": 25, "text": "USD a month", "kind": "extracted",
  "evidence": [{"source": "https://hosting.example/prices", "quote": "$25 a month"}]
}]}
```

To change it, give the version that you read and only what changes:

```json write
{"changes": [{"key": "price/hosting", "saw": 1, "due": "2027-06-30"}]}
```

## Mistakes

- **You write a new value and leave the old evidence.** Give `evidence` or `rests_on` again with each new value.
- **You raise `saw` to get past a `conflict`.** Read the fact again first. Perhaps your change is not needed any more.
- **You set `supported` yourself.** A person approves. Leave `status` out.
- **You set `wrong` and get `forbidden`.** Your key may only propose. Write the right value, or say in `text` what is wrong, and tell a person.
- **You add the same fact under another key.** `find` it first, and change that one.
