# Verification

## Red

`cargo test -p factkeep-team --no-fail-fast --test briefing`, while the six ways into a brief only answered "not built":

```text
test a_brief_gets_its_pages::memory ... FAILED
test a_brief_is_dropped::memory ... FAILED
test a_closed_place::memory ... FAILED
test the_agent_writes_already::memory ... FAILED
test the_agent_writes_elsewhere::memory ... FAILED
test the_person_changes_the_list::memory ... FAILED
test someone_else_lets_it_write::memory ... FAILED
test result: FAILED. 0 passed; 28 failed; 14 ignored; 0 measured; 0 filtered out
```

`cargo test -p factkeep-team --no-fail-fast --test briefing`, for one's own briefs. The list was emptied by hand for this run.

```text
test the_person_comes_back_later::memory ... FAILED
test result: FAILED. 28 passed; 2 failed; 15 ignored; 0 measured; 0 filtered out
```

The same command, for a brief without a place. For this run the new place had to be there already, as before.

```text
test no_place_yet::memory ... FAILED
test no_place_yet::sqlite ... FAILED
test result: FAILED. 30 passed; 2 failed; 16 ignored; 0 measured; 0 filtered out
```

**Over HTTP, MCP and the command line.** These tests were written beside the code, and compiled together with it for the first time. So their first red run mostly says what the tests got wrong. It also found real faults, before anything was changed for them:

- `tools::the_tools_are_short`: `hold` took more than its share with `suggest`. The limit stays as it was, and `pages` is in `docs/manual`.

## Green

The same command: 28 passed, 0 failed, over memory and SQLite. The tests of `factkeep-contract`, `factkeep-core`, `factkeep-team`, `factkeep-app` and `factkeep-review` together: 2259 passed, 0 failed.

**With the server and the command line.** `cargo test -p factkeep-server -p factkeep`, with `briefs` for this change: all green but the two of the last line below. The tests of `factkeep-contract`, `factkeep-core`, `factkeep-team`, `factkeep-app`, `factkeep-review` and `factkeep-mcp` together: 2307 passed, 0 failed. With `docs/openapi.json` written for one run, those two were green too, and the file was put back.

**On 5f0123a1, with a test for `runner allow` and the sample of a day.** `cargo test -p factkeep-server -p factkeep`, in parts beside each other: 930 passed, 7 failed, 171 ignored. Then each of the 7 was green:

- Four that wait for the index (`index` and `kept`) passed one after the other. Other builds ran at the same time as the full run.
- `the_shapes_that_the_browser_knows_are_those_of_real_answers` passed once the sample in `web/client/shapes.test.ts` had `aside`.
- `described::a_program_without_a_key_reads_it` and `it_is_the_stored_one` passed with `docs/openapi.json` written, and the file was put back.

Clippy is clean on both crates. The small crates together: 2319 passed, 0 failed.

## Not run

- The vault tests, which are ignored without their flag
- `cargo xtask verify` as a whole
- `described::a_program_without_a_key_reads_it` and `it_is_the_stored_one` are red until `docs/openapi.json` is written with `cargo xtask openapi`, where the branches come together
