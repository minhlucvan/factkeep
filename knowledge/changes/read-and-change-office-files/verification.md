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

The packed parts came later, after the owner's yes to `miniz_oxide`. Before the library was in:

```text
test packed_parts_are_read_and_written ... FAILED
test a_part_that_unpacks_to_more_or_less_than_it_says_is_refused ... FAILED
test sizes_behind_the_bytes_are_understood ... ok
test spoilt_packed_bytes_never_panic ... ok
thread 'packed_parts_are_read_and_written' (187196982) panicked at crates/office/tests/packed.rs:19:70:
called `Result::unwrap()` on an `Err` value: Broken { at: "_rels/.rels", problem: "it cannot be unpacked" }
thread 'a_part_that_unpacks_to_more_or_less_than_it_says_is_refused' (187196981) panicked at crates/office/tests/packed.rs:41:35:
called `Result::unwrap()` on an `Err` value: Broken { at: "_rels/.rels", problem: "it cannot be unpacked" }
test result: FAILED. 2 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s
```

The other two tests of that file, for sizes behind the bytes and for spoilt bytes, need no unpacking and passed before.

## Green

```text
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.33s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.54s
test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.70s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.58s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

**Breaks on purpose.** 28 guards were taken out, one at a time, in a copy, and all tests ran:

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
| kept results | `cells_come_and_go`, `one_cell_changed` and 15 more |
| mark to calculate | `a_mark_to_calculate_that_is_there_is_used`, `no_old_result_stays` and 1 more |
| merged, protected, table, pivot | `a_cell_of_something_larger_is_refused`, `a_workbook_by_xlsxwriter` |
| a cell with a formula | `a_cell_of_something_larger_is_refused` |
| hint how far a row goes | `an_empty_place_is_filled` |
| words there twice | `words_must_be_there_once` |
| words in a field and so on | `what_is_not_there_once_is_refused`, `words_that_are_more_than_words_are_refused` and 1 more |
| two edits of the same words | `several_edits_look_at_the_old_text` |
| document that tracks changes | `a_locked_or_tracking_document_is_refused` |
| reading the new file back | none at first. `a_file_that_reads_otherwise_is_never_given_back` was added for it |
| unpacking ends well | none at first. `packed_bytes_must_fill_the_room_and_end_there` was added for it |
| unpacking uses all bytes | none at first. The same new test |
| unpacking fills the size | `a_part_that_unpacks_to_more_or_less_than_it_says_is_refused` |
| all three of these | the same |
| not more than 200 times smaller | the same |
| packing at all | `packed_parts_are_read_and_written` |

**Numbers**, release build, a sheet of 100,000 rows with 199,999 filled cells, best of 5. Python's `zipfile` packed the second file:

| Step | Not packed, 11 MB | Packed, 1.4 MB |
| --- | --- | --- |
| Read card and text | 104 ms | 110 ms |
| Change one cell, with reading back | 347 ms | 428 ms |
| Set 10,000 cells in one call | 379 ms | 480 ms |
| Compare two versions | 11 ms | 9 ms |

The most memory the program used was 711 MB and 753 MB. It held several copies of the file and of the text at once. Other work ran on the computer, with a load of about 5.

**Files by other programs** are read, changed and refused as they should be, at the first try: openpyxl 3.1.5, XlsxWriter 3.2.9, python-docx 1.2.0, python-pptx 1.0.2 and the Mac's `textutil`. They are in `tests/files`, and `tests/by_others.rs` says what each holds. The empty files that python-docx and python-pptx start from were once saved by Word and PowerPoint for Mac 2011, and their styles, themes and layouts are still those.

**Other programs open what we changed.** `unzip -t` finds no fault. openpyxl, python-docx and python-pptx open the changed files and find the new values, and openpyxl sees the mark to calculate again. The Mac's `textutil` reads "Order 55 boxes of milk & tea.", with a plain and with a tracked change.

**`cargo xtask verify` passed** on 27 December 2026, with the library in. All 1908 tests that ran passed, and 305 are marked `ignore` in crates that this change does not touch. Its steps and its end:

```text
== format
== lint
== checks
== tests
== specs
Totals: 33 passed, 0 failed (33 items)
verify passed
```

An earlier run, before the library, stopped at `a_kill_at_any_moment_leaves_whole_commits` in `store-vault`, which this change does not touch. The test gives each writer a fixed, short time, and failed on a busy computer (load 9 to 12). It passed later without a change.

## Not run

- **Excel, Word and PowerPoint** are not on this computer. Nobody saw them open a changed file, or Excel calculate again.
- **A file from Excel itself, or from today's Word or PowerPoint.** None was at hand.
- Numbers on another computer.
