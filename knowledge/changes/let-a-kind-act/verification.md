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

## Green

- `cargo test -p factkeep-core --lib`: 380 passed
- `cargo test -p factkeep-team --test kind_rules`: 32 passed, 16 ignored (a vault)

## Not run

- The addresses, asking an agent, and the program that calls the rules are not built yet, so nothing happens by itself yet
- The full suites of contract, app and team after this change: begun and stopped, so they are still to run. Before it, after the
  merge of the tasks for people: 1,637 passed
