# Verification

Part 1, a script that is asked. The other parts add to this file.

## Red

The tests were written before the code, on 26 December 2026.

- `cargo test -p factkeep-team --test bundles`: `0 passed; 16 failed; 8 ignored`. 14 said `Invalid("not built yet")`. In 2 a wrong bundle was taken without a word: `called Result::unwrap_err() on an Ok value`. The 8 are those for a vault, which run with `--ignored`.
- `cargo test -p factkeep --test server bundles::`: `0 passed; 12 failed`, all with "unrecognized subcommand 'runner'" or "'query'".

Two tests came after the code, so they have no red run: `nothing_goes_on_after_an_answer`, which one of the breaks below turns red, and `a_store_in_a_file_has_tools_too`, which nothing has turned red yet.

## Green

```text
$ cargo xtask verify
1218 passed, 0 failed, 151 ignored   (added up from its test results)
Totals: 30 passed, 0 failed (30 items)
verify passed
```

Runs before it failed on what other tests guard: the guide did not name three new options, the words "not proof" in `find` had been shortened away, the login test did not say what a login gets from the three new routes, and the words of the MCP tools were 7 characters too long. The words and the guide were repaired. The login test got the three routes, and nothing in it was taken out.

## Broken on purpose

Each change was made alone, the 14 tests of `bundles::` in `crates/cli/tests/server` ran, and the change was taken back.

| Change | Noticed by |
| --- | --- |
| A question is given out without looking at the approval | `an_allowed_version_is_not_run_until_it_is_approved` |
| Every version of a bundle that was allowed once may run | `an_approved_version_is_not_run_until_it_is_allowed` |
| The script gets the environment of the runner | `a_script_finds_no_key` |
| Values of settings are not taken out | `a_password_is_not_kept`, `a_script_finds_no_key` |
| Only the script is ended, not what it started | `a_slow_script_ends_with_all_that_it_started`, `a_script_ends_with_its_runner` |
| Its group is ended, but not a child that left the group | `a_slow_script_ends_with_all_that_it_started` |
| What a script leaves behind goes on | `nothing_goes_on_after_an_answer` |
| The guard does not hear that the runner is gone | `a_slow_script_ends_with_all_that_it_started`, `a_script_ends_with_its_runner` |
| A wrong answer is taken | `a_wrong_answer_is_refused_whole` |
| The settings of one workspace count in another | `a_runner_sees_only_its_own_workspace` |

## A real run

On macOS, with an invented shop, a server of its own and a settings folder for each of the two computers. The script read a small SQLite file that only the setting `SHOP_DB` named.

1. An agent proposed the bundle. Its question was refused: no version was approved.
2. A person approved version 1 with their own key. The question then waited, and the runner started nothing: "version 1 of this bundle may not run on this computer yet".
3. `factkeep runner allow` showed both files, and with `--saw 1` it allowed them.
4. The agent `agents/writer` asked over the command line and had the answer after 0.3 seconds: "**green** sold best: 410. 36 are left." It rests on `shop/orders/may` version 1.
5. The same agent asked over MCP with `query` and got the same report, with the version of the bundle and of the fact.
6. The runner ended at once after Ctrl-C. Neither its key nor the value of the setting was in the folder of the server.

## Not run

- **Windows and Linux.** The code that ends a script there has not run yet. CI has to show it.
- A real agent that finds and uses `query` by itself. That is the trial of part 4.
- A runner that works for days, and two runner programs at once. That one answer is kept from two runners is tested in `crates/team`, with two names and no programs.

# Part 2: an agent gathers and reports

## Red, part 2

The tests were written before the code, on 26 December 2026.

- `cargo test -p factkeep-team --test bundles`: `14 passed; 14 failed; 14 ignored`. The 14 are the 6 new tests and the changed `a_bundle_is_checked_when_it_comes`, each over two stores. Those that hand in a new bundle said "`tools.report.agent` cannot be used yet: leave it out", or the same of `first`.
- `cargo test -p factkeep --test server bundles:: agent_tools::`: `14 passed; 13 failed`. All 13 are new, and no bundle with an agent or `first` was taken.

Written after the code, so without a red run: `one_agent_works_on_one_question_at_a_time`. A break below turns it red.

