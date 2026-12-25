# Verification

## Red

`cargo test --no-fail-fast -p factkeep -p factkeep-app`, before the implementation:

```text
test a_folder_and_a_key_give_each_fact_once ... FAILED
test a_large_folder_is_never_cut_off ... FAILED
test a_slash_means_everything_below ... FAILED
test help_is_json_too ... FAILED
test a_folder_names_what_it_cannot_read ... FAILED
test get_without_a_key_gives_everything ... FAILED
test the_help_is_short_and_whole ... FAILED
test every_example_in_the_help_works ... FAILED
test the_words_of_the_command_line_work_here_too ... FAILED
test a_batch_takes_the_names_of_the_options ... FAILED
test a_batch_says_each_thing_once ... FAILED
`rent`: unknown field `source`, expected one of `value`, `text`, `kind`, `status`, `rests_on`, `evidence`, `valid`, `public_at`, `due`
error: invalid value 'many/' for '<KEY>...': `many/` is not a key: use segments of a-z, 0-9, `.`, `_` or `-`, joined by `/`, that start with a letter or digit
```

`a_quote_needs_one_source` passed at first, because the old message for an unknown field happens to name `quote` and `evidence`. It now also refuses that message, and then failed. The number of facts was added later, after a run with agents, and its two tests failed first as well.

## Green

```text
test result: ok. 37 passed; 0 failed   (crates/cli/tests/command_line.rs)
test result: ok. 40 passed; 0 failed   (crates/cli/tests/mcp.rs)
test result: ok. 4 passed; 0 failed    (crates/cli/tests/documents.rs)
test result: ok. 22 passed; 0 failed   (crates/app/tests/changing_facts.rs)
```

## Broken on purpose

31 breaks in a private copy, one at a time. Twenty-nine were caught. Two got through: a folder that matches by its letters, so that `a/` also gives `ab`, and a key that counts as missing after its own folder. `a_folder_and_a_key_give_each_fact_once` now covers both and catches them.

## What agents read, before and after

The tool results of fresh `claude-sonnet-5-5` and `claude-haiku-5-5` agents at medium effort, in characters. Tasks and data are invented for this, and are not those of `evals`. The agents were told only that the command is `factkeep`. "Before" is 4e9086d.

**A boat club, SQLite.** Three fresh sessions for each job: record four documents, list and count the facts, take in a letter with a new price. Averages of five jobs:

| Model | Session | Before | After |
| --- | --- | --- | --- |
| Sonnet | record | 5,557 | 4,353 |
| Sonnet | list | 6,370 | 4,739 |
| Sonnet | update | 9,493 | 6,492 |
| **Sonnet** | **whole job** | **21,420** | **15,584 (-27%)** |
| Haiku | record | 11,992 | 9,484 |
| Haiku | list | 6,507 | 5,129 |
| Haiku | update | 18,636 | 15,946 |
| **Haiku** | **whole job** | **37,135** | **30,559 (-18%)** |

Calls for each job fell from 12.8 to 8.8 and from 26.0 to 20.4. All 60 sessions were right.

One Haiku session printed the program file itself, 18,676 characters. It is counted.

**A choir, vault.** One session: find what needs attention, look up an old value, repair one number, add a fact. It was written after the help page and never used to change it. Averages of five:

| Model | Before | After |
| --- | --- | --- |
| Sonnet | 9,220 | 5,282 (-43%) |
| Haiku | 10,860 | 8,575 (-21%) |

All 20 were right.

How this came to be, so that nobody reads more into it:

- The boat club ran three times with the new program. After the first (17,090 and 27,557) the page got its lines about `--value`, `--rests-on` and dates, from what those transcripts showed. After the second (15,158 and 26,104) `get` got the number of facts, because Haiku counted 9 instead of 8 in two of five lists. The table is the third.
- The check of the choir job first refused keys with an explanation behind them. It was mended, and both programs ran again. The first time gave 9,276 and 5,347 for Sonnet, 10,757 and 6,554 for Haiku.
- Five runs each are few. They show the direction, not the exact size.

`factkeep --help` itself grew from 1,949 to 2,791 characters. It saves by making the second page (2,000 characters and more) and the refused calls unnecessary. Haiku still opens a second page in some sessions.

## Not run

- The evaluation in `evals`. Whether this closes the gap to plain files is not known.
- Agents that use the MCP server with the option names. A protocol test covers it.
- Linux and Windows.
