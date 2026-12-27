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

## Not run

- Nothing uses `words.rs`, `derive.rs` and `file.rs` so far, so no line in the log says that an index was thrown away. 2.1 does both. The search of the app is still the one of before
- The full `cargo xtask verify` with 1.1 and 1.2. Only the tests and clippy of the server and `cargo xtask check` ran
- The lines were not compared with those of `listing.rs` by a program. No task asks for it yet: it fits 2.1, while the old list still stands
- The rights of the file and links were looked at on macOS only
