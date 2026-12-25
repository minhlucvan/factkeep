# Verification

## Red

The memory store refused every call and the rule found nothing. `cargo test --workspace --no-fail-fast`:

```text
test key::tests::refuses_malformed_keys ... ok
test staleness::tests::current_facts_are_not_stale ... ok
test staleness::tests::staleness_travels_through_the_chain ... FAILED
test staleness::tests::a_new_source_version_makes_its_dependent_stale ... FAILED
test staleness::tests::a_missing_source_makes_its_dependent_stale ... FAILED
test staleness::tests::a_cycle_ends ... FAILED
test result: FAILED. 1 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test refuses_a_write_without_an_expected_version ... FAILED
test keeps_old_versions_readable ... FAILED
test refuses_an_unknown_commit ... FAILED
test checks_facts_that_were_only_read ... FAILED
test refuses_two_writes_to_one_key ... FAILED
test lists_a_scope_by_whole_segments ... FAILED
test lists_in_pages ... FAILED
test reads_back_in_order ... FAILED
test refuses_a_commit_that_saw_an_old_version ... FAILED
test lets_one_of_many_writers_win ... FAILED
test writes_all_or_nothing ... FAILED
test result: FAILED. 0 passed; 11 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Two tests passed at this point, so red proves nothing about them. `refuses_malformed_keys` was written with its code. `current_facts_are_not_stale` expects an empty list, which the stub returned; the four tests beside it show the rule can find something.

## Green

The same command after the implementation:

```text
test key::tests::refuses_malformed_keys ... ok
test staleness::tests::staleness_travels_through_the_chain ... ok
test staleness::tests::a_cycle_ends ... ok
test staleness::tests::current_facts_are_not_stale ... ok
test staleness::tests::a_missing_source_makes_its_dependent_stale ... ok
test staleness::tests::a_new_source_version_makes_its_dependent_stale ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test refuses_a_write_without_an_expected_version ... ok
test reads_back_in_order ... ok
test refuses_an_unknown_commit ... ok
test refuses_two_writes_to_one_key ... ok
test lists_in_pages ... ok
test keeps_old_versions_readable ... ok
test lists_a_scope_by_whole_segments ... ok
test refuses_a_commit_that_saw_an_old_version ... ok
test checks_facts_that_were_only_read ... ok
test writes_all_or_nothing ... ok
test lets_one_of_many_writers_win ... ok
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## Broken on purpose

Afterwards, a copy of the repository was broken in 21 ways, one at a time: 12 in the code and its tests, 9 in the rules around it. Two breaks got past the tests:

- Staleness that travelled only one step. The chain in the test is now one fact longer.
- A capital letter inside a key. The test now tries `aB`.

A third, a removed scenario marker, is caught only once the spec is archived, as intended. With both tests tightened and this change archived, all 21 were caught.

## Not run

- Linux, and the CI workflow itself: the repository has no remote yet. All runs were on macOS.
- Speed and memory use at size.
- A store that saves to disk or a network. The memory store is the only one so far, so the contract has not been tried against real storage.
