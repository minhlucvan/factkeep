# Verification

Each task adds its own `###` below these headings.

## Red

### A yes makes nothing stale, from 1.1

There was no red run. The test asks how it is today, and it was green the first time it ran.

## Broken on purpose

## Green

### A yes makes nothing stale, from 1.1

```text
$ cargo test -p factkeep-team --test control a_new_version
test a_new_version_makes_stale_before_any_yes::vault ... ignored
test a_new_version_makes_stale_before_any_yes::memory ... ok
test a_new_version_makes_stale_before_any_yes::sqlite ... ok
test result: ok. 2 passed; 0 failed; 1 ignored
```

## Not run

- The same over a vault, and in the whole server.
