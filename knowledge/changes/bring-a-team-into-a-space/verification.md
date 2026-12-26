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

### What the lead found while reading, 2.3 and 2.4

- **An approved page that the folder changed** stood only in the line of the folder. An agent could hide a change there. `cargo test -p factkeep-team --test day an_approved`: `0 passed; 2 failed`.
- **A rule without `kept_by`, or with half a name,** did not say what to do, or was taken. `cargo test -p factkeep-contract folder`: `4 passed; 2 failed`.
- **The task about a page** told every agent to run `factkeep ask`, which one that only sees may not do. `an_agent_answers_in_a_folder` failed.

### A result finds its place, 2.5

With the shapes and no behaviour, all but one of the first twelve tests of `cargo test -p factkeep-team --test placing` failed, because no push gave a draft. The one that passed, `a_draft_claims_no_file_of_a_folder`, holds a rule that was there before. Two tests about a no were written after the code, and nobody saw them fail. Over the server, `cargo test -p factkeep --test server -- placing::` had `1 passed; 3 failed`, because the tool did not say which drafts it made. The test in the browser came after that.

Tests of 2.2 and 2.4 looked for the page before the yes. Those of 2.2 now run over a page that was there before, and those of 2.4 over the draft. The draft has its own tests for the same scenarios.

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
| A page that someone changed here still counts as from the folder | `a_page_of_a_folder_that_changed_here_waits`, now `an_approved_page_that_changed_waits` |
| What was seen may be ahead of the store, as after a backup | `what_one_has_seen_is_new_for_the_other` |
| A page is told with its task and once more alone | `each_act_is_there_once` |
| The line of a folder counts one page | `a_folder_is_one_line` |
| A refused result still waits | Nobody at first. `what_is_refused_waits_no_more` has the missing case now, and notices |
| A question is told in every version of a task that waits | Nobody. No code writes a waiting task again while it waits, so no test can reach it |

### A result finds its place, 2.5

Each alone, and then taken back:

| Broken | Noticed by |
| --- | --- |
| The yes does not expect the version of the task | `a_draft_goes_to_one_place_and_replaces_nothing` and ten others |
| The task still names the draft after the yes | `a_yes_puts_the_page_at_its_place` and three others |
| The place that a person chose is not used | `a_person_chooses_another_place`, `nothing_that_stands_there_is_changed` |
| A draft is not known by its place when it comes again | `a_result_that_was_sent_back_is_one_result` |
| A draft is news in Today | `a_draft_is_no_page` and two others |
| The journal tells one yes twice | `a_yes_puts_the_page_at_its_place` |
| A folder forgets which draft has the name | `a_folder_hands_a_draft_in_again` |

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

### What the lead found while reading, 2.1 and 2.2

- **Which file a page is.** `cargo test -p factkeep-contract`: `35 passed`. Of the team, `spaces`: `10 passed`, and `day`: `26 passed`.
- **A part of a step that a person refused.** `cargo test -p factkeep-team --test playbooks`: `102 passed`.

### What the lead found while reading, 2.3 and 2.4

`cargo test -p factkeep-contract`: `36 passed`. Every test of `factkeep-team` passed, and over the server those about questions, members, the day and placing: `14 passed`.

### A result finds its place, 2.5

`cargo test -p factkeep-team --test placing`: `28 passed` over memory and SQLite, and over a vault, which is ignored by default, `14 passed`. In `between`, a page, another place or a no comes before each call to the store: `23 passed`. Over the server, a folder, the terminal and the browser: `5 passed`.

## Not run

- **The shapes of the requests, 0.1,** are only written down. Nothing answers those of 4 yet.
- **The invented company on Windows and Linux.** On Windows it has no links, because not everybody may make them there.
