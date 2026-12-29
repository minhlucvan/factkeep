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

`cargo test -p factkeep --test server -- parts:: kinds::`, before a save kept the text and before the answer had its words:

```text
a_person_and_an_agent_keep_their_text: status 400, {"code": "does_not_fit", …}
every_way_over_the_server_says_the_same: the answer `does_not_fit` is not described
```

The whole suite of the server then found four mistakes of this change that its own tests had not seen:

```text
every_read_has_a_mark_and_refuses_what_it_does_not_know: `GET /v1/kinds?colour=red` was answered
fewer_searches_of_agents_work_at_once_than_there_are_cores: opening a page waited 2.06 s for lists that were behind
a_change_of_the_lines_needs_a_new_format: a line of the index has `whole`, and `held.json` did not know it
several_pages_of_a_kind_have_a_name: left: "Nhà cung cấps", right: "Nhà cung cấp"
```

Two older tests took format 3 of a collection for that of a newer program. This change makes 3 a known one, so they name 4
now. What they ask is the same.

`cargo test -p factkeep-server --lib derive`, before the index read the links in properties:

```text
a_link_in_a_property_is_a_link_of_the_page: left: ["[[Fig]]"], right: ["[[Ash]]", "[[Elm]]", "[[Fig]]"]
```

`pnpm test` in `web`, before the screens were there, and later for a card that somebody moves:

```text
app/kinds/words.test.ts, app/kinds/map.test.ts: the modules are missing
a card that somebody moves leaves all others where they are, if it covers none: types/b: expected [ 0, 0 ] to deeply equal [ 580, 0 ]
```

## Green

- `cargo test -p factkeep-core --lib fitting`: 4 passed
- `cargo test -p factkeep-app --test kinds`: 7 passed
- `cargo test -p factkeep-core --lib kind_`: 10 passed
- `cargo test -p factkeep-sync`: 73 passed
- `cargo test -p factkeep-team --test kinds`: 6 passed, 3 ignored (a vault)
- `cargo test -p factkeep-team -p factkeep-app`: all passed, and those over a vault are ignored as always
- `cargo clippy` over core, app, team, sync and review with `--all-targets`: no warning
- `cargo test -p factkeep-server --lib`: 136 passed, 1 ignored (it writes `docs/openapi.json`)
- `cargo test -p factkeep --test server`: 650 passed, 170 ignored (they need a browser)
- `cargo test -p factkeep` for the program, the command line, the documents, MCP and review: 20, 46, 15, 52 and 7 passed
- A closed page: `a_closed_page_is_known_to_nobody_who_may_not_see_it` was red with a filter that hides nothing
  (`left: ["closed/plan", "notes/may", "teas/ash"]`), and is green
- All tests of the web app: 756 passed, and the types are clean
- Looked at by hand in a local copy with invented data, dark, light and 390 wide: map, list, a set, a kind from a
  sentence, its four tabs, limits, moving a card, a new page of a kind

## Not run

- By hand: the step back after a set, and the screens as a reader. The program under it was of before the last merge
- A dry round of a folder does not foresee this refusal yet
- The walks with a browser and `cargo xtask verify`

## After the review of 29 December

Red, `cargo test -p factkeep-team --test kinds --test suggesting memory`, the new tests with the code from before (4f58436d):

```text
an_agent_cannot_switch_a_kind_off: a format that nobody can read: Pushed { written: [types/seed/collection.views 2] }
an_agent_adds_nothing_that_clashes: called `Result::unwrap_err()` on an `Ok` value: Pushed { … }
a_page_comes_back_from_the_trash_as_it_was: DoesNotFit([germination: "Germination goes from 0 to 100"])
a_draft_is_held_to_the_place_where_it_goes: called `Result::unwrap_err()` on an `Ok` value: Decided { … }
a_value_that_belongs_to_another_change: taking it would strand the other change
```

The first form of the guard for agents was too strict: `a_page_that_comes_during_a_move_keeps_its_views`,
`how_a_collection_is_shown_is_no_page` and `a_folder_without_a_page_moves_with_its_views` failed. It holds only at kinds now, and
where a place would give its pages another kind. Those tests stayed as they were.

Green: core and team 1,985 passed, contract, app, review and sync 450 passed. 729 tests are ignored, most of them for a vault.

Not run yet: every test of the server and of the program (a bad value leaves its lines, 10,000 pages, `/kinds`), and the red runs
of those points.
