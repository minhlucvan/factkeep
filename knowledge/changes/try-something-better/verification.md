# Verification

## 1.1 and 1.2, the shape and the rule

The shape and the rule were written together with their tests. So the red runs were made with the rules taken out: the limits, the places in `reserved.rs`, and five lines of `trying.rs`.

```text
$ cargo test -p factkeep-contract
test suggestion::tests::it_is_read_as_it_was_written ... FAILED
test suggestion::tests::its_place_names_the_page_and_the_agent ... FAILED
test suggestion::tests::what_is_not_whole_is_named ... FAILED
test result: FAILED. 68 passed; 3 failed

$ cargo test -p factkeep-core trying
test trying::tests::it_asks_with_all_results_and_goes_on_when_all_are_read ... FAILED
test trying::tests::the_first_version_that_a_person_judged_counts ... FAILED
test trying::tests::the_same_words_are_the_same_idea ... FAILED
test trying::tests::what_is_over_stays_over ... FAILED
test result: FAILED. 0 passed; 4 failed
```

With the rules, 98 tests of `factkeep-contract` and 273 of `factkeep-core` pass, and clippy says nothing.

## 2.1 to 2.3, the team

Work in progress. The first run over 2.1 and 2.2 had 42 of 46 tests green. What was added after it has not been built yet, because the disk was too full.

Two tests failed in it, each over two stores. Both expected something wrong:

- `results_are_its_own_work` looked for the words "is for" in the refusal of the page itself as a result. The refusal was right, and says "it is the page that the new words are for". The test now looks for "that the new words are for". The code did not change.
- `a_page_that_moved_is_locked_or_went` wrote pages without saying which version it had read. The store refused the test's own write with `MissingExpectation`, before any suggestion was asked about. The test now names each version. What it asks of a suggestion did not change.
