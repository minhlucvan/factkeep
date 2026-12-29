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
