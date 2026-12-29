# Verification

Part 0 only, on 29 December 2026. Nothing else of this change is built.

## Red

`cargo test -p factkeep-team --test talking`, with the four new tests and the code of before. The memory store and SQLite gave the same:

```text
an_agent_that_may_not_read_the_page ... FAILED
  called `Result::unwrap_err()` on an `Ok` value: SaidInThread { …, questions: [Key("sys/tasks/…/question-1")] }
a_page_that_is_closed_after_the_question ... FAILED
  left: (0, 1, 1)  right: (0, 0, 0)        (held, ready, number of ready)
a_claim_that_is_over_opens_nothing ... FAILED
  left: (0, 1, 1)  right: (0, 0, 0)
a_task_on_a_closed_page ... FAILED
  left: [".../other", ".../count"]  right: [".../other"]
test result: FAILED. 38 passed; 8 failed; 23 ignored
```

What such a claim gave, from a run before:

```text
Some(("Is this right?", [Input { key: Key("shop/launch"), version: Some(Version(1)), … }],
  Some("It is about these words: \"42 shops\"\n\n")))
```

## Green

- `cargo test -p factkeep-team`: 1,655 passed, 0 failed, on the memory store and SQLite
- The four new tests on the vault store: 4 passed
- `cargo clippy -p factkeep-team --all-targets -- -D warnings`, `cargo fmt --all --check` and `cargo xtask check`

On the way `only_a_person_asks` failed, because a page that does not exist was refused with another kind of error than before. The code was changed, and not the test.

**Breaks on purpose.** Each made at least one of the four tests fail: a claim that is over counts again, the inbox without the filter, a claim without the check, and an agent that is not checked in a thread or under a page.

## Not run

- `cargo xtask verify`, and the tests of the server and the command line (`cargo test -p factkeep --test server`)
- The other tests of the team on the vault store
- A real server with a closed page. No server can close one yet

## Whether it can happen today

Before the mending and after it, `with_walls` is called in tests only, in `release/0.2.0` and here, so on a server each page of a space is open to everyone in it. This was read in the code, and not tried on a running server.
