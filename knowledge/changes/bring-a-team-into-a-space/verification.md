# Verification

Each part adds its own heading.

## Red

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

## Green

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

## Not run

- **A walk by a script through a page with two spaces.** I went through the pages by hand in one browser. The 15 walks of the app passed with one space. The pages for several spaces come with part 3.
- **The link behind a proxy with TLS.** The server cannot know its address there, so it prints `https://YOUR.ADDRESS`.
- **The invented company on Windows and Linux.** On Windows it has no links, because not everybody may make them there.

## Part 0: shared shapes

**Red.** `cargo test -p factkeep-contract` before the names were known: `31 passed; 3 failed`. After that, `cargo test -p factkeep-team --test spaces`:

```text
test result: FAILED. 2 passed; 4 failed; 3 ignored
```

- A rule of a folder could not be stored: "holds `_folder` beside something else".
- A page lost its file outside when an agent changed it.

**Green.** Both pass, with every other test of the two crates.

**Not run.** The shapes of the requests are only written down. Nothing answers them yet.
