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

### Rights from the store to the rows, 3.3 in `crates/app`, and values over time, 3.6

Both were written without a build. On release/0.4.0 (59b9fa52) they compiled at the first try. Red at the first run:

```text
$ cargo test -p factkeep-app --test views
test result: FAILED. 13 passed; 5 failed
```

All five were the ones over time, and the mistake was in the tests: their pages were only proposed, and a chart draws none of those. **It showed a real gap, too:** such a page was not even counted among those that wait, so the chart was empty without a word. A test for that was red (`left: ([], 0), right: ([], 1)`), and then the rule was mended.

All other new tests passed at first sight. So **thirty lines were broken on purpose, one at a time,** and each new test was red at least once. One break was noticed by none, because a second filter did the same as the first: it is gone. A test for what a mandate accepted came last, and was red when that rule was taken out.

Green: 22 tests in `views::over`, 18 in `crates/app/tests/views.rs`, and `cargo clippy` for core, contract and app.

`cargo xtask verify` did not run through in one piece. Format, lint, the checks and the app passed in it, and so did the tests of the package `factkeep` (858 passed). Then the disk was below its limit, so the run was stopped and the other crates were tested one after the other, with `cargo test -p`: none failed. `openspec validate --all --strict` ran by itself and passed. In the first run `boxed::an_agent_that_uses_too_much_is_stopped` never ended, while another build ran beside it. Alone and in the second run it passed.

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

- **"What it needs is gone" has no mark,** although the words for it are tested. That the page opens and somebody is told comes with 3.5 and 4.2.
- **A view reads no tasks, no journal and no facts yet,** and says so. So 3.3 stays open.
- Nothing passes in a real history yet: the doors of 3.5 have to give `ViewSight::may_open` the function that `editor::history` asks, and `was_trashed` the answer of the tree. The tests give both by hand.
- No time was measured. The limit of 2 seconds is not built, because it belongs to the doors.
- **The doors of 3.5 are a draft that was never compiled:** the shapes with their examples, and the tests in `crates/cli/tests/server/views.rs`. None was seen red. `cargo fmt` ran.
- **The first look of 4.1 draws answers that were written by hand.** `tsc` passed, and so did the 10 tests of `web/app/views`. The whole web run failed 3 of 1,102 tests the first time, none of them of views, while the computer had other work. Alone, one of the three ran past its 5 seconds. The next whole run passed all 1,102. It was looked at wide and on a phone, light and dark. Later cards, the calendar and a view in a view were looked at too, in light. The block that asks the server is `web/app/views/on-page.tsx`, tried with answers written by hand. Since then the text of a page shows it: "A view on a page" below.
- **The limit of versions was mended and never compiled.** It counted versions before anybody asked who may open them, so "more than 5,000 versions" told of hidden ones. Now it counts only what this reader may open, and in a past view nothing after its day. The new tests, in `over_tests.rs` and in `crates/app/tests/views.rs`, were not run, so none was seen red.
- **What is left of it:** if the pages that a reader may read have four times as many records as the limit allows, the view stops also for whoever may open few of them, with the same words. The lead accepted that, and `docs/limits.md` says so. Hidden sources and a hidden kind do not count there.
- **So nothing limits how many sources a "public by" view reads.** They are read before anybody knows which of them are hidden, and the rule runs over all of them once for each point. The time is not measured. The 2 seconds of the doors must end it, and that alone can still tell by its time.
- **`crates/team/tests/views.rs` is a draft too.** It asks that a page which now stands in a closed place is in no past view. Only in `crates/team` can a test close a place.
- 3.4 is not done, and nothing after 3.6 is finished.

### A view on a page, a part of 4.2

Written while no build was free, on top of the views on `release/0.4.0`.

