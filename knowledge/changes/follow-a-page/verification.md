# Verification

## Red

**1.1 and 1.2,** `cargo test -p factkeep-contract --no-fail-fast`, with the type `Steps` written and nothing registered:

```text
steps::tests::only_a_team_writes_steps: assertion failed: is_kept(&at) && belongs_to_tasks(&at)
steps::tests::steps_are_read_as_they_were_written: left: None, right: Some("_steps")
work: Task: unknown field `stays`, expected one of `key`, `place`, `stands`
lib:    FAILED. 69 passed; 2 failed
shapes: FAILED. 8 passed; 1 failed
```

## Green

**1.1 and 1.2,** the same command: lib 71, `earlier` 4, `shapes` 9 and `tree` 14 passed, none failed. `cargo check -p factkeep-team --tests` finishes, so the shapes fit the code that builds them. The shapes test leaves out each optional field in turn, so runs, tasks and drafts of before are read as they were.

## Not run

- `docs/openapi.json` is not written anew. The new fields of a run, a step and a draft change it, and that needs a build of the server. Until then the test of the description fails
