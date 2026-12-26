# Verification

## Red

The types, signatures and arguments existed, and every body answered "not written yet". `cargo test -p factkeep-app --no-fail-fast`:

```text
test a_batch_is_whole_or_nothing ... FAILED
test a_circle_without_versions_is_refused ... FAILED
test a_dry_run_checks_and_writes_nothing ... FAILED
test a_fact_comes_with_its_reasons ... FAILED
test a_late_author_gets_the_current_record ... FAILED
test a_long_answer_is_read_in_parts ... FAILED
test a_move_does_not_hide_staleness ... FAILED
test a_move_keeps_the_chain_sound ... FAILED
test a_move_never_replaces ... FAILED
test a_new_fact_is_proposed_and_says_its_kind ... FAILED
test a_past_view_cannot_become_another ... ok
test a_past_view_judges_dates_on_its_own_date ... FAILED
test a_public_history_leaves_out_later_versions ... FAILED
test a_question_gives_up_rather_than_mix ... FAILED
test a_source_is_taken_at_its_version_now ... FAILED
test adding_twice_is_refused ... FAILED
test an_answer_never_mixes_two_moments ... FAILED
test an_explanation_names_the_versions_used ... FAILED
test an_explanation_of_a_loop_ends ... FAILED
test case_and_accents_do_not_matter ... FAILED
test due_facts_are_listed_ahead_of_time ... FAILED
test every_answer_keeps_to_the_date ... FAILED
test every_word_must_be_there ... FAILED
test facts_in_a_batch_may_rest_on_each_other ... FAILED
test filters_must_all_fit ... FAILED
test linking_adds_or_brings_up_to_date ... FAILED
test other_fields_stay ... FAILED
test past_views_refuse_every_change ... FAILED
test public_facts_wait_for_sources_outside_the_scope ... FAILED
test sources_must_exist ... FAILED
test the_json_of_an_answer_is_flat_and_plain ... FAILED
```

`cargo test -p factkeep -p factkeep-app --no-fail-fast`, with the app's questions and changes written, and the project file, dates and command not:

```text
test a_check_that_cannot_run_ends_with_2 ... FAILED
test a_closed_pipe_is_no_crash ... FAILED
test a_project_in_a_vault ... ignored, needs the real store
test a_project_in_sqlite ... ignored, needs the real store
test a_wrong_address_makes_nothing ... FAILED
test a_wrong_project_file_stops_the_command ... FAILED
test an_offset_is_exact ... FAILED
test days_end_and_begin_in_their_offset ... FAILED
test failures_are_json_too ... FAILED
test finds_the_project_file_above ... FAILED
test init_can_be_tried_and_needs_a_lasting_store ... FAILED
test json_is_one_document ... FAILED
test no_store_is_an_error_that_helps ... FAILED
test one_past_view_at_most ... FAILED
test tests::a_check_finds_only_what_needs_attention ... FAILED
test tests::a_day_counts_in_the_offset_of_the_project ... FAILED
test tests::a_part_of_a_long_answer_says_how_to_go_on ... FAILED
test tests::a_refused_set_shows_the_current_fact ... FAILED
test tests::a_whole_day_of_work ... FAILED
test tests::past_views_answer_and_refuse_to_write ... FAILED
test tests::stored_text_cannot_command_a_terminal ... FAILED
test the_nearest_name_wins ... FAILED
test the_nearest_project_file_is_used ... FAILED
test args::tests::a_value_is_json_or_text_and_keeps_its_digits ... ok
test args::tests::the_arguments_fit_together ... ok
test init_never_replaces_a_project_file ... ok
test says_its_version ... ok
```

Tests that already passed prove nothing here. The breaks below show that the `init` test can fail. The two tests of the arguments and the version test only cover code that existed by then. These were written after the code and were never red: `a_fact_is_never_born_stale`, `a_move_changes_no_verdict_on_random_facts`, `questions_and_changes_can_move_between_threads`. The breaks show that the first two can fail.

The nesting limit came with a later merge. `a_dry_run_checks_and_writes_nothing` was given a value that is too deep, and failed because a dry run accepted it, until the same check ran there.

A later finding, from using the command by hand: a price moved from 20 to 25 still showed the quote "$20 a month", marked as supported, and `check` found nothing. The new test, before the fix:

```text
test a_quote_does_not_outlive_its_value ... FAILED
called `Result::unwrap_err()` on an `Ok` value: Written { commit: Some(CommitId(2)), ... version: Version(2), changed: true }] }
test result: FAILED. 17 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.26s
```

The example in `other_fields_stay` had the same fault: it kept the quote "one" beside the value 2. Its evidence has no quote now. `a_whole_day_of_work` and the end-to-end test had it too, with "EUR 100" beside 120, and now give the new quote.

After the vault store was merged, three more scenarios. `cargo test -p factkeep --test command_line`:

```text
---- a_failed_init_leaves_nothing stdout ----
  left: 1
 right: 0
---- a_check_lists_every_note_to_fix stdout ----
  left: 2
 right: 1
---- a_day_counts_where_the_vault_is stdout ----
due: 2027-03-01T23:59:59.999Z
```

