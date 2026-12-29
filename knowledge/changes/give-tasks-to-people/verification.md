# Verification

## Red

**2.1, 2.2 and 2.4.** `cargo test -p factkeep-team --test by_hand memory`, with the new functions there and empty:

```text
test a_person_begins_and_finishes::memory ... FAILED
test the_words_change_while_an_agent_works::memory ... FAILED
test the_tasks_of_a_page::memory ... FAILED
test a_task_on_a_closed_page::memory ... FAILED
called `Result::unwrap()` on an `Err` value: Invalid("not built")
test result: FAILED. 2 passed; 19 failed; 0 ignored; 0 measured; 42 filtered out
```

The two that passed are "The page of a task moves" and "What came out of a task". The code for them came with the shapes, so nobody saw them red.

**2.3 and "The page of a task moves".** The same command, with `open_task` empty. The last one was a fault in 2.2: a task that a list knew already stayed at the old address of its page.

```text
test a_task_is_opened_as_a_page::memory ... FAILED
test its_own_page_goes_along::memory ... FAILED
test one_title_for_both::memory ... FAILED
test the_page_of_a_task_moves::memory ... FAILED
  left: (Some(Key("shop/launch")), None)
 right: (Some(Key("shop/old/launch")), None)
test result: FAILED. 20 passed; 4 failed; 0 ignored; 0 measured; 48 filtered out
```

**One title after a restart.** A fault in 5b5fd198: only a task that changed once more was known by its page, so after a restart a new title of the page did not reach the task.

```text
test one_title_for_both::memory ... FAILED
  left: ("Two", "do-call")
 right: ("do-call", "do-call")
```

"A space from before" was green at its first run: it says that nothing changed for tasks of 0.1.

**Over HTTP, MCP and the command line.** These tests were written beside the code, and compiled together with it for the first time. So their first red run mostly says what the tests got wrong. It also found real faults, before anything was changed for them:

- `protocol::a_new_field_disturbs_nobody`: a program of now could not read the tasks of a server of 0.1, because `is` was missing there. It now reads them without it.
- `tools::the_tools_are_short`: `push`, `assign` and `hold` took more of what every agent reads than their share. The limits stay as they were, and `page`, `until`, `pages`, `on` and `names` are in `docs/manual`.
- `claim` over MCP did not pass on the new words of a task. The compiler named that.

## Green

**2.1, 2.2 and 2.4.** All tests of `factkeep-contract`, `factkeep-core` and `factkeep-team`, over memory and SQLite: 1908 passed, 0 failed.

**2.3 with all of the above.** The same, 1916 passed, 0 failed.

**With the server and the command line.** `cargo test -p factkeep-server -p factkeep`, with `by_hand` for this change: all green but the two of the last line below. The tests of `factkeep-contract`, `factkeep-core`, `factkeep-team`, `factkeep-app`, `factkeep-review` and `factkeep-mcp` together: 2307 passed, 0 failed. With `docs/openapi.json` written for one run, those two were green too, and the file was put back.

**The own page of a task ends it.** Red in the app, `web/app/tasks/task.test.tsx`: `expected ' It waits until Ana takes it. ' to contain 'This task is yours.'`. Green with "Done" on the page.

**The same in a browser.** `a_person_ends_their_own_task_on_its_page`: "Done" is pressed with the keyboard, and the task is over. It was written after the code, so it was green at its first run.

## Not run

- The tests over a vault, which are ignored by default
- "A space from before" uses tasks written by hand in the form of 0.1, not a folder that the program 0.1 made
- `cargo xtask verify` as a whole
- `described::a_program_without_a_key_reads_it` and `it_is_the_stored_one` are red until `docs/openapi.json` is written with `cargo xtask openapi`, where the branches come together
