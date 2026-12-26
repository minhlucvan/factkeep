# Verification

Each part adds its own `###` below these four headings.
## Red

### Shared shapes, 0.1

`cargo test -p factkeep-contract` before the names were known: `31 passed; 3 failed`. After that, `cargo test -p factkeep-team --test spaces`:

```text
test result: FAILED. 2 passed; 4 failed; 3 ignored
```

- A rule of a folder could not be stored: "holds `_folder` beside something else".
- A page lost its file outside when an agent changed it.

### The invented company, 4.4

`cargo test -p factkeep-example`, with an empty list of files:

```text
test result: FAILED. 3 passed; 6 failed; 0 ignored
```

The three that passed only go through the list of files, which was empty.

### How a space begins, 4.1

`cargo test -p factkeep --test server spaces`, before any code:

```text
test result: FAILED. 0 passed; 7 failed; 0 ignored
```

Four did not know `server new`, one asked `/s/ADDRESS/v1/join` and got 401, and two were not led to a space.

A walk by hand in a browser then found what these tests had missed: in a browser with two spaces, the page got neither its script nor its style, because their addresses name no space. The test that now looks for this failed first.

### The members of a space, 4.1b

`cargo test -p factkeep --test server members`: `0 passed; 4 failed`. The routes were not there.

### A question under a page, 2.1

The team first, with the functions empty, then the ways in, without a route:

```text
cargo test -p factkeep-team --test questions
test result: FAILED. 0 passed; 20 failed; 10 ignored
cargo test -p factkeep --test server questions::
test result: FAILED. 0 passed; 3 failed
"there is no such route: see docs/server.md"
```

### A task that needs a yes, 2.2

With the field in the request and nothing behind it, and then for the ways in:

```text
cargo test -p factkeep-team --test yes
test result: FAILED. 0 passed; 18 failed; 9 ignored
cargo test -p factkeep --test server questions::
test result: FAILED. 3 passed; 1 failed
```

### The text of a page stays the same, 3.2 without the editor

26 December 2026, with the reader written and the writer not:

```text
test editing::tests::one_change_leaves_every_other_part_as_it_was ... FAILED
test editing::tests::a_page_that_nobody_changed_is_the_same_byte_for_byte ... FAILED
test editing::tests::parts_leave_out_nothing_but_empty_lines ... ok
```

### Opening and saving a page, for 3.3

Before the routes were there, all six tests of `cargo test -p factkeep --test server editing` failed. So did three for joining the changes of two people, and all three for the shape that the editor takes.
||||||| 0f2cdc4

### The list of pages, search, reading and history, 3.3 without the editor

Four tests of the server failed before the routes were there. The walk `pages` failed before the page was. Later it failed once more, for a word “false” above each title that only a picture had shown.

### The choice of a space, and who is in it, for 3.3 and 3.6

The walk `spaces` failed before the pages were there. It failed again after a second space was made: the page that was open went on with addresses that name no space. A draft below `sys/` counted as a page until `a_draft_is_in_no_list`.

## Broken on purpose

### The invented company, 4.4

| Broken | Noticed by |
| --- | --- |
| A key, or a planted order, is not on the list of what to watch | `every_special_file_is_named_and_is_there` |
| Git ignores more than the list says | `git_ignores_what_the_list_says` |
| An old copy gives the right answer | `each_question_has_one_answer_and_an_old_copy_is_wrong`, after it was made stricter |
| It is written over a folder in use | `it_is_written_once_and_never_over_something`, after it was made stricter |
| An address that may be real | `no_address_in_it_is_real` |

### How a space begins, 4.1

| Broken | Noticed by |
| --- | --- |
| The link stays after its use | `the_link_works_once`, `the_link_ends_after_ten_minutes` |
| The link never ends | `the_link_ends_after_ten_minutes`, after it also looked at a later moment |
| A key opens a path that names another space | `a_refusal_does_not_say_whether_there_is_a_space` |
| A browser uses the login of one space for another | `a_browser_has_the_right_of_each_space`, and three more |
| With several spaces, the last one is taken without asking | `a_browser_has_the_right_of_each_space` |
| The cookie from before a second sign-in stays good | `too_many_browsers_or_spaces_end_the_oldest_alone` |
| Two spaces cannot have the same name | `a_second_space_says_nothing_about_others` |
| A person lets a computer into a space that it did not name | `a_computer_joins_the_space_that_it_names` |
| Someone who may only approve makes a space | `a_second_space_says_nothing_about_others` |
| Another website sends the form of the link | `the_link_works_once` |

### The members of a space, 4.1b

