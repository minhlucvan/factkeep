# Verification

Tasks 2.1 and 2.2a so far: the formula, the sum over many pages, and the worked-out values and checks of a kind, as pure rules.

Each task adds its own `###` below these headings.

## Red

### Values that are worked out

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

### Views

### What is wrong with a view, 3.2

The tests ran against the new types with an empty rule.

```text
$ cargo test -p factkeep-core --lib views
test result: FAILED. 4 passed; 17 failed; 0 ignored; 0 measured; 396 filtered out
```

Two of the four are older tests that share the word. The other two, `the_views_of_the_design_have_no_fault` and `odd_words_are_answered`, ask for no fault and no crash. **An empty rule passes them, so nobody saw them red.**

Later one more was seen red: a sum of something that is no number was told twice, once at the sum and once where it is shown.

### The shape, 3.1

**No red run.** The types and their three tests were written together.

### The review of the first code, 3.1 and 3.2

A reviewer read b5389162 and named six faults and some smaller ones. All were seen red against the old rules before anything was mended:

```text
$ cargo test -p factkeep-core --lib views
test result: FAILED. 19 passed; 16 failed; 0 ignored; 0 measured; 396 filtered out; finished in 67.05s
```

- 13 of the 16 are new tests. Three older ones failed because the message about `{this}` names `on` now.
- **Most of the 67 seconds was one view with 3,000 reads.** The same tests take about a second now.
- Of the new tests, four had expectations of mine that were wrong, and not the rule. Three looked for `on` in other quotes, and one said that `{this.a{b}` cannot be read, which it can.
- Found while mending, and also seen red: a property with the id `title` on the other page would have taken the place of the title there.
- **Not seen red:** `the_load_of_each_person_stands_beside_their_hours`. It asks for no fault, and was written after the mending.

## Green

### Values that are worked out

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

### Views

```text
$ cargo test -p factkeep-core -p factkeep-contract
test result: ok. 95 passed; 0 failed     (contract)
test result: ok. 417 passed; 0 failed    (core)
```

The other tests of both crates passed too, and one that was ignored before still is.

After the review of the first code:

```text
$ cargo test -p factkeep-core -p factkeep-contract
test result: ok. 95 passed; 0 failed     (contract)
test result: ok. 431 passed; 0 failed    (core)
```

Two tests came after that run, for the title of another page and for the seventh screen. With them only the tests of views ran again, `cargo test -p factkeep-core --lib views`: 37 passed, none failed.

### The rows of a view, the part of 3.3 in `core`

Red, with a rule that gives no rows for any read:

```text
$ cargo test -p factkeep-core --lib reading_tests
test result: FAILED. 1 passed; 8 failed
```

- **The one that passed was too weak.** `a_step_never_reads_another_kind_or_one_of_several` asked something of all rows, and there were none. It counts them now.
- Before that all nine failed for a mistake in the tests: their views had no `show`.
- **Three lines of the rule were broken on purpose, one at a time,** and each time one test failed: the kind of the page that a step leads to, a step to several pages, and a hidden page told as an empty value.

Green, with the rule as it was written:

```text
$ cargo test -p factkeep-core -p factkeep-contract
test result: ok. 95 passed; 0 failed     (contract)
test result: ok. 442 passed; 0 failed    (core)
```

The other tests of both crates passed too, and one that was ignored before still is.

### The sums of a view, the part of 3.3 in `core`

On top of a5c7228e. Red, against a stand-in that gives 0 for everything:

```text
$ cargo test -p factkeep-core --lib views
test result: FAILED. 46 passed; 7 failed
```

The seven are the new ones in `result_tests.rs`. The real rule passed them at its first run, so **eight lines were broken on purpose, one at a time,** and each time at least one test failed: the old value in a page counts, three spellings of one person are three groups, what was left out is not told, a part gets a sum, a part is counted by its kept rows, a hidden page is told as unclear, choices stand by their words, and a condition asks the page for a value that is worked out.

Green:

```text
$ cargo test -p factkeep-core -p factkeep-contract
test result: ok. 96 passed; 0 failed     (contract)
test result: ok. 481 passed; 0 failed    (core)
```

The other tests of both crates passed too, and one that was ignored before still is.

### Rows judged by a partial sum, 3.3 in `core`

Red, with the new word there and always empty: `test result: FAILED. 53 passed; 1 failed`, for `it_is_said_once_that_partial_sums_judged_some_rows`. Two cases came after the rule, for a sum on the open page and for a read that takes the rows of another. They were seen red by breaking the rule there, and so was that nothing is told when another condition decides.

Green: contract 96 passed, core 482 passed, none failed.

After release/0.3.0 (61258ed5) came in: contract 96 passed, core 486 passed, none failed, and so did the other tests of both crates.

### The ten screens, 1.1

- **All ten of the first design were read as TOML and asked with kinds of an invented shop.** The first time the rule found a mistake of the author: screen 4 read Customer and never used it. After that, none has a fault.
- **Six were broken on purpose,** and each answer named the right line. A program outside the repository did this, because `core` may not use `toml`. The test for it belongs to `crates/app`, in 3.3.
- **Screen 7 changed after that.** Its new form was asked as a test in `core`, and not read as TOML.
- "No fault" means that a file can be, and not that its screen shows the right thing. Nothing reads or draws yet.

## Not run

### Values that are worked out

- `cargo xtask verify` and `cargo clippy`. No other crate was built with this.
- Nothing calls these rules yet: not the ways in, the index, the rules of a kind or the app. So the scenario "Below a limit" has no test, and "Written by hand" and the checks are only shown in the core.
- How long it takes over 10,000 pages of a store. The sum of 10,000 rows alone is a part of the tests.

### Views

- `cargo xtask verify`, `cargo xtask check` and `cargo clippy`. Another session had the machine for builds.
- **"What it needs is gone" has no mark,** although the words for it are tested. That the page opens and somebody is told comes with 3.5 and 4.2.
- **The part of 3.3 in `crates/app` is written and was never compiled,** with its tests in `crates/app/tests/views.rs`. So nothing yet shows that the rights of a reader hold from the store to the rows. It reads no tasks, no journal and no facts. The test of two worlds, `nothing_in_an_answer_differs_because_of_a_page_that_is_hidden`, has not run either. **It knows no worked-out value of a kind yet,** so a view calls those unclear. The tests of core give such values by hand.
- `cargo clippy` over the rows and the sums of 3.3.
- 3.4 and all after it are not built.
