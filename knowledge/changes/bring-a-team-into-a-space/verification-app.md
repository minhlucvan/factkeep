# Verification of part 3, the app

Part 3 has its own file, so that the parts that are built at the same time do not write into the same one.

## 3.2 The text stays the same

Not finished: the half without the editor is done. That Tiptap takes these parts and gives them back is not shown yet.

**How it works.** The server reads a page into parts, with the place of each in the text. An editor sends back, for each part, "the same" or what stands there now. What is the same is copied from the stored text and never goes through the editor. Before a text is stored it is read again, and if it does not say what the person left, nothing is stored.

### Red

26 December 2026, with the reader written and the writer not:

```text
test editing::tests::one_change_leaves_every_other_part_as_it_was ... FAILED
test editing::tests::a_page_that_nobody_changed_is_the_same_byte_for_byte ... FAILED
test editing::tests::parts_leave_out_nothing_but_empty_lines ... ok
```

### Green

`cargo test -p factkeep-core editing`: 15 passed. `cargo test -p factkeep-review --test pages_stay`: 2 passed. Each number below is the same on every run.

| What | How many |
| --- | --- |
| Made pages in the habits of many hands, opened and saved | 5,000, not one byte different |
| Every page in `knowledge` and `docs`, opened and saved | more than 200, not one byte different |
| Pieces of junk, opened and saved | 60,000, not one byte different |
| One change of any kind in such a page: words, boxes, items, rows | more than 15,000. Every other part is the same, none was refused |
| A part moved, taken away or added | more than 16,000, none was refused |

Three faults that the first tests could not see:

- An item four spaces in made its whole list unknown, so a person would have seen its source. An unknown part always comes back as it was, so no test failed. Now a test counts what is unknown: in this repository only comments.
- A text such as `7. seven` right below the address of a link is a line of words, and in another place it is a list. It is now written so that it goes on to say the same.
- Code without an end lost a line that held only a tab when it got its end. Other dice in the same test found it.

### Broken on purpose

| Break | Noticed by |
| --- | --- |
| Nothing reads the result again | `what_markdown_cannot_say_is_refused` |
| What a list hides is not noticed | `a_list_that_hides_something_is_shown_as_it_is_written` |
| An address goes missing | `parts_leave_out_nothing_but_empty_lines` and four others |
| Signs that were typed are not marked as words | `typed_signs_stay_what_was_typed` and two others |
| The backslash before a line is forgotten | `one_change_leaves_every_other_part_as_it_was` |
| Two lists next to each other become one | `parts_can_be_moved_taken_away_and_added` |
| Line ends of Windows are lost | `line_ends_stay_those_of_the_page` |
| No limit to how deep a page goes | the test program runs out of stack |
| A list is always written anew | `a_person_finds_their_own_way_of_writing_again` |
| A nested list is unknown | `only_html_and_addresses_are_unknown` |

The first, second and seventh survived at first. Their tests were written because of that.

### Limits

- Within the paragraph, item or cell that a person changes, `_so_` can become `*so*`, and a line end of two spaces can become a backslash.
- A new column writes the whole table anew, and a new item in a numbered list writes that list anew, because its numbers move.
- Lists and quotations more than 12 deep are shown as they are written.
- Some looks cannot be said in Markdown, such as bold that ends in the middle of a word after a bracket. Then nothing is stored, and the message says what to do.
