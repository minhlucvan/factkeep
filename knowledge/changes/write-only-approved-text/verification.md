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

## Green

### One rule for what is approved, from 1.2

`factkeep-core` and `factkeep-team` pass. The tests of vaults did not run there.

### What reaches the file, from 1.3 to 1.6

```text
$ cargo test -p factkeep-sync
test result: ok. 100 passed; 0 failed
```

## Not run

- `cargo xtask archive`, and so 1.1
- Four tests of DeepAgent that the owner has not allowed: `what_left_the_agent_ends_with_it`, `a_message_is_not_given_twice_when_the_runner_is_killed`, `stop_ends_the_work_and_gives_the_task_back` and `an_agent_that_uses_too_much_is_stopped`
