# Verification

Run on 30 December 2026 on a Mac, with four jobs and no debug info.

## Red

Each commit with tests has the functions empty. None of them compiled as it was, so each got the small repairs that came later: the word `KindDiffers`, a function for the called name of a kind, another name for `ended` in the team, and a store that is there for the tests of the folder and of the server. No repair fills one of the empty functions.

| Part | Commit | Command | Red | Green already |
| --- | --- | --- | --- | --- |
| 1.1, 1.2 | `0790798e` | `cargo test -p factkeep-core space_files` | 29 | 2 |
| 1.3a | `0e7e3748` | the same | 10 | 32 |
| 1.3b | `c6e7620b` | `cargo test -p factkeep-app --test space` | 9 | 0 |
| 1.3b | `c6e7620b` | `cargo test -p factkeep --test space` | 5 | 0 |
| 1.4a | `909e5038` | `cargo test -p factkeep-app --test space` | 5 | 9 |
| 1.4a | `68c27dc2` | the same | 9 | 13 |
| 1.4b | `15772e7e` | `cargo test -p factkeep-team --test space_code` | 36 | 0 |
| 1.4b | `15772e7e` | `cargo test -p factkeep-server --lib workspace` | 6 | 1 |
| 1.4b | `15772e7e` | `cargo test -p factkeep --test server hand_ins` | 4 | 0 |
| 1.3c, the text | `e9952bec` | `cargo test -p factkeep-core views` | 3 | 79 |
| 1.3c, the text | `e9952bec` | `cargo test -p factkeep-app --test view_text` | 3 | 1 |

**The five ways, without the wall of the server.** At first these tests failed because of their own setup, so they proved nothing. With a setup that works, each one says what got out:

- opening, also by its id: the whole hand-in, `left: (Some(Record { … key: Key("sys/hand-ins/5f0c2a917be34d18"), version: Version(2) …`
- history: `left: (2, 1) right: (0, 1)`
- search below `sys`: the whole hand-in, `right: ([], 0)`
- a copy: `left: ["notes/tea", "sys/hand-ins/5f0c2a917be34d18", "types/tea"]`
- keeping in step: the same three names
- and a write that is refused: `Conflict { key: Key("sys/hand-ins/5f0c2a917be34d18"), expected: None, actual: Some(Version(2)) }`

The red of the server tests in `hand_ins` is only that nothing can be handed in yet. It does not show a leak by itself.

**What the first green run found.** A kind with a sum or a link that is closed to the reader was refused, because the mark in its place is no kind. 6 tests of `app`, 4 of `team` and 1 of `core` failed for it. The link got a test of its own after the repair, so that one was never red. Seven tests could not hold as they were written, and were mended: the wrong property, a word that is kept for pages, a search that leaves out `sys`, an unknown word for a sum, two answers of the server, and the letters "old" in "holds".

## Green

At `5dd286e3`:

| Command | Passed | Failed | Not run |
| --- | --- | --- | --- |
| `cargo test -p factkeep-contract` | 142 | 0 | 0 |
| `cargo test -p factkeep-core` | 631 | 0 | 0 |
| `cargo test -p factkeep-app` | 224 | 0 | 0 |
| `cargo test -p factkeep-team` | 2043 | 0 | those over a vault |
| `cargo test -p factkeep-team --test space_code vault -- --ignored` | 18 | 0 | 0 |
| `cargo test -p factkeep-server --lib` | 165 | 1 | 1 |
| `cargo test -p factkeep`, all but `server` | 212 | 0 | 0 |
| `cargo test -p factkeep --test server` | 857 | 1 | 204, and the 4 below |

Both that fail say the same: `docs/openapi.json` does not have the five new routes. It is written when the branch is joined, with `cargo xtask openapi`.

`cargo clippy --all-targets` for these six crates with `-D warnings` says nothing. `cargo xtask check` gives `ok` for all 15 checks.

## Not run

- `cargo xtask verify`, because it runs four tests of the runner that the owner has not allowed: `what_left_the_agent_ends_with_it`, `a_message_is_not_given_twice_when_the_runner_is_killed`, `stop_ends_the_work_and_gives_the_task_back` and `an_agent_that_uses_too_much_is_stopped`
- The walks in a browser, the other tests over a vault, and those of the app in TypeScript. Nothing in the app changed
- `cargo test -p factkeep-core -p factkeep-app` on another system than macOS

## Not there yet

- Closed parts are real only when a server says what a reader may read. The command line reads all that the store gives
- (The views and mandates folders and the Today hand-in page are now in place; see the Green section below.)
- Which pages would no longer fit is not told yet. That is 1.8 too
- Whoever has the file of a store without a server reads all of it, also what was handed in. Walls are only on a server

## Green on 31 December 2026, after the join

At `2c952fff` (the space-files branch merged into the release tree) and the walk fix `eb8fbde2`:

| Command | Passed | Failed | Not run |
| --- | --- | --- | --- |
| `cargo test -p factkeep-team --test attack_hand_in` | 36 | 0 | 10 over a vault |
| `cargo test -p factkeep --test space` | 10 | 0 | 0 |
| `cargo test -p factkeep --test server -- --ignored walk::space_code` | 1 (Chrome) | 0 | 0 |
| `cargo test -p factkeep --test documents` | 15 | 0 | 0 |
| `cargo test -p factkeep --test server hand_ins` | 4 | 0 | 0 |
| `cargo test -p factkeep-team --test space_code` | 44 | 0 | 22 over a vault |

The Today walk first failed because it called the POST-only `/v1/store/get` with GET; the fix uses `Tab::post`. The walk then passed. Views and mandates as files, the whole-change back (`factkeep space back KEY [--yes]`), and the guide are in `docs/space-code.md`.

Not run: the paid `track orders` trial (1.10) and the final `cargo xtask verify` for the whole release (1.11).
