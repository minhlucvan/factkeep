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

## 1.1 again, after the review of `ad9730dd`

29 December 2026. The review found words that `every_text` missed in silence, and time that grew with the square.

**Red.** The new tests with `crates/office/src` of `ad9730dd`. 8 failed:

```text
test a_part_in_utf_16_is_read_like_any_other ... FAILED
test a_key_that_no_reader_of_xml_gives_is_found ... FAILED
test a_part_that_was_only_looked_over_raw_is_named ... FAILED
test a_text_that_is_called_a_picture_is_looked_over ... FAILED
test a_day_is_stored_as_a_date_where_the_cell_shows_dates ... FAILED
test a_refusal_names_only_some_sheets ... FAILED
test very_many_edits_are_refused ... FAILED
test many_things_take_no_long_time ... FAILED
sheets took 41.525801625s
```

The last one stopped at the sheets, so the old time of the other five kinds is not known.

**Time now,** in a release build, for 100,000 of each in one small file:

| What | Time |
| --- | --- |
| Sheets of one link | 43 ms |
| Sheets with a link each, whose parts are missing: refused | 232 ms |
| Defined names | 28 ms |
| Slides whose parts are missing: refused | 74 ms |
| Headers of one part | 126 ms |
| 25,000 open fields in Word with 300,000 words in them | 88 ms |

4,000 sheets or slides that are really there take 14 ms and 20 ms.

**Memory now.** Each number is the peak of a program that reads the file from the disk. `Look` is `every_text`. No other session compiled Rust just before and after the main run, but one `rustc` ran at its start, and the load of the computer was about 10. So the times may be somewhat too long. The memory does not depend on that.

| File | Read | Change | Look |
| --- | --- | --- | --- |
| Workbook, 82,000 cells | 16 MB, 0.05 s | 30 MB, 0.25 s | 16 MB, 0.10 s |
| Workbook, 635,000 cells | 105 MB, 0.56 s | 235 MB, 2.0 s | 104 MB, 0.75 s |
| Word, 146,000 paragraphs | 136 MB, 0.23 s | 147 MB, 0.85 s | 136 MB, 0.42 s |
| The most tabs that fit | 113 MB | **302 MB, the most of all** | 114 MB |
| The most cells that fit | 110 MB | 296 MB | 111 MB |
| Workbook with a part of 28 MB in UTF-16 | 22 MB | 36 MB | 107 MB |
| Workbook with 40 MB of XML | Refused | Refused | Refused |
| Cells that share one long text | Refused in 0.01 s | Refused | Refused |

**How many at once.** Four small files, four that wait for the large one, and the large one. By these numbers that is at most about 700 MB: 300 for the large one, and 45 for each of the others. This sum was not measured.

## 1.1 a third time, after the review of `792d75ac`

29 December 2026. The second review found that a key was missed in silence if its second half had a look, such as bold. The end of any tag in the next run ended the line. This is how Office really splits a word, and no test had it.

**Red.** One test with 21 ways to part a key, with `crates/office/src` of `792d75ac`. 19 were missed. The other two, a key before a word and a key in a very long line, were found before too:

```text
left: ["a look in Word", "the end of a page", "a soft hyphen", "white space of the file", "white space in a run", "a mark for a comment", "a text box", "a table in a text box", "words that are gone", "a help for reading", "a hyphen of its own", "a hyphen as a symbol", "a look in Excel", "a look in a chart", "mathematics", "fonts in an old drawing", "behind a word", "in a table", "a name and a tab"]
right: []
test a_key_that_is_parted_in_any_way_is_found ... FAILED
```

**Now** each paragraph, row and comment has a line of its own, and all runs in it go there. Other words stand alone and end nothing. If a tracked change is in a line, the words before the change come too. 37 breaks in the search for keys ran again, 19 of them new. Three were not noticed at first: words of other tags in the line, words that were moved away, and runs in no paragraph. The test has a case for each now, and notices all 37. So it tries 23 ways. The parts of the test for tracked changes and for words that stay apart were written with the code, so only the breaks show that they notice something.

