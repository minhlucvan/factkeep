# Verification

The runs are in the order of the tasks.

## Red

**1.1 and 1.2, the contract.** With the types alone and empty rules, `cargo test -p factkeep-contract --no-fail-fast`:

```text
test address::tests::a_link_means_the_page_of_its_time_when_the_address_was_given_away ... FAILED
test address::tests::an_id_is_never_a_key_and_comes_back_from_its_address ... FAILED
test address::tests::a_page_that_came_back_is_the_same_page ... FAILED
test address::tests::a_link_to_an_old_address_means_the_page_up_to_its_last_version_there ... FAILED
test address::tests::the_same_number_at_another_time_is_another_id ... FAILED
test recipe::tests::a_recipe_has_a_limit_in_characters_and_the_message_does_not_repeat_it ... FAILED
test recipe::tests::a_recipe_says_something_exact ... FAILED
test result: FAILED. 40 passed; 7 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test every_refusal_of_a_store ... FAILED
test the_store_over_a_wire ... FAILED
test result: FAILED. 5 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.51s
```

The two tests of the shapes fail because no id could be read.

**2.1, the shared tests.** The stores compile with the new fields and know no move. 24 of the 27 new tests fail, the same ones in memory, SQLite and the remote store. `cargo test -p factkeep-store-memory --no-fail-fast`:

```text
test adds_no_version_for_another_recipe ... FAILED
test changes_and_moves_at_once ... FAILED
test checks_what_was_read_at_an_old_address ... FAILED
test follows_a_link_to_a_fact_that_moved_again ... FAILED
test gives_the_same_fact_for_both_keys ... FAILED
test leads_on_from_every_old_address ... FAILED
test keeps_one_id_for_every_version ... FAILED
test lets_a_fact_go_back ... FAILED
test lets_one_of_two_movers_win ... FAILED
test moves_a_fact_without_a_version ... FAILED
test names_every_fact_before_this_one ... FAILED
test never_means_a_version_that_was_not_there ... FAILED
test never_passes_an_old_yes_to_a_new_fact ... FAILED
test reads_a_fact_by_its_id ... FAILED
test refuses_a_move_that_did_not_look ... FAILED
test refuses_a_move_to_an_address_in_use ... FAILED
test refuses_a_write_to_an_old_address ... FAILED
test refuses_to_give_a_left_address_to_an_old_fact ... FAILED
test returns_every_recipe ... FAILED
test returns_every_version_across_a_move ... FAILED
test says_that_a_fact_only_moved ... FAILED
test starts_a_new_fact_above_the_one_that_left ... FAILED
test tells_nothing_of_a_later_move ... FAILED
test works_an_id_out_from_the_log ... FAILED
test result: FAILED. 39 passed; 24 failed
```

Three passed in a store that cannot move anything. Two of them ask for a refusal or for nothing, which is right without a move too. The third, `moves_a_place_of_10000_facts`, did not look whether the old addresses are empty. It does now.

## Broken on purpose

## Green

**1.1 and 1.2.** `cargo test -p factkeep-contract`: 54 passed, 0 failed.

## Not run