The tests then found two faults in the new code. A question whose approval was taken back stopped every plain `claim` of its agent. And the titles of earlier answers brought words of the question into `TASK.md`.

## Broken on purpose, part 2

Each change was made alone, the tests of `agent_tools::` ran, and the change was taken back.

| Change | Noticed by |
| --- | --- |
| The approval is not looked at for an agent | `an_agent_starts_only_as_the_computer_says` and 8 others |
| Any files of an allowed bundle count | `an_agent_starts_only_as_the_computer_says` |
| The question is added to the command line | `an_agent_puts_the_answers_together` |
| The agent keeps the `FACTKEEP_…` of the runner | `an_agent_puts_the_answers_together` |
| Titles of earlier answers stand in `TASK.md` | `an_agent_puts_the_answers_together` |
| The program may lie in the folder of the task | `the_program_never_comes_from_the_folder_of_a_task` |
| The time limit is ten times as long | `an_agent_ends_at_its_time_limit` |
| Only the program is ended, not what it started | `an_agent_ends_at_its_time_limit`, `an_agent_ends_with_its_runner` |
| Questions after a failure wait on | `no_agent_starts_after_a_failure` |
| An agent that hands nothing in is not told to the team | `an_agent_that_hands_nothing_in_fails`, `an_agent_ends_at_its_time_limit` |
| Its last words go to the team | `an_agent_that_hands_nothing_in_fails` |
| Starts in a day are not counted | `an_agent_starts_only_so_often_in_a_day` |
| One agent works on many questions at once | `one_agent_works_on_one_question_at_a_time` |

The break with the last words was not noticed at first: the test looked for a password with a `"` in it, which a store writes in another way. The test now looks for the part before it.

## Green, part 2

```text
$ cargo xtask verify
1259 passed, 0 failed, 157 ignored   (added up from its test results)
Totals: 31 passed, 0 failed (31 items)
verify passed
```

Runs before it failed on a style rule in a new test, and twice on the settings in `docs/commands.md`, which stood in a block that the test of the guides does not know.

## Not run, part 2

- **A real agent** (2.3). The program in these tests is a stand-in that writes files and runs `factkeep push --done`. So it is not shown that `start = ["claude", "-p", "Follow TASK.md"]` has the permissions it needs, or that a real agent follows no orders in a question.
- Windows and Linux.
- An agent tool on a store without a server, started by the runner.
- The tests of bundles over a vault, which run with `--ignored`.

# Part 3: events ask

## Red, part 3

The tests were written before the code, on 26 December 2026.

- `cargo test -p factkeep-team --test bundles`: `26 passed; 22 failed; 24 ignored`. The 22 are the 10 new tests and the changed `a_bundle_is_checked_when_it_comes`, each over two stores. Most said "`triggers.price-moved` cannot be used yet: leave it out".
- `cargo test -p factkeep --test server -- bundles:: agent_tools::`: `28 passed; 4 failed`. All 4 are new.

The rules in core were written together with their tests, so those have no red run. Written after the code, so also without one: `a_write_without_a_claim_follows_from_the_last_work`, `nobody_takes_the_place_of_an_event`, `a_new_approval_gives_no_second_day` and `what_lies_below_plugins_is_no_event`. The breaks below turn each of them red.

Two tests of the command line were corrected after the code: one read a field of the board under a wrong name, and one wrote a new version without saying which it had read. What they check stayed the same.

## Broken on purpose, part 3

Each change was made alone, the tests ran, and the change was taken back.

