# Verification

Each task adds its own `###` below these headings.

## Red

### Words, from 1.2

The nine tests ran against a version that cut words as the search of today does.

```text
$ cargo test -p factkeep-server --lib index::
signs_of_chinese_and_japanese_stand_in_their_order: 会議
a_word_stays_whole_in_twelve_scripts: left: [], right: [9]: Chinese
accents_and_capitals_do_not_matter: STRASSE in Straße
signs_that_do_not_count_are_named: left: words: [Start("c++")], left_out: [], right: words: [Start("c")], left_out: ['+']
test result: FAILED. 1 passed; 8 failed
```

`every_word_must_be_there` passed from the beginning: the search of today asks for every word too.

The first version of the new code failed once more: `会。議` was found by `会議`, because the full stop was taken out and both signs then stood side by side. A row now ends with a sign that nobody can look for.

### Lines, from 1.2

The nine tests ran against a function that gave empty lines, with `{}` as the held example.

```text
$ cargo test -p factkeep-server --lib index::
a_small_line_comes_back_as_it_was ... FAILED
what_is_in_the_trash_is_only_in_the_trash ... FAILED
what_is_no_text_has_a_title_and_an_address ... FAILED
a_link_is_found_from_the_other_end ... FAILED
what_no_list_shows_gives_nothing_to_find ... FAILED
a_page_that_moved_says_where_it_was ... FAILED
a_page_gives_its_line_its_links_and_its_words ... FAILED
a_change_of_the_lines_needs_a_new_format ... FAILED
test result: FAILED. 10 passed; 8 failed
```

`what_someone_types_is_in_the_words` passed, because it had no words to look at. It now counts them and wants more than 15.

### The file, from 1.1

The tests ran against an opening that made the tables and looked at nothing.

```text
$ cargo test -p factkeep-server --lib index::
the_index_of_another_space ... FAILED: it says nothing
the_store_went_back ... FAILED: it says nothing
a_store_that_went_its_own_way ... FAILED: it says nothing
another_format_and_another_file ... FAILED: it says nothing
a_file_that_cannot_be_read ... FAILED: it says nothing
a_link_is_removed_and_never_followed ... FAILED: it says nothing
damage_inside_is_found ... FAILED
a_change_of_the_lines_needs_a_new_format ... FAILED: Raise the format
test result: FAILED. 18 passed; 11 failed
```

`an_index_that_is_behind_still_fits` passed, because an opening that looks at nothing takes everything.

### The page that is missing, from 2.1

There are 1,001 pages. One of them changes after the first 500 were read. The list and the trash of before stopped at the commit that was the last one when they began. The new state of the page stood behind it, and the old one was told no more.

```text
$ cargo test -p factkeep-server --lib listing::
a_page_that_changes_during_the_first_look_is_listed ... FAILED
  left: (1000, "Tea")
 right: (1001, "Coffee")
a_page_that_changes_during_the_first_look_is_in_the_trash ... FAILED
  left: []
 right: ["Coffee"]
```

This is mended without the saved index, in `read_news` of `crates/server/src/api/lists.rs`: a look ends where an answer reaches its own end.

### Someone who sleeps longer than the server waits

`news::sleepers_hold_up_neither_others_nor_the_end` failed on a busy computer. With 35 seconds of sleep before the first look, which are not in the suite, it fails each time, because the server cuts whoever takes nothing for 30 seconds.

```text
$ cargo test -p factkeep --test server -- news::sleepers
panicked at crates/cli/tests/server/news.rs:74:47: UnexpectedEof, "failed to fill whole buffer"
test result: FAILED. 0 passed; 1 failed; finished in 81.28s
```

## Green

### Words, from 1.2

```text
$ cargo test -p factkeep-server --lib index::
test result: ok. 9 passed; 0 failed
```

### Lines, from 1.2

```text
$ cargo test -p factkeep-server --lib
test result: ok. 43 passed; 0 failed
```

