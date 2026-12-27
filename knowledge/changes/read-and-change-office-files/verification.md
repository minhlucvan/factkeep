# Verification

## Red

27 December 2026, `cargo test --offline -p factkeep-office --no-fail-fast`, with the types there and no behaviour. All 51 tests of behaviour failed. Three had passed at first, because the stub refuses everything: they now ask for the reason of the refusal.

```text
test a_paragraph_that_moved_is_the_same ... FAILED
test a_sentence_was_replaced ... FAILED
test a_paragraph_was_put_in ... FAILED
test cells_come_and_go ... FAILED
test one_cell_changed ... FAILED
test a_long_text_that_is_all_new_is_quick ... FAILED
... 45 more
test result: FAILED. 0 passed; 6 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: FAILED. 0 passed; 22 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: FAILED. 0 passed; 8 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: FAILED. 0 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: FAILED. 0 passed; 11 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Still red today, on purpose. The test is marked `ignored`, so `verify` does not count it:

```text
$ cargo test --offline -p factkeep-office --test packed -- --ignored
thread 'packed_parts_are_read_and_written' (185623059) panicked at crates/office/tests/packed.rs:20:70:
called `Result::unwrap()` on an `Err` value: Broken { at: "_rels/.rels", problem: "it cannot be unpacked" }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
--
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.00s
```

## Green

```text
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.50s
test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.02s
test packed_parts_are_read_and_written ... ignored, waits for the owner's yes to `miniz_oxide`: see design.md of read-and-change-office-files
test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

**Breaks on purpose.** 22 guards were taken out, one at a time, in a copy, and all tests ran:

| Taken out | Tests that failed |
| --- | --- |
| two parts with one name | `names_that_deceive_are_refused` |
| names that lead out | `names_that_deceive_are_refused` |
| unpacked size | `a_file_that_unpacks_to_too_much_is_refused` |
| number of parts | `a_file_that_unpacks_to_too_much_is_refused` |
| sum of a part | `a_list_that_differs_from_the_parts_is_refused` |
| list and parts tell the same | `a_list_that_differs_from_the_parts_is_refused` |
| document type | `xml::tests::it_refuses_what_is_no_xml`, `deep_or_foreign_xml_is_refused` |
| entities | `xml::tests::it_refuses_what_is_no_xml`, `deep_or_foreign_xml_is_refused` |
| depth | `deep_or_foreign_xml_is_refused` |
| number of attributes | `deep_or_foreign_xml_is_refused` |
| link out of the package | `names_that_deceive_are_refused` |
| signature | `signed_locked_and_old_files_are_refused` |
| kept results | `cells_come_and_go`, `one_cell_changed` and 13 more |
| mark to calculate | `a_mark_to_calculate_that_is_there_is_used`, `no_old_result_stays` and 1 more |
| merged, protected, table, pivot | `a_cell_of_something_larger_is_refused` |
| a cell with a formula | `a_cell_of_something_larger_is_refused` |
| hint how far a row goes | `an_empty_place_is_filled` |
| words there twice | `words_must_be_there_once` |
| words in a field and so on | `what_is_not_there_once_is_refused`, `words_that_are_more_than_words_are_refused` and 1 more |
| two edits of the same words | `several_edits_look_at_the_old_text` |
| document that tracks changes | `a_locked_or_tracking_document_is_refused` |
| reading the new file back | none at first. `a_file_that_reads_otherwise_is_never_given_back` was added for it |

**Numbers**, release build, a sheet of 100,000 rows with 199,999 filled cells, not packed, 11 MB, best of 5:

| Step | Time |
| --- | --- |
| Read card and text | 113 ms |
| Change one cell, with reading back | 372 ms |
| Set 10,000 cells in one call | 451 ms |
| Compare two versions | 16 ms |

The most memory the program used was 637 MB. It held several copies of the file and of the text at once.

**Other programs.** `unzip -t` and Python's `zipfile` find no fault in six files, four of them changed ones, and Python's XML reader takes every small part of the changed files. The Mac's `textutil` reads "Order 55 boxes of milk & tea." from the document, with a plain and with a tracked change.

**`cargo xtask verify` did not pass yet.** Format, lint and all nine checks passed. Then one test of another crate failed, and the run stopped there:

```text
thread 'a_kill_at_any_moment_leaves_whole_commits' (186546125) panicked at crates/store-vault/tests/killed.rs:125:5:
the writers were killed before they wrote: 18
error: test failed, to rerun pass `-p factkeep-store-vault --test killed`
tests failed
```

This change does not touch `store-vault`. The test gives each writer a fixed, short time, and three other sessions ran `verify` on the same computer, with a load of 9 to 12. Run again, it failed three times, with 11, 22 and 10 writes, and passed the fourth time. All that `verify` had not reached was then run by hand and passed: the other tests of `store-vault`, those of `xtask`, the tests in documents, and the specs (`Totals: 33 passed, 0 failed`).

## Not run

- **A whole `verify` that passes.** It must run again on a quiet computer, and after the library is in.
- **Real Office files.** They are packed with DEFLATE, and unpacking waits for the owner's yes to a library. Until then every real file is refused.
- **Part of one scenario:** a file that unpacks to more than it says. It needs the same library.
- **Excel, Word and PowerPoint** are not on this computer. Nobody saw them open a changed file, or Excel calculate again.
- Numbers with packed parts, and on another computer.
