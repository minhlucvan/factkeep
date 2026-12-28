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

Three passed in a store that cannot move anything. Two of them ask for a refusal or for nothing, which is right without a move too. The third, `moves_a_place_of_10000_facts`, did not look whether the old addresses are empty. It does now. The vault, run after that, fails the same 24 and this one: 38 passed, 25 failed.

**3.1 to 3.5, tests of one store alone.** The tests of the old file, of the triggers and of what a move does to the files of a vault were written together with the code, so they have no red run. What shows that they can fail is below, in "Broken on purpose". One of them did fail and found a mistake: a move into a new folder below one with capital letters was refused on a disk that ignores them.

**A move past the rights of a team.** The stores could move a page before the team looked at both addresses. So an agent whose task is limited to `desk` took a page out of `rules`, and a server let the same through over HTTP. `cargo test -p factkeep-team --test hardened plain`, and a request to `/v1/store/commit`:

```text
rules/house: Ok(Committed { commit: CommitId(5), recorded_at: Timestamp(1772355600000), versions: [Version(1)] })
test a_plain_move::memory ... FAILED
test a_plain_move::sqlite ... FAILED
test keys::no_key_moves_a_page ... FAILED
```

**A history that ends with a move.** The newest version in a history has the key where it was written, so nothing named the key of now. `cargo test -p factkeep-store-memory a_fact_went`:

```text
assertion `left == right` failed: archive/spend
  left: Missing
 right: This
test says_in_a_history_where_a_fact_went ... FAILED
```

This first run was in memory only. Later, with the code of now but without the use of `to`, the test failed in the same way in all four stores.

**A copy to an edge passes over a move.** The page had moved, and the copy went through. `cargo test -p factkeep-app --test edge a_page_that_moved`:

```text
called `Result::unwrap_err()` on an `Ok` value: Copied { commits: 5, edge: Some(Edge { .. commit: CommitId(6) .. }) }
test a_page_that_moved_stops_the_copy ... FAILED
```

The tests for `anew` and `made` from outside, and for an older server that leaves `to` out, were green at once, because the refusals were there before. The first two were broken on purpose. The third was not.

**4.1 and 4.2, the rules by page.** The new tests with the rules of before: 172 passed, 12 failed.

```text
test artifact::standing::tests::a_yes_never_goes_to_the_page_that_came_after ... FAILED
test artifact::standing::tests::a_yes_goes_with_its_page ... FAILED
test artifact::standing::tests::a_yes_from_before_does_not_count_in_a_place_with_power ... FAILED
test past::tests::a_conclusion_keeps_the_source_that_it_used ... FAILED
test past::tests::a_fact_recorded_later_has_its_first_key ... FAILED
test past::tests::a_view_says_nothing_of_a_later_move ... FAILED
test past::tests::the_fact_that_was_there_first_keeps_its_key ... FAILED
test review::tests::a_moved_source_is_named_where_it_stands ... FAILED
test review::tests::an_approved_proposal_that_moved_is_not_waiting ... FAILED
test scopes::tests::a_rule_that_moved_waits_for_a_yes_in_its_new_place ... FAILED
test staleness::tests::a_new_fact_at_the_address_changes_nothing ... FAILED
test staleness::tests::another_address_makes_nothing_stale ... FAILED
```

The thirteenth, about a decision that an agent copied, passes with both, and so was broken on purpose. `surface::tests::a_moved_source_still_says_how_new_a_file_is` was red before its fix too. The random test for moves was written after the rules.

**4.3, the check.** With an empty list it named 48 lines in 22 files.

**5.1, moving by command.** The new tests against the old `rename`, which wrote a second fact, `cargo test -p factkeep-app --test moving`:

```text
test a_version_that_nobody_wrote_there_is_refused ... FAILED
test a_taken_address_is_refused_before_and_after ... FAILED
test an_address_is_given_away_only_by_word ... FAILED
test a_write_to_an_old_address_names_the_new_one ... FAILED
test a_yes_does_not_come_along_into_a_place_with_power ... FAILED
test a_locked_page_stays ... FAILED
test a_move_writes_no_other_fact ... FAILED
test a_whole_place_moves_in_one_commit ... FAILED
test an_agent_moves_nothing_that_a_person_approved ... FAILED
test a_view_of_the_past_is_as_it_was ... FAILED
test an_id_reads_the_page ... FAILED
test every_question_leads_on ... FAILED
test one_source_under_two_names_is_one_source ... FAILED
test what_an_earlier_program_moved_stays_two_facts ... ok
test what_belongs_to_a_page_goes_with_it ... FAILED
test result: FAILED. 1 passed; 14 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
```

The one that passes says that facts of an earlier program stay as they are. The random test, and the one about the reason of a refusal, were written after the code. The tests of `init` were too, and were broken on purpose.

**7.4, a copy of a scope.** The new tests against the copy that refused every move, `cargo test -p factkeep-app --test edge`. Each said "a copy cannot take a move along yet":

```text
    a_copy_can_stop_between_any_two_commits
    a_copy_takes_every_move_along
    a_new_edge_says_how_many_pages_left
    a_page_that_comes_in_brings_its_versions
    a_page_that_left_is_gone_and_nobody_learns_where_it_went
    a_page_with_a_number_that_does_not_fit_is_refused_before_anything_is_written
test result: FAILED. 14 passed; 6 failed; 0 ignored; 0 measured; 0 filtered out; finished in 26.05s
```

