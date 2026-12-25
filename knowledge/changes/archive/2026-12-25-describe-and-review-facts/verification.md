# Verification

## Red

Fields and calls existed, the rules did not. `cargo test --workspace --no-fail-fast`:

```text
test review::tests::a_sound_fact_is_not_listed ... ok
test review::tests::open_decisions_are_listed ... FAILED
test review::tests::a_supported_fact_needs_something_behind_it ... FAILED
test review::tests::names_only_the_sources_that_moved ... FAILED
test review::tests::retired_facts_are_left_out ... ok
test review::tests::a_fact_is_due_from_its_date ... FAILED
test review::tests::weak_sources_are_named ... FAILED
test returns_everything_an_author_wrote ... ok
test adds_no_version_for_the_same_fact ... FAILED
test adds_versions_only_for_changed_facts ... FAILED
```

Tests that already passed prove nothing here. The breaks below show that they can fail.

## Green

```text
test review::tests::a_fact_is_due_from_its_date ... ok
test review::tests::a_sound_fact_is_not_listed ... ok
test review::tests::a_supported_fact_needs_something_behind_it ... ok
test review::tests::open_decisions_are_listed ... ok
test review::tests::retired_facts_are_left_out ... ok
test review::tests::names_only_the_sources_that_moved ... ok
test review::tests::weak_sources_are_named ... ok
test adds_versions_only_for_changed_facts ... ok
test adds_no_version_for_the_same_fact ... ok
test returns_everything_an_author_wrote ... ok
```

## Broken on purpose

In a copy, one at a time: text lost, the due date made strict, unsupported facts not reported, retired facts reviewed, weak sources ignored, and a stale source further down not named. All 6 were caught.

## Not run

- Linux and Windows, and the CI workflow: the repository has no remote yet.
- Speed on long histories. It is measured with the first store that saves to disk.
