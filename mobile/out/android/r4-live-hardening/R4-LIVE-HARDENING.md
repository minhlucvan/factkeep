# Android live hardening — round 4 evidence (task-23, 2026-12-31)

**Status: PASS on the emulator for the paths below; NOT a release, physical-device or TLS claim.**
Emulator left running (AVD `fk-api36`, serial `emulator-5554`) in fixture mode at the end.
The lab server was left running on `127.0.0.1:4670` (state noted below).

## Build / artifacts

| Item | Value |
| --- | --- |
| APK | `mobile/out/android/target/app-debug-live.apk` — **25,733,537 bytes**, sha256 `931e3cc5a9124aab8e391219bf64ca58afa1fcf1139f8314f7da2e822430c4e1` |
| History | round 3 live APK 25,836,495 bytes sha256 `699e488a…`; round 2 fixture APK `app-debug-rust.apk` 25,769,789 bytes sha256 `588bbc02…` (kept) |
| Build | `source /tmp/fk-android-toolchain/env-android-rust.sh; cd mobile/android/mvp; /tmp/fk-android-toolchain/gradle/gradle-8.13/bin/gradle :app:assembleDebug :app:testDebugUnitTest --no-daemon` → BUILD SUCCESSFUL |
| JVM tests | **22/22**: `RustCoreTest` 12, `LiveJsonTest` 6, `LiveCallGateTest` 4 (new: one call in flight, stale token after invalidate, old token cannot clear a newer call). XML in `mobile/out/android/test-results/` |
| Instrumented tests | **4/4** `FactkeepUiTest` on `emulator-5554` (`:app:connectedDebugAndroidTest`, fixture mode, unchanged sync path): approve, refuse-cancel, refuse-confirm, capture. XML: `mobile/out/android/test-results/TEST-instrumented-FactkeepUiTest.xml` |
| Fixture smoke | `mobile/mvp/smoke.sh` **PASS — 20 pass, 0 fail, 4 not run, 1 pending** → `fixture-smoke.txt` |
| Repo check | `CARGO_HOME=/tmp/fk-cargo-home cargo xtask check` **exit 0** (all 14; `app/build`, `.gradle`, `.kotlin` removed first; no home paths in evidence) |

## Off-main + in-flight design (what changed)