**7.1, moves in a team.** The new tests against the team that refused every move, `cargo test -p factkeep-team --test moving memory`. Each said "moves a fact, and a team does not let that through yet":

```text
test a_decision_does_not_move_alone::memory ... ok
test a_claim_locks_the_page_where_it_stands::memory ... FAILED
test a_new_task_names_a_page_by_an_old_address::memory ... FAILED
test a_page_moves_with_all_that_belongs_to_it::memory ... FAILED
test a_new_page_gets_no_yes_of_the_old_one::memory ... FAILED
test a_page_that_left_the_scope_is_outside::memory ... FAILED
test a_move_needs_the_right_at_both_addresses::memory ... FAILED
test a_draft_does_not_replace_a_page_that_moved::memory ... FAILED
test a_no_after_the_move_opens_the_task::memory ... FAILED
test a_moved_no_opens_nothing_again::memory ... FAILED
test a_question_stays_under_its_page::memory ... FAILED
test a_result_comes_back_after_the_move::memory ... FAILED
test a_result_waits_for_its_yes_after_the_move::memory ... FAILED
test a_task_holds_its_page::memory ... FAILED
test a_task_means_the_page_of_its_time::memory ... FAILED
test a_task_works_on_the_page_where_it_stands::memory ... FAILED
test a_tip_keeps_what_it_did::memory ... FAILED
test a_write_to_an_old_address_names_the_new_one::memory ... FAILED
test an_agent_moves_only_its_own_proposals::memory ... FAILED
test nobody_without_a_yes_takes_a_rule_away::memory ... FAILED
test the_journal_names_the_page_of_now::memory ... FAILED
test what_belongs_to_a_page_is_not_left_behind::memory ... FAILED
test what_belongs_to_the_team_does_not_move::memory ... ok
test result: FAILED. 2 passed; 21 failed; 0 ignored; 0 measured; 46 filtered out; finished in 0.47s
```

The two that pass ask only for refusals. The breaks below show what they hold. The tests for a run of a playbook, for a bundle and over HTTP were written after the code, so they have no red run.

**4.4, a login in a recipe.** Until now a server refused every recipe. `cargo test -p factkeep --test server recipes::`, then the past views in `factkeep-core`, then one in `factkeep-app`:

```text
test recipes::a_recipe_without_a_login_comes_back ... FAILED
test recipes::a_login_in_a_recipe_comes_in_nowhere ... FAILED
{"code":"forbidden","message":"this is not allowed: the write of `sales/total` brings a recipe, and a team does not let that through yet: write the fact without it"
test past::tests::a_recipe_does_not_tell_of_a_later_move ... FAILED
test past::tests::a_recipe_does_not_name_what_the_view_does_not_show ... FAILED
 left: Script { script: Fact(Dependency { key: Key("secret-plan/sum"), version: Version(1) }) }
right: Script { script: Fact(Dependency { key: Key("tools/sum"), version: Version(1) }) }
test a_past_view_names_no_script_that_it_does_not_show ... FAILED
```

The tests of a login in `factkeep-team` and `factkeep-app`, and the one that the server writes nothing past the team, were written after the code. The breaks below show that they can fail.

**Decisions, seals and the recipe beside the yes, 6.1**, `cargo test -p factkeep-review --test moving`:

```
test a_yes_and_its_seal_go_with_the_page ... FAILED
test a_page_that_moved_gets_its_first_yes ... FAILED
 left: 200
right: 409
test a_new_page_has_a_yes_of_its_own ... FAILED
 left: 404
right: 200
test a_yes_covers_what_the_page_used_and_not_what_came_there ... FAILED
 left: (String("waiting"), Array [String("spend/search")])
right: (String("approved"), Array [])
test a_seal_holds_for_the_words_that_the_person_saw ... FAILED
test what_must_not_move_is_named_where_it_stands ... FAILED
test a_page_says_beside_the_yes_how_it_was_made ... FAILED
test a_page_says_that_a_newer_script_exists ... FAILED
test result: FAILED. 1 passed; 8 failed
```

The one that passed is the copied decision. The test of a moved source that cannot be read was written after the code.

**Lists, links and favourites, 7.2.** `cargo test -p factkeep-core --test links`, `cargo test -p factkeep-server --lib listing`, `cargo test -p factkeep --test server kept::`:

```
test a_page_is_found_by_the_address_that_it_left ... FAILED
test result: FAILED. 6 passed; 1 failed
test listing::tests::a_page_that_moved_leaves_no_old_line ... FAILED
test listing::tests::a_page_holds_while_its_moved_source_does ... FAILED
test listing::tests::a_page_in_the_trash_that_moved_is_there_once ... FAILED
test listing::tests::an_unreadable_page_that_moved_is_not_told_twice ... FAILED
test listing::tests::a_link_leads_on_to_a_page_that_moved ... FAILED
test result: FAILED. 11 passed; 5 failed
test kept::a_favourite_stays_the_page_that_it_was ... FAILED
test kept::a_folder_that_moves_as_a_whole_stays_at_the_side ... FAILED
test kept::what_an_older_program_kept_leads_on ... FAILED
test kept::what_was_seen_goes_with_the_page ... FAILED
test kept::a_link_in_words_leads_on ... FAILED
test result: FAILED. 0 passed; 5 failed
```

