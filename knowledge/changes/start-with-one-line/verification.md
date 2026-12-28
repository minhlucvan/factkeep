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

- **Of the orders, only `factkeep start` without a name was followed by an agent with a model.** The other five were not, and nothing was tried in Codex. So task 1.5 stays open.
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

## The one prompt, with a real agent

26 December 2026, on the word of the owner. Claude Code 2.1.318 with the model `sonnet`, a server on this computer, and an invented project of three files. The agent got the text of the page and nothing else. A script typed the code, and from the third round on only if the agent had written it to the person. The program was told beforehand to allow edits in the folder and `factkeep` commands, as the line for a timer does. **A person who has not allowed that is asked, and how often was not counted.** A measurement of another session ran at the same time, so the seconds are rough.

| Round | Fresh projects | Code shown to the person | First result handed in | Stopped by permissions |
| --- | --- | --- | --- | --- |
| 1, as first written | 1 | 1 | 1 | 5 times |
| 2, told to "wait until the command ends" | 1 | **0** | 0 | 0 times |
| 3, told to end its turn after the code | 3 | 3 | 3 | 1, 2 and 2 times |
| 4, the folder for work stays | 3 | 3 | 3 | 0, 0 and 2 times |

In rounds 3 and 4 the code came after 5 to 9 seconds, and the first result was handed in after 33 to 39 seconds, for 0.12 to 0.14 USD each. No agent of these rounds asked anything before its result. All went on by themselves after the code. A second paste in a finished project needed no code, replaced nothing, and asked what to do next.

What went wrong, and what changed:

- **Round 1:** the order had files written with the shell, which Claude Code stops. Now they are written with the file tool, in the folder `factkeep-work`. A test refuses orders that do otherwise.
- **Round 2:** the agent waited in silence and never showed the code. Now the text says to end the turn. No test can hold this: only a run with an agent shows it.
- **Round 2:** the agent asked for the goal, though `README.md` has it, because its list of files came back empty. Now the order names the files to open.
- **Round 3:** Claude Code does not let an agent delete a folder unasked. Now the folder stays, and its `.gitignore` hides it from Git. The same test holds that.

One round more was started and thrown away: the script that played the person did not notice the answer. Three projects a round are few, and one kind of project is less.

`cargo xtask verify` after these changes: 1,198 tests passed, 0 failed, 144 ignored, and "verify passed". A run before it, started with `nohup`, failed four tests of `review`: `nohup` hides from every program below it that a terminal closed, and those tests need that signal.

## One yes instead of many

26 December 2026, asked for by the owner. The four scenarios came first, and their tests failed with `unexpected argument '--allow-commands' found`: 15 passed, 4 failed.

Then three agents in Claude Code (model `sonnet`), each with a fresh project. Beforehand, Claude Code was allowed edits and only the commands that come before the question: `login ADDRESS`, `start`, and `init --skills` with and without `--allow-commands`. They stand for the clicks of a person.

| Answer | Question after | First result after | Stopped by permissions after the answer | The person's own settings |
| --- | --- | --- | --- | --- |
| "Yes" | 9 seconds | 37 seconds | never | made, and Git ignores them |
| "yes, go on" | 10 seconds | 33 seconds | never | made |
| "No, please ask me" | 18 seconds | none: it asked for `login --as` | at the next command | not made |

No agent allowed itself anything before the answer. So a person who allows edits in the folder clicks about three times and says yes once. That number is counted from the order, not watched with a person. How Claude Code behaves in its strictest mode, where it asks before each edit too, was not tried.

| Break | Noticed by |
| --- | --- |
| Git may take the file | `one_yes_allows_the_work_and_nothing_that_decides` |
| Any login is allowed, not only that of an agent | the same |
| The command allows itself | the same |
| What stood in the settings is lost | the same, `an_agent_asks_for_the_yes_once` |
| A store of one's own is fine | `nothing_is_allowed_where_it_would_reach_too_far` |
| Any folder counts as the top one | the same |
| A dry run writes | `nothing_is_allowed_without_the_word` |
| Setting up allows without the word | the same, and two more |
| The question comes again after the yes | `an_agent_asks_for_the_yes_once` |
| Other programs get the question | the same |