18 of these are the index: nine for the words, nine for the lines. Then the code was broken in fifteen ways, one after the other: a draft, an ended page or the trash can be found, the mark of the trash, sources, addresses, id, file or table are lost, an own heading counts as a link, an unreadable page is missing, nothing reads as empty, a value as it is reads as a word, the address is not searched, and the format is raised alone. Each made a test fail. For the first fourteen that was also one beside the held example.

### The file, from 1.1

```text
$ cargo test -p factkeep-server --lib
test result: ok. 61 passed; 0 failed; 1 ignored
```

Thirteen breaks on purpose, each caught by a test: a link that is followed, a log that is left, a witness as of now, no proof, no witness, any format, any program, a witness that is only an address, a file that is removed because it could not be opened, damage that is not told, rights for everybody, an index that forgets that it is whole, a table that changes without a new format.

The held example now holds the tables too. The format stays 1, because no server has written an index yet.

### News, from 4.1 to 4.3

Red, before the two addresses were there:

```text
$ cargo test -p factkeep --test server news::
{"code":"not_found","message":"there is no such route: see docs/server.md"}
test result: FAILED. 0 passed; 12 failed
```

Green: 15 tests over real HTTP, and 6 of the ring. One of these takes 600 steps in a random order: saves, moves, and four who listen, by the ring or by the store. In the end each of them knows where every page stands.

One fault was in the first version and came out by a test: a line did not notice that its browser had signed in to one more space.

A second fault was in the first version, and also in the design. The test with the random order failed on one seed, during a break that had nothing to do with it. A page that was saved and moved between two looks was told at the commit of the save, so whoever had heard of that commit missed the move:

```text
a_page_that_is_saved_and_then_moved_is_told_after_the_move ... FAILED
  left: ["teas/fig"]
 right: ["trees/ash", "teas/fig"]
```

It has a test of its own now. The random order was then tried with 40 more seeds, and none failed. With the fault, 1 of 20 did, so the fixed test holds this and not the random one.

19 breaks on purpose. 18 were caught at once: a move at its old commit, locks that are told, a change that comes twice, a ring that says it has all (twice), 101 pages, any run of the server, a changed role, an old look at the key, a look only when there is news, an old cookie, no joining, a place that is kept, nine lines, someone asleep who holds up the end, a queue, no beat, any page may ask. A mark with a commit that never was got through, and has a line in a test now.

### A break inside a message, from 4.2

Found by the session that builds the browser part. Every event of a message had the mark of its end, so a line that broke in between lost the rest. The test cuts a message with `hello` and two changes after each of its events:

```text
$ cargo test -p factkeep --test server news::a_break
a_break_between_two_events_loses_none ... FAILED
after 1: only ["ash", "end"]
```

Now only the last event has the mark.

### The worker, from 2.1

Red, against a worker that does nothing:

```text
$ cargo test -p factkeep-server --lib -- index::take index::follow
test result: FAILED. 0 passed; 17 failed
```

The main test makes 500 random steps: pages in several scripts, sources, moves, a new page at an old address, approvals, refusals, the trash and locks. One index follows in parts of 1 to 7. Three others are built anew, in parts of 1, 7 and 500. Everything they say must be the same: lines, addresses, sources, links and words. 25 other orders passed too.

24 breaks on purpose. 21 were caught at once, one of them because the tests never ended. For three the tests were sharpened, and catch them now: no wake after a save, the same trouble in the log again and again, and an old trouble that still refuses. The others are, among them: whole too early, no witness, lines and their place saved apart, the commit of a record as its place, words or links of before that stay, a yes read as "newest", a refusal that does not count, one torn source that stops all, damage that nobody looks for, and a panic that ends the worker.

### The search, from 3.1

Red, against a search that finds nothing:

```text
$ cargo test -p factkeep-server --lib -- index::search
test result: FAILED. 2 passed; 8 failed
```

The two that passed were empty: the random test had nothing to compare with. It now also asks that more than 60 of its 300 searches find something. It compares each search with one that reads every page, for an index that followed and for one that was built anew. 25 other orders passed too.