The one of the older program failed only because its table was missing.

The first version of the code then lost what someone had seen of a page that never moved. Three tests that were there before noticed it: `a_person_says_what_they_have_seen`, `what_one_person_has_seen_is_theirs_and_no_fact` and `a_page_is_seen_by_its_id`.

**Steps and questions fill in the recipe, 7.3**, `cargo test -p factkeep-team --test playbooks --test bundles`:

```
test an_answer_says_what_was_asked_and_when::memory ... FAILED
test an_answer_says_what_was_asked_and_when::sqlite ... FAILED
 left: None
right: Some(Query { words: "What sold best?", ran: Commit(CommitId(6)) })
test a_result_of_a_step_says_which_step_made_it::memory ... FAILED
test a_result_of_a_step_says_which_step_made_it::sqlite ... FAILED
```

The test of the step stopped at a mistake of its own: a tip with a wrong field, and then keys outside the scope of the step. So it never ran red against the missing recipe. The break "a step says nothing" below shows that it notices that.

### 8.2, a page that moves takes its file along

The tests of the round came before the code, but they name a field that did not exist, so they did not compile. Their first run was against the first version of the code: `a_page_that_left_its_part_touches_nothing` failed, because a page that went to another part was named twice, the second time with a wrong reason. That each of the others fails without its part of the code is shown by the breaks.

The refusal of a move that a file cannot follow ran red in both places, against the old behaviour:

```
a_page_that_is_a_file_stays_in_its_part (app): called `Result::unwrap_err()` on an `Ok` value: Moved { ... to: Key("other/plan") ... files: [] }
a_page_that_is_a_file_stays_in_its_part::memory and ::sqlite (team): called `Result::unwrap_err()` on an `Ok` value: Committed { commit: CommitId(5) ... }
```

A fault that a new case found: a page that moves between the look and the write stopped the whole round.

```
a_page_that_goes_away_meanwhile_gets_no_second_one: Store(Moved { from: Key("wiki/notes/a"), to: Key("wiki/notes/old/a") })
```

**Part 9.** The first measuring of 9.2 showed that a page that had moved opened faster than another one. It did, because its properties offered no choices any more. So each place that takes the key of a record was looked at again. On the code before:

```text
a_page_holds_on_to_a_source_that_moved       left: (["prices/milk"], false)   right: (["old/milk"], false)
a_page_that_moved_is_at_home_where_it_stands left: ("shops/shop", [])         right: ("shops/shop", ["open"])
an_open_comment_says_what_is_wrong_after_a_move::memory, ::sqlite             Err value: Busy
```

Then two spaces were compared: one where everything moved, and one with the same pages that never did. Every read of both ways to look must say the same. That found two more:

```text
a_folder_without_a_page_moves_with_its_views::memory, ::sqlite
  Err(Invalid("`teas/collection.views` belongs to a page, so it moves only together with that, ..."))
a_source_that_moved_is_no_change_of_the_page
  left:  [{"name": "sources", "was": "spend/search version 1", "now": "costs/search version 1"}, {"name": "cited places", ...}]
  right: []
```

**The id from commit, time and first address, 28 December.** On `5454f592`, with the tests changed and the code as it was:

```text
test address::tests::a_text_that_no_store_gives_is_no_id ... FAILED
test works_an_id_out_from_the_log ... FAILED            (memory, SQLite and vault)
  left: Some(FactId("F1-1-DC5W"))
 right: Some(FactId("F1-GS6AP56SV0"))
test a_setting_that_makes_one_more_fact_changes_no_id ... FAILED
  left: ["F1-2-XMCT", "F1-4-XMCT", "F1-5-XMCT"]
 right: ["F1-1-XMCT", "F1-2-XMCT", "F1-3-XMCT"]
test a_copy_takes_every_move_along ... FAILED           (the copy gave `F3-1-EZX0`)
```

The third one is the mistake itself: `F1-2-XMCT` was the page `c`, and after one line in `factkeep.toml` it was the page `b`.

## Broken on purpose

Each rule was broken by itself in a copy of the repository, and the tests were run. Each break was noticed.

**The address that was given away, with an old yes at that address.** `never_passes_an_old_yes_to_a_new_fact` fails in each store if that store forgets the page before:

| Broken | Also fails |
| --- | --- |
| Memory: `before` is empty | `names_every_fact_before_this_one` and 3 more |
| SQLite: `before` is empty | the same |
| Vault: `before` is empty | the same |
| Remote: `before` is empty | the same |
| Memory: a new page starts at version 1 | `starts_a_new_fact_above_the_one_that_left` and more |
| SQLite: the same, and the trigger does not look | the same |
| Vault: the same | the same, and `an_earlier_vault_gives_every_answer_of_before` |
| Contract: a link never asks who stood there before | `a_link_means_the_page_of_its_time_when_the_address_was_given_away` |

**The common rules** in `crates/contract/src/moves.rs` and `address.rs`:

