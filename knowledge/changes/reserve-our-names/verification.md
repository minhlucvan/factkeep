# Verification

On 26 December 2026 a work was renamed to an artifact, and `_work` to `_artifact`. The runs below are from before that and keep the old names, unless they say otherwise.

## Red

The scenarios as tests, with the new names in the tests, an empty rule and the old names in the code. `cargo test --workspace --no-fail-fast`:

```text
1 x test a_dry_run_refuses_reserved_names ... FAILED
1 x test a_file_that_holds_a_reserved_name_still_works ... FAILED
1 x test a_folder_that_uses_a_reserved_name_still_works ... FAILED
1 x test an_agent_is_told_what_is_reserved ... FAILED
1 x test every_command_keeps_reserved_names_free ... FAILED
1 x test nothing_moves_into_or_out_of_sys ... FAILED
3 x test refuses_a_key_in_an_unknown_place_of_ours ... FAILED
3 x test refuses_a_value_with_an_unknown_name_of_ours ... FAILED
1 x test result: FAILED. 11 passed; 3 failed
1 x test result: FAILED. 12 passed; 2 failed
1 x test result: FAILED. 16 passed; 1 failed
1 x test result: FAILED. 18 passed; 1 failed; 2 ignored; 0 measured; 0 filtered out; finished in 2.42s
1 x test result: FAILED. 18 passed; 11 failed
1 x test result: FAILED. 19 passed; 2 failed
1 x test result: FAILED. 29 passed; 1 failed
1 x test result: FAILED. 3 passed; 1 failed
3 x test result: FAILED. 30 passed; 2 failed
1 x test result: FAILED. 39 passed; 1 failed
1 x test result: FAILED. 5 passed; 4 failed
1 x test result: FAILED. 58 passed; 1 failed
1 x test result: FAILED. 9 passed; 5 failed
1 x test work::tests::ordinary_facts_are_left_alone ... FAILED
1 x test work::tests::reviews_have_keys_that_name_their_fact ... FAILED
```

`accepts_the_names_it_knows` and `leaves_data_that_only_looks_reserved` passed from the start: they guard the rule from taking too much. The breaks below show that they can fail. The tests of the review app failed too, because they looked for the new names.

`a_vault_with_a_folder_sys_can_be_used` was written after the rule. Its first run corrected my own document: a move is refused only while the note rests on the newest version.

The key `sys` itself was added after a review, with failing tests in each store and for moves first.

## Green

```text
cargo xtask verify
482 passed, 0 failed, 6 ignored
Totals: 13 passed, 0 failed (13 items)
verify passed
```

Broken on purpose: 20 parts, one at a time, all caught. An unknown value; an unknown place; each of the three known names forgotten; several names, no `_`, `system/`, `team/sys/` and `sys/reviews-old/` taken for reserved or known; each of the three stores and the dry run without the check; a move without its check, and with it in one direction only; a title and a review looked for under the wrong name; and reading that refuses.

## Not run

- Linux and Windows.
- The page in a browser: only stored names changed, and the page does not name them. The tests ask the running app over HTTP.
- `cargo deny`: it is not installed here.
