# Verification

Each task adds its own `###` below these headings.

## Red

### A yes makes nothing stale, from 1.1

There was no red run. The test asks how it is today, and it was green the first time it ran.

### Who decided and which work gave it, from 2.3

The tests ran against a function that gave nothing.

```text
$ cargo test -p factkeep-team --test standing
`plan` is missing
`shop/tea` is missing
test result: FAILED. 0 passed; 14 failed; 7 ignored
```

### A link from how it is written, from 2.2

```text
$ cargo test -p factkeep-core --test links
assertion `left == right` failed: #place
  left: None
test result: FAILED. 7 passed; 1 failed
```

## Broken on purpose

### Who decided and which work gave it, from 2.3

Each line was changed alone, and the named tests of `cargo test -p factkeep-team --test standing` failed.

| Broken | Noticed by |
| --- | --- |
| What a mandate left does not wait | `a_mandate_said_something` |
| Only what a mandate left waits | `the_task_is_named`, `a_yes_from_before_it_came_to_power_does_not_count` |
| A yes to any version counts | four tests |
| A yes from before a move to power counts | `a_yes_from_before_it_came_to_power_does_not_count` |
| A mandate goes before a person | `a_mandate_said_something` |
| The older version that counts is not told | three tests |
| An older yes does not make it wait | `a_newer_version_waits` |
| A mandate that moved has its old address, in both places | `a_mandate_that_moved_is_named_where_it_stands` |
| The task of an older version is named | `the_task_is_named` |
| Refused is told as nobody | three tests |
| Nobody needs a right | `what_nobody_knows_is_left_out` |

One of the two places of a mandate that moved was not noticed at first. The test has a value of its own for it now.

### Out of date through all levels

`stale` goes through `stale_through` now, so both have one rule. With one level only, the tests of `staleness` fail.

## Green

### A yes makes nothing stale, from 1.1

```text
$ cargo test -p factkeep-team --test control a_new_version
test a_new_version_makes_stale_before_any_yes::vault ... ignored
test a_new_version_makes_stale_before_any_yes::memory ... ok
test a_new_version_makes_stale_before_any_yes::sqlite ... ok
test result: ok. 2 passed; 0 failed; 1 ignored
```

### Who decided and which work gave it, from 2.3

```text
$ cargo test -p factkeep-team --test standing
test result: ok. 18 passed; 0 failed; 9 ignored
$ cargo test -p factkeep-team --test standing --test control -- --ignored
test result: ok. 16 passed; 0 failed
test result: ok. 9 passed; 0 failed
$ cargo test -p factkeep-core
test result: ok. 350 passed; 0 failed
```

The ignored ones run over a vault. After that run, one test of `standing` got one more value.

## Not run

- All of it in the whole server.
