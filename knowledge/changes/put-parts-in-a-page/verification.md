# Verification

## Red

`cargo test -p factkeep-core --lib editing`, with the types there and nothing behind them:

```text
a_part_without_a_place_or_a_name_is_refused: called `Result::unwrap_err()` on an `Ok` value: Rule
a_heading_with_the_mark_is_a_tab: called `Option::unwrap()` on a `None` value
a_link_with_such_a_title_is_a_part: left: None, right: Some(PagePart { shows: Table, to: "/varieties", … })
a_new_part_is_read_as_what_it_was: assertion failed: Before.\n\n---\n\nAfter.
```

`cargo test -p factkeep-review --test editor --test pages_stay`, before the document knew them:

```text
a_new_part_and_a_new_tab_are_written: "a page cannot hold `part` as a part: take it away, and save again"
a_part_and_a_tab_have_a_shape_of_their_own: left: … "type": String("paragraph"), right: … "type": String("part")
```

`cargo test -p factkeep-core --lib ties::tests`, with the words of a heading as they were read before:

```text
a_heading_takes_the_link_and_a_value_is_still_a_tie: a heading that is a tab has the same name
```

`cargo test -p factkeep --test server parts::`, with every page below a place as a row:

```text
the_page_of_a_part_is_no_row: left: [… "beans/plan", "beans/tasks"], right: [… "beans/plan"]
```

`taking_a_part_off_takes_only_the_view` was green from the start, because the document of the editor does that already.

## Green

- `cargo test -p factkeep-core --lib`: 361 passed
- `cargo test -p factkeep --test server`: 650 passed
- `cargo test -p factkeep-review --test editor --test pages_stay --test quoted`: 10, 4 and 4 passed

## The whole, on 29 December, with frame, page, work and DeepAgent joined (4044c171)

`cargo xtask verify`:

```text
Totals: 63 passed, 0 failed (63 items)
verify passed
```

4,092 tests passed, 0 failed, 964 ignored (a vault, a browser or a measurement). `cargo test -p factkeep --test server` alone:
737 passed.

## A table of one kind, on 30 December

The app asked `/v1/ask/rows` with `kind`, and the server refused it on the build of 1c52d95a: "there is no field `kind`: did you mean `kinds`?" So such a part showed an error. No test asked the server what the app asks.

**Not run:** nothing of 1.5 was compiled and no test of it ran, because the disk had no room for a build. The red run and the green run follow.
