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

### admin and agents by the command line, 4.2 and 4.3

`cargo test -p factkeep --test server starting`: `0 passed; 5 failed`. There was no `start admin`. A sixth test came later, because nothing told admin that an agent without a window has work: "nobody told admin".

### The plugin for Claude Code, 4.2b

`cargo test -p factkeep --test server hooks`: `1 passed; 6 failed`. The one that passed took the error of an unknown command for a wake, and now looks at the words too. An eighth test came after the trial below: after `/clear` nobody types, so nothing waited.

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

### admin and agents by the command line, 4.2 and 4.3

| Broken | Noticed by |
| --- | --- |
| An agent gets a login without a yes | `no_agent_comes_in_before_a_yes` |
| A handbook that changed after the yes asks for no new one | the same |
| A key made by hand goes round the yes | the same |
| The order holds the newest handbook, not the approved one | `nobody_else_writes_into_the_order` |
| A helper takes over the window of admin | `each_window_is_its_own_agent` |
| admin is woken for an agent that has a window | Nothing at first. The test now has such an agent, and notices it |
| No limit for one day | `the_command_line_is_enough` |
| A new space is empty | all six |

### The plugin for Claude Code, 4.2b

| Broken | Noticed by |
| --- | --- |
| Two programs wait for one window | `new_work_wakes_a_window`. It hung at first, and now fails after a minute |
| The same task wakes a window for ever | the same |
| An agent that holds a task is woken | the same |
| The old conversation goes on waiting after `/clear` | `a_cleared_conversation_waits_no_more` |
| A handbook that is too long is sent whole | `an_agent_has_its_handbook_again` |
| A tool set to no is allowed | `a_tool_that_is_set_to_no_is_refused` |
| Only the whole name of a tool counts | the same |
| The tools of a version without a yes count | the same |
| Damaged settings are shown in every window | Nothing at first. `a_window_without_an_agent_notices_nothing` now tries that |

## Green

### Shared shapes, 0.1

Both pass, with every other test of the two crates. `cargo xtask verify` after the merge, 26 December 2026: 1516 passed, 0 failed, and 15 of 15 walks.

### The invented company, 4.4

`cargo xtask verify`, 26 December 2026: 1513 passed, 0 failed, 231 ignored.

### How a space begins, 4.1

`cargo xtask verify`, 26 December 2026: 1538 passed, 0 failed, 234 ignored. The 15 walks in a browser passed before the last change to the link, which I then went through by hand.

### The members of a space, 4.1b

`cargo xtask verify`, 26 December 2026: 1542 passed, 0 failed, 234 ignored.

### admin and agents by the command line, 4.2 and 4.3

`cargo xtask verify`, 26 December 2026: 1591 passed, 0 failed, 253 ignored.

### The orders, tried with a small model

Haiku 5.5 in Claude Code got only the text to paste, in a copy of the invented company. It had no plugin and no hook. All tries together cost less than 0.20 USD.

- **admin** found the three agents of the folder, left `.env` alone, asked two short questions, and wrote three handbooks with their open questions. While it waited, a question to `stock` woke it, and a helper answered under the name `stock`, in three lines and with the right number.
- **reporter** read its handbook, waited, did a task that came, handed it in and waited again.

What went wrong first, and is mended:

| It did | Now |
| --- | --- |
| It made up the link to a new handbook, because `artifact put` printed none | The command prints the page |
| The helper looked only in Factkeep, found nothing, gave up, and took the same task again | The order says to look in the project too, and never to take a task twice |
| admin did not start a helper, and thought that nobody had approved `stock`, because a list said `proposed` | The order says that the program checked the yes, and names the tool for helpers |
| It named its folder `NAME` | The order says to choose a name |

### Hooks in real windows, 4.2a

Claude Code 2.1.318 with Haiku 5.5, on macOS. The plugin was loaded with `--plugin-dir` for one window at a time, and nothing was installed.

| Question | Answer |
| --- | --- |
| Does a hook with `asyncRewake` wake a window that is idle? | **Yes.** After 60 seconds without a word it went on by itself. A `Stop` hook of this kind did so three times in a row |
| Can the person type meanwhile? | **Yes.** They are answered at once, and the hook goes on waiting |
| Does a refusal hold? | **Yes** in the modes `dontAsk`, `acceptEdits` and `auto`, also for a tool that was allowed by name. The mode that asks nothing at all, `bypassPermissions`, was not tried |
| What happens at `/clear`? | The window gets a new session, and **the old waiting program goes on, and later wakes the new session.** So we must allow only one for each window |
| For how long can a hook wait? | **At least 25 minutes,** with `timeout` set to a day. Without that it ends after 10 minutes, as the documents say. They name no longest time, and nobody tried more |
| What happens when the window closes? | The waiting program gets a signal and ends |
| What does a wake look like? | It also runs the `UserPromptSubmit` hooks. The person sees "Stop hook feedback" and the text |

### The plugin for Claude Code, 4.2b

`cargo xtask verify` with all of part 4, 26 December 2026: 1599 passed, 0 failed, 253 ignored.

In a real window of Claude Code 2.1.318 with Haiku 5.5, loaded with `--plugin-dir`:

- The agent did a task that came while it waited, and waited again.
- After `/clear`, and before anybody typed, new work woke the window. The agent had its handbook and handed the task in.
- `WebSearch`, which its handbook sets to `no`, was refused, also after the person allowed it in the chat.
- Closing the window ended every program that waited.

The two commands that `factkeep init --plugin` prints were run in a settings folder of their own. They wrote only into the project.

### A question under a page, 2.1

`20 passed` and `3 passed`. The list of every route in `logins.rs` and the attacks on another workspace know the six new routes.

- Two checks of length failed on the way, and the text was made shorter, not the check: the help has 3,000 characters and the tools have 10,000.
- What was taken out of the tools stands elsewhere in the same list: what a key looks like, that `text` holds the unit, and what `get` gives.

### A task that needs a yes, 2.2

`18 passed` and `4 passed`. There is one rule for a yes: `needs_a_yes` in `crates/core/src/runs.rs` says for a step and for any other task what waits, and the same code asks, opens again and refuses.

- `a_no_to_a_plain_task_never_crosses` puts a no, a claim and an end between each call of the others. It was green at once, so it has not yet shown that it can fail.
- The tools passed 10,000 characters again. Six short descriptions lost words that said nothing new, and the check stayed as it is.
- Every test of the workspace: 1557 passed, and 2 failed: that length, and a wrong field in a new test. Both are mended, and only the tests of the server were run again: `30 passed`.

## Not run

- **A plugin on Windows, and a hook that waits longer than 25 minutes.** The limit in its settings is seven days.
- **A refusal in the mode `bypassPermissions`.**
- **"Pause" on the page of an agent.** There is no such button yet. An agent that is taken out of the team gets no work.
- **An agent program other than Claude Code,** such as Codex. The test for the command line alone goes through the same steps without a session.
- **A walk by a script through a page with two spaces.** I went through the pages by hand in one browser. The 15 walks of the app passed with one space. The pages for several spaces come with part 3.
- **The link behind a proxy with TLS.** The server cannot know its address there, so it prints `https://YOUR.ADDRESS`.
- **The shapes of the requests, 0.1,** are only written down. Nothing answers those of 2.3, 2.4 and 4 yet.
- **The invented company on Windows and Linux.** On Windows it has no links, because not everybody may make them there.
