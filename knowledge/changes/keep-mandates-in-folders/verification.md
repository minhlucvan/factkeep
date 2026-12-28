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

## Part 3: who hands one in (3.1 to 3.3)

### Red first

`cargo test -p factkeep-team --test handing_in`, with the new fields in place and nothing that fills them:

```text
test a_plugin_with_a_broken_mandate::memory ... FAILED
test the_name_is_taken_by_one_that_waits::memory ... FAILED
test a_plugin_brings_two::memory ... FAILED
test an_agent_had_several_sentences::memory ... FAILED
test a_plugin_brings_a_name_that_is_taken::memory ... FAILED
test the_plugin_is_gone::memory ... FAILED
test the_plugin_gets_a_new_version::memory ... FAILED
test the_name_is_taken_by_one_that_waits::sqlite ... FAILED
test a_plugin_with_a_broken_mandate::sqlite ... FAILED
test a_plugin_brings_two::sqlite ... FAILED
test the_plugin_gets_a_new_version::sqlite ... FAILED
test the_plugin_is_gone::sqlite ... FAILED
test a_plugin_brings_a_name_that_is_taken::sqlite ... FAILED
test an_agent_had_several_sentences::sqlite ... FAILED
thread 'a_plugin_with_a_broken_mandate::memory' panicked at crates/team/tests/handing_in.rs:157:97:
called `Result::unwrap_err()` on an `Ok` value: 1
thread 'the_name_is_taken_by_one_that_waits::memory' panicked at crates/team/tests/handing_in.rs:200:9:
assertion `left == right` failed
  left: ("conflict", None)
 right: ("name_taken", Some(Dependency { key: Key("shop/mandates/stock"), version: Version(1), id: None }))
thread 'a_plugin_brings_two::memory' panicked at crates/team/tests/handing_in.rs:91:5:
  left: []
 right: [Dependency { key: Key("shop/mandates/stock"), version: Version(1), id: None }, Dependency { key: Key("shop/mandates/tea-prices"), version: Version(1), id: None }]
thread 'an_agent_had_several_sentences::memory' panicked at crates/team/tests/handing_in.rs:175:5:
thread 'a_plugin_brings_a_name_that_is_taken::memory' panicked at crates/team/tests/handing_in.rs:149:57:
called `Result::unwrap_err()` on an `Ok` value: Decided { at: Dependency { key: Key("sys/reviews/shop/plugins/feeds/decision"), version: Version(1), id: None }, opened: [], begun: [], opened_tasks: [], begun_tasks: [], stands: None, mandates: [] }
thread 'the_plugin_is_gone::memory' panicked at crates/team/tests/handing_in.rs:137:40:
called `Result::unwrap()` on an `Err` value: NotFound(Key("shop/mandates/tea-prices"))
thread 'the_plugin_gets_a_new_version::memory' panicked at crates/team/tests/handing_in.rs:110:40:
thread 'the_name_is_taken_by_one_that_waits::sqlite' panicked at crates/team/tests/handing_in.rs:200:9:
thread 'a_plugin_with_a_broken_mandate::sqlite' panicked at crates/team/tests/handing_in.rs:157:97:
thread 'a_plugin_brings_two::sqlite' panicked at crates/team/tests/handing_in.rs:91:5:
thread 'the_plugin_gets_a_new_version::sqlite' panicked at crates/team/tests/handing_in.rs:110:40:
thread 'the_plugin_is_gone::sqlite' panicked at crates/team/tests/handing_in.rs:137:40:
thread 'a_plugin_brings_a_name_that_is_taken::sqlite' panicked at crates/team/tests/handing_in.rs:149:57:
thread 'an_agent_had_several_sentences::sqlite' panicked at crates/team/tests/handing_in.rs:175:5:
test result: FAILED. 0 passed; 14 failed; 7 ignored; 0 measured; 0 filtered out; finished in 0.23s
```

Four more tests in the same file came after the code, for what I met while writing it: a mandate of a plugin that a person moved, an agent that says a plugin brought its mandate, a task that needs a yes, and a task from before with the old words. They have no red run.

### Rules that the plan left open

