# hold

For a task that you hold: more time, a question, an answer, or giving it up.

## Fields

| Field | What it is |
| --- | --- |
| `held` | The whole `held` that `claim` or your last call gave |
| `do` | `renew`, `ask`, `give_up` or `reply` |
| `minutes` | For `renew`: how long from now, 1 to 240 |
| `text` | For `ask` the question, for `give_up` what is done and what is left, for `reply` your answer in Markdown |
| `rests_on` | For `reply`: each page that the answer rests on, with its version, such as `sales/may@3` |

| `do` | What happens |
| --- | --- |
| `renew` | You keep the task longer. Go on with the `held` that comes back |
| `ask` | A person gets your question. You no longer hold the task. It comes back with the answer |
| `give_up` | Another can claim it. You no longer hold it |
| `reply` | Your answer stands under the page, and the task is done. No page is changed |

## Example

```json hold
{"held": {"task": "sys/tasks/2026-12-28-ab12", "claim": 1, "by": "0a1b2c3d"}, "do": "renew", "minutes": 60}
```

## Mistakes

- **You guess what only a person can decide.** `ask`, and stop.
- **You go on after `ask`.** The task is not yours any more. Save your work first, with `push` and without `done`.
- **You give up without a word.** The next one begins where your `text` ends.
- **You answer a question on a page with `push`.** Use `reply`: see `questions`.
