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

`cargo test -p factkeep-team --no-fail-fast --test talking`, for the reply of an agent and the limit of a day. The two rules were switched off by hand for this run.

```text
test a_reply_opens_a_thread::memory ... FAILED
test an_agent_names_people_all_day::memory ... FAILED
test result: FAILED. 34 passed; 4 failed; 19 ignored; 0 measured; 0 filtered out
```

**Over HTTP, MCP and the command line.** These tests were written beside the code, and compiled together with it for the first time. So their first red run mostly says what the tests got wrong. It also found real faults, before anything was changed for them:

- `tools::the_tools_are_short`: `hold` took more than its share with `comment`. The limit stays as it was, and `on` and `names` are in `docs/manual`.

## Green

The same command: 34 passed, 0 failed, over memory and SQLite. The tests of `factkeep-contract`, `factkeep-core`, `factkeep-team`, `factkeep-app` and `factkeep-review` together: 2195 passed, 0 failed.

**With the server and the command line.** `cargo test -p factkeep-server -p factkeep`, with `threads` for this change: all green but the two of the last line below. The tests of `factkeep-contract`, `factkeep-core`, `factkeep-team`, `factkeep-app`, `factkeep-review` and `factkeep-mcp` together: 2307 passed, 0 failed. With `docs/openapi.json` written for one run, those two were green too, and the file was put back.

## Not run

- The vault tests, which are ignored without their flag
- "Comments and questions of 0.1" uses the calls that 0.1 had, not a folder that the program 0.1 made
- `cargo xtask verify` as a whole
- `described::a_program_without_a_key_reads_it` and `it_is_the_stored_one` are red until `docs/openapi.json` is written with `cargo xtask openapi`, where the branches come together