| Broken | A test that fails |
| --- | --- |
| An old address counts for every version | `never_means_a_version_that_was_not_there` |
| An address is given away in silence | `refuses_a_write_to_an_old_address` |
| An existing page takes an address that another one left | `refuses_to_give_a_left_address_to_an_old_fact` |
| A move does not look whether something stands there | `refuses_a_move_to_an_address_in_use` |
| One page goes to two addresses at once | `refuses_a_move_to_an_address_in_use` |
| What was only read is not followed | `checks_what_was_read_at_an_old_address` |
| An id that does not fit is taken | `gives_nothing_for_an_id_of_another_store` |
| The id does not hold the time | `the_same_number_at_another_time_is_another_id` |

**Each store:**

| Broken | A test that fails |
| --- | --- |
| Memory: the recipe is dropped | `returns_every_recipe` |
| Memory, SQLite: a past view knows later moves | `tells_nothing_of_a_later_move` |
| Vault: a past view knows later moves | `reads_a_fact_by_its_id` |
| SQLite: the news leave out what only moved | `moves_a_place` |
| SQLite: the step to format 3 is not one transaction | `a_stop_in_the_middle_of_the_step_changes_nothing` |
| Vault: a line counts although the files do not show it | `a_line_that_the_files_do_not_show_moves_nothing` |
| Vault: a rename by hand counts without the date | `an_earlier_vault_gives_every_answer_of_before` |
| Vault: the first of two equal notes counts | `renames_that_nobody_can_tell_apart_do_not_count` |
| Vault: a new title hides that a source changed | `a_new_name_is_a_new_title` |
| Vault: a link to the old name is lost | `a_rename_by_hand_counts_if_the_folder_asks_for_it` |
| Vault: an edit that is not committed has an id | `a_rename_by_hand_counts_if_the_folder_asks_for_it` |
| Vault: a kill leaves the old file away | `a_kill_in_the_middle_of_a_move_loses_nothing` |
| Vault: a refused move leaves the old file away | `a_refused_move_leaves_everything_as_it_was` |
| Remote: a fact that moved is told twice | `a_fact_that_moves_between_two_parts_is_told_once` |

Two were not noticed at first. **An edit at the old place is taken along:** the test had only an edit that makes a version, which another rule refuses. It now has one in a field of its own too, and fails. **A move goes over a file that is there:** there are two guards, and the second one, that a file only gets a second name where none is, held alone. With both gone `a_move_never_writes_over_a_file` fails.

**The rules of part 4,** each in a copy of the core. All are noticed:

| Broken | Noticed by |
| --- | --- |
| A yes from before the move counts in a place with power | `a_yes_from_before_does_not_count_in_a_place_with_power` and two more |
| A yes in the commit of the move counts | the same |
| The list of artifacts forgets the moves | the same, and `a_rule_that_moved_waits_for_a_yes_in_its_new_place` |
| Any link in a decision is taken for this page | `a_copied_decision_is_about_the_other_page` |
| The first fact that had the key is taken | `a_new_fact_at_the_address_changes_nothing` |
| A wrong new fact stands in for one that left | At first by nothing. Now by `a_wrong_new_fact_is_not_the_source` |
| A view shows two facts with one key | `the_fact_that_was_there_first_keeps_its_key` |
| A view leaves later keys in links, gives the key of now, or lists later moves | `a_view_says_nothing_of_a_later_move` |
| A view names a page that was not public | `the_fact_that_was_there_first_keeps_its_key` |
| Tips have no power | `the_places_that_agents_work_by` |
| Staleness goes by the key | both tests of staleness |

**Moves in a view of the past, from outside, and in a copy.** All are noticed:

| Broken | Noticed by |
| --- | --- |
| A step along the moves goes past the view, in the common rules or in SQLite | At first by no test in SQLite, and in memory only by a read by id. Now by `says_in_a_history_where_a_fact_went`, which reads by the oldest name between two moves |
| A step back along the moves goes past the view | the same: a view of before named an address that came later |
| A move, a left address or a recipe comes in from outside | `no_key_moves_a_page`, for each of the three, until 7.1. Now `a_move_goes_around_no_right` for a move, and `no_key_brings_a_recipe` |
| A copy to an edge looks only at the key of now, or only at those of before | `a_page_that_moved_stops_the_copy`, until 7.4 took its place |

**Moving by command.** 23 breaks in `crates/app`, one at a time. 19 were noticed at once: comments that stay behind or go along from the page below, an agent that moves into or out of a place with power or a page with a yes, a move that does not say what needs a new yes or is still stale, a place that moves into itself, a lock that nobody looks at, a write that leads on, an address taken without the word, a source kept under an old name, a needless version for a new spelling, an old name that finds nothing, a public view that forgets who stood there or shows later versions, `explain` by the key, and `init` that switches renames on always or never. The others now have a test:

| Broken | Noticed by |
| --- | --- |
| Only the last decision stops an agent, not an earlier yes that still counts | `an_agent_moves_nothing_that_a_person_approved`, after a page with a yes and a later refusal was added |
| Who reads one fact follows its link to the page that stands there now | `an_address_is_given_away_only_by_word`, after it reads that one fact alone |
| The comment with the reason of a refusal is not found after a move | `the_reason_of_a_refusal_goes_along`, new |
| A list of a place in the past leaves out what moved away | `a_view_of_the_past_is_as_it_was`, after a fact was added on which nothing rests. The first try of this break did not fit the code and broke nothing |

