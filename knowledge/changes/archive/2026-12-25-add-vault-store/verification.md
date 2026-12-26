# Verification

## Red

The tests were written against the empty store. `cargo test -p factkeep-store-vault --no-fail-fast`:

```text
test a_deleted_note_keeps_its_past ... FAILED
test a_dry_run_changes_nothing ... FAILED
test a_hook_can_read_the_store ... FAILED
test a_link_keeps_the_version_it_had ... FAILED
test a_link_to_no_fact_counts_as_missing ... FAILED
test a_merge_is_one_commit ... FAILED
test a_named_key_survives_a_move ... FAILED
test a_refused_commit_leaves_no_trace ... FAILED
test a_write_never_moves_a_link_by_itself ... FAILED
test adds_no_version_for_the_same_fact ... FAILED
test adds_versions_only_for_changed_facts ... FAILED
test an_edit_is_the_next_version ... FAILED
test an_open_list_is_refused ... FAILED
test an_unreadable_field_is_an_error ... FAILED
test changes_only_the_field_that_differs ... FAILED
test checks_facts_that_were_only_read ... FAILED
test dates_never_go_back ... FAILED
test eight_programs_lose_nothing ... FAILED
test fills_in_a_list ... FAILED
test gives_up_when_git_stays_busy ... FAILED
test good_links_are_not_listed ... FAILED
test hides_what_was_not_recorded_yet ... FAILED
test hooks_run_as_they_would_for_a_person ... FAILED
test hostile_values_come_back_exactly ... FAILED
test includes_every_commit_of_that_moment ... FAILED
test is_empty_before_the_first_commit ... FAILED
test keeps_old_versions_readable ... FAILED
test keeps_windows_line_endings_that_git_made ... FAILED
test leaves_other_work_alone ... FAILED
test lets_one_of_many_writers_win ... FAILED
test lists_a_scope_by_whole_segments ... FAILED
test lists_every_mistake ... FAILED
test lists_in_pages ... FAILED
test looks_only_at_its_own_folder ... FAILED
test makes_keys_from_hostile_names ... FAILED
test never_answers_from_an_old_copy ... FAILED
test never_follows_a_symbolic_link ... FAILED
test never_overwrites_a_page ... FAILED
test never_picks_between_two_notes ... FAILED
test never_records_backwards ... FAILED
test part_of_a_second_counts_as_the_next ... FAILED
test reads_a_handwritten_note ... FAILED
test reads_as_of_a_date ... FAILED
test reads_back_in_order ... FAILED
test refuses_a_commit_that_saw_an_old_version ... FAILED
test refuses_a_write_without_an_expected_version ... FAILED
test refuses_an_unknown_commit ... FAILED
test refuses_to_build_on_an_edit ... FAILED
test refuses_to_commit_in_the_middle_of_something ... FAILED
test refuses_to_write_over_an_edit ... FAILED
test refuses_two_writes_to_one_key ... FAILED
test refuses_unknown_settings ... FAILED
test refuses_when_git_would_change_the_note ... FAILED
test returns_a_history_as_of_a_commit ... FAILED
test returns_every_version ... FAILED
test returns_everything_an_author_wrote ... FAILED
test says_how_to_get_a_repository ... FAILED
test says_so_when_a_hook_changes_the_note ... FAILED
test stamps_each_commit ... FAILED
test starts_in_an_empty_repository ... FAILED
test translates_the_words_of_a_folder ... FAILED
test works_beside_a_person ... FAILED
test writes_all_or_nothing ... FAILED
test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
test result: FAILED. 0 passed; 22 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.29s
test result: FAILED. 0 passed; 9 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.72s
test result: FAILED. 0 passed; 10 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.36s
test result: FAILED. 0 passed; 17 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.30s
```

One more was found by reading the app's loader, which reads twice to see that nothing moved. It failed before its fix:

```text
test an_unchanged_edit_reads_the_same_later ... FAILED
```

Found on a real vault after the merge. `cargo test -p factkeep-store-vault --lib a_period`:

```text
thread 'note::tests::a_period_holds_its_first_and_last_day' panicked at crates/store-vault/src/note.rs:535:9:
  left: "2026-03-01T16:59:59.999Z"
 right: "2026-02-28T17:00:00Z"
```

## Green

The same command:

