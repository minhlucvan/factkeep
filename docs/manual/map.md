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

It gives the places directly below, how many pages there are and how many of them a person approved, the approved rules that hold there, and the mandates by which changes there can count without a yes for each.

## Mistakes

- **You go by a rule after its first sentence.** Read the whole rule with `read`, in the version that is named.
- **You go by a newer version.** `newer_waits` says that nobody approved it yet. The named one holds.
- **You think that a rule is over because somebody wants it in the trash.** It stays and holds until a person says yes to that. If the map names it, go by it.
- **You take the map for the content.** It names places and rules. `find` searches, and `read` gives a page.