- **A plugin leaves alone what did not change.** If a mandate is as the plugin brought it last, a new yes to the plugin hands in nothing, also if a person changed or refused that mandate since.
- **One that a person moved** to another `mandates` gets its new version there. One that a person put away, out of every `mandates`, gets none.
- **If one name is taken,** the whole yes to the plugin is refused, and nothing is written.
- **Only a version that no agent wrote** can say that it came with a plugin.
- **A mandate is never a draft,** also from an agent on trial or for a task that needs a yes. It waits where it stands, so one yes is enough.
- **A write without the version that its author saw** is refused at a taken name, as a push is.

### Not done here

- Who may not see the mandate that has the name should get an address with a random ending. That needs the walls, so it waits with 3.4.
- `mandate suggest` answers with the address in `mandate`. A push over HTTP or MCP answers with it in `written`, as for all else.

### Runs

`cargo test -p factkeep-contract -p factkeep-core -p factkeep-team`: 1,535 passed, 1 failed. The one was `over_a_file` in `random.rs`: "too little happened: 360 claims, 39 finished, 0 writes in a scope". That test asks that chance gave at least one such write. It passed in three runs after that, with nothing changed.

`cargo test -p factkeep-app -p factkeep-review -p factkeep-mcp -p factkeep-store-remote -p factkeep-contract`: 461 passed, 0 failed. Clippy on the whole workspace and `cargo xtask check` found nothing. `cargo test -p factkeep` did not run, so 3.1 and 3.3 stay open.

## Part 4: the page

Code and tests were written together, so this part has no red run. The spec for `trust-page` came before the code of the page.

- `change_mandate` in the team changes the file where the property stands, so remarks stay. It takes the version that the person saw. The new version waits, also when a person who may approve made it.
- The page sends nothing before "Save". While something is not saved, nobody can say yes to that version.
- A try now says where the mandate stands. Without that, an inner one was tried as if nothing stood around it.
- Sentences changed as the review of the look asked, also three that the core writes and one test that quoted the old end.

### Runs

`cargo test -p factkeep-contract -p factkeep-core -p factkeep-team`: 1,547 passed, 1 failed. The one quoted the old sentence. With the quote mended, `cargo test -p factkeep-core --lib -p factkeep-app`: 330 passed, 0 failed.

`vitest run app client design`: 214 passed. Clippy on the whole workspace, `tsc`, and `cargo xtask check` found nothing.

The walks in the browser and `cargo test -p factkeep` did not run. The samples in `shapes.test.ts` were written by hand, and only that second run compares them with the server. So 4.2 and 4.3 stay open.

## The names, the links and the page above

### Red first

`cargo test -p factkeep-team --test handing_in`, with the new fields in place and the title as it was stored:

```text
test a_mandate_is_called_by_its_title::memory ... FAILED
test a_plugin_brings_the_titles_too::memory ... FAILED
test a_mandate_is_called_by_its_title::sqlite ... FAILED
test a_plugin_brings_the_titles_too::sqlite ... FAILED
thread 'a_mandate_is_called_by_its_title::memory' panicked at crates/team/tests/handing_in.rs:355:5:
assertion `left == right` failed: a name for programs is no title
  left: "tea-prices"
 right: "Tea prices"
thread 'a_plugin_brings_the_titles_too::memory' panicked at crates/team/tests/handing_in.rs:396:5:
assertion `left == right` failed
  left: ["stock", "tea-prices"]
 right: ["Stock", "Prices from Harbour Roast"]
test result: FAILED. 26 passed; 4 failed; 15 ignored; 0 measured; 0 filtered out
```

The title from a folder, the sentence about two inner ones and the page have no red run: code and test were written together.

### A page above a mandate

`a_page_above_it_goes_away_and_comes_back` and `an_agent_moves_a_page_above_it` passed at once, with no change to the code. The trash takes one page and nothing below it, so the mandate stays where it is, with its yes. A move asks about each page that goes along, so an agent that takes the mandate with it is refused with its name. If `keep-one-tree` lets the trash take what is below, the first of the two turns red.

### Runs

After the merge of the seventh join (e5190206): `cargo test -p factkeep-contract -p factkeep-core -p factkeep-team -p factkeep-app`: 1,687 passed, 0 failed. `vitest run`: 474 passed. `tsc`, clippy on the whole workspace, `cargo check -p factkeep --tests` and `cargo xtask check` found nothing.

