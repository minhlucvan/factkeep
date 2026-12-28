# playbook

Approved ways to do work step by step, and the runs that go on.

Before you plan a larger piece of work, look whether there is a playbook for it.

## Fields

| Field | What it is |
| --- | --- |
| `do` | `list`, `show` or `start`. A person who may approve also has `skip` and `stop` |
| `key` | For `start` the name of the playbook, or the address of a page that can be followed. For `show` the key of a playbook, of such a page or of a run |
| `scope` | For `start`: where the work belongs. A page needs none. For `list`: only this place |
| `works_on` | For `start`: a key for each kind that the playbook names. It need not exist yet |
| `why` | Why you start it, such as the letter that came in. Those who do the steps read it as information. For a page, one line that names the work, such as "Release 14" |
| `step` | For `skip`: the step. Only a person skips |

## Example

```json playbook
{"do": "list"}
```

To start the one with the name `win`, which works on `notes` and `offer`:

```json playbook
{"do": "start", "key": "win", "scope": "sales/blue-cafe", "works_on": {"notes": "sales/blue-cafe/notes", "offer": "sales/blue-cafe/offer"}, "why": "They asked for an offer"}
```

`list` also has `pages`: pages with steps that can be followed. Each says under `to_start` how to call it. Put your own line in `why`.

Each step becomes a task. You or others claim it like any other.

## Mistakes

- **`scope` is missing.** A playbook needs it. A page does not, but only if someone read its steps: `show` it first.
- **You start one that nobody approved.** `not_approved` in the list means that. Ask a person.
- **You do all steps at once.** Claim the step that is ready. A later one can wait for a yes.
- **You want to leave out a step, or stop a run.** Only a person can, in the app or with their own key, not with the login of a computer. If a result needs no change, name it in `stays` of `push`.