`cargo xtask verify` after that: 1,202 tests passed, 0 failed, 144 ignored, and "verify passed".

## Signing in leads to the page that was opened

26 December 2026. The owner opened `/plugins` without a login and stood on the Board after signing in. The scenarios came first, and their tests failed:

```text
test people::signing_in_leads_to_the_page_that_was_opened ... FAILED
    no place: <!doctype html> ...
test joining::signing_in_leads_back_to_the_page_that_takes_the_code ... FAILED
    a second try leads there too
```

The test for foreign places passed before too, because every address led to the Board. The breaks below show that it holds something now.

The form now holds the path itself, so the test of the page "Start" sends `/start` where it sent the word `start`.

| Break | Noticed by |
| --- | --- |
| Any path counts | `signing_in_leads_to_no_foreign_place`, `signing_in_leads_back_to_the_page_that_takes_the_code` |
| A backslash is allowed | `signing_in_leads_to_no_foreign_place` |
| Control characters are allowed | the same |
| The form is not checked | the same, and the one of the page "Start" |
| The query is lost | `signing_in_leads_to_the_page_that_was_opened` |
| A query too long for the form stays | the same |
| A wrong key forgets the page | the same, and the one of the page "Start" |
| The key of an agent forgets the page | the same |
| Signing in always leads to the Board | the same, and the one of the page "Start" |
| The address is not escaped in the page | `an_address_writes_nothing_into_the_page` |
| "Sign in" on a page whose key has ended leads to the Board | the walk `words_stay_when_the_server_starts_again` |

The break without escaping was not noticed at first: the server refuses such an address before it makes the page. Now the test sends it in the form.

One test held the old way: `a_program_without_a_key_is_not_led_to_a_page` ended with a browser that is led from `/w/reports/a` to `/`. It now holds that the page for signing in stands at that address, keeps it and shows nothing of the workspace. What it says about programs is unchanged.

All browser walks: `15 passed; 0 failed`, with one more step in `words_stay_when_the_server_starts_again`.

`cargo xtask verify` after that: 1,369 tests passed, 0 failed, 180 ignored, and "verify passed". It ran with `XDG_CONFIG_HOME` set to an empty folder: on a computer whose owner is logged in, `no_store_is_an_error_that_helps` fails, because `command_line.rs` runs the program with the real settings of that person.

## An agent in Claude Code hands in its first handbook

28 December 2026. The order had the agent hand in its own handbook before it had a login. The test ran without `AI_AGENT` and `CLAUDE_CODE_SESSION_ID`, so it passed. A window of Claude Code sets both, and there the command is refused. Now the order uses the login of admin for that one page.

The new tests with the order as it was in 26d4ecac:

```text
test starting::an_order_leads_an_agent_past_the_handbook_that_it_does_not_have ... FAILED
test starting::a_window_that_hands_in_its_handbook_is_never_admin ... FAILED
    no `FACTKEEP_AGENT=agents/admin factkeep login`: # Order: get this project going
test starting::the_admin_of_someone_else_is_asked ... FAILED
    no `FACTKEEP_AGENT=agents/admin factkeep login`: # Order: get this project going
test result: FAILED. 8 passed; 3 failed
```

They stop where the old order lacks the words, before any command is refused. The refusal itself was seen by hand, on a test server and in a space made as in the browser, with both variables set:

```text
factkeep artifact put agents/helper me --title helper
error: you are an agent and have not logged in, so nothing was done in the name of your owner
```

With the new order, the tests of `starting` passed in the join of 668b66f0 with the other changes of that evening. This was run there, not on the branch alone.

Known and left for later: whoever begins this way first owns admin in that space, and admin looks as if it was here for about three minutes.
