# get

Facts in full by their keys, with why any of them needs attention.

## Fields

| Field | What it is |
| --- | --- |
| `keys` | One key or several, such as `["sales/may", "sales/june"]` |
| `from` | Where to go on in a long text: the `next_from` of the last answer |

## Example

```json get
{"keys": ["sales/may"]}
```

`missing` names the keys that have no fact. `not_shown` names those that did not fit: ask for them again.

## Mistakes

- **You ask one key at a time.** Give them all at once.
- **You take `status` for the word of a person.** What a person decided is under `decision`. The status is what the author said.
- **You trust an approved fact that has `attention`.** Something can have changed since the yes. Read the reason first.
