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

### The folder, 1.1 and 1.2

The rules of task 1.1, before they were written. `a_long_text_is_looked_at_quickly` passed, since empty rules are fast:

```text
$ cargo test -p factkeep-core --test folder --no-fail-fast
test files_for_keys_and_hidden_ones_never_leave ... FAILED
test orders_and_programs_are_never_written ... FAILED
test every_case_of_the_table ... FAILED
test result: FAILED. 1 passed; 12 failed
```

The round of task 1.2, with a round that did nothing:

```text
$ cargo test -p factkeep-sync --test round
test a_file_changes ... FAILED
test a_key_stands_in_a_note ... FAILED
test a_name_leads_outside ... FAILED
test a_missing_disk_empties_nothing ... FAILED
test result: FAILED. 2 passed; 21 failed
```

`a_key_that_comes_at_the_last_moment_stays` and `no_saved_text_is_lost_in_a_race` passed, since doing nothing loses nothing. The breaks below stand in for their red run.

### The folder, 1.3

With the shapes of 0.1, and without the new behaviour:

```text
$ cargo test -p factkeep-core --test folder
test result: FAILED. 13 passed; 4 failed
$ cargo test -p factkeep-sync --test round
test result: FAILED. 30 passed; 12 failed
```

This run found a hole in 1.2: a page that changed the file name in itself got its text written into the file of another page.

### The folder, 1.4

The commands were there, and the server did not take the rule of a folder, although `docs/server.md` said so:

```text
$ cargo test -p factkeep --test server folders::
test result: FAILED. 0 passed; 8 failed; 1 ignored
{"code":"forbidden","message":"this is not allowed: `sys/folders/shop` belongs to Factkeep: ..."}
```

Seven failed for this reason. The eighth, with a store on the same computer, failed because the test had no Git repository. So it never had a red run of its own.

Then `kept_by` came, first without a check of it:

```text
$ cargo test -p factkeep-sync --test round
test another_login_keeps_nothing ... FAILED
test a_name_leads_outside ... FAILED
test result: FAILED. 42 passed; 2 failed
$ cargo test -p factkeep --test server folders::
test result: FAILED. 2 passed; 7 failed; 1 ignored
```

The second name was a surprise: a page with a path such as `../x` is no longer read as a page, so `status` did not list it any more. Looking at that showed one more fault, with a red run of its own: a page that gets no file was named only once, and never again.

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

## Broken on purpose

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

### The folder, 1.1 and 1.2

Each was made in the code, and the tests were run again. All 21 were noticed.

| What must never happen | Break | Noticed by |
| --- | --- | --- |
| A key or login file leaves | Names of key files are not looked at | `what_never_leaves_stays_also_if_the_rule_names_it` and 3 more |
| | No text looks like a key | `a_key_stands_in_a_note` and 3 more |
| | The text is not looked at again before it is sent | `a_key_that_comes_at_the_last_moment_stays` |
| | Git is not asked, or not in a repository inside | `a_repository_in_the_folder_has_its_own_rules` |
| | Links are followed | `a_link_leads_outside` |
| A file outside the approved parts is written | The part of a path is not compared | `a_name_leads_outside` |
| Orders, a script or settings are written | No file gives orders | `someone_rewrites_the_orders_of_the_agents` |
| | Any ending is written | the same |
| | What `CLAUDE.md` takes in is forgotten | the same |
| | The right to run is not looked at | `a_file_with_the_right_to_run_is_never_written` |
| A file that changed is overwritten | No look before the write | `someone_types_during_a_round` |
| | The file that was swapped out is not looked at | `no_saved_text_is_lost_in_a_race` |
| | A new file takes a name that is there | `someone_types_during_a_round` |
| | Both changed, and the folder wins | `both_changed_and_neither_is_lost` |
| | The page is not compared before it gets a version | `a_page_that_moves_meanwhile_is_not_overwritten` |
| A missing disk empties the space | What cannot be read counts as gone | `what_cannot_be_read_is_not_gone` |
| An untouched file comes back different | The end of a text is tidied | `untouched_files_come_back_the_same` |

The table joins two of them in one line. The other three: a person is named as the writer, a new part does not read older pages, and two files take one key.

### The folder, 1.3 and 1.4

The 21 breaks above were made again in the new code, with 24 more. 44 of the 45 were noticed at once.

