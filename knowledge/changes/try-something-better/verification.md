# Verification

## 1.1 and 1.2, the shape and the rule

The shape and the rule were written together with their tests. So the red runs were made with the rules taken out: the limits, the places in `reserved.rs`, and five lines of `trying.rs`.

```text
$ cargo test -p factkeep-contract
test suggestion::tests::it_is_read_as_it_was_written ... FAILED
test suggestion::tests::its_place_names_the_page_and_the_agent ... FAILED
test suggestion::tests::what_is_not_whole_is_named ... FAILED
test result: FAILED. 68 passed; 3 failed

$ cargo test -p factkeep-core trying
test trying::tests::it_asks_with_all_results_and_goes_on_when_all_are_read ... FAILED
test trying::tests::the_first_version_that_a_person_judged_counts ... FAILED
test trying::tests::the_same_words_are_the_same_idea ... FAILED
test trying::tests::what_is_over_stays_over ... FAILED
test result: FAILED. 0 passed; 4 failed
```

With the rules, 98 tests of `factkeep-contract` and 273 of `factkeep-core` pass, and clippy says nothing.

## 2.1 to 2.3, the team

The code was written before its tests again. So the red runs were made afterwards: each rule was taken out alone, and `cargo test -p factkeep-team --test suggesting` had to notice it.

| Taken out | Red |
| --- | --- |
| Only the agent itself names results and withdraws | `only_the_agent_itself_names_results`, `the_agent_takes_its_idea_back` |
| A page of someone else is no result | `results_are_its_own_work` |
| A result counts once | `results_are_its_own_work` |
| A page from before is no result | `results_are_its_own_work` |
| The same words after a no, and one idea at a time | `a_no_is_kept`, `one_idea_at_a_time_for_a_page` |
| `agent.toml` cannot be tried | `the_words_can_be_in_a_handbook` |
| A plain push writes no suggestion | `nobody_writes_one_as_a_fact` |
| No yes while a result is not judged | `a_yes_to_what_nobody_read_is_refused`, `trying_longer` |
| No yes over a change that waits | `a_yes_after_the_page_changed` |
| A yes says which page was read | `a_yes_to_what_nobody_read_is_refused` |
| A judgement that changed is noticed | `a_yes_to_what_nobody_read_is_refused` |
| A suggestion that changed is noticed | `a_yes_to_what_nobody_read_is_refused`, `two_people_decide_at_once` |
| What comes back is named | `a_yes_is_taken_back` |
| The person who looks after the agent decides | `who_decides`, `it_waits_for_a_person_once` |
| A locked page is not changed | `a_page_that_moved_is_locked_or_went` |
| The list asks who may read | `a_page_that_someone_may_not_read`, `one_that_nobody_can_read_is_named` |
| A claim asks who may read | `the_walls_hold_everywhere` |
| The journal asks who may read | `the_walls_hold_everywhere` |
| A result is no news of its own | `it_waits_for_a_person_once` |
| A yes is told once | `the_journal_tells_each_step_once` |

### Tests that were wrong

The first run over 2.1 and 2.2 had 42 of 46 green. Two tests failed in it, each over two stores, and both expected something wrong:

- `results_are_its_own_work` looked for the words "is for" in the refusal of the page itself as a result. The refusal was right, and says "it is the page that the new words are for". The test now looks for "that the new words are for". The code did not change.
- `a_page_that_moved_is_locked_or_went` wrote pages without saying which version it had read. The store refused the test's own write with `MissingExpectation`, before any suggestion was asked about. The test now names each version. What it asks of a suggestion did not change.

### A mistake that a test found

With its own writes right, `a_page_that_moved_is_locked_or_went` failed once more, and this time the code was wrong. For a page in the trash the refusal said "decide about that version first", which helps nobody. The trash is now named first. The test did not change.

### All of it

On the base `cc1d3e9`, before the new shapes of the store are taken in:

```text
$ cargo test -p factkeep-team
26 test programs: 858 passed, 0 failed
$ cargo test -p factkeep-team --test suggesting vault -- --ignored
test result: ok. 32 passed; 0 failed; 0 ignored
$ cargo clippy -p factkeep-team --all-targets
no warning
$ cargo fmt --check -p factkeep-team
no difference
```


### On the new base, and results that a reader may not read

The base `51d5a43` is taken in, with the new shapes of a link and of what cannot be read. The rule about hidden results came with it. Each part of it was taken out alone, and `a_result_that_someone_may_not_read` was red each time:

- no yes and no longer while a result is hidden
- no title of a hidden result
- no name of a judgement about it
- the same answer for each guess at such a judgement
- the agent names nothing that the one who decides may not read