**A note of someone's own below `sys`.** Two breaks of a move, both noticed by `a_vault_with_a_folder_sys_can_be_used`. A move that writes what rests on the fact, as before part 5, is refused because of the note. If nothing below `sys` is refused either, the note gets other bytes. Without the comparison of the bytes, the names of the files in Git show it too.

**Moves in a copy, 7.4.** 16 breaks in `crates/app`, one at a time. 15 were noticed at once: a page that leaves keeps its new address or is still shown, moves without a new version left out, a stopped copy that brings a step twice, leaves the rest of a commit out or does not say what is left, a number that does not fit found too late, a page that left and that nobody looks for or that counts as missing, a new page at an old address without the word for it, no comparison with the ledger, old versions with their old date, reviews left behind, no count of those that left, and a page written twice. One was not:

| Broken | Noticed by |
| --- | --- |
| The recipe of a version stays behind | `a_copy_takes_every_move_along`, after two of its pages got a recipe |

**Moves in a team, 7.1.** 56 breaks in `crates/team`, one at a time. 39 were noticed at once: an agent or a person without `approve` that moves a page with a yes or a rule, comments and views that stay behind, a decision that moves alone, to another page or with other words, locks that hold only one address, tasks, runs, tips, questions and the journal that name the old address, a yes that counts for the new page, a page judged where it is not, a draft that replaces the page that moved, and a push that leads on where it must not. Nine more now have a test:

| Broken | Noticed by |
| --- | --- |
| A comment comes at the moment of the move and stays behind | `a_comment_that_comes_during_a_move_goes_along`, before each call to the store in turn |
| A result that was refused has its old address | `a_no_after_the_move_opens_the_task`, after a second move |
| A draft that stands is named at its old place | `a_draft_that_stands_is_named_where_it_went`, new |
| An old yes counts for the inbox once the page is in the handbook | `a_yes_from_before_waits_again_among_the_rules`, new |
| A key where nothing stands leads on to the page that left, or the store hears that nothing ever stood there | `a_second_page_leaves_the_address_too`, new, for both |
| A push reaches the page that stands there now | `a_result_for_an_address_that_was_given_away_is_refused`, new |
| A run starts with the old name of a page | `a_run_goes_on_after_a_move` |
| The file that a page is counts as a new one after a move | `only_the_keeper_says_which_file_a_page_is` |

Eight break nothing that a test of the team can see:

- A recipe that passes is noticed over HTTP, by `no_key_brings_a_recipe`.
- Two hold because a decision that moves names its page at the old address, so no rule for a new decision finds it.
- Two hold because a second check refuses the same: what belongs to Factkeep does not move, and a comment is not settled where it is not. The first one only says it better.
- A page never comes back to an address that another one took, so its first and its last departure lead to the same page.
- The task that made a page is read again after a move. The code that carried it over did nothing and is gone. So is a second check that an agent has no right to approve.

**Recipes and the way to the store, 4.4.** 22 breaks, one at a time: no look for a login in the team, in its way for sealed reviews or in the app, a message that repeats what cannot be read, a field that nobody looks at, a tool that drops the recipe, each rule of what a past view may name, a server that writes past the team, and a review that changes or goes alone on its way through a move. 19 were noticed at once. Three were not, and have a test now: a playbook that the view does not show, a query of a commit later than the version itself, and a run that nobody loaded for the view.

**Decisions and seals, 6.1.** 27 breaks, one at a time, in the seal, the first yes and the first comment at an address that another page left, the refusal at an old address, how a link finds its version, and what the page and the first screen show. 19 were noticed at once. Six were not, and have a test now: the number of the first yes, a comment that is settled at its old address, a comment about another page, which is shown on the page and counted on the first screen, a source that moved and whose own source changed, and an open comment on an older version. Two are never noticed, and need not be:

- A seal without the address of the page. The sealed decision has the same link in it, so the address is under the seal twice.
- A source that two pages share is read twice. That costs time and changes no answer.

**Lists, links and favourites, 7.2.** 28 breaks, one at a time. 19 were noticed at once. Nine were not, and have a test now:

- A page whose file fits the words of a link better than the page that left the address.
- What stands at an address after its page moved and changed between two looks. The same for a source that has another page at its old address, and for one whose number is the same as that of the page that is meant.
- A favourite with something below its address, and a folder that is let go where a kept page stood before.
- A folder that went into one that is kept too, and gets a new page at its old address.
- The values that someone had seen, with an older program and with two pages that had one address.

**Steps and questions, 7.3.** 13 breaks, all noticed. For two of them the tests got a case before the run: a claim that ended without an answer, and a playbook that moves in the middle of a run.

### 8.2

25 breaks. 19 were noticed at once: no file moves; what a stopped round had moved is not found, in two places; a page out of its part is not marked; another part is as good as its own; a taken path is taken; orders move; the brake does not count them; a new page at the old address is heard of first, or takes the path of the file that leaves, or is forgotten; a page is named twice; without the index the old path counts; a new file takes a left address; the names of folders are those of keys; an order goes along; a rule without a yes counts; the team lets it out; the command names no file.

