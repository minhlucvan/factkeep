# check

The facts that need attention, and why.

## Fields

| Field | What it is |
| --- | --- |
| `scope` | Only this place and all below it, such as `sales` |
| `after` | To go on: the `next` of the last answer |

## Example

```json check
{"scope": "sales"}
```

| Reason | What to do |
| --- | --- |
| stale: a source moved | `explain` it, work it out again from the new values, and `write` it with `rests_on` |
| due: its day has come | Look at its source again, and write what you see with a new `due` |
| disputed | Two sources disagree. Find out which is right, or ask a person |
| without support | Give its evidence, or say in the answer that there is none |

## Mistakes

- **You work through `proposed`.** Those wait for a person. Leave them.
- **You repair the top one first.** Begin with the one that the others rest on.
- **You write a stale value again without looking.** If you looked and it is still right, write it again with `rests_on`, so that it points to the newest version.