| Broken | Noticed by |
| --- | --- |
| The last person who looks after a space may leave | `someone_always_looks_after_a_space` |
| The login of a computer keeps a right that the person lost | `a_login_may_never_do_more_than_the_person` |
| Whoever lost the right a moment ago still uses it | `two_who_take_it_from_each_other_leave_one` |
| The login of a computer counts as someone who looks after the space | `a_login_may_never_do_more_than_the_person` |
| The file of the keys ends a key of another space | Nobody. The route looks at the space before that, so this is a second lock |

### The text of a page stays the same, 3.2 without the editor

| Break | Noticed by |
| --- | --- |
| Nothing reads the result again | `what_markdown_cannot_say_is_refused` |
| What a list hides is not noticed | `a_list_that_hides_something_is_shown_as_it_is_written` |
| An address goes missing | `parts_leave_out_nothing_but_empty_lines` and four others |
| Signs that were typed are not marked as words | `typed_signs_stay_what_was_typed` and two others |
| The backslash before a line is forgotten | `one_change_leaves_every_other_part_as_it_was` |
| Two lists next to each other become one | `parts_can_be_moved_taken_away_and_added` |
| Line ends of Windows are lost | `line_ends_stay_those_of_the_page` |
| No limit to how deep a page goes | the test program runs out of stack |
| A list is always written anew | `a_person_finds_their_own_way_of_writing_again` |
| A nested list is unknown | `only_html_and_addresses_are_unknown` |

The first, second and seventh survived at first. Their tests were written because of that.

### Opening and saving a page, for 3.3

| Broken | Noticed by |
| --- | --- |
| The version that was opened is not looked at | `two_people_who_opened_the_same_version_lose_nothing` and one other |
| A page that nobody changed is written | `a_page_that_nobody_changed_is_not_written` |
| Only one try when many save at once | `many_who_save_at_once_all_get_in` |
| Both changed the same part, and mine wins | `changes_to_the_same_part_are_shown_beside_each_other` and one other |
| One side of a clash lacks the part that was left alone | the same, after a second example was added |
| Both added something, and only one stays | `changes_to_different_parts_are_joined` and one other |
| The side of a column is lost | `each_part_has_the_shape_that_the_editor_knows` |
| A new line in a heading stops the saving | `a_line_that_cannot_be_broken_keeps_its_words` |

### The list of pages, search, reading and history, 3.3 without the editor

| Broken | Noticed by |
| --- | --- |
| Any address in a text is a link | the walk: a page shows all its parts |
| Signs that turn the reading direction are not marked | the walk: a page shows all its parts |
| The text moves under the reader | the walk: a change by someone else is offered |
| The list does not follow what others write | the walk: a change by someone else is offered |
| The list stays when an old page opens | the walk: the old page is still there |
| `teas-old` counts as below `teas` | `pages_are_listed_place_by_place`, after a second name was added |
| What is set aside stays in the list | `pages_are_listed_place_by_place` |
| The next part of a long list begins anew | `a_long_place_comes_in_parts` |
| One of the words is enough | `a_page_is_found_by_its_title_its_name_and_its_words` |

### The choice of a space, and who is in it, for 3.3 and 3.6

| Broken | Noticed by |
| --- | --- |
| The new key stays on the page | the walk: another space is made |
| The reason for a refusal is not said | the walk: the last one who looks after the space stays |
| Everyone sees the choice of a right | the walk: who may not change it only reads it |
| A right changes when it is chosen, without a second press | the walk: a person gets more rights, after a check was added |

## Green

### Shared shapes, 0.1

Both pass, with every other test of the two crates. `cargo xtask verify` after the merge, 26 December 2026: 1516 passed, 0 failed, and 15 of 15 walks.

### The invented company, 4.4

`cargo xtask verify`, 26 December 2026: 1513 passed, 0 failed, 231 ignored.

### How a space begins, 4.1

`cargo xtask verify`, 26 December 2026: 1538 passed, 0 failed, 234 ignored. The 15 walks in a browser passed before the last change to the link, which I then went through by hand.

### The members of a space, 4.1b

`cargo xtask verify`, 26 December 2026: 1542 passed, 0 failed, 234 ignored.

### Hooks in real windows, 4.2a

Claude Code 2.1.318 with Haiku 5.5, on macOS. The plugin was loaded with `--plugin-dir` for one window at a time, and nothing was installed.

| Question | Answer |
| --- | --- |
| Does a hook with `asyncRewake` wake a window that is idle? | **Yes.** After 60 seconds without a word it went on by itself. A `Stop` hook of this kind did so three times in a row |
| Can the person type meanwhile? | **Yes.** They are answered at once, and the hook goes on waiting |
| Does a refusal hold? | **Yes** in the modes `dontAsk`, `acceptEdits` and `auto`, also for a tool that was allowed by name. The mode that asks nothing at all, `bypassPermissions`, was not tried |
| What happens at `/clear`? | The window gets a new session, and **the old waiting program goes on beside the new one.** So we must allow only one for each window |
| What happens when the window closes? | The waiting program gets a signal and ends |
| What does a wake look like? | It also runs the `UserPromptSubmit` hooks. The person sees "Stop hook feedback" and the text |