- **Web, red first:** 5 of the new or changed tests in `shown.test.ts`, `part.test.tsx` and `adding.test.ts` failed before the code, each for what was missing. A sixth failed only because the test made its refusal wrongly, and was mended. The test in `text.test.tsx` came with its code and was not seen red. Then `tsc` found nothing and all 1,113 tests passed.
- **Size:** the first load was 192,316 bytes and is 192,449 of 200,000. What draws a view comes only with a page that has one.
- **Rust, not compiled and not run:** `shown.rs` in `core`, `editor.rs` in `review` with their tests, and the new count of versions in `core` and `app` with `over_time_no_number_of_hidden_versions_changes_anything`. Only `cargo fmt` read them. Nobody has seen these tests red.
- **Not looked at in the real app,** because the doors are not there.
- **Not there yet:** the layout of a kind, views under Company, and a way to put a view on a page from the menu of the editor.

### The doors, 3.5, and the rest of 4.2

**The Rust code of both was written without a build.** It was never compiled, and none of its tests ran, neither red nor green: `crates/cli/tests/server/views.rs`, `crates/team/tests/views.rs`, and the topic `views` of the manual. Only `cargo fmt --all` passed. `docs/openapi.json` is not written anew. So 3.5 and 4.2 stay open.

What ran is the web part. Its tests came after the code, so they were not seen red, except the one for the line under Company, which failed on a mistake in the test itself. All 1,121 web tests passed, and the type check found nothing. The pages were looked at in the frame of the real app, with answers made up for that, on a wide window and on a phone in the dark: Views under Company, a view with a change that waits, a view on top of a page of a kind, and "/" with the choice of a view. No page was ever opened from a server.

The first load grew by 228 bytes, from 192,449 to 192,677.

What came after a first reading by somebody else, also without a build of the Rust part:

- **Versions from after the day of a past view used up what it may read,** so the view stopped because of what came later. Now only what the past view shows counts. Test: `over_time_no_number_of_later_versions_changes_a_past_view`. It did not run.
- **A view on a page kept its last answer after a refusal,** and showed it again at the next turn of a setting. Seen red: `expected { title: 'What to order', …(2) } to be undefined`. Now a refusal takes it away at once, also on the page of the view, and a server that is only away or busy takes nothing.
- **Storing at the address of a closed view answered that it had moved,** with its version. Now it answers as if there were none. Test: `a_closed_view_is_none_at_each_door`. It did not run.
- **A closed view inside a view** has a test too, `a_closed_view_inside_a_view_is_none`. It did not run.

- **A closed view hid one that had left its address.** The old address led nowhere, and so told that something came there. Now only what this reader may open counts, also within a view. Found by checker by reading. Test: `a_closed_view_does_not_stand_before_one_that_left`. It did not run.

- **What checker's attacks found on 2d20e63b,** all red there, in `attack-views-red-on-2d20e63b-app.txt` and `-team.txt` of the shared notes:
  - A hidden version told by the gap whether it was in the trash or only proposed, and a hidden version of a kind which properties and which unit it had. Now nothing goes by what a hidden version says. Tests: `a_gap_is_the_same_whatever_the_hidden_version_was`, `a_hidden_version_of_a_kind_does_not_tell_its_unit`.
  - A page of which nothing can be opened left a row with its title. Now it leaves nothing. Test: `a_page_of_which_nothing_can_be_opened_has_no_gap_either`. `a_condition_does_not_tell_a_value_that_the_history_hides` expected a gap for such a page, so its page now has one open version too.
  - In a view of what was public, a hidden page took the address from one that the reader may read. Test: `a_closed_fact_takes_no_address_and_its_date_still_counts`.
  - A yes to a new view went to the one that had left its address, if nobody had looked since. Approving, switching, the view on top and the views in need now look at the newest first.
  - Two of our own tests were set up wrong and never got to what they test.

**These mends were not compiled and no test of them ran** when they were written.

**No test holds the list of links of a page against a closed view.** The server cannot close a place yet: `Caller::may_see` says yes to everything. At the doors only a draft can be out of sight, and `a_view_that_somebody_may_not_see_is_none_at_each_door` holds that. Whoever brings closed places to the server writes the test for the links.

### 4.3, the first screen: asking for a new view

"New view" on the page of all views, the row while an agent makes it, and the page at its address. Tried in a browser with answers that were made up, light, dark and on a phone. No agent made a view yet. **An agent that has no name of its own for its window could not hand in a view with its claim,** because the window was not read from `held`. So whoever asked would not have seen the draft. It is mended, and `whoever_asked_an_agent_for_a_view_sees_its_draft` holds it. Neither was compiled.

