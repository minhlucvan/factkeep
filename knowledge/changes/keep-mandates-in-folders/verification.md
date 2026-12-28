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
