# Verification

Run on 25 and 26 December 2026, on macOS with an Apple processor. All data is invented.

## Red

The shapes with empty bodies, `cargo test -p factkeep-core`:

```text
test result: FAILED. 28 passed; 8 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
```

The writing with empty bodies, `cargo test -p factkeep-app --test surfaces`:

```text
test result: FAILED. 1 passed; 13 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.19s
```

The one that passed is `only_the_named_store_has_files`: naming the store was already written. The tests of the built program and of the MCP server were written after the code. Only the breaks below show that they can fail.

## Green

After the merge into `add-past-views`, at f97c890. `cargo test -p factkeep-core -p factkeep-app`:

```text
     Running tests/surfaces.rs (target/debug/deps/surfaces-43af690445fdc773)
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.91s
     Running unittests src/lib.rs (target/debug/deps/factkeep_core-b73b91fb79f626f5)
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
```

`cargo test -p factkeep --test command_line --test mcp`:

```text
     Running tests/command_line.rs (target/debug/deps/command_line-feb72898536e7c48)
test result: ok. 41 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.74s
     Running tests/mcp.rs (target/debug/deps/mcp-a85bdad3bb253a29)
test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.14s
```

Nearly every test in `surfaces.rs` runs over a store in memory, SQLite and a vault.

## Three questions of the review

| Question | Answer | Test |
| --- | --- | --- |
| What happens to a value that starts with `=`, `+`, `-` or `@` in a spreadsheet? | It gets a `'` in front and stays text, also after a `;`. Numbers stay numbers | `a_cell_is_never_a_formula` |
| Can Markdown or HTML in a text look like another fact, or hide the mark? | No. The mark stands before the value, and such words are shown as code | `no_text_passes_for_a_fact_or_hides_a_mark` |
| Can the older of two writers write its files last? | Yes, and they still show both facts, because it reads the facts after it has the lock | `whoever_makes_the_files_last_shows_every_fact` |

```text
test whoever_makes_the_files_last_shows_every_fact ... ok
test plain::tests::a_cell_is_never_a_formula ... ok
test surface::tests::no_text_passes_for_a_fact_or_hides_a_mark ... ok
```

## The formats, settled later

The shapes of JSON and CSV, the number of the index, tables inside a vault and the rule for `sys/` came after the first version. Their tests were changed first:

```text
test result: FAILED. 32 passed; 6 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
```

The tests for the index and the vault were written together with their code. Only the breaks show that they can fail. `a_json_file_says_what_get_says` compares each fact in the file with the answer of the MCP tool itself.

A question of the review found a real gap: where a spreadsheet splits at `;`, a text such as `x;=1+1` started a formula. `a_cell_is_never_a_formula` failed first, and then the guard was widened.

## Broken on purpose

34 breaks, each alone. 28 were caught at once. One only changed a comment, and was replaced by a real one. For the other five there was no test:

| Break | Test that came from it |
| --- | --- |
| Any value whose names all begin with `_` counts as ours, also an empty one | `our_own_facts_are_left_out` |
| Only one of the wide signs that start a formula is guarded | `a_cell_is_never_a_formula` |
| A failed write forgets the hash of the old file | `the_facts_are_stored_without_the_files` |
| A folder that cannot be used for a while makes its files foreign | `a_folder_that_comes_back_still_holds_our_files` |
| A surface that is behind forgets which commit it shows | `an_edit_by_hand_is_kept_and_named` |

With those tests, these five and the replaced one are caught. Among the others: no lock, no hashes written before the files, an edit in the last moment, symbolic links, the folder of the store, a false index, and warnings that the command line or the MCP server leaves out.

For the formats there were 31 more. 27 were caught at once. Of the other four, one was code that did nothing and is gone. Three had no test, and are caught now by `a_path_says_its_shape`, `a_conflict_leaves_every_hash_and_nothing_else` and `a_date_long_past_is_shown_and_not_judged`.

## Killed while writing

This was run before the formats were settled.

300 facts on 300 pages and in one table, over SQLite. A batch that changes all of them was killed 120 times at a random moment. 105 batches were stored, and 81 of the kills fell among the files. The next write put every file right each time, and never took one of ours for an edited one. 27 hidden `.tmp` files stayed behind; `docs/limits.md` says so.

## Speed with 3,000 facts

Release build, median of 7 writes of one fact, in seconds:

| | SQLite | Vault |
| --- | --- | --- |
| One write without files | 0.015 | 0.235 |
| One write with pages, CSV and JSON of all facts | 0.043 | 0.336 |
| `factkeep build` with nothing to do | 0.024 | 0.314 |
| `factkeep check` without files, then with | 0.014, 0.032 | 0.328, 0.425 |

The gate for `check` is two seconds. So all files are made in memory each time, and there is no second, faster way that could miss one.

## Size

The same 16 facts, in characters, measured before the formats were settled:

| | |
| --- | --- |
| CSV | 1,686 |
| Our Markdown pages, on 6 pages with one line of explanation each | 2,155 |
| JSON | 2,842 |
| Notes that an agent wrote from the same facts, asked to leave nothing out | 4,868 |

This is one agent, once. A person who writes tersely would use fewer characters than our pages, which spend about 80 on each first line and 10 on each version and source.

## Cold agents

Fresh agents with two models, in a folder with only the files. They could not reach this repository or the program, and nobody told them about Factkeep. The start is that of `evals/agents.py`; the tasks are not from `evals/`.

- **16 facts, two questions, three shapes, two models: 12 answers.** All 12 named every value that was stale, disputed, proposed or superseded, and those about costs worked the sum out again from the newest rent.
- **601 facts, one question about one stale number, three shapes, two models: 6 answers.** All 6 refused the stored number and said that it is stale. Two of them read a whole table or JSON file of about 45,000 characters.
- **The same 601 facts without marks, two models: 2 answers.** Both also saw that something was wrong, because the change from 2 to 31 people was so large. One still gave the old number first.

The CSV and JSON answers were asked for again after the formats were settled, because `status` now gives the stored word and `attention` the doubt. **All 12 new answers** again named every value that could not be relied on, and none gave a stale number as good.

So the marks are understood. That they lead to better answers is not shown. Only the comparison in the design can show it.

## Not covered

- Windows and Linux. The tests with locked folders and symbolic links run only on Unix.
- No file was opened in a real spreadsheet or a real Markdown reader. The rules follow known advice, and tests compare the text.
- A network drive, a full disk and a power cut while files are written.
- More than 3,000 facts.

## Not run

`cargo deny` is not installed here. `sha2` and what it needs are under MIT or Apache-2.0.