Of the others, two showed code that did nothing, because another check covers it: parts never lie inside each other. It is gone, and the check that is left was broken and noticed. A page that still says its old path, a file with the right to run, and a page that moves at that moment got cases, and those breaks are noticed now. One more condition was double, because the store refuses the same, and is gone too.

**Part 9.** 22 breaks, one at a time:

- 9 in `holds.rs` and `editor.rs`: the newest version keeps the key where it was written, the page has the name that was asked, another page at the address is the source, and the link, the citation, the news, the value, what the page rests on and the old words keep the old address. All were noticed.
- 13 in the team and the review app, by the comparison of two spaces and by the tests above. Two were missed at first, and have a test now: the views of a page leave alone, and a page comes to the place at the moment when its views leave (`a_page_that_comes_during_a_move_keeps_its_views`, which tries each moment).
- One is missed for good, because it changes nothing: whether a source is gone can be asked at its old address too, because the store leads on.

**The id from commit, time and first address.** 11 breaks.

- Noticed: the address left out of the id, the time left out, small letters taken as an id, and in SQLite the commit read anew for each id. For the last one the test got a limit first.
- Missed, because each changes nothing: a store that looks beyond the moment of a past view (three stores), the comparison of the id after the lookup, and both of these together (three stores). A read of the past finds no later version, so a third net holds. No test had asked for it, and `reads_a_fact_by_its_id` does now.

## Green

**1.1 and 1.2.** `cargo test -p factkeep-contract`: 54 passed, 0 failed.

**2.1.** The 10,000 pages are now a test of each store that keeps facts itself, and all stores share one with 300. For the vault they are written by hand first, because the store makes sure of each new file on the disk, and that alone took a minute.

**3.1, memory.** All tests of the store pass. 10,000 facts moved, and heard of, in 0.2 seconds.

**3.2, SQLite.** `cargo test -p factkeep-store-sqlite`: 92 passed, 0 failed, 4 ignored (three are for the release build or need another test to start them, one is started by the test of the kills). 10,000 facts in 0.6 seconds.

- `tests/before/format-2.sql` is a file that the build of `add-past-views` wrote, with 203 answers of that build beside it. The new program gives the same ones, apart from the id, and no row changed.
- 24 programs were killed while they brought a file with 40,000 facts to format 3. Each file had format 2 or 3 afterwards, some of them each, and every row was as before.
- The build of `add-past-views` was given a file of format 3. It said "the file has format 3, from a newer Factkeep, and this one knows 2: update Factkeep", and the file was the same byte for byte.

**3.3 and 3.4, vault.** All 64 shared tests, 10 for moves, 2 for the old vault and the 71 from before pass. 10,000 notes moved in 16 seconds on a quiet computer and in 76 beside other builds, in a build for tests. Most of it is Git and the file system, and nothing grows faster than the number of notes. The limit of this test is 240 seconds, and 60 for the other stores.

- `tests/before/vault.export` is a vault that the build of `add-past-views` wrote, with old renames, a deleted note, one that came back, one that could not be read and links. Every answer is the one of that build, apart from the id, without the setting and with a date after the history. With an earlier date the answers differ, so the comparison notices.
- A program that moves a note to and fro was killed 30 times. The note was whole at one of its two places each time, with its id, and nothing was left beside it.

**3.5, remote.** `cargo test -p factkeep-store-remote`: 106 passed, 0 failed, once the test for the news had an id of the right form. A server of the build of `add-past-views` was asked to move a page. It answered 400, "unknown field `from`", and wrote nothing. The new client turns that into "update it first". A write that uses nothing new still works with that server.

**The whole workspace.** The first `cargo xtask verify` failed. It found what the tests of the stores could not:

- `docs/commands.md` and `docs/for-agents.md` showed facts without an id, and the new code `moved` was not in the list of errors. Both are there now. The four signs of an id that come from its date are not compared, like the date.
- Eight tests compare a scope with its copy in another store. They left out the commit, because a copy has its own. An id is made from that commit, so they leave it out too.

After that, `cargo xtask verify` on the same commit but for this paragraph:

```text
2152 passed, 0 failed, 359 ignored
Totals: 35 passed, 0 failed (35 items)
verify passed
```

**Moves and the team.** Until 7.1, a team and a server refused every write that moves a fact, takes an address that was left, or brings a recipe. `stays` in `crates/team/src/writing.rs` named each field of a write, so a new field does not compile before someone has decided about it. The same holds in `crates/app/src/change.rs`.

**Files of the program before.** A program built from `c0e629b` wrote a SQLite file and a vault: 10 commits, 150 facts in one of them, a renamed fact, a page, public dates, and in the vault a note by hand that nobody committed. That program and this one then answered the same 136 questions about each, also as of a date and public by a date. Nothing differed but the id. The vault has the same commits after it. The program before refuses the new SQLite file and says to update.

**Part 4.** Facts that moved at random dates, with links by the names of any day, show the same versions in 30,000 past views as facts that never moved. Three rules came with it:

- Five places shortened the versions of a page to its artifacts before they asked for the yes. That lost the moves, so an old yes could have counted in the handbook. `artifacts` in the core keeps them.
- `artifacts`, `standing` and the others say where a page stands from its newest version. So nobody may leave that one out by hand.
- Two facts can have one key at a date that is public by. The one that was there first is shown.