Asking from "/" and saying what to change come after the first screen is accepted.

What 200 views cost is not measured yet: `what_many_views_cost` does it.

### Task 2.2b

Red first, the new tests of `factkeep-app` on the `kinds.rs` of `release/0.3.0`:

```text
a_kind_is_stored_only_as_its_formulas_say        FAILED  (it took a formula that cannot be)
a_check_counts_after_a_yes_and_for_what_is_new   FAILED  (it took a page that breaks a check)
test result: FAILED. 8 passed; 2 failed
```

- `nobody_writes_a_worked_out_value` was green there already: task 2.2a holds it.
- `a_check_has_a_yes_of_its_own` was not seen red as a whole, because the old code has no `approve_check`. Its part about a kind that moves fails if `yes_along` is switched off.
- `a_kind_that_was_wrong_before_can_still_be_changed` in the core was written together with its code, so it was never seen red.
- Task 2.2b2 went in alone, as a fault of 0.2: see `let-a-kind-act`.

### A yes that belongs to another kind

The new test of `factkeep-app` ran on `kinds.rs` and `lib.rs` of commit 1d894a81. It stopped at the first part, a kind that moved without a server. With that line out, it stopped at the second:

```text
a_yes_belongs_to_the_kind_that_had_it   FAILED  (kinds.rs:236: the check of the moved kind no longer refused)
a_yes_belongs_to_the_kind_that_had_it   FAILED  (kinds.rs:248: the other one still has its yes)
```

Both are green now, with all 11 tests of that file.

### Task 2.2c

The three new server tests ran on the server and the shapes of 1d894a81: 0 passed, 3 failed, each with 400, because nobody knew the actions.

The first run with the actions found a fault in the core. `Sown * 2` was refused with "this is a day" and did not name Sown, although the scenario "A formula that cannot be" says that the answer names the place. Red first: `what_cannot_be_says_why` with `Next visit * 2`.

### Tasks 2.2d and 2.2e

**A promise changed: "What a formula stands on changes".** It said that a rule and a check both stop until the next yes. Now the rule stops, and the check goes on with the formula that was approved. It is stronger for the check and the same for the rule. Three scenarios are new: "A check that is changed after its yes", "Somebody without the right takes a check away", "What a check asks is gone".

Red first, the new tests on the code of 2.2c:

```text
a_check_counts_after_a_yes_and_for_what_is_new   FAILED  (a page that breaks the approved check was taken)
computed::a_check_counts_after_a_yes             FAILED  (left: Null, right: the approved one that goes on)
```

- Two rules were shown by switching them off: without `checks_stay` a person who only may write took the check away, and without `rests` the kind said nothing.
- The line on the page has a test of its words, red first. **Nobody has looked at it in a browser.**
- A move of the kind out of Kinds was refused before for whoever may not approve. The test now holds that too.

The suites on ff983108, with 2.2c, 2.2d and 2.2e together:

| Crate | Passed | Failed | Ignored |
| --- | --- | --- | --- |
| core | 524 | 0 | 1 |
| app | 170 | 0 | 4 |
| review | 124 | 0 | 0 |
| sync | 114 | 0 | 0 |
| team | 1723 | 0 | 807 |
| server | 146 | 1 | 1 |
| `factkeep`, `--test server` | 789 | 1 | 193 |

Both failures say that `docs/openapi.json` is not what the server does. It is written anew at the join. `cargo clippy --all-targets` of these crates without sync, and `cargo xtask check`, found nothing. `cargo xtask verify` did not run, and neither did the tests that are ignored, such as those over a vault.

### Task 2.3a

**No server test can show two readers in 0.3.** `Caller::may_see` answers yes to everything, because folder rights come with the one tree. So the tests for two readers, for two worlds and for a right that is taken away run on the function itself, `worked_values`, with only the pages that each reader may read. The test over the server is task 5.4b of `keep-one-tree`, before the first closed page.

Nothing is kept between two questions, so no copy can reach another reader.

What these tests do not show: the function is only given the pages that a reader may read, so the test of two worlds would hold for any function that keeps nothing. That the server leaves the others out is the work of `Known::seen`, which `Kinds::of` asks before anything else. Only task 5.4b can show both together. A page has no unit of its own, because the unit belongs to the property, so no hidden page can bring another one.

