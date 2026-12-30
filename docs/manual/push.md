# push

Hands in what you made or changed, for a task or without one, all or nothing.

## Fields

| Field | What it is |
| --- | --- |
| `held` | For a task: the whole `held` that `claim` or your last call gave |
| `documents` | Pages that you made or changed |
| `documents.key` | Where it belongs |
| `documents.saw` | The version that you changed. Leave it out if the page is new |
| `documents.title` | Its title |
| `documents.markdown` | The whole text. Give one of `markdown`, `html` and `json` |
| `documents.html` | The whole page as HTML |
| `documents.json` | Data of any form |
| `documents.file` | A file from your disk, such as a PDF: see below |
| `documents.rests_on` | What you made it from: keys, or `key@3` for a version. Without a task, a new document must say it, and `[]` says that it rests on nothing |
| `edits` | Small changes of documents that are there, without sending all of one. Each has `key`, `saw` and its own `edits`: see `pages` |
| `facts` | What you found. Each takes all that `write` takes: see `write`. The next task gets them |
| `facts.key` | Its key |
| `facts.value` | The value alone, such as 443 |
| `facts.text` | What it is, such as the unit |
| `facts.kind` | `observed`, `extracted`, `derived` or `asserted` |
| `used` | The tips that helped you, by the names that `claim` gave |
| `learned` | Tips for the next one: `key`, `title`, `when`, `do`, `why`, `ends_if`, and `not_when` if you like. `saw` changes one |
| `stays` | Results that the task must give and that need no change, each with why |
| `suggest` | Other words for a page that tells you how to work, which only you try: `{"page": "notes/offer", "saw": 3, "edits": [{"old": "One text.", "new": "Two texts."}], "why": "…"}`, and `path` for a file in a folder |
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

## For some tasks

- **`tried`** names the suggestion whose words led to these `documents`.
- **`words`** is the `version` in `new_words`, if a person changed the task after your claim and you followed the new words. Without it, your work counts for the words of your claim.
- **`order`** is the `order` in `new_words`, if a person changed the page of the task after your claim and you followed that. Name only what `new_words` asks for.
- **`seen`** says what you saw for each of the `boxes` that `claim` gave: `[{"box": "It fits on one page", "is": true, "saw": "152 words"}]`. Use the words beside the box as they are. One that is not true stops nothing, and a person sees it first. It is only what you say, and no yes.
- **`held`** has `task`, `claim` and, if `claim` gave one, `by`. Send it as you got it.

## A file

`{"documents": [{"key": "offers/may", "title": "Offer", "file": {"name": "offer.pdf", "size": 48213}, "rests_on": []}]}`, alone in its push. `size` is in bytes. Nothing is written yet: `send` in the answer has a `command` for your shell and a `header` for its input, good once within ten minutes. If it fails, ask again. For a task, put the `claim` it gives back into `held`.

## Without a task

Leave `held` out. You can hand in `documents` and `edits`, and a person decides about them. All else here belongs to a task. If you hold one, you have to name it.

`unseen` in the answer names what nobody can look into for keys and passwords, such as a PDF. Tell your person.

## Mistakes

- **There is a key or a password in it.** Then it is refused. Say only where the key is kept.
- **You send only the lines that changed as `documents`.** That replaces the whole text. Use `edits`.
- **You raise `saw` after a `conflict`.** That throws away what someone else wrote. Read the new version, put your change on it, and use its number.
- **You forget `done`.** The task then stays yours until your time ends.
- **You use another key than the task named.** Each result in `gives` needs exactly its key.
- **You name a tip that you only read.** `used` is for those that you went by.