16 breaks on purpose, all caught, one of them because the test did not end. It ends now. Among them: `bm25` as the order, a yes for another version, a source that changed, words that no page has any more, and a missing "not complete".

`things` has the title in its form for the order now. The format stays 1, because no server has written an index yet.

### The same as the lists of today, from 2.2

500 random steps, and in between every line of the lists and of the trash is compared. This found two faults, and both were in the lists of today, over HTTP too:

- After a move, a page stood at both addresses until the next start. Found by reading, before the comparison ran
- A page that was approved at its new address had no approval in a list. The comparison found this one

Both are mended in the lists of today. 15 other orders passed after that.

One difference stays until 2.3, and the comparison leaves it out: if a source moved, the lists of today do not see that it changed later. The index does.

### The lists read the index, from 2.3

Red, over HTTP, against the lists of before:

```text
$ cargo test -p factkeep --test server search::
test search::a_table_and_a_search_find_the_same ... FAILED
test search::an_answer_names_what_did_not_count ... FAILED
test search::pages_open_and_are_saved_without_an_index ... FAILED
test search::without_the_file_every_list_is_the_same ... FAILED
test search::whoever_may_not_see_a_page_finds_neither_it_nor_its_words_nor_a_count ... ok
```

The last one passed before and passes now. It is there so that the rights stay as they were: another space, a draft that waits for a yes, and the trash. In each case neither the page, nor its words, nor a count of it is told, in the search, in a table and in the list of a place.

All tests of the server that were there pass unchanged. The unit tests of the old lists went away with the code that they tested. What they asked of names and links is asked of the new lines in `index/lines/tests.rs`. The comparison in `index/same.rs` now has the store itself as its judge: after random steps, the lines in memory must be those of a new start, and those that come out when each fact is read with all its versions.

What the tests found on the way:

- The look for damage beside the work named a file that a new one had replaced already, and the new one was thrown away too. It now says which file it looked at
- While the pages were not known, "there is no page" also said "and nothing here has a name like it". Nobody could know that, so it says so

19 breaks on purpose. The tests that were there caught 13, one of them only by never ending: a commit that does not wake the worker. For 4 there are sharper tests now. Two are left:

- Not reading the lines again after a new file. No test shows a difference, because the new file gives all its lines as changes. A page that moves away in that same moment could keep its old line, so the lines are read again
- The ring asking the store and not the index how far to tell. The listener asks the index before, so this shows only if two saves come within the same moment. No test makes that moment

After the last change, on this branch:

```text
$ cargo test -p factkeep-server
test result: ok. 107 passed; 0 failed; 1 ignored
$ cargo test -p factkeep --test server
test result: ok. 472 passed; 0 failed; 73 ignored
$ cargo test -p factkeep --test documents
test result: ok. 15 passed; 0 failed; 0 ignored
```

`cargo fmt --all --check`, clippy of the two crates without a warning, `cargo xtask check` and `openspec validate save-the-index --strict` passed too.

### Many searches of agents at once, from 2.5

The checker measured `87243a0` against `a549ee3` with 64 requests of agents at once: opening a page went from 158 to 41 ms, and saving from 4.6 to 25 ms, because the searches took all cores.

Red, on 10 cores. The index is held, so that every search takes two seconds, and all of them were worked on at the same time:

```text
$ cargo test -p factkeep --test server search::fewer
20 of 20 on 10 cores
test search::fewer_searches_of_agents_work_at_once_than_there_are_cores ... FAILED
```

Now it is 8 on 10 cores. This says how many work at once, and **not** that saving is faster: that is not measured yet.

While a space builds its first index, every search in it would hold such a place for two seconds, also for other spaces. So after the first one waited in vain, the next ones are refused as `behind` at once, and each of them wakes the worker.

### A line for each space, from 2.5

The first order of these places was wrong, and it was committed as `e80fc0a`. A search took the shared place first and then waited for the others. So one space with many agents, or one full of slow requests, held up the searches of all others.

Red, on the code of `e80fc0a` joined with `6c79191`:

