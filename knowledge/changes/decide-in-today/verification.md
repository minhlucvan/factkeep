# Verification

## Red

What stands after a decision is taken back, before its rule was written (`cargo test -p factkeep-core standing`):

```text
thread 'artifact::standing::tests::what_was_taken_back_was_never_said' (295854870) panicked at crates/core/src/artifact/standing.rs:268:9:
  left: Approved
 right: Waiting(Some(Version(7)))
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 350 filtered out; finished in 0.00s
```

`cargo test -p factkeep-team --no-fail-fast --test taking_back`. This code was written beside its tests. For this run, the new rule of what stands, the new count, the version before, the filter for closed pages and the look at what followed were switched off by hand. So it shows that the tests need them, and not that each was red before its own lines were written.

```text
test a_changed_page_waits::memory ... FAILED
test a_no_is_taken_back::memory ... FAILED
test a_placed_draft_is_taken_back::memory ... FAILED
test a_yes_is_taken_back::memory ... FAILED
test a_yes_that_was_used_stays::memory ... FAILED
test something_closed_rests_on_it::memory ... FAILED
test the_view_of_an_earlier_day::memory ... FAILED
test two_proposed_pages_that_nobody_approved::memory ... FAILED
test result: FAILED. 14 passed; 16 failed; 15 ignored; 0 measured; 0 filtered out
```

## Green

- `cargo test -p factkeep-team --test taking_back`: 30 passed, 0 failed, over memory and SQLite.
- The tests of `factkeep-contract`, `factkeep-core`, `factkeep-team`, `factkeep-app` and `factkeep-review` together: 2231 passed, 0 failed.

## Not run

- The addresses, MCP and the command line (1.5)
- The vault tests, which are ignored without their flag
