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
