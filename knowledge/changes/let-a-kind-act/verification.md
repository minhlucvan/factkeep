# Verification

## Red

`cargo test -p factkeep-core --lib page_kinds`, while a yes covered the rule and not the words or the properties:

```text
only_what_a_person_approved_counts: people read something else now, left: 1, right: 0
a_rule_stops_if_what_it_names_means_something_else: left: 1, right: 0
```

`cargo test -p factkeep-core --lib kind_rules`, before a condition was asked of one page:

```text
it_happens_when_a_value_becomes_so_and_not_while_it_stays_so: left: 0, right: 2
```

`cargo test -p factkeep-team --test kind_rules` was written together with the code, and most of it was green the first time. So
each brake was taken out once, and put back:

```text
its own work starts it again: a_value_goes_back_and_forth
no end after failures: it_stops_after_five_failures
no look at who may read the page, for either person: a_closed_page_is_told_to_nobody_else
no look at who may approve: the_person_may_no_longer_approve
what was before the yes counts: a_day_comes_once, a_closed_page_is_told_to_nobody_else
```

Two rules in a circle: before, work on the task of one rule could set off the other one, up to ten deep. The test was made
strict first, and ran against the code before:

```text
two_rules_feed_each_other::memory: the work on the first task sets off nothing: left (2, 0), right (1, 0)
two_rules_feed_each_other::sqlite: the same
```

The name of a kind could hold an order, and it stood unquoted in the task. Before the fix, for both stores:

```text
words_of_others_are_quoted: Order again / It comes from “When Stock falls below 100, order again”, which the kind Variety
/ ## Who you are
```

`a_stopped_agent_gets_the_task_and_stays_stopped` was green at once: the runner asks whether an agent is stopped, and no task
changes that.

## Green

- `cargo test -p factkeep-core --lib`: 380 passed
- `cargo test -p factkeep-team --test kind_rules`: 32 passed, 16 ignored (a vault)

- All small crates, joined with DeepAgent: 2,523 passed, 766 ignored (most of them for a vault)
- Web: 762 passed. In the browser, with the server before these rules: only the map, the tab of what a kind has and the phone
  were looked at, not a rule that waits or works

## The whole, on 29 December, with frame, page, work and DeepAgent joined (4044c171)

`cargo xtask verify`:

```text
Totals: 63 passed, 0 failed (63 items)
verify passed
```

4,092 tests passed, 0 failed, 964 ignored (a vault, a browser or a measurement). `cargo test -p factkeep --test server` alone:
737 passed.

Each guard was taken out of the server once, and `cargo test -p factkeep --test server` run:

```text
each rule counts without a yes: a_kind_acts_after_a_yes FAILED
```

The walk `a_rule_waits_on_its_kind_until_a_person_says_yes` is green: no switch before the yes, and "Works" after it.
