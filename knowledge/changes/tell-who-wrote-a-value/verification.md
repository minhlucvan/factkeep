# Verification

## Red

The tests of the story and of taking a value were written together with the code, so there is no red run of them before it.
What they found on the way:

```text
a_waiting_value_is_taken_where_it_stands: left: (404, "unknown_name"), right: (404, "not_found")
```

The test was wrong there: a stranger hears the same as at every other address.

Three older tests compared the whole list of properties, which says now who wrote each value: `editing`, `reads` and `shapes`.
They ask for that too. The browser knows the new shape, in the words that the pages use already.

## Green

- `cargo test -p factkeep-core --lib value_story`: 2 passed
- `cargo test -p factkeep-team --test suggesting value`: 6 passed, in memory and in SQLite, and 3 ignored (a vault)
- `cargo test -p factkeep --test server values::`: 4 passed
- `web`: types clean, 625 tests passed

## The whole, on 29 December, with frame, page, work and DeepAgent joined (4044c171)

`cargo xtask verify`:

```text
Totals: 63 passed, 0 failed (63 items)
verify passed
```

4,092 tests passed, 0 failed, 964 ignored (a vault, a browser or a measurement). `cargo test -p factkeep --test server` alone:
737 passed.

Each guard was taken out of the server once, and `cargo test -p factkeep --test server` run:

```text
the source of a value is lost: a_value_says_what_its_writer_said_of_it FAILED
```
