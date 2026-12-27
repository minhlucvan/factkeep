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
