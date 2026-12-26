# Verification

Only the texts of the server so far: 1.2 to 1.4, and their part of 1.1 and 1.6. The command line and the fresh agents follow.

## Red

On 26 December 2026, before the first line of the texts was written. All ten tests in `crates/cli/tests/server/pages.rs` failed:

- `a_stranger_learns_how_to_begin_and_nothing_else`: 303, with the way to `/`
- `the_map_says_who_you_are_and_where_things_are`: 404 for `/llms.txt`
- `a_page_and_its_text_show_the_same`: the answer was HTML and not `text/markdown`
- `only_who_asks_for_html_gets_a_page`: no `Vary`
- `an_older_version_says_that_there_is_a_newer_one` and `all_parts_together_leave_nothing_out`: an HTML page without any content
- `a_name_of_another_workspace_is_no_name_here`: 200 and the page, for a name that is not here
- `a_program_without_a_key_is_not_led_to_a_page`: 200 and the page for signing in
- `reading_everything_writes_nothing`: 404 for `/llms.txt`
- `stored_words_stay_in_their_place`: 403 in its own preparation, because the server refuses a broken artifact. So this one proved nothing in red. It was corrected later, and the breaks below show that it works.

## Green

All ten pass, and so do three tests of the parts and quotes in `crates/server/src/sheet.rs`. The walk in a real browser, on 26 December 2026 with Chrome on macOS:

```text
$ cargo test --release -p factkeep --test server walk:: -- --ignored --test-threads=1 --nocapture
test walk::a_drawn_page_and_its_text_say_the_same ... texts: 5 steps
test walk::a_phone_and_a_keyboard_are_enough ... narrow: 20 steps
test walk::a_warning_stands_at_the_top ... warnings: 3 steps
test walk::an_output_opens_at_its_version ... output: 2 steps
test walk::facts_that_wait_stand_on_the_board ... facts: 3 steps
test walk::people_and_agents_work_together ... together: 22 steps
test walk::the_board_stands_with_ten_thousand_tasks ... many: 2 steps
test walk::the_page_goes_on_after_the_server_was_away ... away: 2 steps
test walk::the_stored_status_is_not_beside_the_decision ... stored: 2 steps
test walk::words_stay_when_the_server_starts_again ... restarted: 2 steps
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 122 filtered out; finished in 49.22s
```

The new walk `texts` compares the page as it is drawn with the text: six states of a task, four of an artifact, both versions of an agent, and each line of the activity in its order.

The tests that open a page as a browser now send `Accept: text/html`, as every browser does. Nothing else in them changed.

## Broken on purpose

30 changes, one after the other. 28 were noticed at once. Two were not, and the tests were made stricter until they were: a board of very short tasks showed only the first 200, and the line that says who made a version was left out.

| Change | Noticed by |
| --- | --- |
| No word that the content is data; a fence of three signs; quotes that let a line break through; signs that a terminal obeys; a goal outside of the fences | `stored_words_stay_in_their_place` and others |
| A part that forgets an entry, loses a letter or does not say that a line was cut | The tests in `sheet.rs` |
| The parts do not name the version; only the first 200 tasks | `all_parts_together_leave_nothing_out` |
| No `Vary`; any word with `text/html` in it; a weight of 0; `as=text` as Markdown | `only_who_asks_for_html_gets_a_page` |
| A program with a bad key is led to the page for signing in; the refusal does not name `/llms.txt` | `a_program_without_a_key_is_not_led_to_a_page` |
| A start that names a workspace, or that a bad key does not get | `a_stranger_learns_how_to_begin_and_nothing_else` |
| The wrong number of tasks; a reader is told to claim | `the_map_says_who_you_are_and_where_things_are` |
| Another word for a state of a task or an artifact; a title without quotes; the activity the wrong way round | The walk `texts` |
| Sources or the maker left out | `a_page_and_its_text_show_the_same` |
| No word of a newer version; another status for a name that is not here | `an_older_version_says_that_there_is_a_newer_one`, `a_name_of_another_workspace_is_no_name_here` |
| Opening the board claims a task | `reading_everything_writes_nothing` |

## Not run

- `get` with an address, the attack with a link to a strange server, the five fresh agents and the guides: 1.5, 1.7, 1.8 and a part of 1.6.
- How long the text of a very large artifact takes. Each part reads the whole of it again.
- Safari, Firefox, Linux and Windows.
