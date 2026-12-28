# facts

What a fact is, how sure it is, and how to keep it right.

A fact has one key, one value, and says where it comes from. A correction adds a version. Nothing is ever deleted.

**Everyone with a key of this space can read all of it.** Never write a password or a key down, or what some of them must not know.

## Which kind

| `kind` | When | What it needs |
| --- | --- | --- |
| `extracted` | You quote a document | `evidence` with `source` and the exact `quote` |
| `observed` | You read it from a live system | `evidence` with its `source` |
| `derived` | You worked it out from other facts | `rests_on` with every source |
| `asserted` | A person told you | Who said it, in `text` or `evidence` |

## How far to trust one

| You see | It means |
| --- | --- |
| `status`: `proposed` | Someone wrote it, and no person has accepted it yet. This is usual |
| `decision` | A person approved this version. `proved` says that the server knows who |
| `accepted` | It passed the checks of a mandate, and no person looked at it |
| `attention` | It may no longer hold: read the reason first, also if it was approved |
| `disputed` or `wrong` | Do not use it. `explain` and `history` say more |
| `unreadable` | It is there, but its note has a mistake. Do not guess it, and do not write it again elsewhere |

## Find, then write

```json find
{"words": "units"}
```

If it is not there, write it. If it is, change that one, with the version that you read as `saw`:

```json write
{"changes": [{"key": "stock/cups", "value": 12, "text": "cups left", "kind": "asserted"}]}
```

## Repair a stale fact

1. `check` names it and the source that moved.
2. `explain` shows every source, with the version used and the one now.
3. Work the value out again. Begin with the fact that the others rest on.
4. `write` it with `saw`, the new `value` and the whole `rests_on`.

Never write the old value again only to make the warning go away.