**Memory.** Two `rustc` of other sessions ran, so the times are somewhat too long. The five files above take the same as before, within 1 MB. One line of 28 MB takes 130 MB to look over, and 128 MB if it has tracked changes and comes twice. Reading it takes as much.

## 1.2 One shape for a part and an edit

`DocumentPart`, `DocumentEdit`, `CellAt` and `CellValue` in `crates/contract`. The first run did not compile, because the shapes were missing. No other red run exists for them. The breaks below stand in for it.

## 1.3 Reading a card and parts, editing, one file of several

29 December 2026, after `release/0.3.0` (`61258ed5`) was merged without a conflict.

`crates/core/src/text_parts.rs`: lines, and what stands under a heading. The tests were written with the code, and there was no red run. The breaks stand in for it.

**Moved, with no other behaviour.** The rule for edits by words went from `crates/team` to `crates/core/src/word_edits.rs`, and tables as CSV went to `crates/app/src/csv.rs`, each with its tests. `artifact edit` now goes through the new functions. Its own tests are unchanged and pass.

**New.** `crates/app/src/documents.rs` has `document_card`, `document_part` and `change_document`. They store nothing.

**Red.** 12 tests in `crates/app/tests/documents.rs`, with functions that only refuse:

```text
called `Result::unwrap()` on an `Err` value: Bytes("nothing is built yet")
test result: FAILED. 0 passed; 12 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
```

**Green.** The first run of the real functions had 8 of 12. Four failures were wrong expectations in the new tests, about the order of slides, a second sheet that counts from the changed cell, the number of answers and the head of an old Excel file. One test of `artifact edit` also failed, because the refusal of empty words had other words. The code was changed for that, not the test. Three tests came later, with no red run.

**Breaks on purpose.** 32 in `documents.rs` and `csv.rs`. Four were not noticed at first: a size that is not compared, a binary file that is good UTF-8, the note on formulas without a result, and a table that would be none after an edit. The tests have a case for each now, and notice all 32.

## 1.3 again, after the review of `c4bafd46`

The review found three faults. A test for each failed first:

```text
test a_change_of_many_large_files_is_refused ... FAILED
test a_note_names_its_file ... FAILED
test data_can_be_read_and_not_changed_in_parts ... FAILED
test result: FAILED. 16 passed; 3 failed
```

- The files of one change have at most 64 MB together. That is known before the first one is opened.
- A note names its file.
- A page in JSON is refused with words that are true: it can be read in parts, and not changed in parts.

The limit was 64 MiB, and a refusal called it 68 MB. It is 64,000,000 bytes now.

**Whether a block can miss a cell** in a file whose cells have another order: no. The reader refuses such a sheet. The new test `a_sheet_out_of_order_is_refused` passed at once.

Four more breaks on purpose, and all are noticed. One of the 32 before went, with the refusal that it broke. The numbers below are from before this. After it, all tests of `factkeep-app` ran again, and `clippy` for it and for `factkeep-team`. The tests of the other crates did not.

## 1.4 Keys, and what differs

`change_document` refuses an edit that brings in what looks like a key, in a text, a table and an Office file. So no door can forget it. This holds for `artifact edit` too, which did not look for keys before. `look_for_keys` does the same for a whole document that is put in, and names what nobody can look into. `what_differs` says what changed between two versions. `joined_lines` in `crates/core` and it now find other lines with one function, `other_lines`.

**Red.** Seven tests in `crates/app/tests/document_checks.rs`, with functions that do nothing:

