# Verification

## 1.2 and 1.4, on 30 December 2026

Written while another session had the only place for builds, and built later the same day with `081aecb6` of `release/0.3.0` merged in. The first build needed one export corrected. Then all new tests passed at once, so the red run came after the code: single places were broken on purpose, one build each.

| What | State |
| --- | --- |
| `cargo test --workspace --no-fail-fast` | 4,750 passed, 22 failed, 1,088 did not run. All 22 had one cause, see below |
| `factkeep-server --lib` and `factkeep --test server` after the mend | 160 and 843 passed, none failed |
| `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`, `cargo xtask check` | nothing found |
| Web tests and `tsc` | not run. `web/client/shapes.ts` and its sample got `files_wait` and `place` |
| `cargo xtask verify`, the walks in a browser | not run |
| `docs/openapi.json` | not written. It lacks `/v1/page/look`, `files_wait` and `place`. The runs above had it written for a moment |

**Found by the whole run:** the new address had the same name in the table as the action `page.look`, which was there before. One took the place of the other in the description of the server. It is called `page_file_look` now, and the address stayed. The test `each_line_of_the_table_is_one_of_a_kind` guards it.

**Broken on purpose,** 23 places. Without the address, and with files that are never read, 10 tests of the server fail:

```text
test looked_files::a_workbook_shows_its_cells_and_names_what_is_left_out ... FAILED
test looked_files::a_word_file_shows_headings_words_and_tables_in_order ... FAILED
test looked_files::slides_come_with_their_titles_and_notes ... FAILED
test looked_files::a_new_version_marks_one_cell_and_what_follows_from_it ... FAILED
test looked_files::what_cannot_be_opened_says_why ... FAILED
test looked_files::whoever_may_not_read_the_file_hears_that_nothing_is_there ... FAILED
test file_find::a_page_is_found_by_the_words_of_its_file ... FAILED
test file_find::only_the_words_of_now_are_found ... FAILED
test file_find::a_file_that_cannot_be_read_holds_up_nobody ... FAILED
test file_find::whoever_may_not_read_the_file_finds_none_of_its_words ... FAILED
```

Of the other 22, 18 were noticed at once. The other four:

- **A cell that only follows counts as changed:** the first break changed nothing that can be seen. A better one was noticed.
- **A search waits for a file:** the test hung instead of failing. It fails now.
- **A page took the place of its file, and the file still waits:** not noticed. Test: `a_page_in_place_of_a_file_keeps_its_own_words`.
- **A file above the limit is fetched before it is refused:** not noticed, and there is **no test for it**. The answer is the same, only memory is lost.

## Known limits

- A file whose bytes are missing is looked for three times. Then the log says so, and a search does not.
- A folder with more than 64 MB of files that a search reads: the files after that have no words in a search, although the look at one of them says that all of its words are found.
- What a tracked change took out is told, and not how much.
- What changed without a mark does not name: the settings of a printer, names of bookmarks, and a height that Excel gave a row itself.
- If one of several equal paragraphs moved, `other` can be named although the marks tell it already.
- If a row was put in the middle of a sheet, the looks of the cells below stand at other addresses, and `formatting` is named, and `other` if a chart or a picture stands below.

## What changed without a mark

Written on 30 December 2026 and **never compiled**: another session had the turn to build. There is no red and no green run yet. The tests are in `crates/office/tests/unseen.rs` and `crates/app/tests/looked.rs`. The files in them are written by hand in the form that Office uses. No file was saved by a real Excel, Word or PowerPoint, which is task 1.6.

`docs/openapi.json` does not have the new field yet.
