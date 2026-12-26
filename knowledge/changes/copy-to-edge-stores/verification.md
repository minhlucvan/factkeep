# Verification

## The trial, task 1.1

`cargo test --release -p factkeep-app --test edge_trial -- --ignored --nocapture --test-threads 1`, on 26 December 2026, on an Apple M4 with macOS and Git 2.56, while other builds ran.

The ledger is a SQLite file with 10,000 commits and 4,667 invented facts. One fact has 484 versions. 2,353 commits have several facts, 4,712 lie in the same second as the one before, and 7,535 between two seconds. 518 are decisions below `sys/reviews`. The replay uses only `changed`, `history` and `commit`, and writes a stand-in for the progress in each commit.

| | SQLite | Vault |
| --- | --- | --- |
| Can it take over the history? | Yes | Yes, for all that was copied, with the exceptions below |
| Copied | All 10,000 commits, 15,747 versions | 3,323 commits, 5,140 versions, then the 20 minutes were over |
| Versions with another number, content, writer, sources or order | 0 | 0 |
| Dates | All exact | The same or the next whole second, never earlier. 3,795 are later |
| Past views compared by recorded date | 123, no difference | 126, no difference at whole seconds, nothing too early at others |

### Time of the copy

Seconds in all, and milliseconds for each commit since the line before:

| Commits | SQLite | | Vault | |
| --- | --- | --- | --- | --- |
| 100 | 0.5 s | 4.6 ms | 13.7 s | 137 ms |
| 1,000 | 4.9 s | 5.0 ms | 291 s | 304 ms |
| 2,000 | 10.4 s | 5.5 ms | 590 s | 299 ms |
| 3,323 | | | 1,200 s | 461 ms |
| 10,000 | 60.5 s | 4.2 ms | not reached | |

SQLite does not get slower. The vault does. To see the end of its curve, `how_a_vault_slows_down` lets Git make a history and then times 15 small commits of the store on top. Two runs, with less load on the computer:

| History | One commit | `git log` alone | Open the store |
| --- | --- | --- | --- |
| 100 | 70, 64 ms | 11, 11 ms | 43, 35 ms |
| 1,000 | 88, 104 ms | 20, 22 ms | 63, 42 ms |
| 3,000 | 124, 158 ms | 42, 51 ms | 81, 86 ms |
| 10,000 | 331, 313 ms | 141, 175 ms | 301, 280 ms |

So 10,000 commits would take from about half an hour, by the second table, to about two hours, by the first. This is worked out, not measured. The growth is about as large as the time to open the store: after each commit the vault reads the whole Git log and builds all versions again.

### Facts that a vault does not take as they are

`what_a_vault_does_with_unusual_facts` writes 25 unusual facts, each into an empty store. 22 are the same in both, among them a decision, a task, Windows line ends, a zero byte in the text, a value of 5 MB, and a source that is not there. Three are not:

- **A part of a key with 300 letters is refused.** The ledger takes up to 500 characters in one part, and a file system takes 255 bytes with the ending `.md`. A copy would stop at that commit for ever.
- **A date before 1970 is refused.** Git cannot record it. A server cannot make one unless its clock is wrong.
- **A commit without a writer gets one:** the name in the settings of Git. A server always names a writer, but a ledger on a computer need not.

### After the vault reads only new commits

With the change (`read-only-new-commits`), the vault took all 10,000 commits in 27 minutes, and no commit got slower. All 15,747 versions and 123 past views agree. The first two points below are built, in that change and in the one for keys (`refuse-long-key-parts`).

### What this asks of the design

1. **Git, before 1.4:** the vault store must read only the commits that are new since its last look. This needs no change of the contract. The rest of a commit, about 65 ms, stays.
2. **Keys, before 1.2:** either the contract refuses a part of a key that no file can have, or the command looks at all keys before the first copy and names those that do not fit. The first is safer, because a key can also be added later.
3. **Writer:** the promise "the same writer" holds only for commits that name one. The spec should say so, or the command should refuse such a ledger.
4. **Dates and numbers:** nothing to change. What would reverse the design, a vault that cannot keep them, did not happen.

### Not run

- A ledger behind a server, a copy that is killed and goes on, and one that goes on in a program started later.
- Views by public date. They follow from the versions and dates that were compared.
- Linux and Windows. Windows also refuses some names, such as `con.md`.

## Red

The edge to Git, on 26 December 2026.

**The kept key.** `cargo test -p factkeep-conformance` before `sys/edge` was known: `accepts_the_names_it_knows` failed with `ReservedKey(Key("sys/edge"))`.

