# Verification

Both halves together, with release/0.3.0 at cc8f1ee9, on 30 December 2026.

## Red

The tests were written beside the code, and nothing was compiled before both were there. So each red run is from later: the finished tests, with one part of the code taken out.

```text
$ cargo test -p factkeep-team --test work_pages
the changes of any person count as the order      98 passed; 6 failed: another_person_answers, another_person_changes_a_sentence, whom_it_is_for_changes_a_sentence
the changes of anybody count as the order         92 passed; 12 failed: also an_order_in_an_answer, an_order_in_the_title, somebody_else_writes_an_order_into_it
an agent can take what is still being written     96 passed; 8 failed: ana_still_writes, ana_does_it_herself, taken_back, the_page_changed_meanwhile
handing over does not ask for the newest version  102 passed; 2 failed: the_page_changed_meanwhile
```

The trash, with the code of before:

```text
$ cargo test -p factkeep-team --test work_pages --test planning -- throw thrown trash
a_yes_to_the_plan_is_none_to_the_trash: starting the plan threw it away
the_page_of_the_work_is_thrown_away: nobody begins
an_agent_throws_the_plan_away: and she is asked, once
2 passed, 12 failed
$ cargo test -p factkeep-team --test work_pages --test planning -- question_off
0 passed, 8 failed: an answer, a box, a title and a new plan each took the question off
```

Three faults showed only when both halves ran:

- Over MCP, an agent heard nothing of `seen` and `questions`, because the words about a plan took their place. `an_agent_reads_the_page_over_mcp` found it.
- What an agent made of a page that was handed over waited for no yes. The walk `the_whole_journey` found it. The test of that scenario was too weak. Now it fails without the fix: `Ana is asked for her yes, left: [], right: [letters/lamp]`.
- The manual page for `push` was 446 characters too long.

## Green

```text
$ cargo test --workspace --no-fail-fast
4895 passed, 1 failed, 1148 ignored
$ cargo test -p factkeep --test server walk:: -- --ignored
182 passed; 1 failed
```

- The two that failed were the manual page for `push` and a line in the walk `away` that was changed by mistake. After both were corrected, they passed, with all tests of the tools and of the manual. The whole was not run again.
- `cargo clippy --workspace --all-targets -- -D warnings`: nothing. `cargo xtask check`: all ok.
- The app: 989 tests passed, and its types are right.
- The descriptions of the tools stay below 9,700 characters, which their test holds.
- Nine walks opened the window for a new task, or the one with a question. Both are pages now, so these walks go through the page. Two walks are new: a plan from its first yes to its second one, with the question about the trash between them, and an agent that asks and says what it saw.

## After that

What a walk on a real server and a second reading of the code asked for. Red, each time with one part of the code taken out:

```text
$ cargo test --workspace --test work_pages --test planning
opening a task asks for a yes                     192 passed; 2 failed: a_task_that_needed_no_yes
writing on an opened page changes nothing         190 passed; 4 failed: also ana_writes_on_an_opened_page_while_an_agent_works
the words of an agent count too                   192 passed; 2 failed: a_task_that_needed_no_yes
no line says who had it                           192 passed; 2 failed: who_had_it_last
no line says that it was thrown away              190 passed; 4 failed: the_page_of_the_work_is_thrown_away, a_plan_without_a_yes_is_thrown_away
an answer may be dropped                          192 passed; 2 failed: an_agent_writes_the_page_anew
the words of a person do not count at a plan      192 passed; 2 failed: a_waiting_plan_with_words_of_a_person
a message asks for no yes                         3 failed: what_came_of_a_message, what_an_agent_makes_of_a_message_waits_for_a_yes
$ cargo test --workspace --test server
the side lists work without a place               1 failed: a_page_of_work_without_a_place_is_with_the_tasks
no place names its task                           1 failed: the same
nothing says what to ask first                    1 failed: the_folder_says_what_to_ask_first
```

Files in a page of work, with the code as it was:

```text
what_lies_in_the_page_of_the_job: a file put in before the yes to the plan reached no step
what_does_not_come_along_is_said: nobody said that 3 of 23 pages stayed away
one_large_file_does_not_stop_the_work: version 1 of `reports/film` cannot be put into a folder: 104857601 bytes
a_real_file_comes_with_the_work: the new words did not say how to get what is linked in them
```

A file that was put in before the claim came with each byte already.

Green, at 91278b0f: all tests, 4913 passed and none failed. The walks, 182 passed and 1 failed: `a_plan_is_started_on_its_page` waited for a button that the app no longer shows after a no. It was corrected, and the 7 walks for work passed. The app: 1014 tests passed. After the four mends for files, only the crates that they changed were tested: 3344 passed, none failed.

A result in the place of its order, with the code as it was:

```text
a_result_in_the_place_of_its_order: a person answered on `a-letter`, and your text leaves that out
a_step_leaves_the_page_of_its_job: called `Result::unwrap_err()` on an `Ok` value, with version 2 of the page of the job
an_answer_with_several_lines: the list stood in one line
an_agent_over_mcp_gives_the_result_a_name_of_its_own: nothing named a place for the result
a_folder_gives_the_result_a_name_of_its_own: TASK.md named `outputs/reports/may.md`
a_terminal_shows_a_job_in_lines: `\u{a}` stood where a line ends
without the look at an agent that leaves out its claim: 120 passed; 2 failed: a_result_in_the_place_of_its_order
```

The test of the folder renames its file to the name that the refusal gives, and pushes again. It does so for a file in `outputs/` and for one in `inputs/`, after a person answered. `from_the_work_to_its_result` was green before the change: the page led to its result already.

Green with it: the four changed crates, 3358 passed and none failed. The walks for work, parts, the trial and the keys passed. The app: 1059 tests passed.

## Not run

- Four tests of the runner that the owner has not allowed: `what_left_the_agent_ends_with_it`, `a_message_is_not_given_twice_when_the_runner_is_killed`, `stop_ends_the_work_and_gives_the_task_back` and `an_agent_that_uses_too_much_is_stopped`.
- `cargo xtask verify`, because it runs the four.
- The tests over a vault, the walks that make pictures, and the walk `demo`.
- Part 4 of the tasks: no real agent has worked by a page yet, so nothing says how good the work gets.
