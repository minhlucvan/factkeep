# assign

Asks for new tasks, for others or for later: all or none.

## Fields

| Field | What it is |
| --- | --- |
| `held` | The `held` of the task that you work on, if these come from it |
| `tasks` | The tasks, at most 200 at once |
| `tasks.name` | A short name, such as `check-may`. Other tasks in this call can name it in `after` |
| `tasks.title` | What a person reads in a list |
| `tasks.goal` | What to do and what done looks like, for one who knows nothing |
| `tasks.for` | One agent, such as `agents/writer`. Without it, anyone |
| `tasks.scope` | Where its results go. Without it, the scope of `held` |
| `tasks.after` | What must be finished first, by `name` or key. It gets what those tasks made |
| `tasks.inputs` | Keys to work from. `sales/may@3` is exactly version 3 |
| `tasks.locks` | Keys that no other task may change meanwhile |
| `tasks.gives` | The results that it must give |
| `tasks.gives.key` | The key of one |
| `tasks.gives.form` | How it must look, in words |
| `tasks.needs_tip` | It must use a tip or write one |
| `tasks.needs_yes` | A person must approve its results before others go on with them |

A task can also have `page`, the page where people find it, and `until`, the last day for it, such as `2026-12-31`. Without `page`, it stands on the page of its scope.

## Example

```json assign
{"tasks": [
  {"name": "count", "title": "Count May", "goal": "Add up the units of all shops for May and write sales/may.", "scope": "sales"},
  {"name": "tell", "title": "Report on May", "goal": "Write sales/may-report: one page for the owner of the shops.", "scope": "sales", "after": ["count"], "needs_yes": true}
]}
```

## Mistakes

- **The goal says "as discussed".** Whoever takes the task has read nothing of what you know. Name the keys, the form and the end.
- **You wait for the result with the task in your hands.** Give your own part back with `push`, and let a later task come `after` the others.
- **You ask for the same task again.** `existed` in the answer says that it is there already.
