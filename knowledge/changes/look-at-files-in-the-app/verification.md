# Verification

## 1.2 and 1.4, on 30 December 2026

**Nothing here was compiled or run.** Another session had the only place for builds. The tests stand in a commit of their own before the code, so that the first build can show them fail.

| What | State |
| --- | --- |
| `openspec validate --all --strict` | passed |
| `rustfmt` | done, so every file can be parsed |
| Red run of the server tests, against the commit with the tests alone | not run |
| `cargo test`, `cargo clippy`, `cargo xtask check`, `cargo xtask verify` | not run |
| Web tests and `tsc` | not run. `web/client/shapes.ts` and its sample got `files_wait` and `place` |
| `docs/openapi.json` | not written. It lacks `/v1/page/look`, `files_wait` and `place` |

To look at in the first build:

- `held.json` has the format 7 and a hash of the new tables that was counted outside the program. The test `a_change_of_the_lines_needs_a_new_format` says whether it is right. If another branch raised the format to 7 too, take the next number.
- How long a search takes while a large file is written into the index. Only the thread of the index writes, and 1 MB of words is the most at once.

## Known limits

- A file whose bytes are missing is looked for three times. Then the log says so, and a search does not.
- A folder with more than 64 MB of files that a search reads: the files after that have no words in a search, although the look at one of them says that all of its words are found.
- What a tracked change took out is told, and not how much.
