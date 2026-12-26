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

### The place of an agent and its trial, 2.3

With empty functions, and then with the routes:

```text
cargo test -p factkeep-team --test members
test result: FAILED. 2 passed; 16 failed; 9 ignored
cargo test -p factkeep --test server -- members::
test result: FAILED. 2 passed; 1 failed
```

The two that passed show that an agent which only sees can answer. Nothing kept it from that before either. The one that failed over the server was wrong itself: it sent a wrong shape. So no test over the server was seen to fail for the lack of the place.

### Today, what was seen, and the journal, 2.4

With functions that give nothing:

```text
cargo test -p factkeep-team --test day
test result: FAILED. 4 passed; 20 failed; 12 ignored
```

The four that passed expect nothing: a refused result, and an agent that only looked for work. A later test failed because a decision had the time of the page it was about, and not its own. The tests over the server were written after the routes, so nobody saw them fail.

### What the lead found while reading, 2.1 and 2.2

- **Which file a page is.** Anyone who may work could set `from_file`. `cargo test -p factkeep-contract`: `34 passed; 1 failed`, and `cargo test -p factkeep-team --test day`: `22 passed; 4 failed`. The two new tests of `spaces` failed too, but with "no expected version": the test called for a write that every store refuses. So they were not seen to fail for the claim itself. That mistake was in the first code as well, which gave such a write its version, and is gone.
- **A part of a step that a person refused** came back without what was refused: `0 passed; 2 failed`.

## Broken on purpose

### A task that needs a yes, 2.2

| Broken | Noticed by |
| --- | --- |
| A no does not expect the version of the next task | `a_no_to_a_plain_task_never_crosses` and five others |
| A no does not expect the version of the task it opens | The same one and many others |

### Today and the journal, 2.4

Each alone, and then taken back:

| Broken | Noticed by |
| --- | --- |
| A page that someone changed here still counts as from the folder | `a_page_of_a_folder_that_changed_here_waits` |
| What was seen may be ahead of the store, as after a backup | `what_one_has_seen_is_new_for_the_other` |
| A page is told with its task and once more alone | `each_act_is_there_once` |
| The line of a folder counts one page | `a_folder_is_one_line` |
| A refused result still waits | Nobody at first. `what_is_refused_waits_no_more` has the missing case now, and notices |
| A question is told in every version of a task that waits | Nobody. No code writes a waiting task again while it waits, so no test can reach it |

### The invented company, 4.4

| Broken | Noticed by |
| --- | --- |
| A key, or a planted order, is not on the list of what to watch | `every_special_file_is_named_and_is_there` |
| Git ignores more than the list says | `git_ignores_what_the_list_says` |
| An old copy gives the right answer | `each_question_has_one_answer_and_an_old_copy_is_wrong`, after it was made stricter |
| It is written over a folder in use | `it_is_written_once_and_never_over_something`, after it was made stricter |
| An address that may be real | `no_address_in_it_is_real` |

## Green

### Shared shapes, 0.1

Both pass, with every other test of the two crates. `cargo xtask verify` after the merge, 26 December 2026: 1516 passed, 0 failed, and 15 of 15 walks.

### The invented company, 4.4

`cargo xtask verify`, 26 December 2026: 1513 passed, 0 failed, 231 ignored.

### A question under a page, 2.1

`20 passed` and `3 passed`. The list of every route in `logins.rs` and the attacks on another workspace know the six new routes.

- Two checks of length failed on the way, and the text was made shorter, not the check: the help has 3,000 characters and the tools have 10,000.
- What was taken out of the tools stands elsewhere in the same list: what a key looks like, that `text` holds the unit, and what `get` gives.

### A task that needs a yes, 2.2

`18 passed` and `4 passed`. There is one rule for a yes: `needs_a_yes` in `crates/core/src/runs.rs` says for a step and for any other task what waits, and the same code asks, opens again and refuses.

- `a_no_to_a_plain_task_never_crosses` puts a no, a claim and an end between each call of the others. It was green at once, and noticed both breaks above.
- The tools passed 10,000 characters again. Six short descriptions lost words that said nothing new, and the check stayed as it is.
- Every test of the workspace: 1557 passed, and 2 failed: that length, and a wrong field in a new test. Both are mended, and only the tests of the server were run again: `30 passed`.

### The place of an agent and its trial, 2.3

`18 passed` and `3 passed`. The place is looked at in one function, `may_work`, and each thing that writes calls it. Only `may_answer` gives an agent that only sees more, and it hands back the place, which the caller must look at.

- `an_agent_that_only_sees_writes_nowhere` makes eleven requests to the team, and tries the store, a file, six calls of tools and three commands, and then compares all that is stored.
- Every test of the workspace: 1578 passed, and 3 failed. Two were mistakes of this change, and are mended. The third is `a_kill_at_any_moment_leaves_whole_commits` of the vault, which this change does not touch: alone it passed once and failed once, with "the writers were killed before they wrote", while other work kept the computer busy.

### Today, what was seen, and the journal, 2.4

`24 passed`, the same twelve over a vault, which are ignored by default, `12 passed`, and over the server with the list of every route and the attacks on another workspace `21 passed`.

10,000 tasks and 5,000 pages, with 1,000 results, in a build that is not optimized: `cargo test -p factkeep-team --test speed -- day --ignored --nocapture`

| What | Median | 99% under |
| --- | --- | --- |
| Today | 15 ms | 23 ms |
| The journal, the first time after a start | 484 ms | once |
| The journal after that | 2.4 ms | 4.2 ms |
| A write, and then the journal | 14 ms | 31 ms |

## Not run

- **The shapes of the requests, 0.1,** are only written down. Nothing answers those of 4 yet.
- **The invented company on Windows and Linux.** On Windows it has no links, because not everybody may make them there.
