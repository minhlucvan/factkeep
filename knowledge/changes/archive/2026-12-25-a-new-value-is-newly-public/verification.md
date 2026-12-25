# Verification

Run on 25 December 2026, on macOS with an Apple processor. All data is invented.

## Red

`cargo test -p factkeep-app --test changing_facts public_date`, before the change:

```text
test the_same_value_keeps_its_public_date ... ok
test a_new_value_does_not_take_the_old_public_date ... FAILED
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 19 filtered out; finished in 0.00s
```

The first one guards what already worked. The built program showed the same fault: `find --public-by 2026-04-01` gave a value that was set in December.

## Green

The code was broken on purpose in three places, in a copy. The unbroken copy passed.

| Break | Caught by |
| --- | --- |
| The old date is kept | `a_new_value_does_not_take_the_old_public_date`, `other_fields_stay` |
| The date is cleared by every change that names the value | `the_same_value_keeps_its_public_date` |
| A date that the author gives is ignored | both new tests |

`other_fields_stay` was changed: it expected the old date to stay with a new value. The design says why.

`cargo xtask verify`: passed, as part of `cargo xtask archive`.

## Not run

- Linux and Windows.