Red first:

```text
$ cargo test -p factkeep-core --lib formula::pages        # with a stand-in that finds no value
test result: FAILED. 2 passed; 3 failed
$ cargo test -p factkeep --test server computed::         # with a server that tells no value
the_values_stand_on_the_page_and_in_the_table   left: Null   right: {"left_out": [...], "unit": "g", "value": "100"}
test result: FAILED. 3 passed; 1 failed
$ pnpm --dir web exec vitest run app/kinds app/page/kind.test.tsx
Tests  2 failed | 21 passed
```

What it costs, with `cargo test --release -p factkeep --test server worked_out_among -- --ignored --nocapture`: 10,000 batches lead to 100 seeds, and the kind of the seeds has a sum of all batches and a formula. It is the middle of 9 answers over HTTP, in ms.

| | Open a seed | Table of 100 seeds | Save a seed |
| --- | --- | --- | --- |
| Without worked-out values | 1 | 2 | 4 |
| With a sum and a formula, first try | 58 | 59 | 3 |
| With a sum and a formula, now | 21 | 23 | 3 |
| And three approved checks, now | 21 | 22 | 3 |
| And 1,000 more versions of the kind, first try | 58 | 59 | 27 |
| And 1,000 more versions of the kind, now | 21 | 23 | 13 |

- The first try asked for each page anew what its kind means and read each link as a whole text. Now it remembers both, for this one answer only.
- A save read the history of the kind twice, and then once more for each check. Now it reads it once. It still grows with the history, by about 1 ms for 100 versions.
- A page or a table of a kind without worked-out values does not pay for this: it only looks whether a kind has one.

The suites with 2.3a: core 529 passed, app 170, review 124, sync 114, team 1723, server 146 and `--test server` 790. One test of the server and one of `--test server` failed: `it_is_the_stored_one` and `a_program_without_a_key_reads_it`. Both say that `docs/openapi.json` is not what the server does, and it is written anew at the join. All 927 web tests, the type check, clippy of these crates without sync with `--all-targets`, and `cargo xtask check` found nothing. `cargo xtask verify` and the walks in a browser did not run, and nobody has looked at these values in a browser yet.

### How worked-out values look, after 2.3a

The pictures showed what no test caught: a value broke before its unit, the explanation stood beside it, a cell had no room on the right, and a typed number had no unit. A walk now measures all of it in the browser, at 1200 and at 375 px. Red first, on the old app:

```text
walk::kinds::what_is_worked_out_has_its_room_on_a_page_and_in_a_table
"150.5 g" on 2 lines, the explanation beside it
$ pnpm --dir web exec vitest run
Tests  4 failed
```

The test that sorts and filters a table by a worked-out value was never red. It worked already, and only the test was missing.

### Task 2.3c

Red first:

```text
$ cargo test -p factkeep --test server computed::a_check_waits
assertion `left == right` failed: []   left: 0   right: 1
$ pnpm --dir web exec vitest run app/today app/kinds
Tests  3 failed | 60 passed
```

- **Nothing in Today says yes to a check.** Its line leads to the page of the kind, and the button there approves exactly the version that a person sees. Before, that page had no button for a check at all.
- **One line for each kind.** If two people wrote the checks, it names nobody.
- **Put aside, it stays aside** when something else of the kind changes, and comes back when a check does.
- **A check that nobody approved can be taken away there too,** with a way back. One that was approved and then changed has no such button, because it would end the approved one: a person puts it aside, or changes it back over the actions.
- A waiting check can always be worked out, because nobody can take away a property that it asks. The server test holds that too.


What Today costs, with the same measure as for 2.3a, in ms: 2 before, 3 with three approved checks, and 25 after 1,000 more versions of the kind. It reads the history of each kind that has a check, so it grows with that history, and a space without checks does not pay for it.

The suites with 2.3c: core 529 passed, app 170, review 124, sync 114, team 1723, server 147 and `--test server` 793, and none failed. For this run `docs/openapi.json` was written anew. The change does not hold that file, so without the join two tests fail on it. All 929 web tests, the type check, clippy with `--all-targets`, and `cargo xtask check` found nothing.

