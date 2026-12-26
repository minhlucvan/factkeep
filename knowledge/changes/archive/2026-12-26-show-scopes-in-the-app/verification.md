# Verification

## Red

On 26 December 2026, before anything was built except the empty field `scopes`:

- `the_board_names_the_scopes`, in memory and over a file: `left: {}`, and wanted were four scopes with their counts
- `a_task_names_its_scope_and_the_pages_that_applied`: the text of the task had no scope
- `the_board_of_one_scope_has_all_of_it_and_nothing_else`: tasks of other scopes stood in it
- The walk `scopes`: failed in its first step, because no row named its scope. So its later steps did not run in red. The breaks below show that they can fail

## Green

All of them pass. The walk in a real browser, with Chrome on macOS:

```text
$ cargo test --release -p factkeep --test server walk:: -- --ignored --test-threads=1 --nocapture
test walk::a_drawn_page_and_its_text_say_the_same ... texts: 5 steps
test walk::a_person_ends_their_own_computers ... logins: 12 steps
test walk::a_phone_and_a_keyboard_are_enough ... narrow: 22 steps
test walk::a_task_shows_where_it_belongs ... scopes: 7 steps
test walk::a_warning_stands_at_the_top ... warnings: 3 steps
test walk::an_output_opens_at_its_version ... output: 2 steps
test walk::facts_that_wait_stand_on_the_board ... facts: 3 steps
test walk::people_and_agents_work_together ... together: 22 steps
test walk::the_board_stands_with_ten_thousand_tasks ... many: 2 steps
test walk::the_page_goes_on_after_the_server_was_away ... away: 2 steps
test walk::the_stored_status_is_not_beside_the_decision ... stored: 2 steps
test walk::words_stay_when_the_server_starts_again ... restarted: 2 steps
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 144 filtered out; finished in 42.35s
```

The walk `narrow` also opens a task with a very long scope at 375 pixels and goes through it with Tab.

One older step changed: it counted the cards of the form for new tasks, and there is one more now. It counts the tasks instead.

## Broken on purpose

22 changes. 21 were noticed at once. One was not: a form that still had the scope of the task before. The walk opened the form with a new visit, which forgets everything. Now it goes there inside the app, and the change is noticed.

| Changes | Noticed by |
| --- | --- |
| What lies below a scope or what is over counts wrongly, or a scope without open tasks is gone (3) | `the_board_names_the_scopes` |
| A next part without the scope, a row without it, a map that does not name it (3) | `the_board_of_one_scope_has_all_of_it_and_nothing_else` |
| In the text of a task: no scope, every page approved, the wrong order, no version, a task that nobody claimed not told apart (5) | `a_task_names_its_scope_and_the_pages_that_applied` |
| On the board: the choice ignored, or only for the first tasks, or a row without its scope (3) | The walk `scopes` |
| On a task: every page approved, the wrong order, a link to the newest version, talk of pages without a scope, a task that nobody claimed not told apart (5) | The walk `scopes` |
| In the form: the scope lost when asked again, not sent, or kept for the next form (3) | The walk `scopes` |

That `prices-old` is not below `prices` is a rule of `crates/contract`, which this change does not touch. The tests above contain such a scope.

## Not run

- The tests that are ignored by default, except the two of the board over a vault, which pass.
- Safari, Firefox, Linux and Windows.
