# Verification

The page has no place to write or upload an agent or an artifact, so "Save and approve" is not there.

## Red

Before the server had the routes, `cargo test -p factkeep --test server app::` failed all 14 tests, each with 404 `there is no such page`.

## Green

`cargo xtask verify` passed with the server and its separate cookies merged (`3b3f9c9`). The walk in a real browser passed on the same build, as below.

## Broken on purpose

Each line was changed alone, and the tests ran again. At first 8 of 13 changes were noticed, so two tests were made stricter and two were added. After the merge with the engine and the server, 19 changes were tried, and all 19 were noticed:

| Change | Test that fails |
| --- | --- |
| The keys of all workspaces are listed | `one_workspace_never_shows_in_another` |
| Everyone may look after keys | `only_a_manager_learns_of_keys` |
| The key one is signed in with can end | `a_person_ends_a_key_but_not_their_own` |
| A key of another workspace can end | `a_person_ends_a_key_but_not_their_own` |
| A chain leaves out what a follower also waits for | `a_chain_has_all_its_arrows` |
| The activity shows the oldest first | `the_activity_says_who_did_what` |
| The activity ignores from where it was asked | `the_activity_says_who_did_what` |
| Names go into the page as they are | `a_name_is_never_a_tag` |
| A stranger's script is led to a page | `a_stranger_sees_nothing` |
| Any address is a page | `a_stranger_sees_nothing` |
| What is wrong inside reaches the browser | `a_broken_store_tells_the_page_nothing_of_the_inside` |
| Who may only work can decide | `only_who_may_approve_can` |
| Anyone who may approve can write a review as a plain fact | `an_approval_has_the_name_of_the_key` |
| The page's own checks are left out | `a_decision_on_the_server_keeps_the_checks_of_the_page` |
| What lies under an artifact may move before the approval is written | `an_approval_names_all_that_must_not_move` |
| The team is not told what must not have moved | `the_team_learns_what_must_not_move` |
| Settling a comment does nothing | `a_decision_on_the_server_keeps_the_checks_of_the_page` |
| A chain is listed by name | `a_chain_has_all_its_arrows` |
| The newest version of an agent counts as approved | `only_a_decision_approves_in_the_app_and_for_a_claim` |

## In a browser

The browser of the desktop app (Chromium), with a server in a debug build and an invented workspace with 10,007 tasks.

- The board stood after 50 ms, and drew more tasks while scrolling. The server answered the first page of the board in 21 to 39 ms, and in 541 ms the very first time.
- A change by an agent appeared on the open activity by itself. Words in an open answer and the place of the cursor stayed.
- A question was answered, three tasks were made as a fan-out, and a key was made and ended, the last with the keyboard alone.
- At 375 pixels no main page was wider than the screen. Light and dark were both looked at.
- Tags, scripts and signs that turn the reading direction showed as text. A page with a script, a form and a link out ran nothing.
- When requests failed, the page said so, tried again and went on. When the server started again, it asked the person to sign in.

This found faults that no test had: a fault of the page was reported as a lost server, times were in UTC without saying so, a reader was told that something waits for their decision, and pressing Enter twice ended a key. All are fixed.

A second look, after the lead used the app:

- The board stood with 10,012 tasks, and choosing `agents/writer` left 3,353.
- A report names the task that made it below its title and leads there.
- At 375 pixels the bar with Approve and Refuse goes away while the box with the same buttons is visible, and comes back after it.
- An approved artifact showed "Status proposed" beside "Approved". Now its top names only the decision. `disputed` on an artifact and the status of a plain fact still stand at the top. All three were looked at.
- A script that failed while it started left the page of the local app, which said that the key is wrong. No test noticed, because no test runs the script of the page. So a change to it needs a look in a browser.

With the hardened task engine merged, the board had 10,012 tasks, could be narrowed by agent and by asker with a count for each name, and answered in 6 ms after the first time.

## Only a decision approves

The app counted a version that a person wrote as `supported` as approved. `only_a_decision_approves_in_the_app_and_for_a_claim` failed with `left: ("approved", Number(1), false)`, `right: ("waiting", Null, false)`. Now the page of the agents asks the same function as a claim, and the test compares the two.

## A walk through the page

At first, no test of the repository ran the script of the page. So a script walked through it in the browser of the desktop app: 28 steps with a person who may manage, one who may only read, a second person and two agents, on a server with an invented workspace. It presses, types and reads as a person does, and takes about four seconds. This first walk was not part of the repository. The next part says what came of it.

It found two faults that nobody had seen, and both are fixed:

- Pressing a box in the picture of a chain led to `/t/[object SVGAnimatedString]`: "never: the join". The address of a link in a drawing is an object and not a text.
- After the server was away for a moment, a page could miss a change for good: "never: caught up". The page took a change as seen before it had drawn it. Now it does so afterwards, and asks again when it could not.

Then 53 lines of the page were broken, one at a time, with an unbroken walk after each. At first six went unnoticed: the place of the joining task in the form, the choice of an agent, the choice of an asker, the new state after a refused answer, the word that the server is away, and going on after it. The steps for them were made stricter, and all 53 were noticed.

