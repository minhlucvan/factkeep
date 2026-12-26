# Verification

Each part has its own section. Part 1 is the folder.

## Red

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

## Green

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

## Breaks on purpose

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

## Limits so far

- **Not every key is noticed.** The search knows how the keys of some well-known services begin, and lines such as `password: …`. It misses a password in the middle of a sentence, and anything inside a picture
- **Orders are known by name and place, and by `@name` in `CLAUDE.md` or `AGENTS.md`.** If such a file only says "read plan.md", then `plan.md` can still be written from its page
- **Text that a plugin of an editor runs,** such as a block of code in Obsidian, is not noticed
- An editor that writes into an open file, and does so between our swap and our look, can lose that one save. Editors that write a new file and rename it do not
- Once in about 2,000 tries macOS refused the save of the other program at the moment of our swap. That program gets an error, and the text is still there

## Not run

- **The yes of a person is not checked yet.** `_folder` has no shape until task 0.1. Until then `round` takes the rule from its caller, and no command calls it
- Both changed is asked and not joined, and nothing goes to the trash. That is task 1.3, with a kill at every call
- A server, 5,000 files, and any command: task 1.4
- Linux and Windows. Only macOS was tried
- A real folder of a person. It was never read
