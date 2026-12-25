# Verification

## Red

Fields and calls existed, the rules did not. `cargo test --workspace --no-fail-fast`:

```text
test past::tests::a_fixed_copy_replaces_the_wrong_one_from_the_start ... FAILED
test past::tests::a_loop_appears_whole_or_not_at_all ... FAILED
test past::tests::an_unknown_public_date_is_the_recorded_date ... FAILED
test past::tests::a_published_correction_starts_on_its_own_date ... FAILED
test past::tests::being_about_the_past_does_not_show_a_fact_early ... FAILED
test past::tests::agrees_with_the_plain_way_on_random_histories ... FAILED
test past::tests::our_own_thinking_counts_from_its_recorded_date ... FAILED
test past::tests::a_fact_with_an_unknown_source_is_left_out ... FAILED
test past::tests::conclusions_wait_for_their_sources ... FAILED
test past::tests::being_about_the_future_does_not_hide_a_fact ... FAILED
test past::tests::private_facts_wait_until_they_are_public ... FAILED
test past::tests::public_facts_appear_although_recorded_later ... FAILED
test includes_every_commit_of_that_moment ... ok
test stamps_each_commit ... ok
test is_empty_before_the_first_commit ... FAILED
test hides_what_was_not_recorded_yet ... FAILED
test returns_every_version ... FAILED
test returns_a_history_as_of_a_commit ... FAILED
test reads_as_of_a_date ... FAILED
test never_records_backwards ... FAILED
```

Tests that already passed prove nothing here. The breaks below show that they can fail.

## Green

```text
test past::tests::a_fixed_copy_replaces_the_wrong_one_from_the_start ... ok
test past::tests::an_unknown_public_date_is_the_recorded_date ... ok
test past::tests::a_fact_with_an_unknown_source_is_left_out ... ok
test past::tests::a_published_correction_starts_on_its_own_date ... ok
test past::tests::being_about_the_future_does_not_hide_a_fact ... ok
test past::tests::being_about_the_past_does_not_show_a_fact_early ... ok
test past::tests::our_own_thinking_counts_from_its_recorded_date ... ok
test past::tests::conclusions_wait_for_their_sources ... ok
test past::tests::a_loop_appears_whole_or_not_at_all ... ok
test past::tests::private_facts_wait_until_they_are_public ... ok
test past::tests::public_facts_appear_although_recorded_later ... ok
test past::tests::agrees_with_the_plain_way_on_random_histories ... ok
test is_empty_before_the_first_commit ... ok
test includes_every_commit_of_that_moment ... ok
test hides_what_was_not_recorded_yet ... ok
test never_records_backwards ... ok
test reads_as_of_a_date ... ok
test returns_a_history_as_of_a_commit ... ok
test returns_every_version ... ok
test stamps_each_commit ... ok
```

## Broken on purpose

In a copy, one at a time: the public date ignored, an unknown public date always shown, our own analysis trusting its public date, sources ignored, a missing source allowed, the oldest version shown, both date boundaries made strict, the clock allowed to go back, the clock ignored, history ignoring its commit, history newest first, milliseconds rounded down, and a day counted from its start. All 14 were caught.

## Not run

- Linux and Windows, and the CI workflow: the repository has no remote yet.
- Speed on long histories. It is measured with the first store that saves to disk.
