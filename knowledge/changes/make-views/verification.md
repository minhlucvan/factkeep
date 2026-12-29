# Verification

Only task 2.1 so far: the formula and the sum over many pages, as a pure rule.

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

## Not run

- `cargo xtask verify` and `cargo clippy`: another session has the machine for large builds. So no other crate was built with this.
- Nothing calls the formula yet: not the kinds, the ways in, the index, the rules or the app. So the scenarios "Written by hand" and "Below a limit" have no test.
- How long it takes over 10,000 pages.