```text
test a_deleted_note_keeps_its_past ... ok
test note::tests::a_period_holds_its_first_and_last_day ... ok
test a_dry_run_changes_nothing ... ok
test a_hook_can_read_the_store ... ok
test a_link_keeps_the_version_it_had ... ok
test a_link_to_no_fact_counts_as_missing ... ok
test a_merge_is_one_commit ... ok
test a_named_key_survives_a_move ... ok
test a_partial_copy_does_not_fetch_when_read ... ok
test a_refused_commit_leaves_no_trace ... ok
test a_refused_commit_leaves_no_trace_in_a_larger_repository ... ok
test a_write_never_moves_a_link_by_itself ... ok
test accepts_a_value_as_deep_as_allowed ... ok
test adds_no_version_for_the_same_fact ... ok
test adds_versions_only_for_changed_facts ... ok
test an_edit_is_the_next_version ... ok
test an_open_list_is_refused ... ok
test an_unchanged_edit_reads_the_same_later ... ok
test an_unreadable_field_is_an_error ... ok
test changes_only_the_field_that_differs ... ok
test checks_facts_that_were_only_read ... ok
test dates_never_go_back ... ok
test eight_programs_lose_nothing ... ok
test fills_in_a_list ... ok
test flow::tests::reads_what_people_and_programs_write ... ok
test flow::tests::refuses_what_it_does_not_understand ... ok
test gives_up_when_git_stays_busy ... ok
test good_links_are_not_listed ... ok
test hides_what_was_not_recorded_yet ... ok
test hooks_run_as_they_would_for_a_person ... ok
test hostile_values_come_back_exactly ... ok
test ignores_git_settings_meant_for_another_repository ... ok
test includes_every_commit_of_that_moment ... ok
test is_empty_before_the_first_commit ... ok
test keeps_old_versions_readable ... ok
test keeps_what_was_written_meanwhile ... ok
test keeps_windows_line_endings_that_git_made ... ok
test leaves_other_work_alone ... ok
test lets_one_of_many_writers_win ... ok
test links::tests::code_is_not_prose ... ok
test links::tests::finds_targets ... ok
test lists::tests::a_cell_cannot_break_out ... ok
test lists::tests::paths_are_relative_to_the_note ... ok
test lists_a_scope_by_whole_segments ... ok
test lists_every_mistake ... ok
test lists_in_pages ... ok
test looks_only_at_its_own_folder ... ok
test makes_keys_from_hostile_names ... ok
test names::tests::a_key_stays_itself ... ok
test names::tests::every_vietnamese_letter_is_plain ... ok
test never_answers_from_an_old_copy ... ok
test never_follows_a_symbolic_link ... ok
test never_overwrites_a_page ... ok
test never_picks_between_two_notes ... ok
test never_records_backwards ... ok
test note::tests::a_field_over_several_lines_is_replaced_whole ... ok
test note::tests::finds_the_title_outside_code ... ok
test note::tests::only_a_known_status_makes_a_fact ... ok
test part_of_a_second_counts_as_the_next ... ok
test reads_a_handwritten_note ... ok
test reads_as_of_a_date ... ok
test reads_back_in_order ... ok
test refuses_a_commit_that_saw_an_old_version ... ok
test refuses_a_path_that_git_ignores ... ok
test refuses_a_value_that_is_too_deep ... ok
test refuses_a_write_without_an_expected_version ... ok
test refuses_an_unknown_commit ... ok
test refuses_to_build_on_an_edit ... ok
test refuses_to_commit_in_the_middle_of_something ... ok
test refuses_to_write_over_an_edit ... ok
test refuses_two_writes_to_one_key ... ok
test refuses_unknown_settings ... ok
test refuses_when_git_would_change_the_note ... ok
test respects_and_keeps_file_rights ... ok
test returns_a_history_as_of_a_commit ... ok
test returns_every_version ... ok
test returns_everything_an_author_wrote ... ok
test returns_numbers_exactly ... ok
test says_how_to_get_a_repository ... ok
test says_so_when_a_hook_changes_the_note ... ok
test stamps_each_commit ... ok
test starts_in_an_empty_repository ... ok
test translates_the_words_of_a_folder ... ok
test works_beside_a_person ... ok
test works_with_any_git_settings ... ok
test writes_all_or_nothing ... ok
```

Speed, on 3,300 invented notes and 500 commits, release build, one laptop that was busy with other builds:

```text
open, list and read all, first time: 317 ms
list and read all again: 120 ms
list and read all at commit 250: 11 ms
open and read every version: 383 ms
versions: 13280
commit one fact: 275 ms
list and read all with an edit: 21 ms
find problems: 67 ms
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.21s
```

`factkeep check` on the same shape of folder took 0.9 to 1.0 seconds as a whole program.

## Broken on purpose

In a copy, one line at a time, 35 breaks. The last full run caught 32: `--only` left out, no undo of files or of the new-file mark, content written meanwhile not kept, side branches counted, dates not kept in order, the clock rounded down, edits written over or built on, links followed for reading and for writing, the first of two notes picked, Git filters ignored, merges and missing branches ignored, changed settings or a moved branch missed, links not pinned, a tag edit counted as a version, no version after a deletion, no store lock, hooks left waiting, a hook's change missed, comments and Windows line endings lost, a list cell that breaks out, our settings passed to hooks, old content fetched, unreadable fields ignored, edits stamped anew, deep values accepted, and read-only files replaced.

Three were not:

- A page in the way was still refused, by the second check when the file is put in place. The test now also looks at the reason, and catches it.
- Git settings inherited from another program were not tested. `ignores_git_settings_meant_for_another_repository` now catches it.
- Reading fractions through `serde_json` changes nothing any more, because the workspace now turns on `float_roundtrip`.

Two of the 32 were caught only after an earlier run, when a test was made stricter: following a linked folder, which Git refused too, but after the file had been written outside; and an unfinished merge, which Git refused too, with a worse message.

By hand, a writer was killed with `kill -9` while a slow hook ran. Git finished the commit by itself, no temporary file stayed, and the next read was right.

## Not run

- Linux and Windows. Windows line endings were tested on macOS with Git's own setting. Links on Windows and file systems without hard links were not.
- Git older than 2.56. The store needs 2.25 for `--pathspec-from-file`.
- Signed commits, repositories with SHA-256 names, submodules, linked worktrees and sparse checkouts.
- Power loss. Files are flushed before they are put in place, but folders are not.
- A real person's notes. All of this ran on invented notes in temporary folders.
