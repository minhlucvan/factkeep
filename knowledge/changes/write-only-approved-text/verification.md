# Verification

Each task adds its own `###` below these headings.

## Red

### One rule for what is approved, from 1.2

The first version of the rule asked only what people said, as the page did.

```text
$ cargo test -p factkeep-core --lib mandates
an_old_yes_is_no_yes_where_a_page_came_to: left: Never, right: TakenBack
a_yes_to_the_trash_names_that_version: left: TakenBack, right: Version(Version(2))
one_rule_says_which_version_has_a_yes: left: Version(Version(1)), right: Version(Version(2))
test result: FAILED. 34 passed; 3 failed
```

### The step for one file, from 1.3

The table ran against the rule from before, which knew only the newest version.

```text
$ cargo test -p factkeep-core --test folder
a_file_follows_what_was_approved: 13 of 37 cases are wrong, such as
  "a change waits: Write and not Nothing"
  "an older version got the first yes: Nothing and not Write"
  "their text got a no, and another change waits: Write and not Nothing"
  "the trash waits: TrashFile and not Nothing"
test result: FAILED. 19 passed; 1 failed
```

### What reaches the file, from 1.5 to 1.7

The new tests ran while each file still followed the newest version, as in 0.2.0.

```text
$ cargo test -p factkeep-sync --test round approved::
an_approved_page_changes: left: written ["notes/price.md"], right: written []
the_answer_is_no: left: written ["notes/price.md"], right: written []
a_page_moves_while_a_change_waits: left: "61", right: "91"
an_approved_page_goes_to_the_trash: the file is gone before anybody agreed
an_older_program_wrote_a_waiting_text: left: written [], right: written ["notes/price.md"]
many_get_the_approved_text_only_after_a_yes: left: None, right: Some(30)
test result: FAILED. 3 passed; 22 failed
```

Three passed before too, and they should: a person who goes back to the approved text, two changes in the same place, and an older program that refuses a newer record.

Two then failed for a wrong reason. The test moved a page without its decision, and a server refuses that. Now it moves both.

### Stopped rounds and any order of changes, from 1.8

`whatever_happens_nothing_typed_is_lost_and_nothing_waiting_comes_in` plays people and an agent at random on two computers with one space, and stops rounds at random calls. After each step it looks for three things: a waiting word in a file, a typed word that is nowhere any more, and a typed word that left its file without a yes. It found no fault in the program, so the program was broken on purpose:

```text
each file follows the newest version:    s1t1 waits, and it is in a on computer 0
a typed text counts as the program's:    seed 2, turn 32: a word left its file without a yes
```

A longer run found one thing beside these rules. While a round asks whether many files may go, 0.2.0 called the files that are gone in step. Now such a page would even say that its file has the approved text.

```text
$ cargo test -p factkeep-sync --test round files_that_are_gone_have_no_text
  left: (Some(30), 5)
 right: (Some(30), 35)
```

### What the server and the command say, from 1.9

```text
$ cargo test -p factkeep --test server folders::in_step
a_page_says_that_its_file_has_the_approved_text: left: "same", right: "kept_back"
the_command_and_the_page_say_what_the_file_has: left: (Null, Null, []), right: the two pages
all_three_lists_together_name_no_more_than_a_thousand: 1,001 pages were taken
test result: FAILED. 12 passed; 3 failed
```

### The words on the page, from 1.10

```text
$ vitest run --root web app/folder/lives.test.tsx app/page/state.test.tsx
a page with a change that waits says which text its file has: expected 'in step'
a page from a folder says only its folder: expected 'Saved in t…' to contain 'The folder larkmoor keeps the approve…'
```

### An older text that a stopped round wrote, from the review of 1.6

A yes that is taken back brings an older version into the file. The review of `97b234e1` stopped the program between the file and the record, and the next round sent that text as a new version. The table, six tests and the random test showed it before the change.

```text
$ cargo test -p factkeep-core --test folder
"stopped after an older text was written: Send and not Nothing"
"the same, and another change waits: Join and not Nothing"
"stopped after the file went to an older trash: TrashPage and not Nothing"
"the same, and another change waits: Ask and not Nothing"

$ cargo test -p factkeep-sync --test round
a_round_is_stopped_after_a_yes_was_taken_back: left: (["notes/price.md"], 3), right: ([], 2)
a_round_is_stopped_after_the_first_yes_to_an_older_version: left: (["notes/price.md"], 4), right: ([], 3)
a_round_is_stopped_while_another_change_waits: left: (["notes/price.md"], [], 5), right: ([], [], 4)
a_round_is_stopped_after_the_file_went_to_an_older_trash: left: (["notes/price.md"], 4), right: ([], 3)
a_round_that_goes_back_is_stopped_at_every_call: stopped at call 6, the page of notes/trash.md went to the trash
whatever_happens_nothing_typed_is_lost_and_nothing_waiting_comes_in: seed 4, turn 59: a text that nobody typed was sent
a_damaged_decision_is_said_once: left: 2, right: 1
test result: FAILED. 102 passed; 7 failed
```

