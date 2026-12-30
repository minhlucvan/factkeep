# Verification

## Red

The new tests of the server against the code of release 0.3.0 at `0b7e284f`, `cargo test -p factkeep --test server`:

```text
places::a_person_answers_whether_a_page_may_go: left: [("teas/black", 2)], right: []
places::of_a_folder_only_what_nobody_approved_goes_at_once: left: [("teas/black", 2), ("teas/green/sencha", 2)], right: [("teas/green/sencha", 2)]
places::an_agent_brings_back_only_what_it_threw_away: left: (Null, Number(3)), right: (Bool(true), Number(3))
places::a_folder_in_the_trash_ends_no_yes: called `Option::unwrap()` on a `None` value
trash::an_agent_takes_no_approved_page_away_and_brings_none_back: [(false, "an approved page went"), (false, "a page that a person threw away came back"), (true, "an approved page went"), (true, "a page that a person threw away came back")]
mandates::a_mandate_is_told_whole: the sentence did not name the trash
```

`crates/team/tests/leaving.rs` has no red run on the old code, because it needs the new types. On its first run with the new code it found a fault: whoever may approve only asked too, if they sent back a page that carried the question.

```text
who_may_not_approve_asks_like_an_agent: assertion failed: done.waits.is_empty()
a_question_goes_along_with_its_page: Store(Moved { from: Key("sys/reviews/teas/green/decision"), to: Key("sys/reviews/old/green/decision") })
```

The second one was a page that moved while it waited: nobody could answer about it any more.

## Green

- `cargo test -p factkeep-team`: 1787 passed, with 44 in `leaving`
- `cargo test -p factkeep --test server`: 801 passed, 1 failed. That one compares `docs/openapi.json`, see below
- All other crates: 1308 passed, 1 failed, for the same reason
- `cargo clippy --workspace --all-targets -- -D warnings` and `cargo xtask check`: nothing found
- `tsc --noEmit`, and `vitest run`: 930 passed
- The walks `kinds`, `day`, `trust`, `writing`, `reading` and `frame` in a browser: passed, with the app as it was built before this change
- `kinds::kinds_among_10000_pages`: passed

## Not run

- **The app of this change in a browser.** `crates/review/built` and `docs/openapi.json` are made anew when the change is joined. Until then no walk sees the new line in Today, and two tests fail that compare the description.
- **The cost of throwing away among 10,000 pages** is not measured by itself.
- `cargo xtask verify` as a whole, and the tests with a vault.
