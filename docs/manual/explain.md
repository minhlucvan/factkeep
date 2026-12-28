# explain

Where a fact comes from, and what rests on it.

## Fields

| Field | What it is |
| --- | --- |
| `key` | The key of the fact |

## Example

```json explain
{"key": "sales/may"}
```

`rests_on` has every source below it, with its evidence, the version that was used and the one now. `used_by` has the facts that rest on this one.

## Mistakes

- **You correct a stale fact without looking here.** A source below its own source may have moved. Begin with the lowest one.
- **You change a fact and forget `used_by`.** Those become stale. `check` names them.
