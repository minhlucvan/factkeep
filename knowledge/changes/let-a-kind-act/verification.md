# Verification

## Red

`cargo test -p factkeep-core --lib page_kinds`, while a yes covered the rule and not the words or the properties:

```text
only_what_a_person_approved_counts: people read something else now, left: 1, right: 0
a_rule_stops_if_what_it_names_means_something_else: left: 1, right: 0
```

## Green

- `cargo test -p factkeep-core --lib page_kinds`: 7 passed

## Not run

- Everything else of this change is not built yet