**The copy.** `cargo test -p factkeep-app --test edge`, with a copy that finds nothing to do. The types were written together with the code, so this run came after the first draft of it, and the code was taken out for it:

```text
test result: FAILED. 0 passed; 13 failed; 0 ignored
```

With the code back, 12 passed and one still failed, for a mistake that was real: `a_foreign_commit_stops_the_copy`. Someone had deleted a note without a commit, and the copy went on.

**A killed vault.** `cargo test -p factkeep-store-vault --test killed`, before the vault kept a list of what it writes: 4 of 4 failed. Notes stayed staged without a commit, and the next write was refused.

**The guide.** `every_document_works_as_written` failed because a new folder has no name for Git. The guide now has that step.

The tests of the command itself, in `crates/cli/tests/server/edges.rs`, were written after the command. Their first failures were mistakes in the tests, so they count as proof only through the breaks below.

**A database, task 1.10.** The tests came first. `cargo test -p factkeep --test server databases`, before the command knew `sqlite://`:

```text
databases::a_write_into_the_database_stops_the_copy --- FAILED
databases::a_database_is_made_only_after_a_yes --- FAILED
databases::a_wrong_file_is_left_as_it_was --- FAILED
databases::a_database_needs_and_holds_no_more_than_a_key_to_read --- FAILED
databases::a_killed_copy_into_a_database_goes_on --- FAILED
error: --to is a folder in Git for now: write `vault://` and the folder
test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 234 filtered out
```

`a_database_and_git_give_the_same_answers`, in `crates/app/tests/edge.rs`, passed at its first run. The copy uses only the calls that every store has, so the app needed no new code. Its proof is the breaks below.

## Broken on purpose

Each was put in alone, seen to fail, and taken out again. The hashes of the sources were the same afterwards.

| Broken | Noticed by |
| --- | --- |
| A version is left out | `a_scope_is_copied_with_its_history` and 6 more |
| The date of now in place of the ledger's | `a_date_is_never_too_early` and 8 more |
| The reviews are left out | `decisions_come_along` |
| The progress is one commit too far | `a_copy_shows_one_moment` and 4 more |
| No look for later commits at the edge | `a_foreign_commit_stops_the_copy` |
| No look at commits in between | `a_foreign_commit_cannot_hide_behind_the_progress` |
| No look at deleted notes | `a_foreign_commit_stops_the_copy` |
| The last commit is not compared with the server | `one_edge_is_a_copy_of_one_ledger` |
| Another scope or server is accepted | `one_edge_is_a_copy_of_one_ledger` |
| A place that is in use is accepted | `a_place_with_facts_of_its_own_is_refused` |
| The writer is left out | `a_scope_is_copied_with_its_history` and 4 more |
| The push forces | `a_push_only_adds` |
| The push sends what was not checked | `a_push_only_adds` |
| A source outside the scope makes a fact stale | `a_source_outside_is_named_and_not_blamed` |
| No question before the first copy | `the_first_copy_needs_a_yes` |
| The vault keeps no list of what it writes | all 4 tests of `killed.rs` |
| Git does not hold the lock of the vault | `a_commit_that_git_finishes_alone_stays` |

For the database:

| Broken | Noticed by |
| --- | --- |
| The file is made before the yes | `a_database_is_made_only_after_a_yes` |
| `--push` is not refused | `a_wrong_file_is_left_as_it_was` |
| The copy stays in memory | 4 of the 5 tests of the command |
| No look for later commits | `a_write_into_the_database_stops_the_copy` |
| The progress is not used | `a_killed_copy_into_a_database_goes_on` and one more |
| The date of now, or only whole seconds | `a_database_and_git_give_the_same_answers` |
| A version is left out | `a_database_and_git_give_the_same_answers` |

## Green

`cargo xtask verify`, at the end:

```text
1311 passed, 0 failed, 162 ignored
Totals: 31 passed, 0 failed (31 items)
verify passed
```

`a_killed_copy_goes_on` kills the real command again and again, more than five times in each run, while it copies 60 commits from a real server. At the end both histories are the same, and Git counts 60 commits. `a_killed_copy_into_a_database_goes_on` does the same with 150 commits and SQLite, and demands that at least three kills fell in the middle of the copy. There the dates are compared too, to the millisecond. `every_document_works_as_written` follows the page `docs/edges.md` from top to bottom.

## Not run

- **A real host such as GitHub**, and a push that needs a login. The remote in every test is a bare repository in a temporary folder.
- **Linux and Windows.** The tests that kill a program run on macOS and Linux only, and were seen on macOS.
- **A power cut.** A killed program was tried, not a computer that stops.
- **Someone who rewrites the history of the branch** with the same number of commits and the same last one. The command does not look for that.
