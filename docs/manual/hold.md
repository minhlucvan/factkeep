# hold

For a task that you hold: more time, a question, an answer, or ending it.

## Fields

| Field | What it is |
| --- | --- |
| `held` | The whole `held` that `claim` or your last call gave |
| `do` | `renew`, `ask`, `give_up`, `reply`, `send_back`, `suggest` or `comment` |
| `minutes` | For `renew`: how long from now, 1 to 240 |
| `text` | For `ask` the question, for `give_up` what is done and what is left, for `reply` your answer in Markdown, for `send_back` what is not right |
| `rests_on` | For `reply`: each page that the answer rests on, with its version, such as `sales/may@3` |
| `step` | For `send_back`: the earlier step that must be done again |

| `do` | What happens |
| --- | --- |
| `renew` | You keep the task longer. Go on with the `held` that comes back |
| `ask` | A person gets your question. You no longer hold the task. It comes back with the answer |
| `give_up` | Another can claim it. You no longer hold it. A question to a tool ends with this |
| `reply` | Your answer stands under the page, and the task is done. No page is changed |
| `send_back` | The earlier step is open again, and whoever does it reads your `text`. New pages that you pushed for your step go along to be read, and are no results, unless a result rests on one. You no longer hold the task |
| `suggest` | For a brief: a person sees the pages that you would write, and chooses. You no longer hold the task |
| `comment` | Your `text` stands beside a page. You keep the task |

- **`suggest` takes `pages`,** 1 to 30, such as `[{"key": "shop/porto/plan", "title": "Plan", "about": "Who does what"}]`. In `text`, say what a person should know about them.
- **`comment` takes `on`,** the page with the version that you read, such as `shop/launch@3`, or a thread to go on with. In `names`, name the people it is for, such as `["people/ana"]`. They find it in Today.

## Example

```json hold
{"held": {"task": "sys/tasks/2026-12-28-ab12", "claim": 1, "by": "0a1b2c3d"}, "do": "renew", "minutes": 60}
```

## Mistakes

- **You guess what only a person can decide.** `ask`, and stop.
- **You go on after `ask`.** The task is not yours any more. Save your work first, with `push` and without `done`.
- **You give up without a word.** The next one begins where your `text` ends.
- **You correct the work of an earlier step yourself.** If your task is a step and what you got is not right, use `send_back`. A task that is no step has no earlier one.
- **You answer a question on a page with `push`.** Use `reply`: see `questions`.
