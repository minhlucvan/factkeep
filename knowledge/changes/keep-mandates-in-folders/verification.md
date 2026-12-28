# Verification

## Part 1: the folder

### Red first

The tests of the scenarios are in `crates/team/tests/folders.rs`, `crates/team/tests/costs.rs` and `crates/cli/tests/server/mandates.rs`. The shapes in the contract changed in the same step, so the tests could not be compiled against the code from before. Their first run against the new code was red in five places, each in memory and in SQLite:

```text
test a_file_changed_since_they_looked::memory ... FAILED
test an_old_name_is_used_again::memory ... FAILED
test it_goes_away_and_comes_back::memory ... FAILED
test one_is_left_from_a_trial::memory ... FAILED
test the_words_promise_more::memory ... FAILED
test result: FAILED. 30 passed; 10 failed; 20 ignored; 0 measured; 0 filtered out
```

| Test | What it found | Mended in |
| --- | --- | --- |
| `a_file_changed_since_they_looked` | A yes to version 1 was taken although version 2 was there | `reviewing.rs`: a yes to a mandate names the newest version |
| `it_goes_away_and_comes_back` | An agent could put an approved mandate into the trash | `mandates/files.rs` and the list of what only a person does |
| `an_old_name_is_used_again` | The test itself: a page at an address that another one left is written as a new one | The test |
| `one_is_left_from_a_trial` | The test itself: no store takes a fact at `sys/mandates` any more, so it cannot be made there | The test has a store with one from before |
| `the_words_promise_more` | The test itself: without `over_people`, a price that a person settled always waits | The test |

One more was found by reading, and has its line in `it_goes_away_and_comes_back`: an agent could put a page without files over a mandate and into the trash in one step.

`cargo test -p factkeep-core -p factkeep-team`: 1,374 passed, 0 failed.

### Not done yet

- The tests of the server and of the command need a slot on this computer, so 1.5, 1.7 and 1.10 stay open until they ran. "A copy at the edge" is among them, in `edges.rs`.

### What a save costs

`cargo test --release -p factkeep-team --test costs -- --ignored --nocapture`, 1,000 saves below `shop` in memory:

| Mandates | Time before | Calls before | Time after | Calls after |
| --- | --- | --- | --- | --- |
| none | 339.956 ms | 6 | 695.764 ms | 8 |
| 1 for `shop` | 1.050 s | 9 | 1.253 s | 8 |
| 100 for `shop` | 1.996 s | 108 | 2.129 s | 8 |
| 100 for `money` | 567.868 ms | 8 | 682.214 ms | 8 |

"Calls" are calls of the store for each save. The computer was busy with other builds during the second run (load 12 to 14), so its times are not comparable to the percent. The calls are. A space without a mandate pays two calls more for each save, because a mandate can now also stand in each place above the fact, and one look goes to each. `a_save_does_not_read_the_files` holds that no file is read, and that 100 cost as many calls as one.

## Part 2: nesting

### Red first

The tests of the team, with the new shapes in place and the old rule. Each of the 13 failed in memory and in SQLite:

```text
test a_yes_to_an_inner_mandate_is_not_missed ... FAILED
test result: FAILED. 28 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s
test an_inner_one_is_taken_away::memory ... FAILED
test at_most_four_deep::memory ... FAILED
test one_is_tried_where_it_would_stand::memory ... FAILED
test tea_is_stricter::memory ... FAILED
test the_day_is_full_outside::memory ... FAILED
test the_file_of_the_inner_one_is_damaged::memory ... FAILED
test the_inner_one_is_paused::memory ... FAILED
test the_inner_one_waits_for_its_yes::memory ... FAILED
test the_last_day_of_the_inner_one_is_over::memory ... FAILED
test the_outer_one_covers_less::memory ... FAILED
test the_outer_one_is_paused::memory ... FAILED
test the_yes_to_the_inner_one_is_taken_back::memory ... FAILED
test what_both_accepted_goes_back_from_each::memory ... FAILED
test result: FAILED. 41 passed; 26 failed; 33 ignored; 0 measured; 0 filtered out; finished in 2.43s
```

The rule in the core and its tests in `crates/core/src/mandates/nested.rs` were written together, so they have no red run. `one_more_inside_never_accepts_more` puts one more mandate into 50,000 random trees.

### What else came up

`between.rs` read all files through a reader that gave the same text for each. So since part 1 the mandate in `a_decision_and_a_mandate_never_cross` could not be read, and that test proved nothing. The reader now gives the real file, and the test asks that a mandate answered about the new version.

### Rules that the plan left open

- Two inner ones beside each other that both cover a change must both say yes. If one yes were enough, a second inner one could let through what the first holds.
- An inner one that cannot be read holds all that the one around it covers, because nobody can tell what it is about.
- What several accepted together counts for each of them, and each can take it back.

`cargo test -p factkeep-contract -p factkeep-core -p factkeep-team`: 1,522 passed, 0 failed.