- `AppViewModel` live paths now use `viewModelScope` + `withContext(Dispatchers.IO)`: `connect()`, all live `onEvent` dispatches (including refresh, approve, refuse-with-reason, later, savePage, openItem, openPage, signOut), `reloadLive()` and live `submitCapture()`. Results are applied back on the main dispatcher.
- `LiveCallGate` (pure Kotlin, unit-tested): `begin()` returns a token only when no live call is in flight (double taps / double-sends are refused); `invalidate()` advances the epoch on Disconnect / clear; `finish(token)` only clears the in-flight flag for a current token, so a late result after Disconnect is dropped. `disconnect()` also cancels `liveJob` and closes the LiveApp (UniFFI keeps an in-flight call's cloned handle alive; its result is ignored).
- UI state: `AppUiState.Content.busy` (live call in flight) and `ConnectForm.connecting`. Connect button shows **Connecting…** and is disabled; the two fields are disabled; Reload shows **Reloading…**; banner/block Retry shows **Retrying…**; Review Approve shows **Approving…**, Refuse / Keep for later are disabled; Capture shows **Saving…** and is disabled; Sign out is disabled. While busy, further live events are ignored by the ViewModel. Disconnect stays enabled and cancels/invalidates the in-flight call.
- Fixture mode stays synchronous and deterministic (the 4 instrumented tests still pass). No keys in state/logs/screenshots; the key is cleared when a connect attempt starts.

## Emulator QA (Android 16 / API 36 arm64-v8a, `emulator-5554`)

| # | Check | Result | Evidence |
| --- | --- | --- | --- |
| 1 | Connect failure — wrong key (`fk_` + zeros) | Typed **signedOut · no_key** error block ("Couldn't connect", core detail, "Check the server address and key, then try again. kind: signedOut · code: no_key"); fixture mode stays (Demo workspace / Not connected / Today 5 waiting) | `03-wrong-key-typed*`, `04-wrong-key-error*` |
| 2 | Connect failure — unreachable `http://127.0.0.1:9` + valid key | Typed **offline · network** ("Connection refused (os error 111)", "You can try again. kind: offline · code: network"); fixture mode stays | `05-unreachable-typed*`, `06-unreachable-error*` |
| 3 | Connect (valid key, default loopback address) — async | Live Today: **Live** chip, "Good morning, Ana", waiting item **How we work here** (by writer), news **Chioggia**, Inbox badge 1 | `07-live-connecting-form*`, `08-live-today-after-connect*` |
| 4 | Live **Approve** (v1) | Review → Approve → Today "Nothing waits for you", no Inbox badge; server `/v1/today` yes/stopped/own **0/0/0**; `review.decision = {act:"approve", version:1, by:"people/ana"}`, standing approved | `09-live-review-before-approve*`, `10-live-after-approve*` + server truth in run log |
| 5 | Seed v2 with agent key (`artifact edit handbook/how-we-work --saw 1 --old … --new …`) + **Reload from server** (async) | Settings Connected + Activity Waiting 1; Inbox "1 waiting", v2 item; `/v1/today` yes 1 | `11-live-settings-after-reload*`, `12-live-inbox-v2*` |
| 6 | Live **Refuse with reason** (v2) | Refuse → **What is wrong?** → reason "The wording is still unclear" → Refuse → Inbox "Nothing waits for you", toast `Refused “How we work here”`; server `/v1/today` 0/0/0; handbook `version 2`, `decision {act:"refuse", version:2, by:"people/ana"}`, standing refused | `13-live-review-v2*`, `14-live-refuse-dialog-v2*`, `15-live-after-refuse-v2*` |
| 7 | Live **Capture** | Capture → title "Round four note", note "First line from the phone." → Save page → live Page: "Not approved", title, body, "Comments" / "No comments yet."; server `/v1/page?key=notes%2Fround-four-note` version 1, standing waiting, markdown "First line from the phone." | `16-live-capture-empty*`, `17-live-capture-filled*`, `18-live-capture-saved-page*` |
| 8 | Offline banner + **Retry** after async change | Server killed → Reload → banner "Live · Offline · showing the last loaded workspace" + Retry; last data kept; Settings Offline + typed `offline · network`; server restarted → Retry → Connected | `19-live-offline-banner-r4*`, `20-live-retry-ok-r4*` |
| 9 | Dark mode while live (`cmd uimode night yes`) | Live state survives the config change; Today / Review / Settings read cleanly in dark; **Live** chip, green Connected, dark surfaces, no unreadable text | `22-dark-settings-live*`, `23-dark-today-live*`, `24-dark-review-live*` |
| 10 | 200% font scale while live (`settings put system font_scale 2.0`) | Today day cell grows (no clipped numbers); Review stacks **Approve** full-width over Keep for later / Refuse; Settings rows stack label above value; no clipping observed | `25-font200-today-live*`, `26-font200-review-live*`, `27-font200-settings-live*` |
| 11 | Rotation while live (landscape) | Live state survives; Settings, Today, Review usable in landscape (content scrolls; action bar above tab bar) | `28-rotation-live-settings*`, `29-rotation-live-today*`, `30-rotation-live-review*` |
| 12 | Reset + final state | `font_scale 1.0`, night no, `user_rotation 0`; Disconnect → fixture Today "Good morning, Me", 5 waiting, no Live chip; Settings shows Demo workspace / Not connected / Live server form; app pid alive, **0** `FATAL EXCEPTION`/`AndroidRuntime` lines in `logcat-r4.txt` | `31-final-fixture-today*`, `32-final-fixture-settings*`, `logcat-r4.txt` |

## Server state when the run ended (left running on `127.0.0.1:4670`)

- `/v1/today`: yes/stopped/own **1/0/0** — `handbook/how-we-work` **v3** waiting (seeded for visual QA, not decided).
- `handbook/how-we-work`: version 3, standing waiting; previous decision `{act:"refuse", version:2, by:"people/ana"}`.
- `notes/round-four-note`: version 1, standing waiting, text "First line from the phone." — the live Capture note.
- Device is back in fixture mode (the lab server's data survives; the app caches nothing).

## Not shown / not claimed

- HTTPS/TLS (only loopback HTTP via `adb reverse`), physical device, release/R8, store, performance, iOS.
- Transient busy labels (`Connecting…`, `Reloading…`, `Retrying…`, `Approving…`, `Saving…`) are implemented + disabled in code and guarded by `LiveCallGateTest`, but were not captured as screenshots because loopback calls/refusals complete in milliseconds; a slow-network capture is still NOT RUN.
- TalkBack/focus order (including the new disabled/busy states), live + TalkBack, live capture at 200% font scale, live 200% dark combination, live rotation of Capture/dialogs: NOT RUN.
- Live Sign out / signed-out block was verified in round 3 (async path changed; Sign out is now disabled while busy; not re-walked here).
- Behaviour while a live call is in flight: navigation events (tabs, rows, back) are ignored by the ViewModel until the call finishes; documented debt for real slow networks (queue/optimistic navigation not implemented).
- Human review remains PENDING.
