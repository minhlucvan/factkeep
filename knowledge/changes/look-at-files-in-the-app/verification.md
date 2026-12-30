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

On 30 December 2026, with 0283d7f0 and 80d36bcf merged. The code was written before it could be compiled, so the red runs come from breaking it on purpose.

**Red.** With a list that is always empty, 15 tests of `cargo test -p factkeep-office --test unseen` failed, among them:

```text
test a_chart_changed_moved_or_was_taken_out ... FAILED
test a_look_that_changed_is_named_and_nothing_else ... FAILED
test a_part_that_nobody_knows_is_something_else ... FAILED
test words_a_comment_and_a_link_that_only_moved_are_named ... FAILED
test a_file_of_openpyxl_without_its_chart_and_in_bold ... FAILED
```

**Broken in 33 other places,** 28 in the Office crate, 4 in the app and 1 in the review. The first time, 6 of them were not noticed. For five a test was missing or too weak. The sixth was a real fault: a row that got a height for the first time was not told, because only rows with a height were kept. The test `a_look_that_changed_is_named_and_nothing_else` failed for it, and is green now. With `only_bytes` always false:

```text
test a_file_says_whether_only_its_bytes_changed ... FAILED
```

**Green.** All of them are noticed now. Each run without a failure:

- `cargo test -p factkeep-contract -p factkeep-office -p factkeep-app`: 443 passed, 5 ignored.
- `cargo test` for `factkeep-review`, `xtask`, `factkeep-server`, `factkeep-team` and `factkeep`: 3,362 passed, 1,131 ignored. Of these, 923 need a vault that makes a Git commit each time, and 181 need a browser.
- `a_chart_that_was_taken_out_is_named_without_a_mark` in the tests of the server came after that run, and passed with the tests of `looked_files`, `shapes` and `described`.
- `cargo clippy --all-targets -- -D warnings` for these eight crates, `cargo fmt --all -- --check` and `cargo xtask check`.

**Memory,** in a build without optimising. Reading a workbook with 660,000 cells takes 103 MB, and 205 MB if it is to be compared. A document with 90,000 paragraphs takes 86 MB and 98 MB. Two versions are read one after the other. A comparison takes two to three times as long as reading.

**Not proven.**

- No file was saved by a real Excel, Word or PowerPoint. The files are written by hand in the form that Office uses, or made from a file of openpyxl. So a program can note something for itself that is not on the list yet, and `other` or `formatting` is then named once too often. That is task 1.6.
- No test has a file that is small enough to read and too large to compare.
- The browser walks, the web tests and `cargo xtask verify` did not run here.
- `docs/openapi.json` was written for the run, passed, and was put back. It is written where the branches are joined.

## 1.3, 1.5 and 1.7: the app with the real server

On 30 December 2026, on 4ba78431, with the app and `docs/openapi.json` built from it.

- Web: 1,013 tests passed, `tsc` found nothing. Each part is within its size: the first load has 190,433 of 200,000 bytes, the reader of PDFs 515,654 of 530,000.
- `cargo test` for `xtask` and `factkeep-review`: none failed. `cargo xtask check`: nothing found.
- Walks in Chrome, without optimising: 164 passed at first. 18 failed, because the two pages for trying the parts were not built (`pnpm --dir web run trial` and `sample`). With them all 18 passed.
- New: `walk::files`. An agent hands in a workbook, Ana reads it and says yes. The next version lacks its chart, the page says so, and she says yes again. A PDF of three pages is drawn in its closed frame, which the app cannot look into. The walk of the workbook passed at once. That of the PDF failed first, because the test took small pages to be as wide as the frame.

**Looked at by hand,** light, dark and 390 px wide, 18 files: a changed cell, a chart taken out, bold letters, a file saved again, a chart that got a row more, Word, PowerPoint, a folder, a damaged file, and PDFs with two kinds of scan, JPEG 2000, Chinese letters, signs, scripts, a password, damage and many pages. Nothing was wider than the screen, and the browser named no error. A search led to the paragraph in the slide, the Word file and the file in a folder.

**Not run:** `cargo xtask verify`, the walk with five thousand pages, the one that makes the demo space, those that take pictures, and any browser but Chrome.

## 1.9: text, CSV and HTML that somebody put in

On 30 December 2026, on a branch from e8124227. Only the app changed, and no package came in.

**Red.** Before the change a ZIP had no words beside the yes (`expected '' to be 'This file cannot be shown here. Open …'`), a CSV was called "text" or "a file", nothing but PDF and Office was looked into, and a page that Ana put in was said to be made by an agent. Four tests failed, and the file with the tests of plain text found nothing to test.

**Green.** Web: 1,079 tests passed, `tsc` found nothing. The first load has 192,264 of 200,000 bytes, the part with the files 41,767 of 160,000. The rules for imports and packages of `xtask` found nothing, run without cargo. `openspec validate --strict`: valid.

**Looked at in Chrome** with an older build of the server: a text with tags and a script in it and a second version, a CSV with 3,001 rows, semicolons and lines in quotes, a CSV in older letters, a log of 9,000 lines, an HTML file, a ZIP and a folder with both. No script ran. The text, the CSV and the ZIP also at 390 px in the dark: nothing was wider than the screen. In Today the ZIP and a small CSV stood in the place of other entries, which only the browser was told.

**Not proven.**

- The server refuses the closed frame for a single HTML file ("this is not a page"), so the app shows its source and says so. The frame itself was seen only with the same page out of a folder, put in its place in the browser. That is task 1.10.
- That server was too old to say that only the bytes differ. So the warning about what cannot be marked still stood below the marks. A test covers the rule, and nobody saw it with the server of today.
- The walks and `cargo xtask verify` did not run.