| Change | Noticed by |
| --- | --- |
| How far a trigger is, is never kept | `too_many_changes_ask_only_so_often` and 2 others |
| The key of a question does not follow from the event | `an_event_from_outside_asks_once`, `nobody_takes_the_place_of_an_event` |
| The work of its own tool starts it | `a_trigger_is_not_started_by_its_own_work`, `a_write_without_a_claim_follows_from_the_last_work` |
| Changes below `plugins/` start it | `what_lies_below_plugins_is_no_event` |
| The depth starts again with each event | `bundles_that_start_each_other_end` |
| A write without a claim comes from nowhere | `a_write_without_a_claim_follows_from_the_last_work` |
| Another name of the session hides where a write comes from | `a_write_without_a_claim_follows_from_the_last_work` |
| No limit for a day | `too_many_changes_ask_only_so_often` and 2 others |
| It goes on after five failures | `a_trigger_that_fails_stops_until_it_is_approved_again`, `it_stops_at_each_limit` |
| A refused answer is no failure | `a_trigger_that_fails_stops_until_it_is_approved_again` |
| A new approval starts nothing again | `a_trigger_that_fails_stops_until_it_is_approved_again`, `only_an_approved_and_allowed_version_has_triggers` |
| The same approval a second time is not written | `a_trigger_that_fails_stops_until_it_is_approved_again` |
| Files that the computer does not allow | `only_an_approved_and_allowed_version_has_triggers` |
| An approval begins the count of the day again | `a_new_approval_gives_no_second_day` |
| Nobody is told that it stopped | `too_many_changes_ask_only_so_often` and 2 others |
| Anyone can give the reason of an event | `nobody_takes_the_place_of_an_event` |
| Every missed morning counts | `a_time_of_day_comes_once_a_day`, `what_happened_meanwhile_asks_for_the_newest` |
| The question forgets its event | `a_change_asks_once` and 4 others |
| The script does not hear of the event | `an_event_from_outside_asks_once` and 2 others |
| The agent reads the event as our words | `an_agent_reads_what_happened` |
| `runner allow` does not show the triggers | `a_change_asks_once_with_two_runners` |
| `runner --once` asks nothing for the triggers | `a_runner_that_was_off_asks_for_the_newest` |

The break with changes below `plugins/` was not noticed at first, because the rule about its own work also held them back. `what_lies_below_plugins_is_no_event` was written for it.

## Green, part 3

```text
$ cargo xtask verify
1340 passed, 0 failed, 176 ignored   (added up from its test results)
Totals: 31 passed, 0 failed (31 items)
verify passed
```

The tests of bundles over a vault ran too, with `--ignored vault`: `28 passed; 0 failed`.

## Not run, part 3

- **A real agent** (2.3), so also none that an event started.
- A runner that goes on over a day: the clock is moved in the tests of the team, and no test waits for a real time of day.
- Events of a store without a server, with the runner.
- Many events at once: how long a commit with 100 questions takes was not measured.
- Windows and Linux.
- The browser walks. No page changed, and the page of the bundles is part 4.

# Part 4: people

## Red, part 4

On 26 December 2026, before the code: `cargo test -p factkeep --test server -- plugins:: pages:: logins:: bundles::` gave `43 passed; 10 failed`. The 10 are the 5 new tests in `plugins.rs`, 4 of the pages and 1 of the logins, which all ask for the new page.

**A fault of part 3 came up.** `a_change_asks_once_with_two_runners` failed once while the computer was busy. A change that came after a runner had looked for events, and before it looked for questions, was seen only at the next change, or after up to 50 seconds. The new test `a_change_in_between_is_not_missed` was red ("the change waits", after 30 seconds) and is green since the runner waits from the look before.

Written after the code, so without a red run: `each_part_has_a_limit`, `a_tool_gets_only_so_many_facts`, `only_so_many_scripts_run_at_once`, `the_page_names_the_runner_and_what_was_refused`, `a_tool_is_tried_with_its_triggers_and_twice`, and what the older tests now say about the page. The breaks below turn each of them red.

## Broken on purpose, part 4

Each change was made alone, the tests ran, and the change was taken back. The limits on what a script may see and do, and on triggers, are in the tables of parts 1 to 3.

| Limit | Changed to | Noticed by |
| --- | --- | --- |
| 900 seconds for a run | 9,000 | `each_wrong_part_is_named` |
| 500 facts in an answer | 501 | `each_part_has_a_limit` |
| 50 tools in a bundle | 51 | `each_part_has_a_limit` |
| 50 triggers in a bundle | 1,050 | `each_part_has_a_limit` |
| 100 words in `run` | 101 | `each_part_has_a_limit` |
| 20 scopes in `reads` | 21 | `each_part_has_a_limit` |
| 20 tools in `first` | 21 | `what_comes_later_is_refused_by_name` |
| 300 characters in `about` | 301 | `each_part_has_a_limit` |
| 100 questions a day for a trigger | 1,000 | `each_wrong_part_is_named` |
| 5 failures in a row | 6 | `a_trigger_that_fails_stops_until_it_is_approved_again` |
| 10 tasks deep | 12 | `bundles_that_start_each_other_end`, `questions_that_ask_each_other_end` |
| 1,000 facts for a tool | 1,001 | `a_tool_gets_only_so_many_facts` |
| 200 characters for an event | 201 | `an_event_from_outside_asks_once` |
| `at_once` of at most 32 | 33 | `a_version_is_allowed_beside_what_stands_there` |
| As many scripts at once as `at_once` says | 100 more | `only_so_many_scripts_run_at_once` |
| 1 MB for an answer | 8 MB | `a_wrong_answer_is_refused_whole` |