## Green

After merging the SQLite store:

```text
test a_batch_is_whole_or_nothing ... ok
test a_check_that_cannot_run_ends_with_2 ... ok
test a_circle_without_versions_is_refused ... ok
test a_closed_pipe_is_no_crash ... ok
test a_dry_run_checks_and_writes_nothing ... ok
test a_fact_comes_with_its_reasons ... ok
test a_fact_is_never_born_stale ... ok
test a_late_author_gets_the_current_record ... ok
test a_long_answer_is_read_in_parts ... ok
test a_move_changes_no_verdict_on_random_facts ... ok
test a_move_does_not_hide_staleness ... ok
test a_move_keeps_the_chain_sound ... ok
test a_move_never_replaces ... ok
test a_new_fact_is_proposed_and_says_its_kind ... ok
test a_past_view_cannot_become_another ... ok
test a_past_view_judges_dates_on_its_own_date ... ok
test a_project_in_a_vault ... ignored, needs the real store
test a_project_in_sqlite ... ok
test a_public_history_leaves_out_later_versions ... ok
test a_question_gives_up_rather_than_mix ... ok
test a_source_is_taken_at_its_version_now ... ok
test a_wrong_address_makes_nothing ... ok
test a_wrong_project_file_stops_the_command ... ok
test adding_twice_is_refused ... ok
test an_answer_never_mixes_two_moments ... ok
test an_explanation_names_the_versions_used ... ok
test an_explanation_of_a_loop_ends ... ok
test an_offset_is_exact ... ok
test args::tests::a_value_is_json_or_text_and_keeps_its_digits ... ok
test args::tests::the_arguments_fit_together ... ok
test case_and_accents_do_not_matter ... ok
test days_end_and_begin_in_their_offset ... ok
test due_facts_are_listed_ahead_of_time ... ok
test every_answer_keeps_to_the_date ... ok
test every_word_must_be_there ... ok
test facts_in_a_batch_may_rest_on_each_other ... ok
test failures_are_json_too ... ok
test filters_must_all_fit ... ok
test finds_the_project_file_above ... ok
test init_can_be_tried_and_needs_a_lasting_store ... ok
test init_never_replaces_a_project_file ... ok
test json_is_one_document ... ok
test linking_adds_or_brings_up_to_date ... ok
test no_store_is_an_error_that_helps ... ok
test one_past_view_at_most ... ok
test other_fields_stay ... ok
test past_views_refuse_every_change ... ok
test public_facts_wait_for_sources_outside_the_scope ... ok
test questions_and_changes_can_move_between_threads ... ok
test says_its_version ... ok
test sources_must_exist ... ok
test tests::a_check_finds_only_what_needs_attention ... ok
test tests::a_day_counts_in_the_offset_of_the_project ... ok
test tests::a_part_of_a_long_answer_says_how_to_go_on ... ok
test tests::a_refused_set_shows_the_current_fact ... ok
test tests::a_whole_day_of_work ... ok
test a_failed_init_leaves_nothing ... ok
test a_check_lists_every_note_to_fix ... ok
test a_day_counts_where_the_vault_is ... ok
test a_project_in_a_vault ... ok
test tests::past_views_answer_and_refuse_to_write ... ok
test tests::stored_text_cannot_command_a_terminal ... ok
test the_json_of_an_answer_is_flat_and_plain ... ok
test the_nearest_name_wins ... ok
test the_nearest_project_file_is_used ... ok
```

## Broken on purpose

In a copy, one at a time. The first run caught 19 of 21. Two were missed:

- The public view read only the newest version. A test now asks for an older version that was public.
- `init` lost its first guard against replacing a file. The stub store hid this, and with the real SQLite store the test catches it.

After that all 21 were caught:

- Asking: one reading is enough; the public view reads only the newest version; sources are not loaded; only the first page is listed; a past view can be left; one word is enough; accents count.
- Changing: a past view can write; a move stops at the first fact above; a move brings stale links up to date; a source may move before the commit; a refusal has no current record; a dry run writes.
- Command: a period starts at the end of a day; `init` replaces the file; a missing store is opened; text is printed as stored; JSON keeps direction marks; a closed pipe is a failure; the environment wins; `check` always ends with 0.

## Tried by hand

The release build over SQLite with 3,000 facts, on one Mac, one run each: `find` 0.03 s, `check` 0.03 s, `explain` 0.03 s, `find --public-by` 0.06 s, a batch of 3,000 facts 0.07 s. Of 12 programs that added one key at once, one won and 11 were told that the fact exists.

Over a copy of a real vault of 3,291 notes and 921 commits, on the same Mac: `check` 1.3 s the first time and 0.5 s after that, `find`, `explain` and `due` 0.4 to 0.5 s, one change 0.6 s. `check` listed 1,108 broken links, and a separate script agreed with every one. `link` and `set` each added one line to a handwritten note and changed no other. The offset mistake above was found there.

## Not run

- Linux and Windows.
- Fresh agents using the command. The checker does that.
