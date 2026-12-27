# Verification

Each task adds its own `###` below these headings. This file is about parts 1 and 2.

## Red

### 1.1 The shapes

`cargo test -p factkeep-contract`: 2 of the 4 new tests failed.

### 1.2 and 1.3 The rules in the core

`cargo test -p factkeep-core --lib mandates`, with the shapes in place and each rule only giving nothing:

```text
test result: FAILED. 5 passed; 11 failed; 0 ignored; 0 measured; 239 filtered out
```

`cargo test -p factkeep-core --lib review`:

```text
test review::tests::what_a_mandate_accepted_is_not_waiting ... FAILED
test result: FAILED. 11 passed; 1 failed; 0 ignored; 0 measured; 244 filtered out
```

### 1.2 and 1.4 The commit of the team

`cargo test -p factkeep-team --test mandates`, each test in memory and in SQLite, and over a vault if asked for:

```text
mandates: test result: FAILED. 4 passed; 30 failed; 17 ignored; 0 measured; 0 filtered out
```

## Green

- 1.1: `cargo test -p factkeep-contract` passed: 72, 4, 9 and 14 tests.
- 1.3: `cargo test -p factkeep-core` passed: 256 tests of the library, and 18, 7, 3, 1 and 1 others.
- 1.4: `mandates` passed with 34 tests. The whole `factkeep-team` then had 2 failures in `between`, because the look for corrections made one more call to the store. Without a mandate it now makes none. After that `between` passed with 27, `mandates` with 34 and `moving` with 62. The other test files did not run again after this repair.
- Part of 1.5: `cargo test -p factkeep-app --test asking` passed with 24 tests.
- Part of 2.1, 2.2 and 2.4: `cargo test -p factkeep-team --test control` passed with 18 tests, 9 over each store. Two of the nine are about Today, which was taken out after that and put back.

## Not run

On 28 December the disk of the shared computer was nearly full, and builds were stopped. So these are written, and nothing of them has a result:

- **`crates/cli/tests/server/mandates.rs`:** the answers for agents, the attacks of 1.6, `explain`, the command, and the undo while the server is killed. The server was type-checked, but these tests never ran.
- **The scenarios "A step asks for a yes" and "The yes comes later in the work":** `what_a_task_asks_a_person_waits`, `what_comes_before_a_yes_waits` and `no_mandate_says_yes_for_a_person`. The commits 62f26dc and 81f5a32 hold them without the code, so the red runs can still be made there.
- **The scenario "What a yes would mean":** `one_sentence_says_what_counts_without_a_look`, also without code in 81f5a32.
- **The scenario "Small steps add up":** `small_steps_add_up` in the team and `small_steps_do_not_add_up` in the core. The owner said yes to this in this session on 28 December 2026. The lead, who decides for the owner that night, gave the exact form. The commit before the code has the tests alone, so the red run can be made there.
- **From the review of the lead:** "An accepted page moves to where agents work by it" with `no_ruling_counts_where_agents_work_by_it`, `an_accepted_page_comes_to_power` and a part of the test in `review.rs`; "Something is taken back that moved there" with `what_moved_to_power_comes_back_without_a_ruling`; the view of a day before and after the move with `an_acceptance_ends_on_the_day_of_the_move`; and the reason of `agrees-with` with `a_value_that_nobody_approved_is_named`. The commit before the code has the tests alone, so the red run can be made there.
- **The page of a decision:** it had no words for "accepted", and its list would have stopped with an error at the first page that a mandate accepted. That was found by reading, and the words are there now. No browser has opened it yet.
- **Every test of `control`** since Today was taken out and put back, and everything after a new base.
- **`cargo xtask verify`.** `docs/openapi.json` is not made anew yet, and neither is the index of the notes.

**Only 1.1 is ticked.** The tests of 1.3 and 1.4 passed, but both got a new scenario since.

## Added to the plan

The scenario "A step asks for a yes" came from the session that leads the release, and was not in the plan that the owner accepted. The requirement now also names the skills, tools and places of an agent, the rules of a collection, and suggested words. All of these follow from "what gives power needs a person". The first four are closed by rules that were there before. **Suggested words have no type in this base:** a test for them waits for the new base. Nothing below `sys/` is ever covered, and the rest is asked of `has_power` alone, so a mandate has no list of its own.

The same session asked for more, also not in the accepted plan: "The yes comes later in the work", "What a yes would mean", and the requirements "A mandate works behind one wall" and "What a mandate did is as closed as its pages" with their fifteen scenarios.

## Decided, not built

**Two mandates left the same change** (task 2.6). The lead decided this for the owner on 28 December 2026. Today the answer keeps one of them, so the page of the other would miss the change.

- The stored answer gets an optional list of the other mandates, each with its version and its reason. An old answer without it reads as before.
- The list is there only if the change was left to a person. If a check of one mandate says no, that holds the change also where another would accept it, as today. The one that would accept it left nothing to anybody, so it is not in the list.
- Each mandate counts by its own reason, as `counted` does now: a check in `stopped`, a full day in `over`, and a person, a pause or the end in neither.
- Whoever may not read something that an entry names does not get this entry. They get the rest, and nothing says that one was left out. No stored reason names anything closed.
- Tests: two that both stop it; one that accepts and one without room; an old answer without the list; a reader who may not see one of the two.

**For the page**, as task 2.4 of `show-policies-and-mandates`: `mandate.undo` takes the commit that the person saw, and there is a read of all that one mandate left to a person.

## Open

- **2.5, Today:** the design of the app has no mandates, so the owner was asked how it should look. On 28 December 2026 they said yes to this order: what a mandate left to a person, one line for each mandate that opens all it accepted, and a sample to look at. It stands in a commit of its own and waits for its tests, with the scenarios "A normal day" and "A look afterwards".
- **The wall for reading:** the fifteen scenarios of "A mandate works behind one wall" and "What a mandate did is as closed as its pages" wait for `Walls`, `Sight` and `View` of the change `keep-one-tree`. No rule of our own says who sees what.
- **What reading the code showed on 28 December:** `mandate try` tells closed keys, counts and values to everybody who may read, without any approved mandate. Leaving out `agrees-with` does not change that. Counts, the limit for a day, `undo` and stored reasons tell something too.
- **If these fifteen are not green when 0.1 leaves,** mandates stay out of 0.1, and the owner chooses. To leave out only `agrees-with` is no way out, because `mandate try` and the counts would still tell.
- **A result that waits for a signature** must never be covered. Its type is not in this base, so the test waits for the branch that brings it.
- **The page of a decision in a browser:** a walk has to open it with an accepted page in its list. Until then it is not known to be mended.
- **Parts 3 and 4:** "A script is not there", "The change moves on during its check", "Another agent judges", "The author is the judge", "The change talks to the judge", "Twenty of twenty", and the judge in "Someone asks why".
- **Sources:** nothing can write below `sys/sources/` yet. The tests use an agent instead. The change `add-sources` must let only its runner hand in what a source brought.
- **Without a server,** `add`, `set`, `apply` and the tool `write` do not go through the team. What a mandate covers waits for a person there.
- **Agents read the limits:** by reading the code, on each way in. `an_agent_can_read_the_limits` says so, and has not run yet.
- **`mandate try`** counts a past change also if a task had asked a person about it.
