# Verification

## Red

The types and arguments existed, every search and command took the new names, and no store kept an author. `cargo test --workspace --no-fail-fast`, with the count of stores in front:

```text
1 test a_hand_edit_shows_the_git_name ... FAILED
1 test a_wrong_name_is_refused ... FAILED
3 test every_version_shows_its_author ... FAILED
1 test facts_are_found_by_their_author ... FAILED
1 test git_shows_the_author ... FAILED
3 test refuses_a_name_that_misleads ... FAILED
3 test repeating_a_fact_keeps_its_author ... FAILED
1 test the_environment_names_the_author ... FAILED
```

Found while building, each with a failing test first:

- Another `trailer.separators` or text encoding in a person's Git settings made the name wrong. The separator is now fixed when reading. An encoding that would garble the name is refused, with the command that fixes it.
- The first repair for that reached the person's own Git hooks. `hooks_run_as_they_would_for_a_person` caught it.

## Green

The code was broken on purpose in 15 places, in copies. Tests failed for each, and passed for the same copies unbroken:

```text
caught memory forgets
caught vault takes any name
caught any length
caught view drops author
caught bad foreign name kept
caught memory takes any name
caught line breaks allowed
caught hand edits have no person
caught changes drop author
caught case matters
caught sqlite takes any name
caught spaces allowed
caught address instead of name
caught own variable ignored
caught text hides author
```

On a copy of a real vault with about 3,300 notes and 927 commits:

- 328 facts showed the Git name of the person who committed them, and the one fact written by an agent showed its program, model and session. No address appeared.
- `git log` showed the three names. The new note did not hold them.
- `check` took 1.8 s the first time and 0.55 s after that. Before this change it was 1.3 s and 0.5 s.

`cargo xtask verify`: passed, as part of `cargo xtask archive`.

## Not run

- Linux and Windows.
- Commits whose names people wrote in an old text encoding.
- Programs other than Claude Code: only the variables it sets were seen for real.

A commit that an agent makes with plain Git, under a person's name, shows that person. Nothing in Git tells them apart.
