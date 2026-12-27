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

## Not run

- What 4.2 asks for beyond 4 lines that sleep: 100 lines of which 50 take nothing, and a proxy that holds everything back. So 4.2 stays open
- The news behind a real proxy, with 1,000 open lines, or in a browser. The speed with many lines is not measured (5.1)
- A move over HTTP: moves are still refused from outside, so only the test of the ring has them
- No server starts the worker yet, and no list or search reads the index. 2.3 does both, after 3.1. So nothing is faster yet
- Speed of the first building, and what one save costs (5.1)
- An index that does not fit although it was just built. It is not built again at once, but no test makes such a case
- The full `cargo xtask verify` with 1.1 and 1.2. Only the tests and clippy of the server and `cargo xtask check` ran
- The lines were not compared with those of `listing.rs` by a program. No task asks for it yet: it fits 2.1, while the old list still stands
- The rights of the file and links were looked at on macOS only