### A question under a page, 2.1

`20 passed` and `3 passed`. The list of every route in `logins.rs` and the attacks on another workspace know the six new routes.

- Two checks of length failed on the way, and the text was made shorter, not the check: the help has 3,000 characters and the tools have 10,000.
- What was taken out of the tools stands elsewhere in the same list: what a key looks like, that `text` holds the unit, and what `get` gives.

### A task that needs a yes, 2.2

`18 passed` and `4 passed`. There is one rule for a yes: `needs_a_yes` in `crates/core/src/runs.rs` says for a step and for any other task what waits, and the same code asks, opens again and refuses.

- `a_no_to_a_plain_task_never_crosses` puts a no, a claim and an end between each call of the others. It was green at once, so it has not yet shown that it can fail.
- The tools passed 10,000 characters again. Six short descriptions lost words that said nothing new, and the check stayed as it is.
- Every test of the workspace: 1557 passed, and 2 failed: that length, and a wrong field in a new test. Both are mended, and only the tests of the server were run again: `30 passed`.

### The text of a page stays the same, 3.2 without the editor

**How it works.** The server reads a page into parts, with the place of each in the text. An editor sends back, for each part, "the same" or what stands there now. What is the same is copied from the stored text and never goes through the editor. Before a text is stored it is read again, and if it does not say what the person left, nothing is stored.

`cargo test -p factkeep-core editing`: 15 passed. `cargo test -p factkeep-review --test pages_stay`: 2 passed. Each number below is the same on every run.

| What | How many |
| --- | --- |
| Made pages in the habits of many hands, opened and saved | 5,000, not one byte different |
| Every page in `knowledge` and `docs`, opened and saved | more than 200, not one byte different |
| Pieces of junk, opened and saved | 60,000, not one byte different |
| One change of any kind in such a page: words, boxes, items, rows | more than 15,000. Every other part is the same, none was refused |
| A part moved, taken away or added | more than 16,000, none was refused |

Three faults that the first tests could not see:

- An item four spaces in made its whole list unknown, so a person would have seen its source. An unknown part always comes back as it was, so no test failed. Now a test counts what is unknown: in this repository only comments.
- A text such as `7. seven` right below the address of a link is a line of words, and in another place it is a list. It is now written so that it goes on to say the same.
- Code without an end lost a line that held only a tab when it got its end. Other dice in the same test found it.

The limits:

- Within the paragraph, item or cell that a person changes, `_so_` can become `*so*`, and a line end of two spaces can become a backslash.
- A new column writes the whole table anew, and a new item in a numbered list writes that list anew, because its numbers move.
- Lists and quotations more than 12 deep are shown as they are written.
- Some looks cannot be said in Markdown, such as bold that ends in the middle of a word after a bracket. Then nothing is stored, and the message says what to do.

### Opening and saving a page, for 3.3

Six tests against a real server, three for the shape, and three for joining. Every page in `knowledge` and `docs` comes back byte for byte also through the shape that the editor takes. So did every page of the invented company, in one run by hand on 26 December 2026: no crate may use `factkeep-example` in its tests yet, so this is no standing test.
||||||| 0f2cdc4

### The list of pages, search, reading and history, 3.3 without the editor

Four tests of the server, and the walk `pages` in a real browser with 12 steps, also at 375 pixels and below `/s/ADDRESS`. That last step failed while the page wrote its addresses without the space.

With the invented company and 5,000 more pages, on a build for tests: the first list took 191 ms, when the server had read nothing yet. After that a list took at most 43 ms, and a search with 5,001 hits 102 ms. That is one run of each on one computer, and no test holds it yet: 3.4 brings one.

### The choice of a space, and who is in it, for 3.3 and 3.6

The walk `spaces` in a real browser with 8 steps, also at 375 pixels, and `a_draft_is_in_no_list`. The test for saving also tries a draft. The server refused that before too, with words that did not fit.

## Not run

- **A walk by a script through a page with two spaces.** I went through the pages by hand in one browser. The 15 walks of the app passed with one space. The pages for several spaces come with part 3.
- **The link behind a proxy with TLS.** The server cannot know its address there, so it prints `https://YOUR.ADDRESS`.
- **The shapes of the requests, 0.1,** are only written down. Nothing answers those of 2.3, 2.4 and 4 yet.
- **The invented company on Windows and Linux.** On Windows it has no links, because not everybody may make them there.
- **Tiptap, 3.1 and the rest of 3.2.** It is not on this computer yet. So nobody has shown that it takes the parts of a page and gives them back as they were.
- **Changing a page in a browser,** and what happens there when someone was faster or the connection is lost. That waits for the editor.
- **A page with keys only.** The walk `pages` opens the list on a narrow screen, and presses no key.
