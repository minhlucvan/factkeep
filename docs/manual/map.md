# map

What is in the space or in one place of it, and which rules hold there.

Use it first in a space that you do not know, before you search.

## Fields

| Field | What it is |
| --- | --- |
| `in` | Only this place, such as `sales`. Without it, the whole space |

## Example

```json map
{"in": "sales"}
```

It gives the places directly below, how many pages there are and how many of them a person approved, and the approved rules that hold there.

## Mistakes

- **You go by a rule after its first sentence.** Read the whole rule with `read`, in the version that is named.
- **You go by a newer version.** `newer_waits` says that nobody approved it yet. The named one holds.
- **You take the map for the content.** It names pages. `find` looks for facts, and `read` gives a page.
