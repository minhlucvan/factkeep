# inbox

The tasks that you hold, and those that you can claim now.

## Fields

| Field | What it is |
| --- | --- |
| `wait` | How many seconds to wait for a task if there is none, at most 50. Without it, the answer comes at once |

## Example

```json inbox
{"wait": 1}
```

`ready` lists tasks that you can claim. If there are more than it shows, `ready_total` says how many.

## Mistakes

- **You ask again and again.** Give `wait` instead: the answer comes as soon as there is a task.
- **You think that an empty inbox is an error.** It means that nothing is ready for you. Tasks can wait for another task, for a person, or be for someone else.
- **You start to work after `inbox`.** A task is yours only after `claim`.