Walks in the browser: all 8 of `walk::kinds`, 10 of `walk::folder` and 18 of `walk::mandates` passed. Of `walk::day` 9 passed and 1 failed: in `what_one_types_at_once_is_the_title_and_then_the_text` the words " all" went to a line of their own. Alone it then passed 10 times of 10, so it fails only sometimes. The cause is not known. `cargo xtask verify` and the other walks did not run.

### Task 2.3b

Red first, with a rule that waits for a sum and the code of before:

```text
$ cargo test -p factkeep-team --test kind_rules worked
worked::a_sum_falls_below_a_limit   KindsActed { made: [], stopped: [], quiet: {} }
worked::one_change_moves_many_sums   left: (0, 0)   right: (100, 1)
worked::a_worked_out_day_comes   left: []   right: [(people/tom, varieties/krim)]
test result: FAILED. 2 passed; 16 failed
```

The two that passed hold that a right that comes or goes wakes nothing. Before this change nothing woke a rule, so they could not fail. With a fault put in on purpose, each of these fails:

| Fault | Fails |
| --- | --- |
| Every page counts, whatever the approver may read | `pages_that_the_approver_may_not_read`, `a_right_comes_and_goes` |
| The work on the task of a rule wakes rules | `the_work_on_the_task_of_a_rule` |
| A move counts as the work of whoever wrote the page | `the_work_on_the_task_of_a_rule` |
| All commits of a look are one step | three tests |

Over the server, `a_rule_goes_by_what_the_page_shows` holds the rule against the number on the page: with a link by address, by title, and by the address that a page left. The two work it out in different places, so this is the guard against a difference.

What it costs, with 10,000 pages that lead to 100, over SQLite. A look runs beside the saves, once a second at most and only after a write:

| | Time |
| --- | --- |
| Save a seed over HTTP, without such a rule | 3 ms |
| Save a seed over HTTP, with one | 4 ms |
| The first look after a start | 210 ms |
| A look after one change, without the commit itself | 42 ms |
| A look after a change that no value depends on, with its commit | 0.2 ms |
| A look after 40 commits at once | 370 ms |

They come from `cargo test --release -p factkeep-team --test kind_rules what_a_look_costs -- --ignored --nocapture` and from the measure named under 2.3a. A space without such a rule reads and keeps nothing more than before.

The suites: core 529 passed, app 170, review 124, sync 114, team 1743, server 147 and `--test server` 794, and none failed. The new tests also passed over a vault. Clippy with `--all-targets` and `cargo xtask check` found nothing. `cargo xtask verify` did not run.

Not built: a mandate that uses a worked-out value. The requirement names it, and no task does.

### Tasks 3.7, 4.4 and 5.3: only for me, the walk, and 10,000 pages

**Red first**, before the code of a desk or of `only_for_me` existed. The team tests named the scenario of the change
spec and failed because a change only for one person was still an ordinary draft for all:

```text
$ cargo test -p factkeep-team --test views
test result: FAILED. 17 passed; 12 failed; 12 ignored
Conflict([Moved { key: Key("views/notes"), saw: None, now: Some(Version(1)) }])
```

The server and web tests were written before the code too, and were green as soon as the code was in; their red run was
not kept separately. What was built:

- **A desk, under `sys/desks/people/NAME/views/<view>`.** The changed file is a folder page there with `view.toml` and
  `README.md`, and its `rests_on` names the for-all view and the version from which it came (`Fact::came_from`).
- **A view only for me is resolved only for its owner's live read.** `for_all`, a waiting version and past views take
  the one for all. Views in other views, a try, a kind's layout, views in need, the guide and files never take it.
- **No other door tells of it.** `is_desk`/`own_desk` keep it out of `opens`, `view_ground`, the raw read store, the
  page API and page history, `changed`, search, the list and the guide; its `view.save` is refused to agents, who make
  drafts for all as before. The tests compare every door with a view that never was.
