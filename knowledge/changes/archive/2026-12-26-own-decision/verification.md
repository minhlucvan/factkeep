# Verification

## Red

`cargo test -p factkeep-core -p factkeep-review -p factkeep-team --lib --test hardened --test random --no-fail-fast`, with the new argument in place but not used:

```text
crates/core: 83 passed; 2 failed (each_version_has_its_own_decision, the_newest_approval_that_still_counts)
crates/team/tests/hardened.rs: 72 passed; 2 failed (an_older_decision_later, in memory and in SQLite)
crates/team/tests/random.rs: 1 passed; 1 failed
```

The random test compared one index with another before, so it could not see this fault. It now compares the inbox with the whole history.

## Green

`cargo xtask verify` passes with 756 tests. The 33 tests of `hardened.rs` that can run over a vault passed, and so did 401 long random runs.

The code was broken on purpose in 7 places, one after the other. Tests fail for each:

```text
caught any decision counts
caught an ended approval still stands
caught known ones count as ignored
caught older decisions are never looked up
caught older decisions always count
caught looked up once for ever
caught only the inbox looks up
```

The last one was missed at first, because the inbox had looked it up for the outbox. The test asks a fresh program for the outbox now.

## Not run

- The web app and the server with this change.

## A test that is not steady

`works_beside_a_person` in the vault store failed once in the full check before this one. It is older than this change. When a person commits at the moment in which Git has moved the branch but not yet its index, their commit takes our new note out again. The file stays on the disk. The same happened in 6 of 134 rounds with Git alone, without Factkeep. The test and the store are left as they are.
