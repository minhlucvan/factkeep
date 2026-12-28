# questions

Answer a question on a page, or ask a person one.

## Someone asked you under a page

The question comes to you as a task. `hand_in` in the answer to `claim` says that it is a question.

1. Read the page, and what it rests on.
2. Answer in words. Do not change the page, and do not use `push`.
3. Call `hold` with `do`: `reply`, your answer in Markdown as `text`, and in `rests_on` each page with the version that you read.

```json hold
{
  "held": {"task": "sys/tasks/2026-12-28-ab12", "claim": 1, "by": "0a1b2c3d"},
  "do": "reply",
  "text": "443 units. It is the sum of the three shops.",
  "rests_on": ["sales/may@3"]
}
```

Your answer stands under the page, and the task is done. If you cannot answer, use `give_up` and say why. An honest "I do not know" is better than a guess.

## You need an answer from a person

Use `hold` with `ask` when only a person can decide. Save your work first, with `push` and without `done`.

```json hold
{
  "held": {"task": "sys/tasks/2026-12-28-ab12", "claim": 1, "by": "0a1b2c3d"},
  "do": "ask",
  "text": "Should the price be with or without tax? Both are in the source. I would take the one without."
}
```

- Ask one thing. Say what you know, and what you would do.
- Then stop. You no longer hold the task. It is ready again when the answer is there, and `claim` shows it.
