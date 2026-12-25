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

An answer that the server refuses because it is too large: `cargo test -p factkeep-store-remote --test client`.

```text
an_answer_that_is_too_large_is_asked_for_in_parts: Backend("ask for fewer keys")
test result: FAILED. 11 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.41s
```

These tests were never red before their code, so breaking on purpose has to speak for them: the store over HTTP, the files by hash, the lost answer over the real engine, `work_beside_the_agent_or_behind_a_dot_is_not_lost`, and the tests that close the gaps below.

After the merge of the changed task engine:

```text
commands::a_person_sees_what_waits: unrecognized subcommand 'approve'
commands::an_agent_is_a_folder: an agent that nobody approved was pulled
every_answer_knows_an_approval_from_its_date_on: `check` still said "someone must accept or refuse it"
what_cannot_be_read_is_named_once_over_all_parts: left ["bad", "mended"], right ["bad"]
```

```text
commands::a_decision_without_a_version_names_it: left "usage", right "invalid"
commands::a_person_writes_and_approves_at_once: left "usage", right "forbidden"
```

After two agents had followed the page about agent teams, and could not see a decision:

```text
commands::a_decision_can_be_seen_afterwards: "attention proposed, so someone must accept or refuse it", after a refusal
a_decision_is_shown_with_its_version_from_its_date_on: a refused fact with the status supported had no reason
a_decision_is_shown_with_its_version_from_its_date_on: left "First.", right "Second.", after a second refusal
team::a_decision_and_a_lock_are_kept_by_the_server: `check` over MCP said that nothing needs attention
```

With the field `last` of the changes, first taken from the end of each part:

```text
team::the_first_part_of_the_changes_names_the_end: left 15, right 25
the_moment_of_a_large_question_is_found_while_others_write: it follows the writers without an end
```

The tests for `locked` and `withdrawn` were green at once. The engine already refused both, and the breaks below show that the tests notice it.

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
red send past strays: commands::work_beside_the_agent_or_behind_a_dot_is_not_lost, commands::work_in_the_wrong_place_is_not_lost
red strays at the top: commands::work_in_the_wrong_place_is_not_lost
red strays in agent/: commands::work_beside_the_agent_or_behind_a_dot_is_not_lost
red end without a result: commands::no_task_ends_with_nothing_in_silence
red earlier results do not count: commands::no_task_ends_with_nothing_in_silence
red a question is not named: commands::a_push_after_a_question_says_what_it_waits_for, commands::a_question_and_its_answer
red example without a kind: commands::the_examples_in_the_task_go_through
red agents see what waits: commands::a_person_sees_what_waits
red accepted work still waits: commands::a_person_sees_what_waits
red files that are not here: an_artifact_names_only_files_that_are_here
red a decision counts in every view: every_answer_knows_an_approval_from_its_date_on
red decisions are not looked at: every_answer_knows_an_approval_from_its_date_on, what_factkeep_keeps_for_itself_stays_out_of_the_way
red an unapproved agent is pulled: commands::an_agent_is_a_folder
red refuse approves: commands::an_agent_is_a_folder, commands::an_agent_that_was_taken_back_hears_it
red facts that wait are not shown: commands::a_person_sees_what_waits
red what was unreadable stays: what_cannot_be_read_is_named_once_over_all_parts
red the server lets nobody decide: commands::a_person_sees_what_waits, commands::an_agent_is_a_folder, commands::an_agent_that_was_taken_back_hears_it, commands::work_beside_the_agent_or_behind_a_dot_is_not_lost, team::a_decision_and_a_lock_are_kept_by_the_server
red locked is an unknown refusal: team::a_decision_and_a_lock_are_kept_by_the_server
red a decision counts for every version: a_decision_is_shown_with_its_version_from_its_date_on
red words of others are the reason: a_decision_is_shown_with_its_version_from_its_date_on
red only the first words count: a_decision_is_shown_with_its_version_from_its_date_on
red settled words are the reason: a_decision_is_shown_with_its_version_from_its_date_on
red words are not read: a_decision_is_shown_with_its_version_from_its_date_on
red a refusal still waits: a_decision_is_shown_with_its_version_from_its_date_on
red a retired fact is refused: a_decision_is_shown_with_its_version_from_its_date_on
red get does not name who approved: commands::a_decision_can_be_seen_afterwards
red find does not name who approved: commands::a_decision_can_be_seen_afterwards
red long words over MCP: team::a_decision_and_a_lock_are_kept_by_the_server
```

## By hand

- `factkeep login` against real certificates, with a made-up key: a good one is accepted, a self-signed and an expired one are refused.
- A vault as the store: `init`, `assign`, `inbox`, `pull`, `push --done`, `outbox`, `check` and `find` in a row.

## Green

`cargo xtask verify`:

```text
== format
== lint
== checks
ok    boundaries   does not prove: that code sits in the right crate
ok    purity       does not prove: that an outside crate they use is pure
ok    scenarios    does not prove: that the named test really checks what the scenario says
ok    notes        does not prove: that a note is true
ok    evidence     does not prove: that the pasted output is real
ok    links        does not prove: that web links work
ok    index        does not prove: that the notes are worth reading
ok    constitution does not prove: that the rules are good ones
ok    private      does not prove: that no private name or number is mentioned: a person must read for that
== tests
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 43 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.74s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.84s
test result: ok. 43 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.84s
test result: ok. 66 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 31.79s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.23s
test result: ok. 26 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.97s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.72s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 82 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.08s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.97s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.60s
test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.85s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.64s
test result: ok. 58 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.10s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.39s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.17s
test result: ok. 19 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 5.10s
test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.47s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.33s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.43s
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 20.29s
test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 24 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 7.48s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 32 passed; 0 failed; 16 ignored; 0 measured; 0 filtered out; finished in 3.86s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s
test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 4.02s
test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 49 passed; 0 failed; 23 ignored; 0 measured; 0 filtered out; finished in 16.36s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.39s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.26s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
== specs
Totals: 18 passed, 0 failed (18 items)
verify passed

836 passed, 0 failed, 47 ignored. After the merge of the page about agent teams and the fix for large answers, `verify passed` again: 838 passed, 0 failed, 47 ignored. After the merge of the changed task engine and the newest server, with `approve` and `refuse`: 907 passed, 0 failed, 68 ignored, `verify passed`. With decisions that can be seen: 909 passed, 0 failed, 68 ignored
Totals: 18 passed, 0 failed (18 items), `verify passed`. The run before it stopped at `works_beside_a_person` in `crates/store-vault`, which this change does not touch. Alone, that test failed in 2 of 40 runs: when a person commits at the same moment, a new note can stay half added in Git. With the archived task engine, the newest server and `last`: 916 passed, 0 failed, 68 ignored
Totals: 18 passed, 0 failed (18 items), `verify passed`.
```

## Not run

- Linux and Windows. All of this ran on macOS.
- A disk that is really full. A limit on the size of files stood in for it.
- A real Factkeep server behind TLS, and a server on another computer.
- The loop with a real agent program. `writer.sh` stood in for it.
- The 68 tests that are ignored by default, such as measurements of speed.
- `cargo deny`, which is not installed here, so the new licences in `deny.toml` were not checked.
- `running::a_kill_loses_no_answered_write` failed once while all tests ran at the same time under load, and passed alone. It belongs to the server.
