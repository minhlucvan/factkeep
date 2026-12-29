# Verification

## Red

`cargo test -p factkeep-team --no-fail-fast --test talking`. The code was written beside its tests. For this run, the four ways into it (`begin_thread`, `reply_in_thread`, `turn_thread`, `threads`) answered "not built", so this shows that the tests need them, and not that each was red before its own lines were written.

```text
test a_closed_page::memory ... FAILED
test a_person_is_named::memory ... FAILED
test an_agent_is_named::memory ... FAILED
test comments_and_questions_from_before::memory ... FAILED
test resolved_and_opened_again::memory ... FAILED
test result: FAILED. 0 passed; 34 failed; 17 ignored; 0 measured; 0 filtered out
```

## Green

The same command: 34 passed, 0 failed, over memory and SQLite. The tests of `factkeep-contract`, `factkeep-core`, `factkeep-team`, `factkeep-app` and `factkeep-review` together: 2195 passed, 0 failed.

## Not run

- The addresses, MCP and the command line (3.1)
- The vault tests, which are ignored without their flag
- "Comments and questions of 0.1" uses the calls that 0.1 had, not a folder that the program 0.1 made
