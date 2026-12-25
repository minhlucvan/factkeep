# Verification

Not finished: one contradiction is open. Here a version that a person wrote as `supported` counts as approved. The permanent spec `agent-tasks` and the task engine say that only a decision about one exact version approves. The lead decides which holds.

## Red

Before the server had the routes, `cargo test -p factkeep --test server app::` failed all 14 tests, each with 404 `there is no such page`.

## Broken on purpose

Each line was changed alone, and the tests ran again. Of 13 changes, 8 were noticed at first. Two tests were made stricter and two were added, and now all 13 are noticed:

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
- A script that failed while it started left the page of the local app, which said that the key is wrong. No test noticed, because no test runs the script of the page. So a change to it needs a look in a browser.

With the hardened task engine merged, the board had 10,012 tasks, could be narrowed by agent and by asker with a count for each name, and answered in 6 ms after the first time.

## Approved means one thing

Before the change `what_an_approver_writes_as_supported_is_approved_everywhere` failed with `left: ("waiting", Number(1))`, `right: ("approved", Number(1))`.

## Not checked

Safari, Firefox, a real phone, a screen reader, Linux and Windows.