```text
$ cargo test -p factkeep-team
860 passed, 0 failed
$ the same test programs with `vault --ignored`
379 passed, 0 failed
$ cargo test -p factkeep-contract -p factkeep-core
373 passed, 0 failed
$ cargo clippy -p factkeep-contract -p factkeep-core -p factkeep-team --all-targets
no warning
```


### On the second join, `e726e20`

```text
$ cargo test -p factkeep-team
862 passed, 0 failed, and 380 over the vault. One rule of another change was still in the code and had one test in each store.
$ cargo test -p factkeep-store-vault
160 passed, 0 failed, 6 ignored
$ cargo test -p factkeep-contract -p factkeep-core
413 passed, 0 failed
$ cargo test -p factkeep-server -p factkeep
771 passed, 2 failed, 100 ignored
```

The two are `people_actions::a_page_is_kept_at_hand_by_its_id`, which heard "the lists of this space are being prepared", and `news::sleepers_hold_up_neither_others_nor_the_end`. Other builds ran at that time. Alone, each passed five times out of five.

The first build of the server found that a claim over MCP did not pass on what an agent tries. It does now. No test shows that yet, because nothing can be suggested over the server before part 3.

### If nobody can say who looks after the agent

The server reads that from the file with the keys. The team only knew "someone" or "nobody", and for "nobody" anyone who may approve decides. So a file that cannot be read would have let others decide. The new part of `who_decides` was red first:

```text
$ cargo test -p factkeep-team --test suggesting who_decides
test who_decides::memory ... FAILED
test who_decides::sqlite ... FAILED
called `Result::unwrap_err()` on an `Ok` value: Dependency { key: Key("sys/suggestions/…/agents/writer/3"), version: Version(2), id: None }
```

Now that is refused, and nothing is written:

```text
$ cargo test -p factkeep-team --test suggesting
66 passed, 0 failed, 33 ignored
$ cargo test -p factkeep-team -p factkeep-mcp
864 passed, 0 failed. What needs a vault did not run again.
$ cargo clippy -p factkeep-team -p factkeep-mcp --all-targets -- -D warnings
no warning
```

### Part 3, on the third join, `91aa062`

The code was written before its tests, because no server could be built then. In the first run four of the nine new tests were red. For three the test was wrong:

- `they_are_listed_part_by_part` wanted 404 for an address that no page can have. The answer is 400 and says how an address looks.
- `nobody_gets_around_the_person` wanted 403 for a person who suggests. The answer is 400 and says to change the page itself.
- `a_yes_writes_the_file_of_a_handbook` wrote `ask` in `agent.toml`, where the word is `asks`.

Running it showed three mistakes in the program:

- A refused `suggest` said "your push is written" and "nothing was written" in one breath. It now says that the work must not be pushed again.
- A plain write to `sys/suggestions/` was refused, but with a hint about tasks. It now names `factkeep suggestion begin`.
- The first page of the help did not name `suggestion`, so two older tests were red. With the new line that page was too long. Three explanations are shorter now, and the limit is the same.

Then each of these was broken alone, and a test had to notice it:

| Broken | Red |
| --- | --- |
| A browser says what it showed | `an_agent_tries_and_a_person_says_yes` |
| An old look decides nothing | `an_agent_tries_and_a_person_says_yes` |
| The answer to a yes names the new version of the page | `an_agent_tries_and_a_person_says_yes` |
| A claim over MCP passes on what the agent tries | `an_agent_does_it_all_with_its_tools` |
| A `suggest` that cannot be read stops the push | `an_agent_does_it_all_with_its_tools` |
| Tips and facts are no results | `an_agent_does_it_all_with_its_tools` |
| Tried words are not in the handbook of a claim | `a_yes_writes_the_file_of_a_handbook` |
| Who logged the agent in decides | `whoever_logged_the_agent_in_decides`, `an_agent_tries_and_a_person_says_yes` |
| A list that changed says so | `they_are_listed_part_by_part` |
| The address names the rule for people | `the_rules_that_the_server_holds_are_in_the_list` |
| A command decides only about what was shown | `the_same_is_typed_on_a_server_and_on_a_file` |

```text
$ RUST_TEST_THREADS=4 cargo test -p factkeep-server -p factkeep
806 passed, 0 failed, 101 ignored
$ cargo test -p factkeep-contract -p factkeep-core -p factkeep-mcp -p factkeep-team -p factkeep-review -p xtask
1455 passed, 0 failed, 388 ignored
$ cargo clippy (contract, core, mcp, team, server, factkeep) --all-targets -- -D warnings
no warning
$ cargo xtask check
14 checks ok
```

Not run: `cargo xtask verify` as a whole, the walks in a browser, and what needs a vault. No screen shows suggestions yet.
