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
| A move, a left address or a recipe comes in from outside | `no_key_moves_a_page`, for each of the three |
| A copy to an edge looks only at the key of now, or only at those of before | `a_page_that_moved_stops_the_copy`, until 7.4 took its place |

**Moving by command.** 23 breaks in `crates/app`, one at a time. 19 were noticed at once: comments that stay behind or go along from the page below, an agent that moves into or out of a place with power or a page with a yes, a move that does not say what needs a new yes or is still stale, a place that moves into itself, a lock that nobody looks at, a write that leads on, an address taken without the word, a source kept under an old name, a needless version for a new spelling, an old name that finds nothing, a public view that forgets who stood there or shows later versions, `explain` by the key, and `init` that switches renames on always or never. The others now have a test:

| Broken | Noticed by |
| --- | --- |
| Only the last decision stops an agent, not an earlier yes that still counts | `an_agent_moves_nothing_that_a_person_approved`, after a page with a yes and a later refusal was added |
| Who reads one fact follows its link to the page that stands there now | `an_address_is_given_away_only_by_word`, after it reads that one fact alone |
| The comment with the reason of a refusal is not found after a move | `the_reason_of_a_refusal_goes_along`, new |
| A list of a place in the past leaves out what moved away | `a_view_of_the_past_is_as_it_was`, after a fact was added on which nothing rests. The first try of this break did not fit the code and broke nothing |

**Moves in a copy, 7.4.** 16 breaks in `crates/app`, one at a time. 15 were noticed at once: a page that leaves keeps its new address or is still shown, moves without a new version left out, a stopped copy that brings a step twice, leaves the rest of a commit out or does not say what is left, a number that does not fit found too late, a page that left and that nobody looks for or that counts as missing, a new page at an old address without the word for it, no comparison with the ledger, old versions with their old date, reviews left behind, no count of those that left, and a page written twice. One was not:

| Broken | Noticed by |
| --- | --- |
| The recipe of a version stays behind | `a_copy_takes_every_move_along`, after two of its pages got a recipe |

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

**Moves and the team.** Until part 7, a team and a server refuse every write that moves a fact, takes an address that was left, or brings a recipe. `stays` in `crates/team/src/writing.rs` names each field of a write, so a new field does not compile before someone has decided about it. The same holds in `crates/app/src/change.rs`.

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

## Not run

- Nothing here ran on Linux or Windows.
- An edge does not notice if a page that is outside its scope now cannot be read at the ledger.
