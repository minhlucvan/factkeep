# How this vault works

The vault holds what the code cannot say: what is promised, why, and what was learned. OpenSpec writes `specs/` and `changes/`. The notes are ours.

## Notes

| Type | Holds | Status |
| --- | --- | --- |
| Claim, `C-` | Something true about the world, and how we know | measured, sourced, lore, stale, wrong |
| Decision, `D-` | A choice, and what would reverse it | proposed, active, superseded |
| Lesson, `L-` | A mistake, and the step that now prevents it | open, absorbed |
| Question, `Q-` | Something only the owner or a test can settle | open, answered, declined |

Start each one from `templates/`. `cargo xtask check` enforces the fields, statuses, links and index.

## Specs and changes

| Folder | Holds | Written by |
| --- | --- | --- |
| `specs/` | What the system promises now | `cargo xtask archive` only |
| `changes/` | Work being planned or built | the skill `factkeep-change` |
| `changes/archive/` | Finished changes, with their red and green runs | `cargo xtask archive` only |
| `schemas/` | The steps of a change | people |

## The loop

1. A correction, a failed run or a surprise becomes a lesson, status `open`.
2. The lesson changes a check, a tool or a skill step. Prefer them in that order.
3. Its status becomes `absorbed`, and `## Step changed` names the file.

A lesson without a changed step is a note, not a lesson. At most 20 may be open.

## Rules

- A wrong claim stays, marked `wrong`. Deleting it invites someone to believe it again.
- A new decision that replaces an old one links to it, and the old one becomes `superseded`.
- `00 Index.md` is generated between its markers. Run `cargo xtask index`.
