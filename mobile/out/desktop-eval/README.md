# Desktop shell evaluation — evidence (2026-12-31)

Evaluation doc: [docs/research/mobile/desktop-shell-evaluation.md](../../../docs/research/mobile/desktop-shell-evaluation.md) (Round 15).

## Incumbent: Tauri desktop trial (`desktop/`, `knowledge/changes/open-in-a-window`) — re-verified this round

Commands ran with `CARGO_HOME=$HOME/.cargo` (cached crates only; `CARGO_NET_OFFLINE=true`; nothing downloaded) and `CARGO_TARGET_DIR=/tmp/fk-r15-desktop-target`:

| Check | Result | Log |
| --- | --- | --- |
| Offline metadata (`cargo metadata --offline --manifest-path desktop/Cargo.toml`) | exit 0 (all 366 lock packages resolved from the cache; Tauri 2.13.1 + wry 0.58.2) | (ran in-shell) |
| Release build (`cargo build --offline --locked --release --manifest-path desktop/Cargo.toml`) | **PASS** — Finished `release` in 34.55 s; `factkeep-desktop` 9,791,104 B; target dir 1.1 GB | `tauri/offline-release-build.log` |
| Pack (`desktop/pack.sh target/debug/factkeep --trial`) | **PASS** — ad-hoc `codesign` of both binaries + bundle; `/tmp/fk-r15-desktop-target/tested/Factkeep Trial.app`; app 259 MB because it embeds the **debug** `factkeep` (262,127,632 B); trial desktop binary 9,712,512 B | `tauri/pack.txt` |
| Packed-app tests (`FACTKEEP_APP=… cargo test --release --offline --locked --manifest-path desktop/Cargo.toml`) | **PASS 4/4** in 4.38 s: `nothing_runs_after_quitting`, `a_page_may_call_nothing`, `a_packed_app_shows_the_space_and_stays_signed_in`, `another_address_does_not_open_in_the_window` | `tauri/packed-tests.log` |
| Packed-app speed/memory (`python3 evals/speed/window.py --bin target/debug/factkeep --app … --rounds 3` then `--rounds 1`) | **NOT COMPLETED** — both runs failed at the harness's 6 s wait: `FAILED Error: late: () => link('Page 1')`, with system load 2.5–3.6; the pack embeds the debug server; WebKit cache dirs under `~/Library/Caches/dev.factkeep.trial/WebKit/...` could not be created in this session and launching the bundle from /tmp logged `sandbox_extension_issue_file_to_process failed … Operation not permitted` | `tauri/speed-attempt-1.log`, `tauri/speed-attempt-2.log` |
| Window screenshot (CUA) | **NOT TAKEN** — CUA `getApp` for `Factkeep Trial` timed out waiting for consent; per the computer-use rules not retried and not worked around | — |

Environment: macOS arm64 (Apple M4, 16 GB), 31 Dec 2026; system load 2.5–3.6 during the speed attempts. No changes were made to `desktop/`, the web client, or the root workspace.

### Recorded trial evidence (29 Dec 2026, from `knowledge/changes/open-in-a-window/verification.md` and `design.md`; release build of 0.2.0)

- Packed app: 4/4 after a red 0/4 run; same four checks as re-run above.
- Speed (5 rounds, packed app, 5,000 pages, server inside) vs the design limits: start 533 ms median (512–2,090; limit 1,000), first page 32 ms (100), again 9 ms (32), 1,000-paragraph page 73 ms (150), one letter 9 ms (16), memory after a rest 369 MB (400 — near the limit).
- Soak: 3 minutes, 2 pages/s — 352 pages, slowest 83 ms; memory 372 → 527 MB, not steadily climbing, above 400 MB while working. Two hours of use **NOT RUN**.
- 182 web walks in Safari's engine: 126 passed, 44 **cannot be judged** (screen-reader questions our program cannot read), 12 failed; with slow history writes 133 / 44 / 5.
- Known fault: the WebKit engine refuses the 101st history `replaceState`/`pushState` within 10 s with `SecurityError`; nothing catches it → the page goes blank after ~100 history changes (affects Safari too). Fix is in the web client (`tab-strip.tsx`, `app.tsx`, `heights.ts`) and was not mended in the trial.
- Not run / open: two hours of use, screen-reader behaviour, Electron fallback, older macOS, 120 Hz, Apple-signed app, `cargo xtask verify` including `desktop/` (the 29 Dec run stopped because `web` packages were not installed and the build filled the disk), Windows/Linux, updates, offline copy of pages, signing account.

## Candidate: native SwiftUI shell using the shared Rust core via UniFFI

- Existing base: `mobile/swift/Mvp` — 25 Swift files, 9,600 lines, one UniFFI-linked macOS host binary 32,415,968 B; 14 screens/routes (Today, Inbox, Review, Page, Capture, Settings, Search, Journal, Graph, Members, Trust, Tasks, Task, Edit) + comment/reply/refuse sheets; fixture + live; 26 fixture snapshots, live route smokes.
- Bounded reuse spike at desktop size (`swiftui-spike/`): scratch copy only, no product changes — see `swiftui-spike/spike-note.md`.

## Conclusion

See the evaluation doc: **no concrete win for a native SwiftUI desktop shell in this timebox — keep the Tauri desktop path; GO is conditional on the owner's Part 2 decisions and on fixing the WebKit history fault.** The mobile UniFFI core remains the mobile architecture; it is not a desktop-parity base today.