- **"Yours" and a way to the one for all** stand in the list and in `View`, on a page, on a kind and on its own page.
  The notice `all_changed` appears when the approved for-all version differs from the base; "Take it" and "Keep mine"
  are `view.save` with `only_for_me` and the personal `saw`, so one shows the new one and the other keeps theirs and
  records the newer base. A personal-only view is not put on top of a kind or offered in "add a view", because that
  would name it to others.
- **A person says "Only for me" where the view or its draft stands.** Whoever may write sees "Only for me": in the
  box that says a draft waits, or beside the view's title when the approved version stands there. It keeps the file of
  the version on screen — a waiting draft or the approved one — with `view.save` and `only_for_me`, and no `saw`,
  because their copy is new. A read-only person is not offered it, and somebody who already has their own copy sees
  "Yours" and "Look at the one for all" instead. It is offered wherever the view stands — its own page, a draft that
  waits, or a block on a page. The web test checks the request and the control for a waiting draft, an approved view,
  a block on a page, a read-only person and an owner.
- **\"Mine is off when the view for all is off.\"** The switch is read from the for-all view; the owner's answer is off
  with their own title. A personal copy created when no for-all view existed gets no `all_changed` when one appears.

What ran after `cargo fmt --all`, each test set from this worktree's sources:

```text
$ cargo test -p factkeep-app --test views
test result: ok. 47 passed; 0 failed

$ cargo test -p factkeep-core views
test result: ok. 86 passed; 0 failed (and `folder` 1 passed)

$ cargo test -p factkeep-team --test views
test result: ok. 29 passed; 0 failed; 12 ignored (the vault runs)

$ cargo test -p factkeep --test server views::
test result: ok. 28 passed; 0 failed; 1 ignored (the walk)

$ pnpm --dir web test views
Test Files 7 passed (7), Tests 47 passed (47)

$ pnpm --dir web types
tsc --noEmit (no output)

$ cargo test -p factkeep --test server walk::views -- --ignored --test-threads=1
test walk::views::a_person_asks_an_agent_makes_and_another_sees_it ... ok
test result: ok. 1 passed; 0 failed
```

The walk goes through the real window: Ana asks for a view in "New view", `agents/writer` claims the task and saves the
draft with `held`, the page says "waits for your yes", Ana presses Approve, Ben signs in and sees the view, Ana keeps one
only for herself with "Yours" and "Look at the one for all", and Ben's list and page show neither her own nor a view that
only she made.

**10,000 pages, target 300 ms.** The test is `views_large`; it measures a view of 10,000 Seeds that counts, sums and
shows the first 20 rows over HTTP, after one warm answer, median of nine. Release (the shipped program):

```text
$ cargo test --release -p factkeep --test server views_large -- --ignored --nocapture
10,000 pages: first answer 195 ms; then 195 ms, median of 9 (198 ms at worst)
test views_large::views_large ... ok
```

The unoptimized build does not meet it: median 1447 ms (first 1619 ms, worst 1653 ms), so the same test without
`--release` fails its 300 ms assertion, and on an earlier cold run the server's two-second patience answered 503. The
threshold was not raised and the measurement was not changed to look only at a warm cache.

`cargo xtask openapi` rewrote `docs/openapi.json` for the new shape fields, and `cargo xtask app` rebuilt
`crates/review/built`. `cargo xtask check` passed while it ran this worktree's own xtask. Not run here: `cargo xtask
verify` (the lead runs it on the merged tree), the vault variants of the new team tests, and walks other than
`walk::views`.

## Addendum, 31 December 2026: only for me with a view in HTML

A personal copy on a desk holds only `view.toml` and `README.md` (`crates/team/src/viewing.rs`, `save_only_view`).
Its HTML look is opened from the view for all at the personal page's version number, so it can be missing or a
different for-all version, and the personal reads and `may_reach` do not reach the HTML frame. This intersection was
not built or tested with this change. It is documented as a known limit in `docs/views.md`, `docs/limits.md` and
`docs/trusted-html.md`; **the owner accepted it as a documented limit for 0.4 on 31 December 2026.** The views spec
now has a scenario for it, and the demo space keeps a plain `views/low-list` copy only for Ana while the trusted HTML
view `views/seed-map` is for all; see `knowledge/changes/run-html-you-trust/verification.md`.
