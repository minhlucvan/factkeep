# Verification

## Red

`cargo test -p factkeep --test command_line`:

```text
---- a_bad_note_is_not_a_missing_fact stdout ----
  left: (2, String("storage"))
 right: (2, String("unreadable"))
---- answers_go_around_a_bad_note stdout ----
  left: 2
 right: 0
---- a_public_view_does_not_name_a_bad_note stdout ----
error: the storage failed: bad.md:3: `due` is not a date: "soon": write it as 2026-12-25 or 2026-12-25T09:30:00Z
---- a_check_lists_every_note_to_fix stdout ----
  left: []
 right: ["bad", "good", "worse"]
```

`a_move_needs_every_note` was written after these, while the loader was being changed. It was not run red. Taking the guard out of the move makes it fail, as shown below.

## Green

```text
test a_move_needs_every_note ... ok
test a_check_lists_every_note_to_fix ... ok
test a_bad_note_is_not_a_missing_fact ... ok
test a_public_view_does_not_name_a_bad_note ... ok
test answers_go_around_a_bad_note ... ok
```

## Broken on purpose

Twelve breaks in a copy, one at a time. Eleven were caught at once: the asked key is skipped, a public view goes around, a move goes around, every page lists bad facts, `due`, `explain` or a review leaves them out, `explain` calls one missing, and three from the day and `init` fixes before this change. The plain text of a search with results left the bad facts out unnoticed. A test now covers it, and catches the break.

## Not run

- Linux and Windows.
- A vault with hundreds of unreadable notes.