With the rule for one file mended, the usual 20 worlds passed and a longer run did not: in seed 52 the answer had changed again before the next round, so what the stopped round wrote was not even the text that counts. For that the record now says beforehand what a file is about to get.

```text
a_round_is_stopped_and_the_answer_changes_again: left: (["notes/price.md"], 3), right: ([], 2)
a_round_is_stopped_after_it_made_a_file_and_the_page_moves: left: ["notes/price.md"], right: []
```

## Green

### One rule for what is approved, from 1.2

`factkeep-core` and `factkeep-team` pass. The tests of vaults did not run there.

### What reaches the file, from 1.3 to 1.6

```text
$ cargo test -p factkeep-sync
test result: ok. 100 passed; 0 failed
```

### Everything, from 1.7 to 1.12

- `cargo test --workspace` without the four tests below: 4,153 passed, 3 failed. Two of the three named the old format of the file of keys, and one wanted the command before an output in `docs/folder.md`. All three pass now, with everything beside them in the same places: 7, 23 and 15 passed.
- The long run of `whatever_happens_nothing_typed_is_lost_and_nothing_waiting_comes_in`: 3,012 worlds with 60 steps each, 0 failed. Earlier long runs ended at what the test itself had wrong: it did not know the question about many files, and it took a second page of the same name for the first one. A usual run has 20 worlds.
- `vitest run --root web`: 896 passed, and `tsc` found nothing.
- Three invented pages in the browser: one with a change that waits, one with a change that got a no, and one whose file somebody had changed. Each has its one quiet line, and a press shows the file.

Measured with 5,000 notes, a server on the same computer, and release builds of 0.2.0 and of this change:

```text
0.2.0: first round: 1.2 s, sent 5000, written 0, in step 5000
0.2.0: quiet: 0.3 s, sent 0, written 0, in step 5000
0.2.0: quiet again: 0.2 s, sent 0, written 0, in step 5000
0.2.0: after 5,000 yes: 0.8 s, sent 0, written 0, in step 5000
0.2.0: quiet, all approved: 0.3 s, sent 0, written 0, in step 5000
update: first round of the new program: 0.6 s, sent 0, written 0, in step 5000
update: quiet: 0.3 s, sent 0, written 0, in step 5000
new: first round: 1.2 s, sent 5000, written 0, in step 5000
new: quiet: 0.2 s, sent 0, written 0, in step 5000
new: quiet again: 0.2 s, sent 0, written 0, in step 5000
new: after 5,000 yes: 1.7 s, sent 0, written 0, in step 5000
new: quiet, all approved: 0.4 s, sent 0, written 0, in step 5000
new: quiet, all approved, again: 0.5 s, sent 0, written 0, in step 5000
new: into an empty folder, all approved: 22.5 s, sent 0, written 5000, in step 5000
```

### An older text that a stopped round wrote, from the review of 1.6

- `cargo test -p factkeep-core -p factkeep-sync`: all pass, 111 of them the tests of a round. `cargo test -p factkeep --test server folders::`: 32 passed, with `docs/openapi.json` written for that run.
- The long run of the random test, which now also stops a round before it can save its record, and wants that no text is sent on a computer where nobody typed: 1,500 worlds with 60 steps each, 0 failed.
- The long run failed once at seed 743 while the test allowed no second page of the same name. The reason is the round that was stopped after it moved a file, as the risks in the design say.
- `a_folder_of_5000_files` passes in a debug build. Into an empty folder it took 54 and 71 s, and 44 s without the note that is saved before each group of files. Other work ran on the computer, and the first round, which has no such note, went from 6 to 9 s as well. So the cost is not known well. The release times above are from before this note.

The whole `cargo test --workspace` was not repeated after this.

## Not run

- `cargo xtask verify` as a whole, because it runs the four tests below
- The tests of vaults and the walks in a browser, which are ignored in a usual run
- `cargo xtask archive`, and so 1.1
- Four tests of DeepAgent that the owner has not allowed: `what_left_the_agent_ends_with_it`, `a_message_is_not_given_twice_when_the_runner_is_killed`, `stop_ends_the_work_and_gives_the_task_back` and `an_agent_that_uses_too_much_is_stopped`
