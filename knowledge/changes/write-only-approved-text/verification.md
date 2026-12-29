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

## Green

### One rule for what is approved, from 1.2

`factkeep-core` and `factkeep-team` pass. The tests of vaults did not run there.

## Not run

- `cargo xtask archive`, and so 1.1
- Four tests of DeepAgent that the owner has not allowed: `what_left_the_agent_ends_with_it`, `a_message_is_not_given_twice_when_the_runner_is_killed`, `stop_ends_the_work_and_gives_the_task_back` and `an_agent_that_uses_too_much_is_stopped`
