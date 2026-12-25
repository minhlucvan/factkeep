# Verification

## Red

The tests existed and the store did not. `cargo test -p factkeep-store-sqlite --no-fail-fast`:

```text
test a_dry_run_changes_nothing ... FAILED
test an_open_list_is_refused ... FAILED
test good_links_are_not_listed ... FAILED
test lists_every_mistake ... FAILED
test fills_in_a_list ... FAILED
test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
test lists_in_pages ... FAILED
test checks_facts_that_were_only_read ... FAILED
test lets_one_of_many_writers_win ... FAILED
test adds_versions_only_for_changed_facts ... FAILED
test lists_a_scope_by_whole_segments ... FAILED
test keeps_old_versions_readable ... FAILED
test includes_every_commit_of_that_moment ... FAILED
test adds_no_version_for_the_same_fact ... FAILED
test is_empty_before_the_first_commit ... FAILED
test hides_what_was_not_recorded_yet ... FAILED
test never_records_backwards ... FAILED
test refuses_a_write_without_an_expected_version ... FAILED
test returns_every_version ... FAILED
test refuses_an_unknown_commit ... FAILED
test refuses_a_commit_that_saw_an_old_version ... FAILED
test returns_a_history_as_of_a_commit ... FAILED
test reads_as_of_a_date ... FAILED
test returns_everything_an_author_wrote ... FAILED
test reads_back_in_order ... FAILED
test refuses_two_writes_to_one_key ... FAILED
test writes_all_or_nothing ... FAILED
test stamps_each_commit ... FAILED
test result: FAILED. 0 passed; 22 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.29s
test says_how_to_get_a_repository ... FAILED
test starts_in_an_empty_repository ... FAILED
test never_answers_from_an_old_copy ... FAILED
test part_of_a_second_counts_as_the_next ... FAILED
test an_edit_is_the_next_version ... FAILED
test a_deleted_note_keeps_its_past ... FAILED
test dates_never_go_back ... FAILED
test looks_only_at_its_own_folder ... FAILED
test a_merge_is_one_commit ... FAILED
test result: FAILED. 0 passed; 9 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.72s
test refuses_unknown_settings ... FAILED
test a_link_to_no_fact_counts_as_missing ... FAILED
test a_named_key_survives_a_move ... FAILED
test reads_a_handwritten_note ... FAILED
test makes_keys_from_hostile_names ... FAILED
test translates_the_words_of_a_folder ... FAILED
test an_unreadable_field_is_an_error ... FAILED
test a_write_never_moves_a_link_by_itself ... FAILED
test a_link_keeps_the_version_it_had ... FAILED
test never_picks_between_two_notes ... FAILED
test result: FAILED. 0 passed; 10 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.36s
test hooks_run_as_they_would_for_a_person ... FAILED
test eight_programs_lose_nothing ... FAILED
test read_inside_a_hook ... ignored, only the hook in the test above runs it
test a_hook_can_read_the_store ... FAILED
test never_follows_a_symbolic_link ... FAILED
test hostile_values_come_back_exactly ... FAILED
test changes_only_the_field_that_differs ... FAILED
test keeps_windows_line_endings_that_git_made ... FAILED
test gives_up_when_git_stays_busy ... FAILED
test a_refused_commit_leaves_no_trace ... FAILED
test leaves_other_work_alone ... FAILED
test says_so_when_a_hook_changes_the_note ... FAILED
test works_beside_a_person ... FAILED
test refuses_when_git_would_change_the_note ... FAILED
test refuses_to_build_on_an_edit ... FAILED
test refuses_to_commit_in_the_middle_of_something ... FAILED
test never_overwrites_a_page ... FAILED
test refuses_to_write_over_an_edit ... FAILED
test result: FAILED. 0 passed; 17 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.30s
```

Five tests were written after the store, so they never failed against the empty one: the four inside `src/lib.rs`, and `waits_for_a_writer_before_it_turns_on_the_log`. The breaks below show that each can fail, except the message for a lock that lasts.

## Green

