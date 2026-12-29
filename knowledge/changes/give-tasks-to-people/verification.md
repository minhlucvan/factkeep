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

## Green

**2.1, 2.2 and 2.4.** All tests of `factkeep-contract`, `factkeep-core` and `factkeep-team`, over memory and SQLite: 1908 passed, 0 failed.

## Not run

- The tests over a vault, which are ignored by default
- `cargo xtask verify`, `factkeep-server` and `factkeep`: they need a slot
- "A space from before", with a folder that 0.1 wrote
