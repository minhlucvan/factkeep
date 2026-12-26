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

## Broken on purpose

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

BREAKS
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

17 tests of the rules, 43 of the round and 8 with the real program and a real server pass.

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

## Not run

- **The shapes of the requests, 0.1,** are only written down. Nothing answers them yet.
- **The invented company on Windows and Linux.** On Windows it has no links, because not everybody may make them there.

### The folder, 1.1 to 1.4

- **"Nobody runs the program any more"** in `folder-sync` has no test. The page can say it only with task 2.4 and the app
- A real agent that does all of this by itself
- Linux and Windows. Only macOS was tried
- A real folder of a person. It was never read
