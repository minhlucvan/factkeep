# find

Searches facts and pages. Start here.

## Fields

| Field | What it is |
| --- | --- |
| `words` | A fact or page must hold each of them, so give one or two. Capitals and accents do not matter. Without words you get all facts |
| `scope` | Only this place and all below it, such as `sales` |
| `by` | Only facts whose last writer gave a name with this in it. The name is no proof |
| `limit` | How many. Without it, 20 |
| `after` | To go on: the `next` of the last answer |

## Example

```json find
{"words": "units", "scope": "sales"}
```

Each row has the key, the version, the status and the value. `more` says how many are left. A page has `_artifact` in its value: `read` gives it whole.

What is in the trash is not found.

## Mistakes

- **You give a whole sentence.** No fact holds every word of it. Try one word that must be there.
- **You say that something does not exist after one search.** Try another word, and look at `unreadable`: a fact can be there and not be readable.
- **You use a value and do not look at `attention`.** It says why the fact may no longer hold. `get` shows more.
