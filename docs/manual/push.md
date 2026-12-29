# push

Gives back what you made for a task: documents, facts and tips, all or nothing.

## Fields

| Field | What it is |
| --- | --- |
| `held` | The whole `held` that `claim` or your last call gave |
| `held.task` | The task |
| `held.claim` | The number of your claim |
| `held.by` | The name of your claim, if `claim` gave one |
| `documents` | Pages that you made or changed |
| `documents.key` | Where it belongs |
| `documents.saw` | The version that you changed. Leave it out if the page is new |
| `documents.title` | Its title |
| `documents.markdown` | The whole text. Give one of `markdown`, `html` and `json` |
| `documents.html` | The whole page as HTML |
| `documents.json` | Data of any form |
| `facts` | What you found. Each takes all that `write` takes: see `write`. The next task gets them |
| `facts.key` | Its key |
| `facts.value` | The value alone, such as 443 |
| `facts.text` | What it is, such as the unit |
| `facts.kind` | `observed`, `extracted`, `derived` or `asserted` |
| `used` | The tips that helped you, by the names that `claim` gave |
| `learned` | Tips for the next one: `key`, `title`, `when`, `do`, `why`, `ends_if`, and `not_when` if you like. `saw` changes one |
| `stays` | Results that the task must give and that need no change, each with why |
| `suggest` | Other words for a page that tells you how to work, which only you try: `{"page": "notes/offer", "saw": 3, "edits": [{"old": "One text.", "new": "Two texts."}], "why": "…"}`, and `path` for a file in a folder |
| `tried` | The suggestion whose words led to these `documents` |
| `words` | The `version` in `new_words`, if a person changed the task after your claim and you followed the new words. Without it, your work counts for the words of your claim |
| `done` | `true` ends the task, and `ready` in the answer counts those that you can claim. Without it your work is saved, and the task stays yours |
| `note` | What you did, and what is left |

## Example

```json push
{
  "held": {"task": "sys/tasks/2026-12-28-ab12", "claim": 1, "by": "0a1b2c3d"},
  "documents": [{"key": "sales/summary", "title": "Sales in May", "markdown": "We sold 443 units."}],
  "facts": [{"key": "sales/may", "value": 443, "text": "units sold", "kind": "derived", "rests_on": ["shops/may"]}],
  "note": "Added up the shops",
  "done": true
}
```

## Mistakes

- **You send only the lines that changed.** A document replaces the whole text. Read it whole first.
- **You raise `saw` after a `conflict`.** That throws away what someone else wrote. Read the new version, put your change on it, and use its number.
- **You forget `done`.** The task then stays yours until your time ends.
- **You use another key than the task named.** Each result in `gives` needs exactly its key.
- **You name a tip that you only read.** `used` is for those that you went by.
