# Verification

Parts 1 and 2 of the plan are built by different hands. This file is about part 2, tasks 2.1 to 2.4 so far.

## Red

`cargo test -p factkeep-team --test playbooks`, with the shapes in place and `start`, `skip`, `stop`, `run`, `runs` and `playbooks` only answering "not built yet". There are 39 tests, each in memory and in SQLite, and over a vault if asked for:

```text
test result: FAILED. 0 passed; 78 failed; 39 ignored
```

- 70 failed because nothing starts yet (`Invalid("not built yet")`).
- 6 failed because a wrong playbook was taken without a word (`unwrap_err()` on an `Ok` value).
- 2 failed because the refusal did not name the step.

One test was wrong itself: `a_late_no_opens_nothing` expected one approval to be enough for two versions that a run gave. It was changed to have the second run give the second version. The rule and the scenario are the same.

The tests that let someone else act before each call to the store found a mistake in the first version of the code:

```text
nothing_goes_on_in_a_stopped_run: sys/tasks/2026-03-01-4b06fb2dd459/part goes on
```

A step could split off a task, or ask a tool, between the look at the run and its end. Now the end looks twice, and a question names the version of the task that asks. The same test then found that a question could still follow from a task that had just been dropped, which is closed too.

The review found two mistakes in the late no: a next step that was given back made it a dead end, and a step behind a skipped one was not seen. Six tests over the code of the review:

```text
test result: FAILED. 84 passed; 12 failed; 48 ignored
```

For the folder of a task (2.5) there were four new tests, two of them in memory and in SQLite. All failed: nothing came from outside, the `details` of a step never reached the agent, and nothing in the folder could say what stays:

```text
playbooks: FAILED. 94 passed; 4 failed; 49 ignored
workspace: FAILED. 27 passed; 2 failed
```

For the interfaces (2.6), one test at the terminal of a person, one of a late no, one of an agent with only tools, one for the routes of a login, and one of a no in the app on the own computer:

```text
review: FAILED. 0 passed; 1 failed
server: FAILED. 17 passed; 4 failed
```

There was no command, no tool and no route. A no in the app would have been written past the step.

## Green

`cargo test -p factkeep-team` passes: 42 tests of playbooks in memory and in SQLite, and 6 tests where someone else acts before each call to the store. The 42 pass over a vault too.

56 rules were taken out, one after the other. At first nothing noticed 16 of them. 13 got a test, and one was code that did nothing, because the rule about three tries covers it already. Two change no answer:

- The board leaves out a step that the agent must not do. Without that, the claim refuses it.
- What waits for a yes is not given to the next step. Without that, the next step does not start anyway.

## Not run

- Tasks 2.5 to 2.8.
- An agent with a model.
