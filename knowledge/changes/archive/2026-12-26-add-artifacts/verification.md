# Verification

On 26 December 2026 a work was renamed to an artifact, and `_work` to `_artifact`. The runs below are from before that and keep the old names, unless they say otherwise.

## Red

The shapes existed and the rules were stubs. `cargo test -p factkeep-core`:

```text
test review::tests::an_approved_proposal_is_not_waiting ... FAILED
test work::blocks::tests::a_table_knows_its_heading ... FAILED
test work::blocks::tests::markup_and_bad_links_are_plain_words ... FAILED
test work::blocks::tests::marks_point_into_the_text ... FAILED
test work::blocks::tests::reads_the_parts_of_a_document ... FAILED
test work::blocks::tests::reads_nested_lists ... FAILED
test work::blocks::tests::tables_and_data_are_one_table ... FAILED
test work::chart::tests::a_chart_reads_the_table_above_it ... FAILED
test work::chart::tests::a_chart_that_cannot_be_drawn_is_shown_as_text ... FAILED
test work::places::tests::a_cell_is_found_by_its_names ... FAILED
test work::chart::tests::numbers_are_read_as_people_write_them ... FAILED
test work::places::tests::a_heading_settles_a_tie ... FAILED
test work::places::tests::a_sound_citation_has_no_problem ... FAILED
test work::places::tests::an_element_is_found_by_its_id ... FAILED
test work::places::tests::the_text_beside_it_tells_equal_words_apart ... FAILED
test work::places::tests::broken_citations_are_reported ... FAILED
test work::places::tests::words_are_found_after_they_move ... FAILED
test work::standing::tests::a_new_version_waits_again ... FAILED
test work::standing::tests::a_decision_must_be_a_decision_about_this_fact ... FAILED
test work::standing::tests::an_approval_counts_for_its_version ... FAILED
test work::standing::tests::an_untrusted_decision_is_ignored ... FAILED
```

Six new tests passed against the stubs. Two follow from rules that already existed, `a_work_is_stale_like_any_fact` and `a_moved_source_reaches_the_approval`, and so does `agents_find_open_reviews_in_the_list`: the design rests on that. `changed_words_are_lost` and `equal_row_names_are_never_guessed` expect "lost", which a stub also says. The breaks below show that each can fail.

The shapes in the contract are read by serde, so their tests passed as soon as the types existed.

## Green

```text
test review::tests::an_approved_proposal_is_not_waiting ... ok
test work::blocks::tests::a_table_knows_its_heading ... ok
test work::blocks::tests::markup_and_bad_links_are_plain_words ... ok
test work::blocks::tests::marks_point_into_the_text ... ok
test work::blocks::tests::reads_the_parts_of_a_document ... ok
test work::blocks::tests::reads_nested_lists ... ok
test work::blocks::tests::tables_and_data_are_one_table ... ok
test work::chart::tests::a_chart_reads_the_table_above_it ... ok
test work::chart::tests::a_chart_that_cannot_be_drawn_is_shown_as_text ... ok
test work::places::tests::a_cell_is_found_by_its_names ... ok
test work::chart::tests::numbers_are_read_as_people_write_them ... ok
test work::places::tests::a_heading_settles_a_tie ... ok
test work::places::tests::a_sound_citation_has_no_problem ... ok
test work::places::tests::an_element_is_found_by_its_id ... ok
test work::places::tests::the_text_beside_it_tells_equal_words_apart ... ok
test work::places::tests::broken_citations_are_reported ... ok
test work::places::tests::words_are_found_after_they_move ... ok
test work::standing::tests::a_new_version_waits_again ... ok
test work::standing::tests::a_decision_must_be_a_decision_about_this_fact ... ok
test work::standing::tests::an_approval_counts_for_its_version ... ok
test work::standing::tests::an_untrusted_decision_is_ignored ... ok
```

## Broken on purpose

In a copy, one at a time: text beside ignored; heading always required; any link kept; trust ignored; approval of any version hides a proposal; short words found alone; heading ignored; HTML dropped from tables; old decision counts; refusal hides a proposal; first of several taken; lost place not reported; chart problem hidden; ignored decisions not counted; settled comment listed; first cell of several taken; missing source not reported; odd commas accepted; comment taken as decision; staleness does not travel. All 20 were caught.

Later, with the rules for words that are not shown and for texts that grow, 9 more: one word covers for two; table cells or link addresses not counted as shown; words of a fence ignored; path left out of the weight; a long heading names tables; any number of charts or points; an id inside another name. Three were missed at first and have a test now. All are caught.

## Not run

- The trial that measured 58% and 91% was not repeated here. Its numbers come from the task.
- Linux and Windows.

## Folders, 26 December 2026

Red, with a rule that accepts every path, `cargo test -p factkeep-contract`:

```text
test artifact::tests::a_folder_with_a_bad_path_or_hash_is_refused ... FAILED
test path::tests::a_path_stays_inside_and_can_be_written_everywhere ... FAILED
test path::tests::two_paths_that_one_computer_takes_for_one_are_refused ... FAILED
test result: FAILED. 10 passed; 3 failed
```

Afterwards all pass. Not covered: two names that write the same accent in two ways are one file on a Mac.
