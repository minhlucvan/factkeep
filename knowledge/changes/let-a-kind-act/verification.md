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

## A kind that gets another address, on 30 December

A fault of 0.2.0: `ruling.rs` was the same there. The tests came first, alone on `5adaaacf`:

```text
a_yes_goes_along_with_its_kind::memory, ::sqlite
panicked at crates/team/tests/kind_rules.rs:466:5: the yes is gone
  left: 0
 right: 1
test result: FAILED. 38 passed; 2 failed; 20 ignored
```

With that line left out for one run, the rule stopped and nobody was told: `KindsActed { made: [], stopped: [], quiet: {} }`.

After the repair 52 passed, and the first five tests about moves passed in a vault too. With `yes_along` switched off, `a_yes_goes_along_with_its_kind` and `a_kind_goes_away_and_comes_back` fail. The other tests about moves came with the repair or were green before it, so they were never seen red.

A move that goes past the server, such as `factkeep mv` on a vault alone, brings no yes along. The rule goes on at the next start of the server, and what happened between the two gets no task.

**Other things with a yes that move,** each with a test in `crates/team/tests/yes_after_a_move.rs`. None was red:

| What | After the move |
| --- | --- |
| An ordinary page | The yes goes along |
| A page of the handbook, a mandate, a playbook, a plugin, an agent with its handbook | The yes does not count at the new address, and the page waits for a person in the list of what waits. That is the rule of `yes_counts` |
| A trigger of a plugin | It rests and says why. After the new yes it goes on with what is new. Its count for the day begins at 0 again |
| The rule of a folder | It cannot move |

On this state, before the commit: all tests of `factkeep-team` (1713 passed, 0 failed), those of the server about kinds (10 passed), clippy for `factkeep-team` and `cargo xtask check`. The tests of kinds and of moves ran over a vault too. `cargo xtask verify` did not run here.

**The page says that the rules of its kind rest.** Red first, over the server:

```text
kinds::a_page_says_that_the_rules_of_its_kind_rest
panicked at crates/cli/tests/server/kinds.rs:579:5: assertion `left == right` failed
  left: Null
 right: true
```

The test of the line in the app was red too, because `RulesRest` was not there. Nobody has looked at the line in a browser, because the built app is made anew later.