```text
$ cargo test -p factkeep --test server
58 slow requests of the other space came first
test search::a_search_that_waits_in_its_space_holds_up_no_other_space ... FAILED
90 of 100 of the other space came first
test search::the_searches_of_one_space_do_not_hold_up_those_of_another ... FAILED
```

Now each space has a line, and the shared place is taken last. A program waits for the index before it takes any place.

The breaks found two weak places of my own:

- The test for the number at once asked in one space only. There the line alone keeps the number, so it passed without the shared places. It asks in two spaces now
- The half second with a place held only for the search itself. The first look of a table still waited two seconds. It holds now for everything that a search does

10 breaks on purpose, and the tests catch 9. Not caught: the place in the line is free again when the work begins, and not when it ends. Then a space has up to twice as many before those of another one, which still is a few and not all.

All tests of the server, on this code:

```text
$ cargo test -p factkeep-server
test result: ok. 107 passed; 0 failed; 1 ignored
$ cargo test -p factkeep --test documents
test result: ok. 15 passed; 0 failed; 0 ignored
$ cargo test -p factkeep --test server
test result: FAILED. 486 passed; 1 failed; 86 ignored
test result: FAILED. 483 passed; 4 failed; 86 ignored
test result: ok. 487 passed; 0 failed; 86 ignored
test result: ok. 487 passed; 0 failed; 86 ignored
test result: FAILED. 486 passed; 1 failed; 86 ignored
```

The first two ran while another program held 57 GB of memory and the computer swapped. `a_person_does_not_stand_in_the_line_of_agents` failed in both, with 24 requests of agents before the person where fewer are allowed. Without that program it passed three times in the whole suite and three times alone, and the limit is as it was. So it can still fail on a computer that swaps.

The last one is a mistake in a test. `an_address_is_a_hash_and_nothing_else` counted all files of the folder, and the index opens its own files beside the work, so they could come between the two counts. With a delay of 25 ms put into the server on purpose, the test of before failed 6 of 8 times. Now it waits for a list first and compares the names: 0 of 16.

### A real server that is killed, has no room, or finds the index of another space, from 2.4

The code was there since 2.1 and 2.3, so these tests passed at once and there is no red run. That they notice something is shown by the breaks:

- While it builds 3,000 pages it is killed each time it is a little further. It goes on from there and never begins anew, and no list and no table comes before the end. Pages open and are saved meanwhile
- Six times it is killed while four write. The lists are then those of a new index, and every page is there of which someone heard that it was saved
- No file may grow over 8 MB. The index does not fit, the facts do. Pages open and are saved, the log says why, and with room again the lists come by themselves. This is a limit for a file and not a disk that is really full: SQLite says "write failed" and not "full". Both take the same way in the code
- The index of one space in the folder of another gives nothing there, and the log names the space
- A backup has no index, and its lists are those of the original
- A date in the past is answered from the store, and no list takes a date in silence

15 breaks on purpose, for 2.4 and 2.5. The tests caught 14. "Answers before it is whole" was not caught, because only the search was asked. Now the table is asked too, and it is caught.

`cargo test -p factkeep-server`: 107 passed, 1 ignored. `cargo test -p factkeep --test server`: 478 passed, 73 ignored. `cargo test -p factkeep --test documents`: 15 passed.

### Tools over MCP that read a whole space, from 2.6

Red. Forty searches over HTTP hold the places and stand in the line, and three tools are called behind them:

```text
$ cargo test -p factkeep --test server a_tool_that_reads_a_whole_space
searches answered before each: [("find", 0), ("check", 0), ("explain", 0)]
test search::a_tool_that_reads_a_whole_space_stands_in_the_line_of_searches ... FAILED
```

Now 32 searches are answered before each of them. `get` and whatever a person asks do not wait.

The second test, a hundred agents who find in one space and one in another, passed before the change too: each space had its own places already, and the test cannot see how busy the processor is. So it only guards the line. Its first bound was too loose for that. With the one it has now, it passed 6 of 6 times, and without the line it failed 6 of 6.

These tools do not wait for the index, because they do not ask it yet. 5 breaks on purpose, and the tests catch all.

