# Verification

So far this covers the keys, the server and the web app: tasks 1.1, 1.2, 1.5 and 1.6.

## Red

With the tests written and nothing built, `cargo test -p factkeep --test server logins` failed all 11, each with 404 `there is no such route`:

```text
test result: FAILED. 0 passed; 11 failed; 0 ignored; 0 measured; 121 filtered out; finished in 2.43s
```

`cargo test -p factkeep-server --lib keys`, on a file of the version before:

```text
test keys::tests::old_keys_keep_their_name_role_and_end ... FAILED
test keys::tests::a_file_of_someone_else_is_left_alone ... ok
  left: (None, None)
 right: (Some(Null), Some(Null))
```

The second one passed because the server refused such files before. The breaks below show that it can fail.

The routes for the page came second. Before they existed, 3 of 14 tests failed:

```text
test logins::a_person_sees_and_ends_only_their_own_logins ... FAILED
test logins::a_login_works_and_decides_nothing ... FAILED
test logins::each_agent_names_its_owner ... FAILED
```

`a_computer_has_a_name_that_fits_on_a_line` passed, because the field was refused altogether. A break below shows that it can fail.

The page of the agents came third, on 26 December 2026. Before it was built, three tests failed:

- The walk `logins`: the page had no part for the computers of a person
- The walk `texts`: the card of an agent did not say that its key was made by hand
- `a_page_and_its_text_show_the_same`: neither did its line in the Markdown

Later the walk `logins` got two steps for a name that someone who may manage took over. They failed too: nothing warned that the keys from before still work.

## Green

`cargo xtask verify` passes. A folder that the program made before this change was also opened by the new server: the two good keys worked, the ended one did not, and the list of keys was the same as before.

The walk in a real browser, on 26 December 2026 with Chrome on macOS:

```text
$ cargo test --release -p factkeep --test server walk:: -- --ignored --test-threads=1 --nocapture
test walk::a_drawn_page_and_its_text_say_the_same ... texts: 5 steps
test walk::a_person_ends_their_own_computers ... logins: 12 steps
test walk::a_phone_and_a_keyboard_are_enough ... narrow: 20 steps
test walk::a_warning_stands_at_the_top ... warnings: 3 steps
test walk::an_output_opens_at_its_version ... output: 2 steps
test walk::facts_that_wait_stand_on_the_board ... facts: 3 steps
test walk::people_and_agents_work_together ... together: 22 steps
test walk::the_board_stands_with_ten_thousand_tasks ... many: 2 steps
test walk::the_page_goes_on_after_the_server_was_away ... away: 2 steps
test walk::the_stored_status_is_not_beside_the_decision ... stored: 2 steps
test walk::words_stay_when_the_server_starts_again ... restarted: 2 steps
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 137 filtered out; finished in 35.66s
```

`logins` goes through the page as someone who may work, as someone who may only read, and as someone who may manage. It ends a computer and an agent, and asks the server with each key what still works.

## Every route and tool

`a_login_works_and_decides_nothing` tries each route and tool with four keys: the login of a computer of someone who may manage, an agent that came from it, an agent that came from the person's own key, and an agent made by hand. Afterwards no decision, comment or key has changed. The test reads the routes from the source, so a new route fails it until someone writes there what these keys get.

## Broken on purpose

41 changes, one at a time. The first run noticed 39. The two others left out the second look at a key just before a new one is written, which only matters if the key ends in that moment. `a_key_that_just_ended_makes_nothing` was added for them, and now all 41 are noticed.

| Changes | Test that fails |
| --- | --- |
| The end of a parent, or of the one above it, does not count (4) | `all_that_came_from_a_key_ends_with_it`, `a_login_lasts_no_longer_than_it_may` |
| A login keeps the role, lasts for ever, or is swapped again, also by an agent (4) | `a_login_works_and_decides_nothing`, `a_login_lasts_no_longer_than_it_may` |
| An agent or a reader makes agents, or someone asks for a person (3) | `who_makes_no_agent`, `only_the_name_of_an_agent_can_be_asked_for` |
| Anyone takes a name, nobody does, or anyone with their own key (3) | `a_name_stays_with_its_owner` |
| A name made by hand is free, or instructions count wrongly (7) | `a_name_made_by_hand_is_for_who_may_manage` |
| The owner after a taking, and names in another workspace (2) | `a_name_stays_with_its_owner` |
| The limit of 200 names (4) | `a_person_owns_at_most_200_names` |
| Whose name it is, asked apart from the writing (1) | `one_of_two_gets_a_free_name` |
| A key that just ended makes another (2) | `a_key_that_just_ended_makes_nothing` |
| An agent or a computer signs in to the page (2) | `a_login_works_and_decides_nothing` |
| Two programs update a file at once, or one of someone else (3) | `old_keys_keep_their_name_role_and_end`, `a_file_of_someone_else_is_left_alone` |
| A long name, and fields nobody may choose (3) | `only_the_name_of_an_agent_can_be_asked_for`, `a_login_lasts_no_longer_than_it_may` |
| No parent or owner is kept, or the log hides the owner (3) | `an_agent_gets_a_name_of_its_own` |

