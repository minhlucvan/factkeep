# Verification

## Red

Each before its repair:

- `the_board_and_the_inbox_name_the_same_facts`: `left: Null`, `right: Number(0)`.
- `a_new_key_is_shown_once`: "an agent never accepts its own work: use --role work or read".
- The walk `facts`: "a fact that waits stands on the board while someone looks — never: the fact".
- The walk `together`: "a person comments, and refuses without words — not: the own act is no news, but the page said “Something about this artifact changed.Show it”". For this the walk lets the answer to an act come 0.4 seconds late, as over a slow line.

## Green

`cargo xtask verify` passed. The walk in a real browser, on 26 December 2026 with Chrome on macOS:

```text
$ cargo test --release -p factkeep --test server walk:: -- --ignored --test-threads=1 --nocapture
test walk::a_phone_and_a_keyboard_are_enough ... narrow: 20 steps
test walk::a_warning_stands_at_the_top ... warnings: 3 steps
test walk::an_output_opens_at_its_version ... output: 2 steps
test walk::facts_that_wait_stand_on_the_board ... facts: 3 steps
test walk::people_and_agents_work_together ... together: 22 steps
test walk::the_board_stands_with_ten_thousand_tasks ... many: 2 steps
test walk::the_page_goes_on_after_the_server_was_away ... away: 2 steps
test walk::the_stored_status_is_not_beside_the_decision ... stored: 2 steps
test walk::words_stay_when_the_server_starts_again ... restarted: 2 steps
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 111 filtered out; finished in 23.44s
```

The first try to repair the news gave a function a name that the page already had. The page then did not start, and all nine walks failed. No other test noticed.

## The way to the facts

At first the line led to the end of the page, by scrolling there. The walk failed for the lead in 3 of 6 runs with "not: in sight". The page scrolled one picture after it was drawn, and the walk sometimes looked in between.

That was not all. The walks had run without animation. With it, and with 400 documents on the page, the page stopped at 10,069 pixels while the facts were 9,878 pixels further down, in 3 of 3 runs: long lists grow while the page scrolls. So whoever comes through that line now gets the facts first, and nothing scrolls.

The walk now has 400 documents, looks at once and again after 1.5 seconds, and runs with animation, as all walks do except the one with the keyboard. On the old page it failed 5 of 5 times with "in sight at once". On the new one it passed 25 of 25 times on a quiet computer and 25 of 25 times beside 12 busy programs (load average 15 on 10 cores).

## Broken on purpose

| Change | Noticed by |
| --- | --- |
| The own act is offered as news | the walk `together` |
| An agent is offered every role | the walk `together` |
| Facts are not on the board | the walk `facts` |
| Many facts are rows of their own | the walk `facts` |
| The line leads to a closed list | the walk `facts` |
| The facts are at the end again, or not there | the walk `facts` |
| Other facts stand before those that wait | the walk `facts` |

News waits in two places: before it asks, and after the answer if an act began meanwhile. Taking away only one of them was not noticed, because the other one covers for it.

## Not run

- Safari, Firefox, a real phone, a screen reader, Linux and Windows.
- The page was not tried with thousands of facts that wait. It names three at most, and the server counts the rest.
