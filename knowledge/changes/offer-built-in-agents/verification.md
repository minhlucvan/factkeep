# Verification

## Red

28 December 2026, 1.1, before the field was there:

```text
$ cargo test -p factkeep-contract --lib -- an_agent_that_says_nothing
unknown field `runs`, expected one of `place`, `window`, `tools`
test result: FAILED. 0 passed; 1 failed
```

## Green

After it, all tests of `cargo test -p factkeep-contract` pass.

## Not run

- `docs/openapi.json` does not have `runs` yet. The program writes that file, and its build waits for a slot beside the release of 0.1. Until then a test of `factkeep` that compares the two would fail.
- Everything after 1.1.
