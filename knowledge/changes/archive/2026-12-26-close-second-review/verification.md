# Verification

## Red

`cargo test --workspace --no-fail-fast`, with the new fields and errors in place but not used: 721 passed, 31 failed. These are the new tests, each over a store in memory and over a SQLite file:

```text
a_guessed_lock, a_source_moves, another_instance_asks, drop_and_then_ask, ends_with_nothing, finish_and_then_ask,
just_started, only_a_kind, refuses_with_a_comment, settles_a_comment, too_many_changes, twelve_months, without_the_team
a_lock_is_taken_while_someone_writes_without_the_team, a_task_before_it_is_damaged
refuses_a_key_that_is_too_long, in all three stores
```

`finish_and_then_ask` is older. It said that a task names a guessed parent, and that another instance is stopped too. The lead session decided both the other way, and the spec says so now.

## Green

`cargo xtask verify` passes. The 71 tests that can run over a vault passed, and so did 401 long random runs and the tests that kill programs.

A push of 250, 500 and 1,000 facts took 10, 16 and 29 ms in memory, and 15, 24 and 46 ms in SQLite, in a build without optimisation. The time grew faster than the number, because the place of each fact was searched for in a list.

The code was broken on purpose in 26 places, one after the other. Tests fail for each:

```text
caught depth by name only
caught the last instead of the deepest
caught holders kept for ever
caught claim is not remembered
caught renewal is not remembered
caught cold limit
caught answer ignores damage
caught damage also stops a drop
caught app ignores locks
caught app expects no lock
caught app does not try again
caught guessed lock
caught any number of changes
caught long names
caught long keys
caught no room for ours
caught only a kind
caught no number
caught chain by name
caught ends with nothing
caught another's comment
caught any version of a comment
caught settled counts as open
caught an agent's words
caught settles anything
caught moved sources
```

Three were missed at first. One break changed nothing, so it was written again, and two tests were made stricter. Three more breaks showed code that nothing needed. It was removed.

## Not run

- The server, the web app and the MCP server for teams with this engine. They are on other branches.
- The speed tests of the board and of claims.
- `works_beside_a_person` in the vault store failed 1 time in the first full run, and not in 12 repeats. This change does not touch the vault store.
