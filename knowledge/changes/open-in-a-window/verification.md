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

The tests in `desktop/tests/packed.rs` and in the modules of `desktop/src` were written with the code, so **there is no red run of them yet**. They and the code wait for the turn to build. Known before that:

- A notice cannot open its page yet, and Quit in the Dock ends the app without a way back. Both need an object of the system that calls our code, and Rust calls that unsafe code, which `desktop/Cargo.toml` forbids. Until the owner decides, a click on a notice should only bring the app to the front, and Quit in the Dock asks whether the server shall go on alone.
- The chosen folder gives the new space its name. It does not come in by itself: that goes on with the steps of a new space, where an agent suggests what comes in and a person says yes.
