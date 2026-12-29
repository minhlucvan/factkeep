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

## Green

- `cargo test -p factkeep-core --lib`: 361 passed
- `cargo test -p factkeep-review --test editor --test pages_stay --test quoted`: 10, 4 and 4 passed

## Not run

- The rows without the page of a part (1.3), and `cargo xtask verify` (1.4)