```text
test result: FAILED. 0 passed; 7 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

**Green.** All nine tests of today pass. One of the seven failed at first because of its own fixture. Two came with the breaks, and one of those found a fault: a file that only had a new name was also called changed in its look.

**Breaks on purpose.** 34. Seven were not noticed at first, each has a case now, and all are noticed.

All tests of `factkeep-core` and `factkeep-app` ran: 684 passed, 0 failed, 5 ignored. `cargo clippy` for both: nothing found. **Not run:** the tests of `factkeep-team` and all above it, although `artifact edit` refuses more now.

## 1.4 again, after the review of `85e4aa80`

The review saw that a key which is only seen over two lines was missed if another key stood there before. That is so. A second gap was beside it: a block of a private key with the same first line and another body passed as the old one. `added_key` stands in `crates/core` now, beside `looks_like_a_key`, and compares whole blocks. Its test failed first:

```text
assertion `left == right` failed: "tea" -> "tea\nsk-ant-invented0invented0invented0"
test result: FAILED. 20 passed; 1 failed
```

## 1.5 Office files in a folder that is kept in step

`Folder` has `office`, which is written only when it is true. The test of the bytes of a rule passed at once, because the field came with it. The three tests of whole rounds failed first:

```text
test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 111 filtered out
```

An older program is played by this one with a word that it does not know. No program of 0.2.0 ran against such a rule.

**Breaks on purpose** for both: 17. One was not noticed at first, that a newer program looks again, and has a case now.

All tests of `factkeep-contract`, `factkeep-core`, `factkeep-app` and `factkeep-sync`: 939 passed, 0 failed, 5 ignored. `cargo clippy` for these four: nothing found. **Not run:** `factkeep-team`, whose tests got the new field and were not compiled, and all above it.

## 1.6 The line on the page of the folder

`web/app/thing` says in plain words that Office files come in too, and that they go one way. This worktree has no web modules: `pnpm install --offline --frozen-lockfile --ignore-scripts` stopped, because its check of the lock file wants data on two packages that is not on this computer. So there was no red run, and the session that leads this release ran the web part of `ce1c53fa` in its own worktree, on 29 December 2026 at 22:28:

- `vitest`: 911 of 911 passed, with the new test
- `tsc --noEmit` and the build: both ended with 0

`factkeep folder suggest --office` came after it. Red first, with `cargo test -p factkeep --test server folders::office`:

```text
crates/cli/tests/server/folders.rs:195:5:
it is an Office file, and the rule does not say that these come in: a person has to approve a rule that does
```

Green with the tests of `factkeep-core`, `factkeep-sync` and `factkeep`: 1,603 passed, none failed.

**In a browser,** the walk `a_rule_says_that_office_files_come_in` opens the page at 1130 and 375 pixels, light and dark. The line stands above the yes, nothing is wider than the screen, and it can be read well. This walk ran with the web part that the lead had built from `ce1c53fa`, put in place for the look only. It fails with the built app of this commit, which does not have the line yet, and passes once the app is built anew.

## 2.0 A refused push says what another one changed

Red with `cargo test -p factkeep-team --test editing`: `no method named push_told found for struct Team<S>`. Green with the tests of `factkeep-team`, `factkeep-server` and `factkeep`: 2,773 passed, none failed. The words come only after the refusal, for at most three pages, and only to whoever may read them: a team whose walls let nobody read says the two versions and nothing else.

## 2.1 HTTP and the command line

`POST /v1/ask/document` and `factkeep artifact read` give the card of a document or one part of it. `edits` in a push and `factkeep artifact edit` set cells, change words on a slide and change one file of a folder. A push over HTTP, `factkeep artifact put` and `factkeep push` refuse a document in which something new looks like a key, and name what nobody can look into.

**There was no red run.** The code was there before its tests. Instead eight breaks on purpose ran one by one against `cargo test -p factkeep-team --test documents`, and each was noticed: no look at whole documents, keys from before that count as new, what nobody can look into left out of the answer, walls that are not asked, an older version that gives the newest, a new file that is not kept, a small file that leaves the store, and no look at the size of all files together.

All tests of `factkeep-app`, `factkeep-team`, `factkeep-server`, `factkeep-sync` and `factkeep`: 3,076 passed and 5 failed. Three of them were real: the help was 5 characters too long, an example in `docs/commands.md` could not run, and a refusal showed the wrong example. They pass since. The other two, `described::a_program_without_a_key_reads_it` and `api::openapi::tests::it_is_the_stored_one`, compare `docs/openapi.json`. It is left to the session that joins the branches, so **they still fail here**.

## 2.2 MCP, and the mark where a person says yes

`push` without `held` takes documents and small changes, and allows what `factkeep artifact put` with the same login allows. `read` takes a `part`. No tool was added.

Red with `cargo test -p factkeep --test server mcp_documents::`: 1 passed, 12 failed, with ``unknown field `rests_on` `` or `` `held` is missing``. The one that passed says that a reader has no `push`, which was so before. Each rule is asked at both doors: the role, the scope, the locks, the mandates, an agent on trial and one that is out, the wait for a yes, `sys/`, keys, and a newer version. In three things MCP is narrower: an agent that holds a task has to name it, whatever belongs to a claim is refused without one, and a new document says what it rests on.

The mark was written before its test, so it has no red run. The server names the files under `unseen` in `/api/artifact`, only for whoever may approve. The app shows one line. It first stood in a yellow box on top of the page. It now stands in the color of the text right above what the yes means, on the page and in Today, and only while a yes is open that this person may give (`web/app/unsearched.tsx`). **The web tests of that change, its types and its look were not checked here.** The page of a mandate needs no such line: a mandate holds only `mandate.toml` and `README.md`. One with a PDF is refused when it is handed in, and gets no yes if it came past that (`no_mandate_with_a_file_that_nobody_can_search_gets_a_yes` in `crates/team/tests/handing_in.rs`, over the memory and SQLite). Without the check at the yes the test fails.

Eight breaks on purpose were each noticed: a task that is held is not asked for, what needs a claim is taken, a new document says no sources, no look for keys, sources that are not written, a mark for everybody, a PDF without a mark, a broken workbook without a mark.

The descriptions of all tools take 9,648 characters, one more than before. No limit was raised. For the room, `held` lost its inner fields in the description, and `tried` and `words` stand only in the manual.

All tests of `factkeep-app`, `factkeep-team`, `factkeep-mcp`, `factkeep-server` and `factkeep`: 3,006 passed, 984 ignored, and 2 failed. Those are the two that compare `docs/openapi.json`, as in 2.1. In the first run three more failed for real reasons: a page of the manual was too long, a refusal did not show the shape of `held`, and `cargo xtask check` found that a source was compared by its key though its page can have moved. They are repaired. `boxed_talk::one_session_changes_no_setting_of_the_next` failed once in that run too, and passed alone and in the next full run. Nobody looked for the reason. `cargo clippy --workspace --all-targets -D warnings`, `cargo fmt --check`, `cargo xtask check` and `openspec validate --all --strict` are clean.

## After the review of 2.2

Red with `cargo test -p factkeep-team --test editing`, each over the memory and SQLite:

- **A source named by its old address, without a version.** Without a task: `price/tea` was `Moved`, though the page can be found. With one: `` `price/old/tea` is named twice as a source: keep one version ``. Now each source is led to its address of now. If the task gave a page that left, and another one stands there, the push is refused and asks which one is meant.
- **A line break in a title or in the name of a single file.** The refusal showed ``- `reports/may`: approved`` as a line of its own. Now names, titles, places and notes are written out, also in a refusal to read such a file, for `\n`, `\r`, U+0085, U+2028 and U+202E.

Green: `editing` passes with 46 tests, and its three new ones pass on a vault too. All other tests of `factkeep-app` and `factkeep-team` passed, and 79 of the server for documents, MCP, the manual, small edits, scopes and the list of allowed commands. `cargo clippy` for `factkeep-app`, `factkeep-team` and `factkeep`, `cargo fmt --check`, `cargo xtask check` and `openspec validate` are clean. The words of the yes in `web/app/thing/rules.ts` and their test did not run here.

## 2.3 The address for bytes

On 30 December 2026, over `release/0.3.0` at `0b7e284f`.

**Red, before the code:** `cargo test -p factkeep --test server bytes_once::` gave 17 failed and 1 passed. `push` did not know `file`. The one that passed only asks for refusals, so without the code it proves nothing:

```
assertion `left == right` failed
  left: (0, 40)
 right: (32, 8)