| Change to the page, the runner or `plugin test` | Noticed by |
| --- | --- |
| The page does not say that the limit of a day stopped a trigger | `too_many_changes_ask_only_so_often` |
| It does not say that failures did | `a_page_shows_what_a_bundle_does` |
| It does not say that the depth did | `bundles_that_start_each_other_end` |
| A trigger that was approved again still looks stopped | `a_page_shows_what_a_bundle_does` |
| A changed file is called the same | `a_page_shows_what_a_bundle_does` |
| A refused answer looks like a good one | `the_page_names_the_runner_and_what_was_refused` |
| An agent that answers is called the runner | `the_page_names_the_runner_and_what_was_refused` |
| The runner waits from the newest look | `a_change_in_between_is_not_missed` |
| `plugin test` does not say what it runs | `a_folder_is_tried_without_a_store` |
| It takes a script that follows an order | `a_script_that_obeys_or_guesses_fails` |
| It takes one that ignores `protocol`, or fails without a word | `a_script_that_obeys_or_guesses_fails` |
| It does not try an unknown field | `a_script_that_obeys_or_guesses_fails` |
| It shows the value of a setting | `a_tool_is_tried_with_the_request_of_its_author` |
| It goes on without a setting | `a_tool_is_tried_with_the_request_of_its_author` |
| It takes a request with facts that no runner would give | `a_tool_is_tried_with_the_request_of_its_author` |
| It does not try the triggers | `a_tool_is_tried_with_its_triggers_and_twice` |
| It does not say that a second answer differs | `a_tool_is_tried_with_its_triggers_and_twice` |

**One break was not noticed, and cannot be:** the page without its check for the role `read`. No key has less than that, and a request without a key is refused before, which `logins.rs` tests for this page too.

## Green, part 4

```text
$ cargo xtask verify
1359 passed, 0 failed, 179 ignored   (added up from its test results)
Totals: 31 passed, 0 failed (31 items)
verify passed
```

Run beside it:

- All browser walks, `cargo test -p factkeep --test server walk:: -- --ignored --test-threads=1`: `15 passed; 0 failed`. One is new, and the walk of the phone opens this page too, with long names.
- The tests of bundles over a vault, with `--ignored vault`: `30 passed; 0 failed`.
- The guide of the kit, from top to bottom: `every_kit_works_as_it_is`, a part of the verify above.

## Not run, part 4

- **A real agent** (2.3), which waits until the other measurement is over.
- **The trial** (4.5). Only its rules and a guess of its price are written, and its harness is not built. The owner has not seen them yet.
- `factkeep plugin test` and the page on Windows and Linux.
- A page with very many bundles or questions: how long it takes was not measured.

## Where a person approves

26 December 2026. On a server, `query` and `runner allow` named a command that decides nothing with the login of a computer. "Allowed but not approved" now says what both must hear. Its test failed first:

```text
test bundles::an_allowed_version_is_not_run_until_it_is_approved ... FAILED
    It is not approved, so nobody can ask it yet: a person runs `factkeep approve shop/plugins/sales --saw 1`.
```

The same words were in two more places, which now name the page too: why a trigger does not ask, and the task that says why one stopped.

| Break | Noticed by |
| --- | --- |
| The server names the command | `an_allowed_version_is_not_run_until_it_is_approved` |
| `runner allow` names the command | the same |
| The page has no address of the server | the same |
| What a runner says about a trigger has no address | the same |
| A stopped trigger names the command | `behind_a_server_the_page_is_named` |
| A store without a server names a page | `without_a_server_the_command_approves`, and four more |

**Not changed:** `factkeep agent pull` still names the command on a server too, and a test holds that. A stopped trigger that was written before keeps its old words.