`cargo test -p factkeep-server`: 115 passed, 1 ignored. `cargo test -p factkeep --test server`: 503 passed, 95 ignored. `cargo test -p factkeep --test documents`: 15 passed.

This does not make `find` faster. How long a person waits now beside agents over MCP is not measured.

### The rows for some addresses, from 2.7

The comparison found a difference by itself, in seed 7 of its random stores. The lead chose which side is right: the new one. Red, with two facts:

```text
$ cargo test -p factkeep-app --test rows
test a_list_leaves_out_the_words_of_an_approval_whatever_was_said_about_a_neighbour ... FAILED
  left: [(Refuse, Some("Too old")), (Approve, Some("I counted it"))]
 right: [(Refuse, Some("Too old")), (Approve, None)]
test rows_say_the_same_as_a_look_at_everything ... FAILED
```

No other reader mixes the words of two facts. `crates/team` looks at what a comment rests on, and `crates/review` and a move look at the page in its address. A refusal always had its own words, because they are matched by address and version.

600 random stores are equal now, with nothing left out of the comparison. The test runs 60 of them each time.

7 breaks on purpose. At first 3 were not caught: the writer, `after` and the trash. The test asked the same rule on both sides, so both were wrong together. It has a second rule in plain words now, and catches all 7.

`cargo test -p factkeep-app`: all passed, 4 ignored that only measure.

### `find` over MCP from the index, from 2.8

Red. The table did not exist, so nothing but the facts could answer:

```text
$ cargo test -p factkeep --test server mcp_find::the_index_says_which_facts_fit
no such table: says
```

The other two tests in `mcp_find.rs` passed before too, because answers may not change. They ask 45 questions, once with the index and once on a server that can never have one, and look at pairs of facts while someone writes.

**The random comparison** in `index/says/tests.rs` asks the index and the facts the same, with moves, trash, decisions, changed sources and facts that nobody can read. 30 runs with different seeds were equal. Each run takes a new seed and names it if it fails.

**Mistakes that the tests found in 2.8:**

- A person waited 2 seconds for an index that is behind, though the facts could answer. Now it is 0.1 seconds.
- The shelf in the tests gave out a broken fact if it was asked by an old address. A store refuses that, and now the shelf does.
- A server that was killed while it made its index left an empty file. The next start said that an index was thrown away. It came up once in a full run on a busy computer. With a pause of 0.3 seconds at that place it failed 3 of 3 times, and since the file gets its name only when it is whole, it passes 3 of 3 with the same pause. An older test wants an emptied file to be told, and it still is. The second join had the same mend with better tests, so that one stays and mine is gone.
- A test with a hundred agents never ended when all of them failed, and left its server behind. All waits of this kind have an end now.

**`find` became too fast for the test with a hundred agents** from 2.6, so they call `check` there, which still reads every fact. The bound is the same. It passes 6 of 6 times, and fails 6 of 6 without the line.

12 breaks on purpose. 11 were caught at once. One was not: rows of now for facts that fit at an earlier commit. Two words now change places in each commit, and that break fails 4 of 4 times, with `birch` in the answer for `walnut`.

`cargo test -p factkeep-server`: 121 passed, 1 ignored. `cargo test -p factkeep --test server`: 506 passed, 95 ignored. `cargo test -p factkeep --test documents`: 15 passed. The tests of the app, of MCP and of the command line passed, and so did clippy for the workspace, `cargo xtask check` and OpenSpec. **Not run here:** the whole `cargo xtask verify` and the walks.

The measurements stand in the design, with the two that are not good.

### A no to a change takes no earlier yes away

Found by the session of `find-and-explore`: after a no to a newer version, the index forgot the yes to the earlier one. The map then left out a rule that still holds. Red, with the new column there and not filled:

```text
index::take::tests::a_yes_belongs_to_the_version_that_a_person_saw ... FAILED
called `Option::unwrap()` on a `None` value
index::same::the_lines_in_memory_are_those_of_the_store ... FAILED
the store says something else
```

