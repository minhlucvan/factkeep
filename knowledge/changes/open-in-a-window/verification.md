# Verification

Only the trial, part 1. On 29 December 2026: Apple M4, 16 GB, macOS 27.0.1, 60 Hz, a release build of 0.2.0, Tauri 2.13.1.

## Red

`FACTKEEP_APP=… cargo test --manifest-path desktop/Cargo.toml`, with an app that started and did nothing:

```text
test another_address_does_not_open_in_the_window ... FAILED
test a_page_may_call_nothing ... FAILED
test nothing_runs_after_quitting ... FAILED
test a_packed_app_shows_the_space_and_stays_signed_in ... FAILED
test result: FAILED. 0 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out
```

## Green

**The packed app.** The same command: 4 passed, 0 failed. So:

- A packed app loads plain HTTP from this computer, with no exception in its settings.
- It signs in by itself, and a later start has the same address and asks for nothing.
- Every command is refused to a page. The shell's own page may call the same command, so the test can tell.
- The server ends when the app quits.
- Another address opens in the browser. **The first form of this test failed and was changed:** it wanted no connection at all, and the engine opens an empty one as soon as a link is pressed. The test now wants that not one byte is sent.

**Speed.** `python3 evals/speed/window.py --app …`, 5,000 invented pages, the server inside, 5 rounds:

| The middle, and from the lowest to the highest | Packed app | Limit |
| --- | --- | --- |
| From the start to a usable list | 533 ms (512 to 2,090) | 1,000 |
| Open a page for the first time | 32 ms (32 to 33) | 100 |
| Open it again | 9 ms (9 to 10) | 32 |
| A page with 1,000 paragraphs | 73 ms (71 to 74) | 150 |
| One letter in that page | 9 ms (9 to 9) | 16 |
| Memory after a rest, with the server, once | 369 MB | 400 |

The 2,090 ms is one start of the five, probably the first. Memory is near its limit.

**Three minutes of opening pages,** two a second: 352 pages, the slowest 83 ms. Memory on the way: 372, 491, 508, 515, 527, 524, 460, 453, 501 MB. It does not climb steadily, but it is above 400 MB while someone works.

**The two engines beside each other,** `--webkit`, 3 rounds near and 2 with the server 100 ms away:

| Milliseconds, the middle | Safari's engine | Chrome | Safari's, 100 ms away | Chrome, 100 ms away |
| --- | --- | --- | --- | --- |
| Start | 415 | 534 | 1,884 | 1,933 |
| Open a page first | 32 | 32 | 189 | 173 |
| Open it again | 9 | 7 | 10 | 12 |
| Table | 70 | 49 | 182 | 154 |
| 1,000 paragraphs | 73 | 49 | 234 | 180 |
| One letter | 9 | 5 | 9 | 6 |

## The walks in Safari's engine

`evals/webkit` ran 182 walks unchanged, in four parts beside each other. In Chrome, the 15 that first failed for another reason than the screen reader were run again: 14 passed.

| | Passed | Cannot be judged | Failed |
| --- | --- | --- | --- |
| At the app's own speed | 126 | 44 | 12 |
| Changes of the history wait their turn, `WEBKIT_HISTORY=slow` | 133 | 44 | 5 |

- **Passed:** writing, pasting, letters with accents and composed ones, undoing, conflicts, saving, and every walk that tries to run a script of others.
- **Cannot be judged:** they ask what a screen reader is told, and our program cannot read that.
- **Failed only at the app's own speed:** seven. At least four came from the fault below: `a_person_looks_at_their_day`, `every_page_looks_the_same`, `a_person_looks_after_an_agent` and `what_others_wrote_does_nothing`. The error itself was seen in the first and the last.

### The app goes blank after 100 changes of the history

**A real fault.** Safari has the same engine, so people who use Factkeep in Safari should have it today; we did not try Safari itself. The engine refuses the 101st `replaceState` or `pushState` within 10 seconds with a `SecurityError`. Nothing catches it, so the whole page goes blank until it is loaded again. Opening one page costs 3 to 4 changes. In a try, 30 pages in 2.8 seconds were enough. People seldom do that, but a fast series of clicks or keys can.

To mend it: write only what is new in `web/app/frame/tab-strip.tsx`, and let no refused write end the page, there and in `app.tsx` and `heights.ts`. That is small. It is not mended here, because it changes the web app and not the trial.

### Other differences

| Walk | Why | To mend |
| --- | --- | --- |
| `a_phone_and_a_keyboard_are_enough` | With Tab, the box for a comment gets the keyboard and stays just below what is in sight, at 375 pixels | Small, probably. Not looked into |
| `what_a_person_looks_for_stands_first` | A date reads "1 Jan 1970 at 08:00" and not "1 Jan 1970, 08:00" | Nothing, or one line |
| `writing::a_part_that_opens_and_a_box` | The walk asks `offsetParent`. What is closed is hidden here too | Only the walk |
| `frame::a_page_says_which_file_it_is` | A bar for scrolling takes 8 pixels in a small window. A real phone has none | Only the walk |
| `folder::a_row_opens_beside_its_table` | Not explained for sure. The same steps by hand work in both engines, so the walk probably does not wait for the page to load again | Probably only the walk |

