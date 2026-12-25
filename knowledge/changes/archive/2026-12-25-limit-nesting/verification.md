# Verification

## Red

The shared behaviours, before the rule existed and with exact number reading turned off again:

```text
test refuses_a_value_that_is_too_deep ... FAILED
  left: Ok(Committed { commit: CommitId(1), recorded_at: Timestamp(1767225600000), versions: [Version(1), Version(1)] })
 right: Err(TooDeep(Key("deep")))
test result: FAILED. 24 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
error: test failed, to rerun pass `-p factkeep-store-memory --test conformance`
test refuses_a_value_that_is_too_deep ... FAILED
test returns_numbers_exactly ... FAILED
  left: Ok(Committed { commit: CommitId(1), recorded_at: Timestamp(1767225600000), versions: [Version(1), Version(1)] })
 right: Err(TooDeep(Key("deep")))
test result: FAILED. 23 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.11s
error: test failed, to rerun pass `-p factkeep-store-sqlite --test conformance`
test returns_numbers_exactly ... FAILED
test result: FAILED. 17 passed; 1 failed; 2 ignored; 0 measured; 0 filtered out; finished in 7.11s
error: test failed, to rerun pass `-p factkeep-store-sqlite --test file`
error: 3 targets failed:
```

The memory store passed `returns_numbers_exactly` from the start, because it never turns a value into text. `accepts_a_value_as_deep_as_allowed` also passed from the start in both stores: it guards the limit from being set too low.

## Green

```text
test accepts_a_value_as_deep_as_allowed ... ok
test returns_numbers_exactly ... ok
test refuses_a_value_that_is_too_deep ... ok
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test accepts_a_value_as_deep_as_allowed ... ok
test refuses_a_value_that_is_too_deep ... ok
test returns_numbers_exactly ... ok
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.67s
```

The first group is the memory store, the second SQLite. SQLite's own two tests for this still pass. One changed: it stored 100 levels to show a deep value that works, and now stores 64.

## Not run

- The Markdown vault store: it is not merged yet, and must pass the same suite when it is.
- Linux and Windows.
