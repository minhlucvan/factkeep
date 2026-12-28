# history

The versions of a fact, the newest first, each with what it changed.

## Fields

| Field | What it is |
| --- | --- |
| `key` | The key of the fact |
| `before` | To see older ones: the `next_before` of the last answer |

## Example

```json history
{"key": "sales/may"}
```

## Mistakes

- **You want an old value back and look for a way to delete the new one.** Nothing is ever deleted. Write the old value as a new version, and say why.
- **You think that ten versions are all.** An answer has at most ten. `more` says how many are left.