These five fail each time. `people_and_agents_work_together`, `folder::a_page_has_its_own_text_above_what_lies_in_it` and `frame::the_side_has_the_sign_of_each_page` pass on one run and fail on another: they look at once, before the page has drawn. `work::each_word_about_work_can_be_read` failed once here and once in Chrome, and passed in the last two runs.

## Not run

- **The end of `cargo xtask verify`.** Format, lint and the checks passed. It then stopped, because the packages below `web` are not installed here. By itself, `openspec validate --all --strict` passed with 64 of 64.
- **The tests of the workspace.** The build filled the disk before one of them ran. The trial changes nothing in `crates`, `web` or `xtask`.
- **What a screen reader is told.** Our program for Safari's engine cannot read it. The walks that ask for it are not judged, although much of what they do before that was done.
- **Two hours of use.** Three minutes were tried.
- `walk::demo`, and `folder::five_thousand_pages_are_there_within_a_second`: a debug build says nothing about a second.
- Tab with the setting of a new Mac, where it skips buttons. The app can set that for itself. Not tried.
- Electron itself, an older macOS, a screen with 120 Hz, an app signed by Apple.

## Beside the limits, for the owner

The owner read this on 30 December 2026 and said "Build it". The two hours are done on the finished app.

| | Limit | Packed app | |
| --- | --- | --- | --- |
| From the start to a usable list | 1,000 ms | 533 ms | kept. One start of five took 2,090 ms |
| Open a page for the first time | 100 ms | 32 ms | kept |
| Open it again | 32 ms | 9 ms | kept |
| A page with 1,000 paragraphs | 150 ms | 73 ms | kept |
| One letter in that page | 16 ms | 9 ms | kept |
| Memory after a rest | 400 MB | 369 MB | kept, and near |
| Memory during work, three minutes | none was set | up to 527 MB | not a limit yet |
| Two hours of use | the same limits | not run | missing |

## 2.6 Asking for a page before the click

**Red:** `answers.ahead is not a function`, twice, and `Cannot find module './ahead.ts'`. **Green:** `vitest` 1,097 passed, `tsc` clean, first load 192,415 of 200,000 bytes.

In Chrome, with the screens of this branch over the program 0.2.0: resting on a link asked for the page and for what lies in it, and nothing said that it was looked at. The press asked for neither again before it counted as seen. Not measured yet: what it saves with a server 100 ms away.

## 2.2 to 2.5: written on 30 December 2026, and nothing of it is compiled yet

**On 31 December 2026 it is compiled and its unit tests are green; the packed-app tests are still not run.** See the section at the end.

The tests in `desktop/tests/packed.rs` and in the modules of `desktop/src` were written with the code, so **there is no red run of them yet**. They and the code wait for the turn to build. Known before that:

- A notice cannot open its page yet, and Quit in the Dock ends the app without a way back. Both need an object of the system that calls our code, and Rust calls that unsafe code, which `desktop/Cargo.toml` forbids. Until the owner decides, a click on a notice should only bring the app to the front, and Quit in the Dock asks whether the server shall go on alone.
- The chosen folder gives the new space its name. It does not come in by itself: that goes on with the steps of a new space, where an agent suggests what comes in and a person says yes.

## 2.1 to 2.5 and 3.1: compiled and tested on 31 December 2026

Worktree `rel-desktop` on `release/desktop-verify`, base `release/0.4.0` = `530d467a`; commit `ee8e6619`. Cargo 1.99.0, rustc 1.99.0, macOS. Shared target `join/target` with `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`; no `desktop/target` was made.

### What had to be fixed

1. **The lock was stale.** `cargo test --manifest-path desktop/Cargo.toml --locked` stopped at once:

```text
    Updating crates.io index
error: cannot update the lock file `desktop/Cargo.lock` because --locked was passed to prevent this
```

`desktop/Cargo.lock` still named the root package `0.0.0` and listed only `serde_json`, `tauri` and `tauri-build`; the macOS `objc2`/`block2` dependencies were missing (and `objc2-core-video` with them). Regenerating the lock (`cargo test` once without `--locked`) added them and set the version to `0.4.0`; all `--locked --offline` runs below then pass. `--locked` now holds for `cargo xtask verify`, which runs it offline.

2. **A borrow after a move.** `desktop/src/server.rs:127` used `log` after line 110 moved it into `Self` when a server already held the folder. Fixed by cloning the path at the move (`log: log.clone()`); no check was weakened.

### Commands and results

All commands run from the worktree root, with the environment above.

