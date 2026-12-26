# Verification

Each part adds its own heading.

## Part 0: shared shapes

**Red.** `cargo test -p factkeep-contract` before the names were known: `31 passed; 3 failed`. After that, `cargo test -p factkeep-team --test spaces`:

```text
test result: FAILED. 2 passed; 4 failed; 3 ignored
```

- A rule of a folder could not be stored: "holds `_folder` beside something else".
- A page lost its file outside when an agent changed it.

**Green.** Both pass, with every other test of the two crates.

**Not run.** The shapes of the requests are only written down. Nothing answers them yet.
