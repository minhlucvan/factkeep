# Verification

Parts 1 and 2 of the plan are built by different hands. This file is about part 2, tasks 2.1 to 2.8.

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

The tests of many agents (2.7) passed at once in the code, and were wrong themselves four times. One waited for ever: a step had its third no by chance, waited for a person as it should, and nobody answered. Now the person answers, and the test ends with a failure after four minutes. The others counted wrong: a no that comes too late opens no step, a person can take a no back, and two runs can ask about one version.

## Green

`cargo test -p factkeep-team --test playbooks` passes: 50 tests in memory and in SQLite. The 50 pass over a vault too. The seven tests over the server and at the terminal pass, and 25 repetitions of the ones with a kill.

## Breaks on purpose

For 2.1 to 2.4, 56 rules were taken out, one after the other. At first nothing noticed 16 of them. 13 got a test, and one was code that did nothing, because the rule about three tries covers it already. Two change no answer:

- The board leaves out a step that the agent must not do. Without that, the claim refuses it.
- What waits for a yes is not given to the next step. Without that, the next step does not start anyway.

After 2.7, 82 breaks ran over the finished code: most of those again, and new ones for the late no, the folder of a task, the interfaces and the kill. A test failed for 79 of them, among them every rule of the yes, of `not_by` and of stopping. Nothing noticed three:

- Work that a step split off counts as begun. It got the test `a_step_that_split_off_work_has_begun`.
- Only a person is shown `skip` and `stop` over MCP. The server refuses an agent all the same. It got the test `only_a_person_is_shown_how_to_skip_and_stop`.
- The test with fifty agents does not see a claim that forgets `not_by`. The board does not offer such a step, so no agent asks for it. Five other tests see this break.

## Speed

`cargo test --release -p factkeep-team --test speed runs -- --ignored`, in milliseconds, the median. "Before" is `add-past-views` with as many plain chains of tasks.

| | Before, 100 | Runs, 100 | Before, 1,000 | Runs, 1,000 |
| --- | --- | --- | --- | --- |
| Claim the oldest | 4.04 | 4.96 | 5.12 | 5.99 |
| Claim after another task was made | 8.0 | 9.0 | 10.1 | 10.9 |
| The inbox of an agent | 0.24 | 0.31 | 0.41 | 1.08 |
| The inbox of a person | 0.10 | 0.20 | 0.62 | 1.94 |

A claim takes about 0.9 ms more, at 100 and at 1,000 runs. Plain chains cost the same as before. A yes takes 4.0 ms at both sizes.

## Not run

- The two tests that came last were not tried against their breaks again. They pass, but nobody has seen them fail.
- An agent with a model.