```text
test tests::every_query_uses_an_index ... ok
test tests::asks_for_commits_that_survive_a_power_cut ... ok
test tests::a_panic_leaves_the_store_usable ... ok
test tests::explains_a_lock_that_lasts ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test hides_what_was_not_recorded_yet ... ok
test is_empty_before_the_first_commit ... ok
test lets_one_of_many_writers_win ... ok
test adds_no_version_for_the_same_fact ... ok
test adds_versions_only_for_changed_facts ... ok
test includes_every_commit_of_that_moment ... ok
test checks_facts_that_were_only_read ... ok
test keeps_old_versions_readable ... ok
test lists_a_scope_by_whole_segments ... ok
test lists_in_pages ... ok
test refuses_a_write_without_an_expected_version ... ok
test refuses_two_writes_to_one_key ... ok
test reads_back_in_order ... ok
test refuses_an_unknown_commit ... ok
test reads_as_of_a_date ... ok
test refuses_a_commit_that_saw_an_old_version ... ok
test never_records_backwards ... ok
test returns_a_history_as_of_a_commit ... ok
test returns_every_version ... ok
test stamps_each_commit ... ok
test writes_all_or_nothing ... ok
test returns_everything_an_author_wrote ... ok
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.61s
test child_adds_25 ... ignored, started by programs_lose_no_update
test child_keeps_committing ... ignored, started by survives_a_killed_writer
test explains_a_path_that_cannot_be_used ... ok
test refuses_a_foreign_file ... ok
test a_huge_commit_number_is_unknown ... ok
test creates_private_files ... ok
test refuses_a_newer_file ... ok
test refuses_a_fact_it_could_not_read_back ... ok
test stops_when_the_file_is_upgraded ... ok
test returns_numbers_exactly ... ok
test survives_reopening ... ok
test the_file_refuses_changes_to_history ... ok
test waits_for_a_writer_before_it_turns_on_the_log ... ok
test reads_thousands_of_keys ... ok
test a_read_is_one_moment ... ok
test survives_a_killed_writer ... ok
test programs_lose_no_update ... ok
test survives_a_cut_log ... ok
test lists_like_a_plain_filter ... ok
test one_of_many_handles_wins ... ok
test result: ok. 18 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 2.43s
test speed ... ignored, a measurement, not a check
```

The tests also passed in several runs in a row, and once with six programs keeping the processor busy.

## Broken on purpose

In a copy, one at a time. 23 of 24 were caught:

- Commits: each write commits by itself; a commit starts as a reader; no waiting for locks; no retry when turning on the log; the set-up not checked again under the lock; faster and less safe commits; a panic closes the store.
- Reads: a scope reaches its neighbours; a page starts at the last key seen; no index for listing; a read that is neither one snapshot nor tied to a commit; plain number reading; the read-back skipped.
- Files: the format not checked while open; the mark not checked; tables of others ignored; the log turned on before the mark is checked; rights open to everyone.
- History: a delete trigger and an update trigger removed; replacing by id and by key allowed; dates allowed to go back.

Not caught: reading a fact back without comparing it. With exact number reading, we know of no fact that reads back differently. The comparison stays in case the contract gains such a field.

The first run of the breaks found two mistakes in the tests, which waited for ever instead of failing. It also showed that nothing tested the retry. Both are fixed.

## Speed

Release build on one Apple silicon laptop, 100,000 facts with 5 versions each, 110 MB:

| Work | Median | 99% under |
| --- | --- | --- |
| Read one fact, latest | 4.0 µs | 5.2 µs |
| Read one fact as of its first version | 4.2 µs | 13.8 µs |
| Read 1,000 facts at once | 2.6 ms | 8.5 ms |
| List 100 keys anywhere | 17 µs | 22 µs |
| List 100 keys of a scope | 16 µs | 23 µs |
| Commit one fact, safe on disk | 3.8 ms | 6.1 ms |

Loading all 500,000 versions, 1,000 a commit, took 6.3 s. The file was in the system's memory while reading.

## Not run

- Linux and Windows.
- A real power cut. Killing the program, cutting the log at 49 points and checking the settings stand in for it.
- A full disk, a read-only file, a damaged file and a network drive. Their messages are written but untested.
- Facts of many kilobytes, one key with a very long history, and files far larger than memory.
