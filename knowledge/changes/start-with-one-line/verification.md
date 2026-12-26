# Verification

Part 1, paste (tasks 1.1 to 1.6). All names and keys in the tests are invented, and every server ran on this computer.

## 1.1 Red first

26 December 2026, before any code: `cargo test -p factkeep --test server joining`

```text
test joining::setting_up_twice_changes_nothing ... FAILED
test joining::setting_up_never_writes_outside_the_project ... FAILED
test joining::a_thousand_strangers_change_nothing ... FAILED
test joining::a_refused_computer_hears_what_to_do ... FAILED
test joining::five_wrong_codes_stop_one_person ... FAILED
test joining::signing_in_leads_back_to_the_page_that_takes_the_code ... FAILED
test joining::the_person_names_the_computer ... FAILED
test joining::a_typed_code_logs_a_computer_in ... FAILED
test joining::an_agent_hears_that_nothing_waits ... FAILED
test joining::only_a_signed_in_person_decides_and_the_code_alone_gives_nothing ... FAILED
test joining::setting_up_replaces_nothing ... FAILED
test joining::an_order_is_that_of_the_program ... FAILED
test joining::the_texts_to_paste_hold_nothing_secret ... FAILED

test result: FAILED. 0 passed; 13 failed; 0 ignored; 0 measured; 177 filtered out; finished in 3.51s
```

Each failed because the thing is not there: `unrecognized subcommand 'start'`, `unexpected argument '--skills' found`, 401 at
`/v1/join` and `/api/start`, and `there is no key: give the key on standard input` from `factkeep login`.

Later on the same day the owner asked for less: a person copies one prompt and pastes it, and the agent does the rest. The scenario "One text is enough" came first, and failed because the page began with a choice of five and `factkeep start` needed a name:

```text
thread 'joining::a_person_only_pastes' panicked at crates/cli/tests/server/joining.rs:331:5
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 192 filtered out
```

Three tests had no red run, because they came after the code: a key that comes late still logs in, the orders name only commands that exist, and the unit tests in `join.rs`.

## Breaks on purpose

Each break was made alone, `cargo test -p factkeep-server --lib join` and `cargo test -p factkeep --test server joining` ran, and the file was put back.

| Break | Noticed by |
| --- | --- |
| A code works for 11 minutes | `a_code_works_for_ten_minutes`, `after_ten_minutes_a_person_may_type_again`, `those_who_gave_up_make_room` |
| A login is given more than once | `the_person_names_the_computer` |
| A code can be typed again after it was used | `a_typed_code_logs_a_computer_in`, `a_refused_computer_hears_what_to_do` |
| 101 computers may wait | `a_thousand_strangers_change_nothing` |
| Six wrong codes | `five_wrong_codes_stop_one_person`, `after_ten_minutes_a_person_may_type_again` |
| Wrong codes count for the workspace, not for one person | the same two |
| The login may do what its person may | `a_typed_code_logs_a_computer_in` |
| A person who may read lets in one that may work | `a_typed_code_logs_a_computer_in` |
| The code alone fetches the login | `only_a_signed_in_person_decides_and_the_code_alone_gives_nothing` |
| Agents and computers let others in | the same |
| Looking at a code lets the computer in | `a_typed_code_logs_a_computer_in`, `the_person_names_the_computer` |
| A stranger may send 8 MB | `only_a_signed_in_person_decides_and_the_code_alone_gives_nothing` |
| The pasted text names the person | `a_person_only_pastes`, `the_texts_to_paste_hold_nothing_secret` |
| The order has the person type commands | `a_person_only_pastes` |
| `start next` says that all is well when nothing waits | `an_agent_hears_that_nothing_waits` |
| The words of a person are not marked in an order | `an_order_is_that_of_the_program` |
| `init --skills` replaces a file | `setting_up_replaces_nothing`, `setting_up_never_writes_outside_the_project` |
| `init --skills` follows a link out of the project | `setting_up_never_writes_outside_the_project` |
| `init --skills` writes in a dry run | `setting_up_replaces_nothing` |

The check that says what the login of a computer gets from every route did not see most routes of the web app: one lone quote in the source hid all after it. It now sees them all. Four of them were new, and nothing older was missing.

## Looked at

The page "Start" in a browser, against a server on this computer: light and dark, wide and 375 points wide, with nothing to scroll sideways. `factkeep login` in a shell whose input stays open showed a code, it was typed on the page, and the command was logged in.

The commands of the orders were run by hand, without a model, against the same server. Two mistakes came out: `artifact get` wrote a file into the project, and a text promised that nothing counts before it is approved, which is not so for tasks.

## Not run

- **No agent with a model has followed any order yet** (task 1.5), neither in Claude Code nor in Codex. So it is not known whether they show the code in time, or how many questions they ask.
- The link that opens Claude Code was built and compared as text, not opened.
- The lines for cron, `/loop` and a CI job were not run.

## The full check

26 December 2026, `cargo xtask verify`: 1,198 tests passed, 0 failed, 144 ignored. The 13 walks in a browser are among the ignored ones, and were run by themselves: 13 passed.

```text
== format
== lint
== checks
== tests
== specs
Totals: 31 passed, 0 failed (31 items)
verify passed
```
