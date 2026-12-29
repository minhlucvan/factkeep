# Verification

## Red

`cargo test -p factkeep-core --lib fitting`, with a rule that finds nothing:

```text
each_kind_of_value_has_its_own_sentence: germination: 120, left: [], right: ["Germination goes from 0 to 100"]
what_is_needed_cannot_be_taken_away: left: [], right: ["State is needed"]
what_stood_there_stays: left: [], right: ["Germination goes from 0 to 100"]
an_edit_is_refused_exactly_if_it_brings_what_does_not_fit: left: [], right: ["germination", "tested"]
```

`cargo test -p factkeep-app --test kinds`, with a check that takes everything: 6 of 7 failed. One of them failed at first
because the test itself was written wrong.

```text
a_value_that_does_not_fit_is_not_taken: called `Result::unwrap_err()` on an `Ok` value: Written { … "seeds/krim" … }
a_link_leads_to_a_page_of_its_kind: called `Result::unwrap_err()` on an `Ok` value: Written { … "seeds/three" … }
```

`cargo test -p factkeep-team --test kinds`, before the team asked: 4 failed, in memory and in SQLite.

```text
no_way_takes_a_value_that_does_not_fit: called `Result::unwrap_err()` on an `Ok` value: Pushed { … "seeds/krim" … }
a_draft_is_held_to_the_kind_of_its_place: called `Result::unwrap_err()` on an `Ok` value: Pushed { … drafts … }
```

`cargo test -p factkeep-sync --test round fit`, before a round asked: both failed.

```text
a_file_with_a_value_that_does_not_fit_waits_alone: left: ["notes/krim.md", "notes/lake.md", "notes/other.md"]
a_join_that_does_not_fit_changes_neither_side: joined: ["notes/krim.md"], waits: []
```

`cargo test -p factkeep-core --lib kind_`, with a reader that finds nothing: 4 of 5 for the sentences failed with
`called Option::unwrap() on a None value`. The test of the ready-made sets was green from the start, because they are data.

## Green

- `cargo test -p factkeep-core --lib fitting`: 4 passed
- `cargo test -p factkeep-app --test kinds`: 7 passed
- `cargo test -p factkeep-core --lib kind_`: 10 passed
- `cargo test -p factkeep-sync`: 73 passed
- `cargo test -p factkeep-team --test kinds`: 6 passed, 3 ignored (a vault)
- `cargo test -p factkeep-team -p factkeep-app`: all passed, and those over a vault are ignored as always
- `cargo clippy` over core, app, team, sync and review with `--all-targets`: no warning

## Not run

- A dry round of a folder does not foresee this refusal yet
- The server and `cargo xtask verify`
