# Verification

Tasks 2.1 and 2.2a so far: the formula, the sum over many pages, and the worked-out values and checks of a kind, as pure rules.

## Red

The tests were written first and ran against stand-ins that take every formula and give nothing. `cargo test -p factkeep-core --lib formula`:

```text
test formula::tests::a_formula_goes_on_after_a_new_name ... FAILED
test formula::tests::any_reckoning_is_exact ... FAILED
test formula::tests::five_companies ... FAILED
test formula::tests::numbers_are_exact ... FAILED
test formula::tests::the_longest_formulas_end ... FAILED
test formula::tests::a_formula_is_worked_out ... FAILED
test formula::tests::days_and_times_are_reckoned_with ... FAILED
test formula::tests::the_last_day_of_many_is_found_and_days_are_not_added ... FAILED
test formula::tests::a_circle_is_refused_and_named ... FAILED
test formula::tests::the_values_of_many_pages_become_one ... FAILED
test formula::tests::units_are_never_mixed ... FAILED
test formula::tests::what_cannot_be_says_why ... FAILED
test formula::tests::what_is_missing_is_never_zero ... FAILED
test formula::tests::any_words_end_in_an_answer ... FAILED
60000 were formulas
test result: FAILED. 1 passed; 14 failed; 0 ignored; 0 measured; 397 filtered out; finished in 0.05s
```

### What a second reader found, 2.1

The tests ran against the formula of commit 9fa16574:

```text
test formula::tests::a_value_that_cannot_be_read_is_not_a_missing_one ... FAILED
test formula::tests::a_time_with_its_zone_is_read ... FAILED
test formula::tests::percent_is_no_weight ... FAILED
test formula::tests::whoever_asks_never_approves_for_themselves ... FAILED
test formula::tests::an_average_margin_over_ten_thousand_sales ... FAILED
test result: FAILED. 15 passed; 5 failed; 0 ignored; 0 measured; 397 filtered out; finished in 0.39s
```

### The values and checks of a kind, 2.2a

The tests of the core ran against empty functions, `cargo test -p factkeep-core --lib`:

```text
test fitting::tests::a_check_is_asked_of_what_a_write_brings ... FAILED
test fitting::tests::a_time_that_nobody_can_read_does_not_fit ... FAILED
test fitting::tests::nobody_writes_what_is_worked_out ... FAILED
test formula::kinds::tests::a_check_asks_only_its_own_page ... FAILED
test formula::kinds::tests::a_circle_is_found_also_through_other_pages ... FAILED
test formula::kinds::tests::a_kind_is_stored_with_ids_kinds_and_units ... FAILED
test formula::kinds::tests::what_a_kind_cannot_have_says_which_and_why ... FAILED
test formula::kinds::tests::what_another_kind_adds_up_stays_as_it_is_read_there ... FAILED
test page_kinds::tests::a_yes_ends_when_what_is_worked_out_means_something_else ... FAILED
test result: FAILED. 420 passed; 9 failed; 0 ignored; 0 measured; 0 filtered out; finished in 28.53s
```

The shapes in the contract were written before their test, so `what_is_worked_out_needs_the_fourth_format` was never seen red. The test of an unknown newer format took 4 as its example. That one is known now, so it takes 5.

## Green

`cargo test -p factkeep-core`, the tests of the formula and the line of the crate:

```text
test formula::tests::a_circle_is_refused_and_named ... ok
test formula::tests::a_formula_goes_on_after_a_new_name ... ok
test formula::tests::a_formula_is_worked_out ... ok
test formula::tests::any_reckoning_is_exact ... ok
test formula::tests::days_and_times_are_reckoned_with ... ok
test formula::tests::five_companies ... ok
test formula::tests::numbers_are_exact ... ok
test formula::tests::the_last_day_of_many_is_found_and_days_are_not_added ... ok
test formula::tests::the_longest_formulas_end ... ok
test formula::tests::the_values_of_many_pages_become_one ... ok
test formula::tests::units_are_never_mixed ... ok
test formula::tests::what_cannot_be_says_why ... ok
test formula::tests::what_is_missing_is_never_zero ... ok
test formula::tests::any_words_end_in_an_answer ... ok
test result: ok. 412 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 15.43s
```

`cargo test -p factkeep-contract`, the first line:

```text
test result: ok. 92 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

One line of the tests was wrong and not the rule: it added g and a number of pieces, which is refused.

### After 2.2a

`cargo test -p factkeep-core` and `cargo test -p factkeep-contract`, the first line of each:

```text
test result: ok. 429 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 20.86s
test result: ok. 93 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
```

### Sums of sums

`a_sum_adds_up_sums_of_sums_and_refuses_a_circle_through_them` was green at once, because the rule was there before it. With the search for circles through other kinds switched off, it failed, and so did `a_circle_is_found_also_through_other_pages`. Switched on again, all 430 tests of `cargo test -p factkeep-core --lib` and the other tests of that crate passed.

## Not run

- `cargo xtask verify` and `cargo clippy`. No other crate was built with this.
- Nothing calls these rules yet: not the ways in, the index, the rules of a kind or the app. So the scenario "Below a limit" has no test, and "Written by hand" and the checks are only shown in the core.
- How long it takes over 10,000 pages of a store. The sum of 10,000 rows alone is a part of the tests.

### Task 2.2b is a draft

- **`factkeep-app`, `factkeep-team`, `factkeep-review` and `factkeep-server` were not compiled with it,** and their new tests never ran, neither red nor green. When there is a slot, run the new tests first against the code of before, and keep that output here.
- Its small part in the core and the contract was compiled: 431 and 93 unit tests passed. The core test `a_kind_that_was_wrong_before_can_still_be_changed` was written together with its code, so it was never seen red.
- **A kind gets another address: written as a test and never run.** From reading, `act_for_kinds` finds the marks at the old address, `Team::kind` finds no kind there, and the rule does nothing without a word. `a_yes_goes_along_with_its_kind` in `crates/team/tests/kind_rules.rs` asks only what 0.2.0 has too, so it can run there. `a_new_kind_at_an_old_address_has_no_yes` should be green before and after the repair.
