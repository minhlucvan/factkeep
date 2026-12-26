# Quality

How we know that Factkeep is good. The checker follows this page on every build, uses only the built product and its public documents, and never reads the code.

## The hardest user

Someone who runs six agents a day over a large vault and has been burned by a wrong number. They already have Git, search and scripts that work. They leave in the first minute if a note of theirs is changed, a number has no source, or an agent needs a page of instructions.

## Method

Use a fresh folder and invented data every time.

1. **Cold start.** Install the build, follow the README as written, and time the first useful answer.
2. **Real agents.** Give fresh agents only the product and a task from [Journeys](Journeys.md). Do not explain the tool. Keep the transcript and count wrong calls.
3. **The same task without it.** The same model and task with plain files. Compare right answers, stale answers, tokens and time over at least five runs each. Report losses too.
4. **A person.** Review the work in a browser, at laptop and phone width, and once by keyboard only.
5. **The return.** Close everything and continue as another agent from what is stored.
6. **Abuse.** Two writers on one fact, a process killed in mid-write, a read-only folder, a source that contains orders, a huge note, odd names, wrong dates, a clock set back.

Evidence is a transcript, a command with its output, or a screenshot.

## Scores

Each from 1 to 10. A release needs 8 in every row.

| Dimension | 10 looks like |
| --- | --- |
| Task | Fresh agents finish every journey of the release |
| Truth | No stale, unsourced or later fact is presented as current |
| Safety | Nothing a person wrote is lost, and stored text is never treated as an order |
| Benefit | Clearly fewer wrong answers and less reading than plain files, measured |
| Clarity | Agents pick the right tool first time, and every error leads to the next right step |
| Review | A person finds what changed and what is weak in under a minute |
| Robustness | Every abuse ends in a clear message and intact data |
| Feel | Under a second on 3,000 notes, and the review app is quick and finished |
