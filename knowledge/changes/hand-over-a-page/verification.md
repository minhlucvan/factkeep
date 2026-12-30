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

## Not run

- Four tests of the runner that the owner has not allowed: `what_left_the_agent_ends_with_it`, `a_message_is_not_given_twice_when_the_runner_is_killed`, `stop_ends_the_work_and_gives_the_task_back` and `an_agent_that_uses_too_much_is_stopped`.
- `cargo xtask verify`, because it runs the four.
- The tests over a vault, the walks that make pictures, and the walk `demo`.
- Part 4 of the tasks: no real agent has worked by a page yet, so nothing says how good the work gets.
