# Verification

## Red

The shared test and the one for old keys, with the new error in the contract but no check:

```text
refuses_a_part_of_a_key_that_is_too_long: Ok(Committed { commit: CommitId(1), .. })
  in memory, in SQLite, in a vault, and over the wire
a_long_part_from_before_the_limit_stays_readable (SQLite): Ok(Committed { commit: CommitId(2), .. })
a_note_with_a_long_name_stays_readable (vault): Ok(Committed { commit: CommitId(2), .. })
```

## Broken on purpose

`refuses_a_part_of_a_key_that_is_too_long` failed for each:

- a limit one byte higher, and one byte lower
- only the last part of a key is looked at
- keys below `sys/` are left out

## Green

`cargo xtask verify` with both changes: 1183 passed, 0 failed, 143 ignored
Totals: 32 passed, 0 failed (32 items), `verify passed`.

## Not run

- Linux and Windows.