The test for the map, `a_no_to_a_change_takes_no_earlier_yes_away`, first stopped at a mistake in its own helper, so it has no red run from before. The first break below is the old code, and it fails there.

`a_yes_belongs_to_the_version_that_a_person_saw` expected no yes in the index after a no. It now expects the yes to version 1, and beside it that the newest version was refused.

6 breaks on purpose, all caught: the yes goes away as before, the no stays on a new version, the no is never kept, a refused version waits, a place shows refused words as approved, a rule has the refused words.

**A list still shows no yes after a no.** `a_list_says_who_checked_a_page_and_whether_it_changed_since` asks for that with the words "a refused page does not ask for a yes". Whether that should change is a question for the owner.

### The server tests on a busy Mac

After the second join, five full runs of the server tests had 3 to 8 failures each. One of all these was real, the list above. One was a connection that ended in the middle of an answer, in `sleepers_hold_up_neither_others_nor_the_end`. Every other one that was looked at was 503, "the lists of this space are being prepared": the index of a new space was not there within 2 seconds. Each of those tests passed 3 of 3 times alone where that was tried. With four tests at a time (`RUST_TEST_THREADS=4`) the whole run is green: 521 passed, 0 failed, 99 ignored, in 455 seconds. No test and no limit was changed for it.

Two suspects in how the index file is made were tried with timers, on 64 tests. Without the forced write to the disk a new space still took up to 2.3 seconds. The rename took 26 ms at most. The same code took 235 ms in one round and 491 ms in the next, so the state of the Mac decides, and nothing was changed.

### Pages that move, joined with the index

`c0cbeba` changed the lists of before, which 2.3 had replaced. Its six new tests of those lists ask the lines of the index now, in `index/lines/tests.rs`, and `moved.rs`, `after_a_move.rs` and `kept.rs` came over as they were. None is dropped.

Two mistakes stood in no conflict:

- A folder at the side asked the lists whether anything of it was left. A save could wait two seconds for that, or the favourite kept its old address. It asks the store now
- Today looked up by address what a person had seen, and that is kept by id since then

The first run found eleven tests of the file that filled a table with one value too few, and a helper that failed if SQLite removed a file while it read the folder. Both are mistakes in tests.

After that, on this code:

```text
$ cargo test -p factkeep-server
test result: ok. 114 passed; 0 failed; 1 ignored
$ cargo test -p factkeep --test server
test result: ok. 500 passed; 0 failed; 86 ignored
test result: ok. 500 passed; 0 failed; 86 ignored
$ cargo test -p factkeep --test documents
test result: ok. 15 passed; 0 failed; 0 ignored
```

13 breaks on purpose, in what was written for the merge. The tests caught 12. "What is seen after a backup counts" was not caught, and has a test of its own now, so there are 115 tests of the server crate.

### Whoever was cut asks again

With the same 35 seconds the test passes: whoever was cut asks again with its mark, and hears the last change in fewer than 30 messages. An end before the 30 seconds is still a failure.

```text
$ cargo test -p factkeep --test server -- news::sleepers
test result: ok. 1 passed; 0 failed; finished in 56.54s
$ cargo test -p factkeep --test server -- news::
test result: ok. 16 passed; 0 failed; 3 ignored
```

## Not run

- What 4.2 asks for beyond 4 lines that sleep: 100 lines of which 50 take nothing, and a proxy that holds everything back. So 4.2 stays open
- The news behind a real proxy, with 1,000 open lines, or in a browser. The speed with many lines is not measured (5.1)
- Any speed: the first building, a save, a search or a table, against the build before (5.1). Nobody knows yet whether something got slower
- A disk that is really full, and a power cut. Killing the program is less than that
- Whether saving is fast again while agents search, and whether 2 free cores are the right number. The checker is asked
- A question that names a commit which the store never had. No read takes such a commit yet
- An index that does not fit although it was just built. It is not built again at once, but no test makes such a case
- The full `cargo xtask verify` with 1.1 and 1.2. Only the tests and clippy of the server and `cargo xtask check` ran
- The rights of the file and links were looked at on macOS only