`cargo test -p factkeep` and the walks did not run. Two walks are new: `another_title_waits_for_its_yes` and `each_way_to_a_mandate_leads_to_its_page`. The samples in `shapes.test.ts` got the titles by hand.

### What an agent changed before a person

The lead asked for this case. The limits already said what they were, but nothing named a check that goes. Red first, `vitest run app/trust/telling.test.ts` with a function that finds nothing:

```text
FAIL  app/trust/telling.test.ts > a yes names each check that goes or comes, and other words
AssertionError: expected { gone: [], come: [], …(1) } to deeply equal { gone: [ { …(2) } ], come: [], …(1) }
Tests  1 failed | 8 passed (9)
```

`a_person_changes_what_an_agent_changed` in the team passed at once: both versions were already told whole. The walk `what_an_agent_changed_is_told_beside_my_own_change` did not run.

## With the join of the main line, 28 December 2026

`cargo xtask verify` on be579851: 3,213 passed, 0 failed, "verify passed". All walks on a release build of the same commit:

```text
test result: ok. 153 passed; 0 failed; 0 ignored; 0 measured; 593 filtered out; finished in 192.70s
```

The first run of the server and the command line had 7 red tests, and the first run of the walks 7 red walks. Four of them were faults of the page: a refused save spoke to an agent, names in a yellow line stood on lines of their own, an approved mandate named no origin, and links in a text were too low. Two were faults of the program: whoever tried a mandate waited up to 2 seconds for the index, and the task for an agent did not say where the folder of a mandate is written. The others were old tests and one example in the documents.

Five faults were put into the page on purpose, in one build. Each turned the walk red that was meant for it, at the place that was foreseen.

Known, and not in this join: what is typed on a version that waits is lost if a newer one comes or someone decides meanwhile. The next part mends that.

This run covers 1.5, 1.7, 1.10, 3.1, 3.3, 4.2 and 4.3. Every scenario of this change has a test in it, except seven about closed places, which wait for the walls with 3.4: "A space has its own", "It names another place", "Who may not see the space", "The page is shared further than its place", "A place is closed later", "The page at the top names a closed place" and "Only an older version named it".

## What was typed, and one origin

### Red first

`cargo test -p factkeep-team --test handing_in`, with the two new fields in place and empty:

```text
test a_change_goes_on_from_what_stands::memory ... FAILED
test a_change_goes_on_from_what_stands::sqlite ... FAILED
test where_one_came_from_is_told_of_one_version::memory ... FAILED
test where_one_came_from_is_told_of_one_version::sqlite ... FAILED
thread 'a_change_goes_on_from_what_stands::memory' panicked at crates/team/tests/handing_in.rs:382:34:
called `Result::unwrap_err()` on an `Ok` value: Dependency { key: Key("shop/mandates/tea-prices"), version: Version(3), id: None }
test result: FAILED. 32 passed; 4 failed; 18 ignored; 0 measured; 0 filtered out
```

`vitest run app/trust/draft.test.ts`, with functions that do not look at the version that stands there:

```text
FAIL  app/trust/draft.test.ts > a newer version comes while somebody types on one that waits
FAIL  app/trust/draft.test.ts > a yes or a no comes while somebody types
FAIL  app/trust/draft.test.ts > a limit of a check goes on only at the same check
FAIL  app/trust/draft.test.ts > what stands there anyway is no change
Tests  4 failed (4)
```

### What it found beside the two points

| Found | Mended in |
| --- | --- |
| After a no to version 2, a change on the page was made of version 2, so what a person refused came back | `mandates/changing.rs` |
| A refused version was still told as one that waits, and the page asked for a yes to it | `index/mandates.rs`, `mandate_waits` |
| A version that a person changed still said that the plugin brought it, so the next yes to the plugin handed its own in over that | `pushing.rs` |
| Who may not read the words that wait was told that there are none, and could write others over them | `trust/terms.tsx` |