For the routes of the page, 16 more changes were tried, and all 16 were noticed: who may see and end a login, what ended is named, where an agent stands, the name of a computer, and the owner and `by_hand` of each agent.

For the page and its Markdown, 26 more changes were tried, and all 26 were noticed: the owner, "(you)" and a key made by hand, the name of a computer put in as HTML, an agent that logged in while the page was open, ending without a question, where the keyboard stands, a login that ended meanwhile, what ends with a key, and the keys that still work after someone took a name.

## A taken name, and the inbox of a computer

Added after the review of the first part. Before the code, both tests failed:

```text
test logins::a_computer_shows_what_waits_for_its_person ... FAILED
test logins::whoever_takes_a_name_hears_of_the_keys_that_go_on ... FAILED
```

Of 10 changes, 8 were noticed at first. An agent made straight from the key of someone who may approve would have seen what waits for people, and someone who took a name back would have been told of their own keys. Both cases were added to the tests, and now all 10 are noticed.

## The share of one person

Two of the three new tests failed before the code. `a_person_has_at_most_1000_good_logins` got a login too many, and `more_logins_give_no_larger_share` did not compile then, so its breaks below stand for the red run. `an_ended_login_is_not_kept_by_the_others_of_its_name` would have passed before: it guards against a mistake that sharing the limits makes possible.

200 agents of one person, with 4 programs each, asked for the board without a pause for 7 seconds, beside one program of a second person. Both programs were debug builds on one shared computer, in turns:

| Program | Second person, median | Slowest hundredth | Answers to the 200 agents |
| --- | --- | --- | --- |
| Before | 115 and 101 ms | 253 and 457 ms | 44,548 and 46,623 |
| After | 2.7 and 3.1 ms | 3.8 and 4.4 ms | 50,757 and 46,136 |
| Alone, without the agents | 2.2 ms | 4.0 ms | |

Nobody was refused in any run.

Of 14 changes, 12 were noticed at first. The names of two people could be mixed up unnoticed, and one change made a test hang and not fail. Both tests were repaired, and now all 14 are noticed.

## The command line: 1.3, 1.4 and 1.7

Before the code, all 10 tests of `crates/cli/tests/server/computers.rs` failed:

```text
error: unexpected argument '--as' found
test result: FAILED. 0 passed; 10 failed; 0 ignored; 0 measured; 155 filtered out; finished in 6.96s
```

Every command in the guides runs in a test, so the guides were changed to what works now. That showed one mistake in them: they exported the person's own key to every program started from that terminal, also to agents. It is now a variable of the terminal only.

Of 16 changes, 15 were noticed at first: the own key kept, something of the machine sent, an agent that works as its owner, each step of the order in which a command finds its agent, a helper that takes over the session, no lock between two logins at once, a second key for the same agent, the agents of another person on the computer, and each missing or wrong address of a page. The agent of a task folder that also counted on another server was not noticed. The test has that case now, and it is.

The walk in Chrome on macOS ran once more on this state, with a debug build: 11 passed, 0 failed.

```text
$ cargo xtask verify
Totals: 29 passed, 0 failed (29 items)
verify passed
```

## Two real sessions

On 26 December 2026, two short sessions of Claude Code 2.1.318 with the model `claude-haiku-5-5`, one after the other, against a server on this Mac with a test workspace. A person had logged the computer in. Each session got one sentence: its name `agents/researcher`, the address, that `factkeep` is installed, and that it should do one task and hand in the result. It had no guide, no skill and no key.

| | First session | Second session |
| --- | --- | --- |
| Logged in with `login --as` | yes, after a refused `inbox` | yes, after a refused `inbox` |
| Claimed a task, pushed a report, ended the task | yes | yes |
| Its answer | right, 720 EUR | right, 576 EUR |

Afterwards there was one key of the name `agents/researcher`, and both sessions were known by it. Each report carries the agent and its own session, and both wait for the person with the address of their page.

Where they stumbled:

- **Both looked into their inbox before they logged in.** Both were refused with `no_agent`, and the next command of each was the right `login --as`. The second one asked for `/llms.txt` and the inbox in one command, so it could not have read the first before the second.
- **Both read `--help` and `/llms.txt` first.** That is how they learned of `--as`. Nobody asked for a key.
- **The first one made the folder of its task among the temporary files,** not in its own folder. The later commands still knew the agent, because the folder says it.
- **Neither named a word of a guide that was unclear.** The first could not tell which of the two waiting tasks was meant, because our sentence did not say it. Both wrote that the price was only `proposed` and that they had not checked its source.

**The setup hid one thing.** The sandbox of the program lets an agent write only in its own folder, and these two sessions were also given the settings folder. Without that, `login --as` ended with "Permission denied" and no next step. A failing test came first:

```text
test computers::an_agent_that_cannot_write_there_hears_what_helps ... FAILED
no login can be kept in .../.config/factkeep: Permission denied (os error 13)
```

Now the message says that the person logs the agent in from their own terminal, and that the agent sets `FACTKEEP_AGENT`. The test follows this advice to the end. No key is made and lost on the way.

## Not run

- A real agent program with its sandbox on and the settings folder closed. The test closes the folder instead.
- The page in Safari and Firefox, and on Linux and Windows.
- The tests that are ignored by default, such as the ones for size.
