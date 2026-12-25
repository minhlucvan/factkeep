# Verification

## Red

The commands, each on a server and on a file, before there was one: `cargo test -p factkeep --test server commands::`. Every one said "unrecognized subcommand".

```text
commands::a_cloned_project_gets_no_key
commands::a_full_disk_leaves_no_half_file
commands::a_key_is_enough
commands::a_key_on_the_command_line_is_refused
commands::a_question_and_its_answer
commands::a_server_that_is_not_there_is_no_empty_store
commands::an_agent_is_a_folder
commands::one_task_from_asking_to_done
commands::three_at_once_and_then_one
commands::waiting_ends_when_there_is_work
commands::what_a_person_reads
test result: FAILED. 0 passed; 11 failed; 0 ignored; 0 measured; 28 filtered out; finished in 3.71s
```

The folder of a task, before pull and push were written: `cargo test -p factkeep-team --test workspace`.

```text
a_changed_input_keeps_its_title_and_what_it_cites
a_disk_that_takes_no_more
a_folder_with_something_else_is_left_alone
a_link_is_never_followed
a_name_that_leads_outside
a_new_claim_replaces_only_what_the_agent_left_alone
a_pull_goes_on_where_it_stopped
a_push_that_never_arrived_is_sent_again
a_push_that_never_heard_the_answer
an_agent_gets_a_task
an_agent_gives_back_its_work
inputs_never_share_a_file
names_that_cannot_be_keys_are_named
only_one_program_uses_a_folder
someone_else_was_first
someone_else_was_first_at_the_last_moment
wrong_bytes_get_no_name
test result: FAILED. 0 passed; 17 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The second skill and the loop: `cargo test -p factkeep --test documents`.

```text
a_loop_goes_on_after_a_failure
the_skill_has_one_home
the_skills_can_be_found
the_team_skill_works_as_written
test result: FAILED. 9 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.21s
```

What the first real run by a person and two agents found: `cargo test -p factkeep --test server commands::`.

```text
commands::a_key_and_a_path_that_are_swapped_are_named
commands::a_person_sees_what_waits
commands::a_push_after_a_question_says_what_it_waits_for
commands::no_task_ends_with_nothing_in_silence
commands::the_examples_in_the_task_go_through
commands::what_waits_for_others_is_blocked
commands::work_in_the_wrong_place_is_not_lost
test result: FAILED. 11 passed; 7 failed; 0 ignored; 0 measured; 36 filtered out; finished in 6.31s
```

These tests were never red before their code, so breaking on purpose has to speak for them: the store over HTTP, the files by hash, the lost answer over the real engine, `work_beside_the_agent_or_behind_a_dot_is_not_lost`, and the tests that close the gaps below.

## Broken on purpose

One thing at a time, in a copy. The first round:

```text
red follow redirects: a_redirect_is_not_followed
SURVIVED parts at different moments: 
red no second try when busy: a_busy_server_is_asked_again
red store wrong bytes: bytes_that_do_not_fit_leave_nothing
SURVIVED a file that is not here: 
red give a name to wrong bytes: wrong_bytes_get_no_name
red tell facts twice: a_lost_answer_of_the_real_engine_is_found_again, a_push_that_never_heard_the_answer, an_agent_gives_back_its_work
SURVIVED write over a file: 
red env key to any server: commands::a_cloned_project_gets_no_key
SURVIVED key as an argument: 
red forget the running copy: commands::a_full_disk_leaves_no_half_file, commands::one_task_from_asking_to_done
SURVIVED newest instead of the version: 
red loop keeps a failed task: a_loop_goes_on_after_a_failure
red http to any host: a_key_never_crosses_the_network_in_the_open
red trust the number of answers: what_is_no_answer_is_an_error
SURVIVED all of sys is ours: 
red no largest size: bytes_that_do_not_fit_leave_nothing
red follow links: a_link_is_never_followed
red forget a lost answer: a_lost_answer_of_the_real_engine_is_found_again, a_push_that_never_heard_the_answer
SURVIVED push over an aside: 
red no lock: only_one_program_uses_a_folder
red key file for all: commands::a_key_is_enough
red start a proposed agent: commands::an_agent_is_a_folder
red do not wait: commands::waiting_ends_when_there_is_work
red replace what is there: commands::one_task_from_asking_to_done
SURVIVED claim before looking at the folder: 
```

What survived got a new test, or the right one was run. The second round:

```text
red parts at different moments: every_part_of_a_large_question_asks_about_one_moment
SURVIVED a file that is not here: 
red key as an argument: commands::a_key_on_the_command_line_is_refused
red claim before looking at the folder: commands::one_task_from_asking_to_done
red all of sys is ours: refuses_a_key_in_an_unknown_place_of_ours
red write over a file: a_file_that_is_saved_meanwhile_is_not_overwritten
red newest instead of the version: commands::an_agent_is_a_folder
```

- "push over an aside" survives because a second guard does the same: the version is compared again, and the push is refused.
- "a file that is not here" was run with a filter that left out its test. It is repeated in the third round, with the guards that the real run brought:

```text
@@THIRD@@
```

## By hand

- `factkeep login` against real certificates, with a made-up key: a good one is accepted, a self-signed and an expired one are refused.
- A vault as the store: `init`, `assign`, `inbox`, `pull`, `push --done`, `outbox`, `check` and `find` in a row.

## Green

`cargo xtask verify`:

```text
@@GREEN@@
```

## Not run

- Linux and Windows. All of this ran on macOS.
- A disk that is really full. A limit on the size of files stood in for it.
- A real Factkeep server behind TLS, and a server on another computer.
- The loop with a real agent program. `writer.sh` stood in for it.
- `cargo deny`, which is not installed here, so the new licences in `deny.toml` were not checked.
- `running::a_kill_loses_no_answered_write` failed once while all tests ran at the same time under load, and passed alone. It belongs to the server.