`the_plugin_gets_a_new_version` asked for the plugin of the version that waits in `plugin`. It now asks for the approved one there, and for the waiting one in `suggested_plugin`. The walk `a_change_over_a_newer_version_is_not_saved` pressed "Save" and waited for the refusal. That button is not there any more until the person goes on, so the walk asks for that. The refusal itself is held in `a_change_in_place_that_cannot_be`.

The tests of the drawn page in `drawn.test.tsx` came after the code and have no red run. The walk `what_was_typed_stays_whatever_comes_meanwhile` did not run.

`cargo test -p factkeep-contract -p factkeep-core -p factkeep-team -p factkeep-app`: 1,693 passed, 0 failed. `vitest run`: 482 passed. `tsc`, clippy on the whole workspace, `cargo check -p factkeep --tests` and `cargo xtask check` found nothing. `cargo test -p factkeep` and the walks did not run.

### A no between the look and the commit

The lead asked whether the commit expects the decision that was read. It did not. Red first, with a no before each call to the store in turn, `cargo test -p factkeep-team --test between`:

```text
test a_change_and_a_no_never_cross ... FAILED
thread 'a_change_and_a_no_never_cross' panicked at crates/team/tests/between.rs:774:17:
test result: FAILED. 29 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
```

The commit now also expects the decision, read before all that depends on it. If one comes between, the change is planned again and finds that its version does not stand any more. The test holds it for a version that waits and for the approved one. After it, `cargo test -p factkeep-contract -p factkeep-core -p factkeep-team -p factkeep-app`: 1,694 passed, 0 failed.

### In the join, before the last mend

On 0714a9df, which holds both mends but not yet the one for a no between the look and the commit: `cargo test -p factkeep --no-fail-fast`: 728 passed, 0 failed. All walks on a release build: 154 passed, 0 failed, `what_was_typed_stays_whatever_comes_meanwhile` among them.

### In the eighth join, 2026-12-28

On a9760a54, which holds work that follows a page, the manual, what a policy says, the map without held mandates and the mends of mandates: `cargo xtask verify`: passed, 3,436 tests, 0 failed. All walks on a release build: 153 passed, 2 failed.

- `a_policy_says_which_version_holds`: the test looked for `v=1` in the text of the page instead of in its address. The page was right.
- `what_others_wrote_does_nothing`: stood still once for three minutes while other programs were at work, and passed 7 times in a row by itself. Why it stood still is not known.

With the test mended, all walks again: 155 passed, 0 failed, in 186 s.

### Each way to stop has a way to go on, 2026-12-28

A mandate, or any page that agents work by, moved away and back to its first address. The new yes had the same words as the first one, and a store keeps no second version of the same words. So the yes was gone without a word, and the page waited for ever. Red first, `cargo test -p factkeep-team --test folders --test moving`, in memory and in SQLite:

```text
it_moves_away_and_back: after notes/tea
the_same_yes_counts_again_after_two_moves: left: [handbook/plan version 1], right: []
```

`a_no_and_then_a_yes`, `it_moves_and_gets_its_yes_there`, `it_is_wrong_and_then_right_again`, `its_last_day_moves_on` and `it_was_paused_and_goes_on` were green from the start. With the mend, contract, core, team and app: 1,940 passed, 0 failed. The server, the command line, the tests in a vault and the walks did not run.

### A mandate stops with the right of who gave it, 2026-12-28

Red first, `cargo test -p factkeep-team --test folders`, with the hook there and nobody asking it: 85 passed, 10 failed, which are these five in memory and in SQLite:

```text
it_stops_with_the_right_of_who_gave_it
the_right_comes_back_and_the_mandate_waits
another_person_says_yes_to_it
who_gave_the_inner_one_may_no_longer_approve
nobody_can_tell_who_may_approve
```

With the code: contract, core, team and app 1,950 passed, 0 failed; web 586 passed; `cargo test -p factkeep-server --lib keys` 7 passed; `cargo test -p factkeep --test server mandates` 23 passed, 17 ignored. One of them takes the new column away from a file of keys, marks it as format 9, and starts the server on it: the mandate goes on. The first run of the last one had 1 failure: the new test asked for the map of a place without a page, which is a mistake in the test. The other tests of the server and the command line, the tests in a vault, the walks and `cargo xtask verify` did not run.
