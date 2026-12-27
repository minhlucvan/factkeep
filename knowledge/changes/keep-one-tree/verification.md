# Verification

The runs are in the order of the tasks. Step 1 was built on `5dbdbbe`, whose `contract` and `core` have the same base as `6c79191`.

## Red

**1.4, the shapes.** `cargo test -p factkeep-contract --test shapes`, with the new test and no shapes:

```text
error[E0432]: unresolved imports `factkeep_contract::Change`, `factkeep_contract::Entry`, `factkeep_contract::Pointer`, `factkeep_contract::Still`
error: could not compile `factkeep-contract` (test "shapes") due to 1 previous error
```

**1.2, the id.** The test and its value were written before the function. The value was worked out a second time in Python, apart from the code:

```text
error[E0599]: no associated function or constant named `begun` found for struct `address::FactId` in the current scope
error: could not compile `factkeep-contract` (lib test) due to 2 previous errors
```

**1.1, the tree.** `cargo test -p factkeep-contract --test tree`:

```text
error[E0432]: unresolved imports `factkeep_contract::tree::Asked`, `factkeep_contract::tree::Found`, `factkeep_contract::tree::Refused`, `factkeep_contract::tree::Tree`
error: could not compile `factkeep-contract` (test "tree") due to 1 previous error
```

These first runs only say that the code is not there. What the random test found in the first version of the code says more:

- A shortcut to an address where nothing stands made that page, so a typing mistake would have succeeded.

**1.3, earlier programs.** `cargo test -p factkeep-contract --test earlier`:

```text
error[E0432]: unresolved imports `factkeep_contract::tree::Did`, `factkeep_contract::tree::Earlier`, `factkeep_contract::tree::Meant`
error[E0599]: no method named `whose` found for struct `Tree` in the current scope
error[E0599]: no method named `meant` found for struct `Then<'a>` in the current scope
error: could not compile `factkeep-contract` (test "earlier") due to 3 previous errors
```

The random old stores then found five mistakes, each before the first green run:

- A page that moved with something below it arrived in the trash.
- `a/b/c` that moved to `a/b` stood below itself.
- `a` that moved to `a/b` took itself for the page above.
- An empty page was thrown away below one that the same commit took back.
- A page without words stayed in the list with nothing below it.

**1.5, when a yes counts.** `cargo test -p factkeep-core --test power`:

```text
error[E0432]: unresolved imports `factkeep_core::needs_yes`, `factkeep_core::yes_counts`
error[E0502]: cannot borrow `tree` as immutable because it is also borrowed as mutable
error: could not compile `factkeep-core` (test "power") due to 2 previous errors
```

**2.0, the new fields.** `cargo test -p factkeep-contract --test shapes`:

```text
test every_refusal_of_a_store ... FAILED
test the_tree_in_the_old_shapes ... FAILED
Refusal: unknown variant `tree`, expected one of `conflict`, `missing_expectation`, `duplicate_write`, `long_key`, [...]
Page: unknown field `which`, expected `after` or `limit`: {"after":"a","limit":3,"which":"words"}
test result: FAILED. 8 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.53s
```

## Broken on purpose

One mistake at a time in the code of step 1. Each was noticed:

| | The mistake | Noticed by |
| --- | --- | --- |
| 1 | An address is read part by part, without the times | it_says_the_same_as_a_world_without_a_tree |
| 2 | A view of the past reads the newest entry | it_says_the_same_as_a_world_without_a_tree, what_was_checked_must_still_stand_there |
| 3 | A reader takes entries that make a circle | entries_that_do_not_fit_are_refused_and_change_nothing |
| 4 | What is in the trash keeps its name | a_slow_save_brings_nothing_back, it_says_the_same_as_a_world_without_a_tree, the_entries_say_what_the_store_said, what_was_below_a_page_stays_where_it_was, what_was_thrown_away_before_stays_there |
| 5 | The list goes by the names alone | it_says_the_same_as_a_world_without_a_tree, the_entries_say_what_the_store_said |
| 6 | Two items may have one address | it_says_the_same_as_a_world_without_a_tree |
| 7 | A slow save brings an old page back | a_slow_save_brings_nothing_back, it_says_the_same_as_a_world_without_a_tree |
| 8 | A page goes below itself | it_says_the_same_as_a_world_without_a_tree, nothing_goes_into_itself_also_not_in_two_steps_of_one_commit |
| 9 | Only the page itself is asked whether it moved | what_was_checked_must_still_stand_there |
| 10 | The length below is not looked at | an_address_below_that_gets_too_long_is_named |
| 11 | Something stands below a shortcut | it_says_the_same_as_a_world_without_a_tree, nothing_leads_through_a_shortcut |
| 12 | A shortcut makes the page that it leads to | it_says_the_same_as_a_world_without_a_tree, nothing_leads_through_a_shortcut |
| 13 | The id leaves the address out | 17 tests, among them `one_more_fact_in_the_commit_changes_no_other_id` |
| 14 | An old move takes along what was below | the_entries_say_what_the_store_said, what_was_below_a_page_stays_where_it_was |
| 15 | An old comment goes to a page without words | an_old_comment_stays_with_its_page_when_a_new_one_stands_there |
| 16 | A link means a version from after the page left | a_link_without_an_id_means_the_page_that_had_the_version_there |
| 17 | A yes ends with a move of anything above | a_yes_never_counts_for_what_nobody_saw |
| 18 | A yes ends with the nearest place only | a_yes_never_counts_for_what_nobody_saw |
| 19 | A yes from the commit of the move counts | a_yes_in_the_same_commit_counts_only_for_a_new_page |
| 20 | A page `types` anywhere has power | a_yes_never_counts_for_what_nobody_saw, the_places_that_agents_work_by, the_files_beside_a_page |
| 21 | The views need a yes | the_files_beside_a_page |
| 22 | The rules of a place have no power | the_places_that_agents_work_by, the_files_beside_a_page |

In the first round, 3 and 13 did not end. Two test programs ran on without their parent, and one took 57 GB of memory, because the limit was on `cargo` only. Since then no way up in `Tree` goes further than 1,000 steps, and a damaged store gives an error (`a_way_up_that_does_not_end_is_refused`). The second round had a limit on time and memory for all that a break starts, and reached it nowhere.

**2.0.** One break at a time in `store.rs` of the contract or in the remote store:

| Break | Noticed by |
| --- | --- |
| A store passes a change of the tree over in silence | `refuses_what_needs_a_tree` |
| A store drops the id of a link in silence | `refuses_what_needs_a_tree` |
| A store lists words when it is asked for the trash | `refuses_what_needs_a_tree` |
| The far store does not hear what is listed | `small_server::refuses_what_needs_a_tree` |
| A page says what is listed when nobody asked | `what_says_nothing_new_looks_as_before` |
| An answer without entries names them | `what_says_nothing_new_looks_as_before` |

No test noticed the last two at first, so `what_says_nothing_new_looks_as_before` was written for them.

## Green

**Step 1.** `cargo test -p factkeep-contract -p factkeep-core -- --nocapture`:

```text
test result: ok. 56 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
19832 entries
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.70s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.78s
12947 changes done, 11053 refused, 13147 pictures of the past compared
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.47s
test result: ok. 189 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 15.66s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.93s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.97s
70948 questions, 0 yeses count for what nobody saw, 692 are asked for again
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.55s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.93s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

`cargo clippy -p factkeep-core -p factkeep-contract --all-targets -- -D warnings` and `cargo xtask check` pass.

**2.0.** `cargo test --workspace --no-fail-fast`: 2,682 passed and 2 failed. Both compare `docs/openapi.json` with what the server says, which now has the new fields. After `cargo xtask openapi`, which only added to the file, both pass, and so does the later `what_says_nothing_new_looks_as_before`. `cargo clippy --workspace --all-targets -- -D warnings` passes.

## Not run

**Step 1.** Only `contract` and `core` were built. Not built with them: every other crate, all walks and `cargo xtask verify`. `has_power` now knows `types/` and `collection.rules`, and `docs/openapi.json` has the new form of an id by hand, so the tests of `team`, `app` and `cli` must run in step 2. No store uses the tree yet.

**2.0.** No store does a change of the tree yet. Each says so and stores nothing. The walks and `cargo xtask verify` were not run.