| Command | Result |
| --- | --- |
| `cargo test --manifest-path desktop/Cargo.toml --locked` | **8 passed, 0 failed**; 13 ignored (`needs the packed app`): `test result: ok. 8 passed; 0 failed; 0 ignored` and `test result: ok. 0 passed; 0 failed; 13 ignored` |
| `cargo clippy --manifest-path desktop/Cargo.toml --all-targets --locked -- -D warnings` | exit 0 |
| `cargo clippy --manifest-path desktop/Cargo.toml --all-targets --all-features --locked -- -D warnings` | exit 0 |
| `cargo test --manifest-path desktop/Cargo.toml --all-features --locked --offline` | **8 passed, 0 failed**, 13 ignored |
| `cargo fmt --manifest-path desktop/Cargo.toml --check` | exit 0 |
| `cargo test --manifest-path desktop/Cargo.toml --quiet --locked --offline` (what `xtask` runs) | **8 passed, 0 failed**, 13 ignored |
| `cargo clippy --quiet --manifest-path desktop/Cargo.toml --locked --offline --all-targets --all-features -- -D warnings` | exit 0 |
| `cargo xtask check` | all 17 checks `ok`; `ok    desktop      does not prove: what the shell does by itself. The walks of the packed app try a call from a page` |
| `cargo test --quiet --locked --offline -p xtask desktop::` | 2 passed, 0 failed |
| `cargo test -p factkeep-server window::` | **1 passed**, 0 failed (170 filtered) |
| `cargo test -p factkeep --test server window::` | **6 passed**, 0 failed (1113 filtered) |

The 8 desktop unit tests: `server::tests::a_start_is_read_only_when_it_is_whole`, `server::tests::a_lock_names_the_program_and_the_port`, `window::tests::only_the_own_server_is_shown`, `window::tests::a_window_comes_back_only_where_a_screen_is`, `window::tests::the_name_of_a_folder_stays_one_word_of_the_link`, `news::tests::a_notice_names_who_asks_and_never_the_page`, `news::tests::all_who_are_at_work_are_named`, `line::tests::an_answer_is_read_whole`.

`cargo test -p factkeep --test server window::` prints a linker warning (`ld: __eh_frame section too large (max 16MB) ...`) and still exits 0; it is not from these changes.

### Full verify with desktop, 31 December 2026

The Tauri crates were missing from the cargo cache, so an earlier `cargo xtask verify` said `not run: the lint and the
tests of desktop/, because the packages of Tauri are not on this computer`. After `cargo fetch --manifest-path
desktop/Cargo.toml --locked` restored the cache, offline metadata resolved and the full command ran on the release tree
at `a275a94b` (the first full pass at `e6ed4350` was the same) with
`CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`:

```text
== desktop format
== desktop lint
== desktop tests
running 8 tests
........
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
running 13 tests
iiiiiiiiiiiii
test result: ok. 0 passed; 0 failed; 13 ignored; 0 measured; 0 filtered out; finished in 0.00s
...
not run: the walks of the packed desktop app, see desktop/tests/packed.rs
verify passed
```

So the desktop fmt/clippy/test steps now run inside `cargo xtask verify`, and the full command exits 0. The only
remaining "not run" line is the packed-app walks: the 13 tests in `desktop/tests/packed.rs` are ignored by `verify` and
were run separately, below.

### Packed-app tests, 31 December 2026

After the desktop check was included, the 13 packed-app tests were run as well. The release CLI and trial app were built:

```text
cargo build --release --locked -p factkeep
desktop/pack.sh target/release/factkeep --trial
FACTKEEP_APP=... cargo test --manifest-path desktop/Cargo.toml --locked --offline --test packed -- --ignored --test-threads=1
```

```text
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 91.67s
```

One test's setup was corrected first: `notices_come_while_the_window_is_closed_and_show_no_page` pushed an ordinary
proposed page, which is Today's `news`, not a waiting `yes`; it now assigns a task with `needs_yes: true`, claims it, and
hands in the draft, which is what waits for a yes. No desktop source change was needed. The 13 passing tests cover the
packed-app server start/watch/stop, window addresses and no rights, first start, quit question and notices.

Still not run: the real 0.3.0 server in both orders (2.2), the menu and a click on the Dock icon (2.4), the actual system
folder chooser (2.5; the trial answers it), and 3.3 two hours of use.

### Not run

- **The real 0.3.0 server in both orders** (2.2), **the menu and the Dock icon** (2.4), and **the actual system folder
  chooser** (2.5; the trial answers it) were not exercised. The packed-app tests for the surrounding paths now pass
  (above).
- **3.3 two hours of use**, owner trials, signing, updates and any release build — not run.
- The `desktop/` check still prints its blind spot: the walks of the packed app are not part of `verify`; they were run
  separately (above).

### Disk

The shared `join/target` grew from 7.7 GB to 9.1 GB (about 1.4 GB, mostly Tauri dependencies; no `desktop/target`). Free space on the volume fell from 8.7 GiB to 375 MiB while other worktrees also built in the same period; build work stopped when free space became tight. The one crate downloaded was `objc2-core-video v0.3.2`.