With `add-past-views` at `eea5333` merged, `cargo test --workspace --no-fail-fast`: 2259 passed, 0 failed, 378 ignored. Clippy and `cargo xtask check` pass. `cargo xtask verify` as a whole and the ignored tests, such as the walks, were not run on this state.

The check `page links` has 42 lines left in 19 files. They are in the app, the review app, the team and the server, which are parts 5 to 7.

**Part 5.** `cargo test -p factkeep-app --test moving`: 17 passed, 0 failed. One of them compares random moves of pages, places and links with a small model.

**7.4.** `cargo test -p factkeep-app --test edge`: 20 passed, 0 failed. After each of ten steps a copy that was continued equals one that was begun anew, in SQLite, and at the end in a vault. A page keeps the versions, links, recipes and writers that it has at the ledger. A page that left stands at the edge under a name made of its id. So a new edge holds it too, up to the version that it left with, and the question before the copy says how many there are.

A copy refuses, before it writes anything, a page that was new at an address outside the scope which another page had left. It begins with a version above 1 there, and no store takes that number without the page before it.

**7.1.** `cargo test -p factkeep-team --test moving`: 28 tests, each over memory, SQLite and a vault, all pass. After each move, a team that followed along says the same as one that begins now: the board, the day, the tips, the journal and what waits for people. Over HTTP, `a_move_goes_around_no_right` tries seven moves with the key of an agent, and one of a page in another space.

- A page that ever got a yes, or that stands where agents work by it, moves only with the right to approve. That holds for a person too.
- The place that a draft asked for can have been left by another page since. Then a person names a place, and nothing is replaced.
- Six lines in `page links` compare addresses after both were led on. They have a list of their own, `OF_NOW`. The other list has no line of the team any more.

With all of it, `cargo test --workspace --no-fail-fast`: 2398 passed, 1 failed, 423 ignored. The one was `a_vault_with_a_folder_sys_can_be_used`. Since part 5 a vault takes a move that the scenario "A vault already has a folder sys" said it refuses, because a move no longer writes the note above. The scenario now says that the note stays as it is, byte for byte, and the test passes. Clippy and `cargo xtask check` pass.

**4.4.** `cargo test -p factkeep --test server --test command_line -p factkeep-server`: 706 passed, 0 failed. `factkeep-core` and `factkeep-app`: 329 passed, 0 failed. Clippy passes.

- A login comes in neither with `/v1/store/commit`, `/v1/team/push` nor the tool `write`, in none of four fields, also not beside a move or in a field where it makes the recipe unreadable. The test looks in the answers, the log and the files of the server.
- A past view says `{"how": "hidden", "was": "script"}` for a recipe that names what it does not show. Nobody can write that kind.

**No way around the team.** `Guarded::commit` lets a review pass its own check if it moves, because the team checks it. In the server, only the team holds the store that writes. All others hold one that refuses, so a new way past the team does not work. `a_move_goes_around_no_right` tries, with the key of an agent and of a person, to move a decision alone, to another page, and with other words, and nothing changes.

**6.1.** `cargo test -p factkeep-review -p factkeep-team -p factkeep -p factkeep-server`: 1,594 passed, 0 failed. Clippy passes for the whole workspace. Two tests came after that run, and `tests/moving.rs` passes with them: 12 passed, 0 failed.

- A yes, its seal and the comments go along with a page. Whoever has the old address open is told where the page stands now, and decides nothing before they looked there.
- Both pages were looked at in a browser, with a query and with a script that has a newer version. The line stands beside the yes, and markup in a query stays text.

**7.2 and 7.3.** The code of both together: `cargo test` for `factkeep` and `factkeep-server` 716 passed, for `factkeep-core`, `factkeep-review`, `factkeep-app` and `factkeep-contract` 503 passed, for `factkeep-team` 783 passed, 0 failed. After that only tests got new cases. Clippy passes for the whole workspace.

- **The test that the lead asked for** is `a_page_that_moved_leaves_no_old_line`: once, twice between two looks, there and back, and with a new page at the old address. Each time the list that was kept equals one that begins now.
- A link that can mean two pages was looked at in a browser, in the text and in a property. It names both with their addresses, and markup in a title stays text.
- A favourite and what someone has seen are kept by the id. An older program kept them by the address, and they get the id once, when the space is opened.
- A script gets its facts when its task is claimed. So the recipe names that commit, and not a later one of a renewal or of the answer. For a tool that needs a setting it names that moment.
- The check `page links` refused two lines of the list. They were right, and the rule stands in the core now, as `Newest` beside `Sources`. The five breaks of it were done again there, and all were noticed.
- 8.2: a page that moves takes its file along, also with another name, into a folder that is new or whose name has capitals, twice between two rounds, with changes on both sides, and without the index. A round that is killed at any call, before or after it, ends the same. Nothing is written over, a move of many files asks first, and a move out of the part is refused by the command and by the team, for people too.

**9.1.** There is no single example to move. So `a_space_whose_pages_all_moved_says_the_same` makes two spaces with the same pages, sources, decisions, comments, views, favourites, a page in the trash, a question with its answer, and tasks with a result. In one of them all of it is made at other addresses and then moved in one commit. About 100 reads of the app and of `/v1` must answer the same, right after the move, and again after 20 actions of people and agents. Left out are ids, times, names of runs, and the words of a text as they are stored. Two things differ by right: a move is news, so what changed comes in another order, and the scope of a task is a place, so it stays.