test result: FAILED. 1 passed; 17 failed; 0 ignored; 0 measured; 990 filtered out
```

**Green:** the 18 in `crates/cli/tests/server/bytes_once.rs`, and 6 beside the code in `crates/server/src/bytes.rs`, where a clock can be given: it ends after ten minutes, also in the middle of a file.

**Changed in the tests since the red run,** each for a reason:

- The author of an agent stands in `by.agent`. The test looked for `by.person`.
- The claim of a task has another number after each push. The test sent the old one, and the answer to an upload now says the new one.
- An almost right secret was made with a 0 as its last digit. One secret in 16 ends with 0, so the test failed now and then. Found by running all of them 48 times, eight at once.

**Found by the tests:** two addresses of one task did not work, because the first file changed the number of the claim. And the list of the tools called `file` required.

**Broken on purpose,** 9 places: two at once may use it, the key is not asked again after the last byte, the push is not tried first, a claim counts after it was given back, sources without a version, a refusal that quotes, too few bytes, copies without a name, and no look for keys. Seven were noticed at once. **Too few bytes** without a stated length and **two copies without a name** were not. Both have a test now, and it noticed them.

**All together:** `cargo test --workspace --no-fail-fast` passed 4,600 tests, 2 failed, 1,032 did not run. Both failures say that `docs/openapi.json` lacks `/v1/bytes` and `Came`. That file is written when this is joined. With it written for a moment, `factkeep-server --lib` passed 153 and `factkeep --test server` passed 812, none failed. That run also found that the test of an agent that is out must know `/v1/bytes` as an address that takes no key. After the big run only the words for a full disk, one test for them and that line changed. `cargo clippy --workspace --all-targets -- -D warnings`, `cargo xtask check` and `openspec validate --all --strict` found nothing.

**With the real `curl`,** by hand: the command from the answer sent a file of 90 MB from a path with a space and a `$` in 9 seconds, in a build without optimisation, and the same bytes came back. With one byte more than announced it got `wrong_size`.

**Not tried:** a full disk, an agent behind our wall, a proxy in front of the server, and Windows. The walks in a browser and the tests of the web app did not run.

**The share of one person** came after all of this, with the tests `nobody_takes_more_than_half` and `a_slow_sender_leaves_room_for_others`. The two tests of a full server now send from several names, because one alone gets no more than half.

**The review of `56258ad4`** by somebody who did not write it, by reading only, found no way into another space, over a stored version, to a second use or to a yes. It found four smaller things, and each was looked up in the code and is right:

- A task that its agent claimed after asking did not count. Test: `an_address_without_a_task_ends_when_its_agent_claims_one`.
- `vault:.kdbx` and `.vault.kdbx` came in at every door, because another reason was found first. `.env` too, which the review did not name. Test: `a_key_file_is_refused_whatever_else_is_wrong_with_its_name`, and one in `crates/core/tests/folder.rs`.
- Only one clock counted the ten minutes. That it stands still in sleep was not shown here. Test: `it_also_ends_by_the_clock_of_the_wall`.
- The log named nobody. Test: `the_log_says_whose_address_it_was`.

**Built and run on 30 December 2026,** with `081aecb6` of `release/0.3.0` merged in. All tests passed in their first build, so the red run came after it: each mend was taken out for a moment, and all seven tests that belong to them failed.

```text
test bytes::tests::nobody_takes_more_than_half ... FAILED
test bytes::tests::it_also_ends_by_the_clock_of_the_wall ... FAILED
test files_for_keys_and_hidden_ones_never_leave ... FAILED
test bytes_once::a_slow_sender_leaves_room_for_others ... FAILED
test bytes_once::a_key_file_is_refused_whatever_else_is_wrong_with_its_name ... FAILED
test bytes_once::an_address_without_a_task_ends_when_its_agent_claims_one ... FAILED
test bytes_once::the_log_says_whose_address_it_was ... FAILED
```

A test of before failed too, `the_time_also_ends_in_the_middle_of_a_file`, because it moves the clock of the wall.

**All together then:** `cargo test --workspace --no-fail-fast` passed 4,746 tests, 2 failed, 1,088 did not run. Both failures say that `docs/openapi.json` lacks `/v1/bytes` and `Came`. With that file written for a moment, both passed. It is written at the join. `cargo clippy --workspace --all-targets -- -D warnings` and `cargo xtask check` found nothing.

**The rest of a refused body** is never read as the next request. The server closes the line. Bodies of 36 bytes and of 7.2 MB, with and without a stated length, and full of hidden requests, each got one answer. Test: `the_rest_of_a_refused_body_is_no_request`.

**Memory,** in a build without optimisation on a Mac, counted every 30 ms with `ps`. The largest that is let in at once is four files of this size.

| Files at once, each about 64 MB | Before | Most |
| --- | --- | --- |
| 1 text | 44 MB | 107 MB |
| 4 texts | 44 MB | 294 MB |
| 1 workbook with a large picture | 44 MB | 106 MB |
| 4 such workbooks | 45 MB | 294 MB |

So each file takes about as much memory as it is large.

**The memory does not come down soon.** Measured again together with `look-at-files-in-the-app`, which also reads a workbook for the search, with the same workbooks:

| Sent | Most | Half a minute later |
| --- | --- | --- |
| 4 at once | 540 MB | 456 MB |
| 8 at once, 2 of them refused | 786 MB | 496 MB |

| Sent one after the other | Most | 2 seconds later |
| --- | --- | --- |
| 16 | 1,083 MB | 967 MB |
| 30 | 926 MB | 536 MB |

`vmmap` says after 8 in a row that the program itself holds 1.3 MB. The rest is freed, and the allocator of macOS keeps it. It fell by itself in the row of 30, from 926 to 170 MB, and rose again. So nothing was seen that grows without end, but a server needs about 1 GB of room for this. Linux and a build with optimisation were not measured.

## Everything, together with release/0.3.0

On 29 December 2026 with `4557b78d` of `release/0.3.0` merged in: `cargo test --workspace` passed 4,445 tests, none failed, 982 did not run (those marked `ignored`, which run only when asked for by name). `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings`, `cargo xtask check` and `openspec validate --all --strict` were clean. The walks in a browser did not run here.

## Green

After the merge and task 1.3: all tests of `factkeep-contract`, `factkeep-core`, `factkeep-office`, `factkeep-app` and `factkeep-team` together: 2,557 passed, 0 failed, 773 ignored. All of `factkeep`, which has the command line and the server: 948 passed, 0 failed, 191 ignored. Of the ignored ones, 760 use a vault and 174 a browser. They did not run. `cargo clippy` for these five, with all targets and `-D warnings`: nothing found. `cargo xtask check`: all checks say `ok`.

## Breaks on purpose

73, each alone, 36 of them on the code of `792d75ac` and 37 again on the new search for keys, for the memory, the waiting, the time, the dates, `every_text`, the shapes and the parts of a text. In the end a test noticed every one. In the first run it was not so:

- **The time of open fields was not noticed.** The test allowed too much time and had too few words. It now takes 1 second in a build for tests, and 14 with the break. The limit is 8.
- **Three runs did not end.** One test ran for ever if the large read beside it failed, and one waited an hour. Both now end and fail.
- **That small files wait too** was noticed only by luck. A test now says how much is small.

One more break was left out: looking for the parts that were not read one by one. No test can notice it, because a file has at most 10,000 parts.

## Not run

- `cargo xtask verify`, and any crate that is not named above.
- A server with many people at once, and another computer.
- Files from real Excel, Word and PowerPoint. None is here.

## Not covered

- Headers, footers and notes of a Word file have no address of their own. They come behind the last paragraph.
- A long document is opened anew for each part.
- Macros and embedded things of other programs are named and not looked into. Pictures, fonts, sound and the settings of printers are passed over in silence if their first 64 bytes are no text. So a key behind the first bytes of a picture is missed, as in a folder.
- A key that stands in two parts of a file, or half in a comment and half in the words, is missed. So is one that grew together with a word before it and is itself split, and one with a field between its halves.
- A password in the cell below its heading is not noticed, as in a Markdown table.
- A time, or a day with a time, stays words in every cell.

## 2.4: a person puts a file in with the browser

On 30 December 2026, on 19a8bb7f. Web tests, types and the built app only, and nothing in Rust was changed or built. The bytes go to `PUT /v1/files/{sha}`, and the page below comes with `/v1/team/push`, which looks for keys. No door is new.

**Red** before the code, `vitest run app/page/put-in app/page/editor/putting app/dropped client/wire`: 4 files failed. **Green** after it: 1,030 web tests, and `tsc` found nothing.

**Tried in Chrome** with a server that was built on the morning of the same day: dropped on the text, beside it and at the side of the app; chosen from the menu with keys; a pasted picture; two files at once; the same name twice; a folder; `.env`; 110 MB; the line lost while 90 MB went up; another page opened meanwhile. The page never had a word of a file that was not there. The browser asks before it closes while a file is on its way.

**Found by that:** if a file is larger than the server takes, a browser hears the refusal only sometimes: one of three times straight at the server. The page then asks whether the server is there, and says that the file may be too large.

A press on a file in the first second did not open it, because the page did not know yet where its links lead. It opens at once now.

**After it, on 7e8a1722.** Again web tests, types and the built app only.

- What lies below a page is not listed there if each of it has a line of its own in the text. With one page more, all of them are listed as before. The menu of the page still opens the table.
- If the server names `largest_file`, a file that is too large is told before a byte is sent. No server did so on that day, so in Chrome the answer of `/v1/me` was changed on its way.
- **Red** before the code: 4 tests. **Green**: 1,033 web tests.
- The walk `a_person_drops_a_pdf_on_a_page_and_on_work` is written and **was not compiled or run**, because that needs the slot. The same steps were done by a script in Chrome, with a newer server that knows pages of work: the file stood there and opened, on a page and on work, and an agent read the same bytes after the work was handed over.

The page of a piece of work is drawn as work, also with files in it: no Journal and no other part of a space. Red before the code: 1 test.

## 2.5: the largest file

On 30 December 2026, on 7e8a1722. `/v1/me` gives `largest_file`, the same number that `PUT /v1/files/{sha}` and the address for one file refuse by. **Written, never compiled, and no test ran, red or green.** `docs/openapi.json` does not have the field yet: it is written where the branches are joined, and until then `it_is_the_stored_one` and `described::` fail. The app reads the number since e3eb08e0.

## 2.6: a PDF or a picture over MCP

On 30 December 2026, on 0efebf07. **Written, never compiled, and no test ran, red or green.** The test was written before the code.

**Read in the code before the change:**

- The tool `read` asked only whether the bytes are good UTF-8. A PDF of plain ASCII came as text, up to 10,000 characters in each answer. One with other bytes, as most have, was refused with "it is not text", and without a way to get it. So was each PNG, JPEG and WebP.
- A small file that is kept in the fact itself came as its base64, cut at the same length.
- `POST /v1/ask/document` went by the ending `.pdf`, and refused text with control signs. Only a PDF without that ending came as text.
- `claim` shows its inputs by the same code as `read`.

Now both go by one rule, `text_of_file`. A drawing in SVG is text and comes as before. So does the source of an RTF file. `get`, the tool for facts, and `POST /v1/store/get` still give a fact as it is stored, also with base64 in it.
