# Verification

## 1.1 The core, its memory, and every text

29 December 2026. `claude/office-core-ce7d4d` (`2ec573c7`) is merged into a branch from `release/0.3.0`.

**Before.** Each number is the largest memory of a program that reads the file from the disk and changes one place in it, in a release build, one file after the other. All files are invented and were packed by Python's `zipfile`.

| File | Packed | XML | Read | Change |
| --- | --- | --- | --- | --- |
| Workbook, 635,000 filled cells | 5.1 MB | 30.7 MB | 103 MB, 0.36 s | 283 MB, 1.7 s |
| Workbook, 940,000 filled cells | 7.5 MB | 46.0 MB | 158 MB, 0.55 s | 439 MB, 2.6 s |
| Word, 146,000 paragraphs | 1.9 MB | 26.9 MB | 136 MB, 0.21 s | 147 MB, 0.8 s |
| Word, only tabs | 0.3 MB | 32.0 MB | 513 MB | 1,320 MB |
| **Workbook in which 5,000 cells share one text of 100 kB** | **below 0.1 MB** | **0.2 MB** | **551 MB** | **1,102 MB** |

So the size of a file says little. With more cells, the last one could take any amount.

**The limit.** What is kept is counted before it is made: the unpacked text, and each cell, paragraph and piece of words with what it holds. One file may count 128 MB. Above 16 MB it waits until no other such file is worked on, in the whole program. The file itself may have 64 MB. There is no setting for it.

**After:**

| File | Read | Change |
| --- | --- | --- |
| Workbook, 82,000 cells, 4 MB of XML. It does not wait | 16 MB, 0.05 s | 30 MB, 0.2 s |
| Workbook, 635,000 cells | 104 MB, 0.38 s | 241 MB, 1.8 s |
| Workbook with 40 MB of XML and more | Refused in 0.4 s | Refused |
| Word, 146,000 paragraphs | 136 MB, 0.23 s | 147 MB, 0.8 s |
| The most tabs that fit, 7 MB of XML | 113 MB | **302 MB, the most of all** |
| The most cells that fit, 15 MB of XML | 110 MB | 296 MB |
| Cells that share one long text | Refused in 0.01 s | Refused |

So a server needs about 300 MB for the large file, and twice the file beside it. An ordinary workbook fits up to about 38 MB of XML, which is some 750,000 filled cells.

**Red.** `cargo test -p factkeep-office --test memory` before the count:

```text
test a_sheet_that_is_there_twice_is_refused ... FAILED
test a_small_file_does_not_wait_for_a_large_one ... ok
test an_ordinary_large_file_still_works ... ok
test large_files_are_read_one_after_the_other ... ok
test many_small_things_are_refused_in_every_kind_of_file ... FAILED
test words_that_many_cells_share_count_for_each_cell ... FAILED
```

The two about waiting pass without the lock, because they show that nothing is lost and nobody small waits. `only_one_is_large_at_a_time` shows the waiting itself.

`--test every_text`, with the function there and doing nothing:

```text
test a_file_that_cannot_be_read_gives_the_reason ... FAILED
test a_key_in_a_comment_is_found ... FAILED
test a_key_in_a_hidden_corner_is_found ... FAILED
test cells_beside_each_other_come_in_one_line ... FAILED
test a_key_in_a_chart_is_found ... FAILED
test a_file_without_a_key_has_none ... ok
test a_part_that_cannot_be_looked_into_is_named ... FAILED
```

## 1.2 One shape for a part and an edit

`DocumentPart`, `DocumentEdit`, `CellAt` and `CellValue` in `crates/contract`. The first run did not compile, because the shapes were missing. No other red run exists for them. The breaks below stand in for it.

## Green

The last run of both crates, in a debug build: 135 tests of `factkeep-contract` and 92 of `factkeep-office` passed, none failed. One test of the second is marked `ignore`, because it only measures.

## Breaks on purpose

30 were prepared, and **only 3 ran**, because the disk was needed for others. Each of the 3 was noticed by `many_small_things_are_refused_in_every_kind_of_file`:

- paragraphs in Word are not counted
- pieces of words in Word are not counted
- paragraphs on slides are not counted

**Still to run,** each as one build of one crate: 5 more for the memory and the waiting, 12 for `every_text`, and 10 for the shapes. Until then nobody knows that a test notices them.

## Not run

- `cargo xtask check`, `cargo clippy` and `cargo xtask verify`: the computer is kept for another session. So nobody has checked the import rules, the lints and the markers of the scenarios yet.
- Any crate but `factkeep-contract` and `factkeep-office`. `factkeep-conformance` and `factkeep-core` were built for their tests.
- A server with many people at once, and another computer.
- Files from real Excel, Word and PowerPoint. None is here.

## Not covered

- Nothing calls `every_text` yet. The folder still holds every Office file back, as before, until 1.3 uses it.
- Macros and embedded things of other programs are named and not looked into. Pictures, fonts and the settings of printers are passed over in silence, as a picture in a folder is.
- A password in the cell below its heading is not noticed, as in a Markdown table.
- A date as words, such as `2026-05-03`, would stand in a date cell as words. 1.3 must take it as a day or refuse it.