| What must never happen | Break | Noticed by |
| --- | --- | --- |
| Something comes in without a yes | The newest rule counts, or an agent can say yes | `an_agent_suggests_a_rule` |
| | What the rule keeps out comes in | `only_what_the_rule_names_comes_in` |
| | Any login keeps the folder | `another_login_keeps_nothing` |
| A page chooses its file | Its path is believed, at once or later | `a_page_names_the_file_of_another` |
| | Its hash is believed | `a_page_has_a_forged_hash` |
| | A claimed name comes before a real file, or two names that differ in capitals are two files | `names_that_differ_only_in_case` |
| | A page with a bad path is not listed, or only once | `a_name_leads_outside` |
| A change is lost | Lines beside each other are joined | `changes_that_do_not_touch_are_joined` |
| | What was joined is forgotten when killed | `a_round_is_killed_at_every_call` |
| | A file is taken away without a last look | `someone_types_before_a_file_goes_to_the_trash` |
| | The trash has one place for each name | `a_page_in_the_trash_moves_its_file_to_a_trash_here` |
| | A text that a killed round left is deleted | `a_text_that_a_round_left_is_not_lost` |
| | Two rounds run at once | `two_programs_at_once` |
| A joined text brings a key | It is not looked at again | `a_join_never_brings_a_key` |
| Orders are written or moved | A file with orders is joined, or goes to the trash | `both_change`, `a_page_in_the_trash_moves_its_file_to_a_trash_here` |
| A missing disk empties the space | Many gone are not noticed, or any number is a yes | `many_are_gone_at_once` |
| | A page that is no page takes its file away | `a_page_that_is_no_page_any_more` |
| `status` changes something | It saves our own record | Nobody. `a_look_changes_nothing` read the record too late. It is stricter now and notices it |
## Green

### Shared shapes, 0.1

Both pass, with every other test of the two crates. `cargo xtask verify` after the merge, 26 December 2026: 1516 passed, 0 failed, and 15 of 15 walks.

### The invented company, 4.4

`cargo xtask verify`, 26 December 2026: 1513 passed, 0 failed, 231 ignored.

### The folder, 1.1 and 1.2

13 tests of the rules and 23 of the round pass.

**Found on the way:**

- The search for keys took longer than ten minutes for one long line of `|`. The test for speed found it. It now looks at a fixed number of letters
- Two rounds at once in one program: the lock of an ended round could stay held by a `git` that was just being started. The lock is now given back by name
- A question to Git with a setting that this command does not take. The round stopped and sent nothing, as it should

The full check from an empty build folder, after 1.1 and 1.2: 1,540 tests passed, none failed, 231 were ignored.

```text
$ cargo xtask verify
== format
== lint
== checks
== tests
== specs
Totals: 32 passed, 0 failed (32 items)
verify passed
```

**Limits:**

- **Not every key is noticed.** The search knows how the keys of some well-known services begin, and lines such as `password: …`. It misses a password in the middle of a sentence, and anything inside a picture
- **Orders are known by name and place, and by `@name` in `CLAUDE.md` or `AGENTS.md`.** If such a file only says "read plan.md", then `plan.md` can still be written from its page
- **Text that a plugin of an editor runs,** such as a block of code in Obsidian, is not noticed
- An editor that writes into an open file, and does so between our swap and our look, can lose that one save. Editors that write a new file and rename it do not
- Once in about 2,000 tries macOS refused the save of the other program at the moment of our swap. That program gets an error, and the text is still there

### The folder, 1.3 and 1.4

17 tests of the rules, 44 of the round and 9 with the real program and a real server pass.

- **Killed at any moment.** In `round.rs` a round stops at each call to the store and to the files, one after the other. In `it_is_killed_at_any_moment` the system kills the real program 12 times at different moments, with changes on both sides of 30 files. After two more rounds both sides are the same, with every change once
- **5,000 files** of 2 KB, a build without optimisation, a server on the same computer: `cargo test -p factkeep --test server -- --ignored folders::`

| Round | Time |
| --- | --- |
| The first, all are sent | 5.4 s |
| Nothing changed | 1.2 s |
| One file changed | 1.3 s |
| One page changed | 1.4 s |
| All into an empty folder on another computer | 54.8 s |

At the end every file had its bytes again, in both folders. `--watch` rests ten times as long as a round took, and at least five seconds.

VERIFY

### A question under a page, 2.1

`20 passed` and `3 passed`. The list of every route in `logins.rs` and the attacks on another workspace know the six new routes.

- Two checks of length failed on the way, and the text was made shorter, not the check: the help has 3,000 characters and the tools have 10,000.
- What was taken out of the tools stands elsewhere in the same list: what a key looks like, that `text` holds the unit, and what `get` gives.

### A task that needs a yes, 2.2

`18 passed` and `4 passed`. There is one rule for a yes: `needs_a_yes` in `crates/core/src/runs.rs` says for a step and for any other task what waits, and the same code asks, opens again and refuses.

- `a_no_to_a_plain_task_never_crosses` puts a no, a claim and an end between each call of the others. It was green at once, so it has not yet shown that it can fail.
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

### The folder, 1.1 to 1.4

- **"Nobody runs the program any more"** in `folder-sync` has no test. The page can say it only with task 2.4 and the app
- A real agent that does all of this by itself
- Linux and Windows. Only macOS was tried
- A real folder of a person. It was never read