"There are 10,000 tasks" and "The server started again" were looked at by hand. In the walk, the server only refused the cookie. The phone was a frame 375 pixels wide.

With the engine, the server and the command line merged (`63d52af`), `cargo xtask verify` passed with 939 tests. The walk passed twice in a new workspace, and noticed the three breaks about live changes again.

## The walk as a test

The walk is now in `crates/cli/tests/server/walk`, as eight ignored tests that a person starts. Each has its own server and its own browser, without a window and with an empty profile. Real keys go to the browser through its own protocol, because a script in a page cannot press Tab. Each of these scenarios has a walk of its own: A person follows an output, A phone and a keyboard, An approved artifact was stored as a proposal, An artifact warns about itself, The server started again, The server was away, There are 10,000 tasks.

It last ran on 26 December 2026 with Chrome on macOS:

```text
$ cargo test --release -p factkeep --test server walk:: -- --ignored --test-threads=1 --nocapture
test walk::a_phone_and_a_keyboard_are_enough ... narrow: 20 steps
test walk::a_warning_stands_at_the_top ... warnings: 3 steps
test walk::an_output_opens_at_its_version ... output: 2 steps
test walk::people_and_agents_work_together ... together: 22 steps
test walk::the_board_stands_with_ten_thousand_tasks ... many: 2 steps
test walk::the_page_goes_on_after_the_server_was_away ... away: 2 steps
test walk::the_stored_status_is_not_beside_the_decision ... stored: 2 steps
test walk::words_stay_when_the_server_starts_again ... restarted: 2 steps
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 110 filtered out; finished in 16.90s
```

It found one more fault. On a page 375 pixels wide, Tab led to a box in the picture of a chain of which up to 110 of 170 pixels were out of sight: `"North, Done" is out of sight -110,60`. A browser does not scroll to a part of a drawing. Now the page does.

60 lines of the page were broken, one at a time: the 53 from before and 7 for these scenarios. At first two went unnoticed: the new state after a refused answer, and the bar with the buttons on a phone. Both steps were made stricter, and then both were noticed. The unbroken walk passed before and after. Without a browser, the tests failed and named what they had looked for.

## Under load

A release build on a computer with 10 cores, while other work ran on it (load average 1.5 to 3.6). Times are medians. Before and after are for one program alone. The last column is what another person waited for the board while three programs asked for the page at once.

| Asked for | Before | After | Board meanwhile |
| --- | --- | --- | --- |
| A chain, from the middle of 3,000 tasks in a row | 9 ms | 6 ms | 4 ms |
| A chain, from a task that 3,000 wait for | 4 ms | 3 ms | 2 ms |
| A chain, 500 followers that each wait for 10 others too | 61 ms, 2 MB, 5,501 tasks | 7 ms, 0.7 MB, 701 tasks | 3 ms |
| The same with 100 others each; one program beside the board | 998 ms, 17 MB, 50,501 tasks | 43 ms, 4 MB, 701 tasks | 15 ms |
| Activity | 26 ms | 18 ms | 5 ms |
| Agents: 500, with 2,000 tasks in work | not tried | 112 ms | 47 ms |

Only the tasks beside a chain had no limit. Now 200 are read, and the page says how many more there are: in the browser it named 701 tasks "and 49,800 more". Red before the change: `a_chain_names_only_a_part_of_what_stands_beside_it`, `left: (203, 202, Null)`, `right: (203, 202, Number(0))`. With the limit taken away it fails with 304 tasks.

The other rows changed only by chance. The list above and below a task was already cut at about 500 each. There the page says that a part is left out, but not how many, because the engine does not count them.

## Decisions go through the team

Everything that a person does with an artifact is now written by the team: deciding, commenting, refusing with an open comment, and settling. The page's own checks run before it, and name what must not have moved until it is written. The server no longer has a door for the page to `sys/reviews`.

Before this, an approval could be stored after its source had moved, when both came at the same moment. `no_approval_slips_in_while_a_source_moves` lets them race 80 times. It failed on the old code three times out of three: `approved after its source had moved`. It passed five times out of five with the change, and failed five times out of five with the protection taken out again. Later it missed one such break in eight, because it depends on the moment. So two exact tests stand beside it: `an_approval_names_all_that_must_not_move` and `the_team_learns_what_must_not_move`.

A person who refuses without words now needs an open comment of their own on that version. A comment by someone else is not enough, and the page then asks for words.

The picture of a chain had the tasks by name. Now they stand in the order in which they were asked for: `a_chain_has_all_its_arrows` failed with `last` before `left`.

With each version having its own decision (`b39d391`), `only_a_decision_approves_in_the_app_and_for_a_claim` also refuses an older version late: the newer one stays approved on the page and for a claim. With the old rule put back on purpose, it fails.

## Not run

- Safari, Firefox, a real phone, a screen reader, Linux and Windows. The narrow page was a frame 375 pixels wide in Chrome, and pressing with a finger was not tried.
- `cargo xtask verify` does not start the walk, because it must not need a browser. `docs/releasing.md` has it as a step before each release.
- The 19 breaks of the server ran before the last merges and were not repeated after them.
