---
name: learn
description: Keep what you learned for the next round. Use when a person refused your work, answered a question, or when something surprised you, and at the end of each round.
---

# Learn

You forget everything when a session ends. Choose the one place that fits. Write few: a weak one pushes out a good one.

| What happened | Where it goes |
| --- | --- |
| A person said that something may stay as it is | A line on the page `care/known`. The script then leaves it out |
| A rule of the handbook can be checked by a script | A line on the page `care/checks`. The script then finds each page that breaks it |
| A way worked better, or a repair was refused, and it can happen again elsewhere | `learned` in your `push`: `key` below the `scope` of your task, such as `varieties/tips/line-ends`, `title`, `when`, `do`, `why`, `ends_if` |
| A step of a skill or of your handbook is wrong or missing | `suggest` in your `push`: the page `agents/admin`, the `path` of the file, `saw`, and `edits` with the old and new words |
| It holds for everyone here | A question to a person, with the sentence that you would put into the handbook |

A line on `care/known` has this form, with the kind and the key first:

```text
- `same subject` `notes/slugs` Ines, 2026-12-29: two gardens, two pages
```

Every page of a finding needs its own line. A person who does not want to hear of a place at all gets one line for it, with `all` and a `/` at the end:

```text
- `all` `old/` Ines, 2026-12-29: nobody uses it
```

A line on `care/checks` has this form. The words between are `is`, `is not`, `<`, `<=`, `>`, `>=`, `is there` and `younger than` with days. The part with `if` can be left out:

```text
- in `varieties` if `status` is `for sale` then `germination` >= `70`: handbook/work/germination-test@1
- in `varieties` if `status` is `for sale` then `tested` younger than `365` days: handbook/work/germination-test@1
```

Write only what an approved page says, and name that page. Of both pages only the approved version counts. They lie below `care`, so give yourself a task with `scope`: `care` and `for`: `agents/admin` to change them.

- **A no is an answer.** If it says that nothing is wrong, do not hand the same thing in again in other words. `hold` with `do`: "ask": say what you learned from it, and ask the person to drop the task.
- **Never write one because nobody answered.** Silence is no yes.
- **Name in `used` each tip that helped you.** So people see which ones are worth something.
- **Correct a tip, and do not write a second one.** If `ends_if` came true, say so and change it.
- Before you suggest new words for a skill, name the two times when the old ones failed.