It found faults that no test of one place had:

- The app offered no choices for the properties of a page that moved.
- "Still right" wrote the old address of a source beside its new version.
- An open comment could not be judged if the old address of its page had been given away.
- A place that has views and no page of its own could not move.
- A newer version that names a source by its address of now looked as if its sources and citations had changed.

The attacks: an agent takes a rule away, a page of another space, and a yes that changes on the way are in `a_move_goes_around_no_right`. New are six who move one page at once, of whom one wins and the others hear where it is, and a page that takes the place of an approved one: an existing page never comes there, a new one waits for its own yes, and a yes for the old version does not count for it.

The list of 4.3 is empty. The check `page links` has one list left, of places that are right, each with its reason.

**9.2, what moves cost.** `evals/speed/moved.py` on 27 December 2026, release, macOS on 10 cores (arm64). Other programs kept 5 to 9 of them busy, so only the comparison of both sides counts, not the times.

- Two spaces with the same 5,000 pages at the same addresses. In one, 1,000 of them came there by a move. Open, table, search, save, a table after a save, and the start: no difference shown. **The first table after a start is slower with moves in all five pairs,** in the middle 445 against 333 ms. On a quieter computer, before the last mends, it was 235 against 208 ms. The memory went from 92 to 96 MB.
- The program before identity (`5492385`) against `a29ceec`, without any move: `speed.py compare` says "no difference shown" for each number of `pages` and `history`. With 5,000 pages some middle values rose by less than it can see: a table from 2.2 to 3.5 ms, opening from 1.6 to 2.5 ms. Many other joined branches lie between the two.

One folder that gets another name, there and back, six times:

| Pages in it | Entries | Commits | The move | First list after it | The same list again |
| --- | --- | --- | --- | --- | --- |
| 10 | 10 | 1 | 5.8 ms | 2.3 ms | 0.8 ms |
| 1,000 | 1,000 | 2 | 161 ms | 74 ms | 1.3 ms |
| 10,000 | 10,000 | 20 | 1.7 s | 0.87 s | 4.8 ms |

**A server takes 1,000 names in one commit, so it moves at most 500 pages at once.** A larger folder goes in parts, and others can see it half moved. The scenario "A place moves with all that is in it" holds in the stores, and not over a server.

After part 9: `cargo test` for the crates core, review, team, server, app, sync, the command line and `xtask`: 2,054 passed, 0 failed, 428 ignored. Clippy passes for the whole workspace.

**The id from commit, time and first address.** On the first form of the change `contract`, `core`, `conformance`, `review`, `app`, `team`, `mcp` and the three stores gave 2,357 passed, 1 failed, 597 ignored. The one was `moves_a_place_of_10000_facts` in the vault: 240.2 seconds with a limit of 240, beside other builds. Alone it took 35 and 29 seconds. Then the lookup got a map for each commit, and `contract`, `conformance`, `app` and all four stores gave 682 passed, 0 failed, 15 ignored. After the last line in the shared suite, its tests ran again in the three stores, 65 each, without the one of 10,000, which ran in SQLite.

10,000 facts of one commit, read by their ids in a build for tests: 0.08 seconds in memory, 0.5 in SQLite, 0.13 in a vault.

The files that an earlier program wrote (`before.rs` in SQLite and in the vault) give the same answers apart from the id, and no row changed. Clippy for the whole workspace and `cargo xtask check` are clean. Of the server, 78 tests of the index and one of `changed` were run.

## Not run

- `cargo xtask verify` as a whole and the walks were not run after 7.1.
- A claim, or the first comment on a page, can come at the very moment of a move, after its own look at the page. The store follows a key that is only read, so it does not refuse. No test covers that order.
- Nothing here ran on Linux or Windows.
- An edge does not notice if a page that is outside its scope now cannot be read at the ledger.
- "A favourite moves out of sight" is tested with a page that no list shows, because it is in the trash. No rule says yet which person may see which place.
- A page that moves and cannot be read at its new address keeps its old line until it can be read.
- An answer names the commit of its claim. A fact that came at the same moment can be in that commit and not in the answer. The links of the answer name each version exactly.
- 8.2: on a disk that cannot rename without writing over, the file gets a second name, and the first one goes to the trash here. No such disk was tried.
- **Waits for the owner, and then replaced:** 8.1, a renamed file moves its page. `identity` says that an agent must not move a page that has a yes, and `folder-sync` says that a renamed file is the same page. Nothing of 8.1 is written. The change `keep-one-tree` answers it.
- After the mends of part 9, the walks and `cargo xtask verify` as a whole were not run.
- A folder with more than 500 pages does not move in one commit over a server. See 9.2.

**The id from commit, time and first address.** The command line, the rest of the server, the documents, the walks, the tests of the web client and `cargo xtask verify` were not run. `docs/openapi.json` and the ids in the documents were changed by hand. The store over HTTP gives on what the server says, and was not run against a real one with the new ids. A space of a build from before was not opened as a whole. That two addresses of one commit give one id is not refused.
