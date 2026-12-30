# Verification

The server half of part 1: tasks 1.1, 1.2, 1.3 and 1.5, on 30 December 2026. The app has its own part.

## Red

The tests were written before the code, and compiled only now. So this run is from later: commit 672f71dc, where each door is a stub, with two names changed that stood twice.

```text
$ cargo test -p factkeep-team --test planning
called `Result::unwrap()` on an `Err` value: Invalid("plans are not built yet")
test result: FAILED. 0 passed; 58 failed; 29 ignored; 0 measured; 0 filtered out; finished in 1.08s
```

Nearly all fail in their preparation, because no plan can be handed in. So the attacks, such as an agent that says yes, proved nothing in red. Nobody has broken the finished code yet to see them fail.

## Green

```text
$ cargo test --workspace --no-fail-fast
4659 passed, 1 failed, 1066 ignored
test plans::a_job_from_the_message_to_its_tasks ... FAILED
```

The one that failed had two handbooks without a yes in its set-up, and they stood before the plan in Today. The set-up approves them now:

```text
$ cargo test -p factkeep --test server -- plans::
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 990 filtered out; finished in 4.07s
```

- For both runs, `docs/openapi.json` was written anew and put back. It is stored when the halves are joined. Until then, two tests that compare it fail.
- `cargo clippy --workspace --all-targets -- -D warnings`: nothing. `cargo xtask check`: all ok.
- The descriptions of the tools take 9,651 characters for an agent and about 9,690 for a person. The test stops at 9,700.

## Both halves together

Merged with the app at d2ca0d09, in a branch of its own. All 961 tests of the app pass. In a real browser, with an invented space: Today shows "admin wrote it, 2 steps and one question", the page of the plan has "Approve and start", and after it there are two tasks. The one that needs an answer waits. After the answer, the writer gets it, with the answer in its note.

## Not run

- Four tests of the runner that the owner has not allowed: `what_left_the_agent_ends_with_it`, `a_message_is_not_given_twice_when_the_runner_is_killed`, `stop_ends_the_work_and_gives_the_task_back` and `an_agent_that_uses_too_much_is_stopped`.
- The ignored tests: those over a vault, and the walks in a browser.
- `cargo xtask verify`, because it runs the four.
- The whole workspace again after the set-up of that one test was corrected.
