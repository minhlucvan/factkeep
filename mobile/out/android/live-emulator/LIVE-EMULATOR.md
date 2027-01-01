# Android live-server mode — emulator evidence (task-22, 2026-12-31)

**Status: PASS on the emulator for the fixture + live paths below; NOT a release or device claim.**
Emulator left running (AVD `fk-api36`, serial `emulator-5554`). The lab server was left running on
`127.0.0.1:4670` after this run.

## Build / artifact

| Item | Value |
| --- | --- |
| APK | `mobile/out/android/target/app-debug-live.apk` — **25,836,495 bytes**, sha256 `699e488ad0a97b1fbed8d11f69c426911a0a16a8e79eb874c223a08b30d7eae4` |
| Kept fixture APK | `mobile/out/android/target/app-debug-rust.apk` (round 2, kept) |
| Package | `dev.factkeep.mobile.mvp`, versionName `0.1.0-mvp`, minSdk 26, targetSdk 36, arm64-v8a |
| Permissions | `android.permission.INTERNET` (live mode); cleartext allowed only for `127.0.0.1` / `localhost` via `res/xml/network_security_config.xml`; everything else HTTPS-only |
| Engine | Fixture: `RustCore` → UniFFI `AppHandle`. Live: `LiveEngine` → UniFFI `LiveApp` (same `.so`, no Kotlin state machine) |
| Build | `source /tmp/fk-android-toolchain/env-android-rust.sh; cd mobile/android/mvp; /tmp/fk-android-toolchain/gradle/gradle-8.13/bin/gradle :app:assembleDebug :app:testDebugUnitTest --no-daemon` → BUILD SUCCESSFUL |
| JVM tests | `RustCoreTest` 12/12, `LiveJsonTest` 6/6 (0 failures/errors/skipped); XML in `mobile/out/android/test-results/` |

## Lab setup used

```sh
# host: seeded lab server (1 handbook version waiting, 1 news page Chioggia)
mobile/live/serve.sh --dir /tmp/fk-android-live --port 4670
# emulator: host loopback -> device loopback
adb -s emulator-5554 reverse tcp:4670 tcp:4670
# install + launch
adb -s emulator-5554 install -r mobile/out/android/target/app-debug-live.apk
adb -s emulator-5554 shell am start -n dev.factkeep.mobile.mvp/.MainActivity
```

The person key was read from `/tmp/fk-android-live/person.key`, typed into the password field with
`adb shell input text` (never echoed), and never written to the repo, README, logs or screenshots.
The app clears the key field after each attempt; the key lives only inside the Rust `LiveApp`.

## Verified on the emulator (Android 16 / API 36, arm64-v8a)

| Step | Result | Evidence |
| --- | --- | --- |
| Fixture mode default | Today: "Good morning, Me", 5 waiting, no Live chip; Settings has Demo workspace + Live server form | `01-fixture-today*`, `02-fixture-settings*`, `17-final-fixture-settings.png` |
| Connect form | Server address prefilled `http://127.0.0.1:4670`; key field masked; Connect disabled until both filled | `02-fixture-settings-ui.xml`, `03-key-entered.png` |
| Live connect | Today shows **Live** chip, "Good morning, Ana", real waiting item **How we work here** (kind Rule, by writer), news **Chioggia**, Inbox badge 1 | `04-live-after-connect*` |
| Live Review | Full server item: Rule/Waits chips, by writer · 3 min ago, body paragraphs, Version v1 (new), Waiting since 3 min ago; Keep for later / Refuse / Approve | `05-live-review*` |
| Refuse requires a reason | Refuse opens **What is wrong?** with helper "A reason is required before the refusal is sent." and disabled Refuse; after typing, helper "The reason is sent with your refusal." | `06-live-refuse-reason*`, `07-live-refuse-typed*` |
| Refuse with reason | Today: "Nothing waits for you", Inbox badge gone, toast `Refused “How we work here”` | `08-live-after-refuse*` |
| Server truth | `GET /v1/today` → yes/stopped/own totals **0/0/0**; `GET /v1/page?key=handbook%2Fhow-we-work` → `review.decision` = `{act:"refuse", version:1, by:"people/ana"}` | curl output in this file's run log (not committed with key) |
| Live Page | Chioggia news row opens the server page: "Not approved", title, writer · updated, body, "Comments" + "No comments yet." | `09-live-page-chioggia*` |
| Live Settings | **Live server** + Connected; Workspace larkmoor, User Ana, Server `http://127.0.0.1:4670`, Role manage, Last sync 06:55; Reload from server; Disconnect and use demo; Session Sign out; Activity 0 waiting / 1 news / 2 pages / 0 approved / 1 refused | `10-live-settings*` |
| Offline failure | Server killed → Reload → banner "Live · Offline · showing the last loaded workspace" + Retry; last data kept; Settings shows Offline + typed error `kind offline · code network`, retryable | `11-live-offline-banner*` |
| Retry | Server restarted → Retry → Connected again, data updated | `12-live-retry-ok*` |
| Signed out | Settings → Sign out → blocking "You're signed out" screen, no tab bar, no workspace data, "Back to demo" | `13-live-signed-out*` |
| Back to demo | "Back to demo" → fixture Today "Good morning, Me", 5 waiting, no Live chip | `14-back-to-demo*` |
| 200% font scale (A-01 / A-02) | Day cells min-height grew to ~72 dp with no clipped numbers; Settings rows stack label/value/chip (no "Worksp/ace"); font_scale reset to 1.0 after | `15-font200-today*`, `16-font200-settings*` |
| Final APK re-check | `699e488a…` installed; fixture Today; connect via Settings → Live Today "Good morning, Ana" (server already at 0 waiting) + Chioggia news; app pid alive, 0 FATAL/AndroidRuntime errors in `logcat-final-live.txt` | `17-final-*`, `18-final-live-today*`, `logcat-final-live.txt` |

## Fixture gates / repo checks (after the change)

- `mobile/mvp/smoke.sh`: **PASS** — 20 pass, 0 fail, 4 not run, 1 pending (human review) → `fixture-smoke.txt`.
- `CARGO_HOME=/tmp/fk-cargo-home cargo xtask check`: **all checks ok** (exit 0) after removing
  `mobile/android/mvp/{app/build,.gradle,.kotlin}`; the smoke log was sanitized so no home path is stored.
- The fixture-only-clean gate allows loopback lab URLs only; app source contains no remote URL and no
  network API in UI code (the Rust core does all HTTP).

## Not shown / not claimed

- HTTPS/TLS against a real server (only loopback HTTP was exercised), real device, release/R8, store.
- TalkBack/focus order with the new connect form/live surfaces; live + dark mode or live + 200% font
  scale; rotation while live; live Capture (savePage) and live Approve were not re-run here (the server
  had 0 waiting after the refusal); only Refuse-with-reason was exercised end-to-end in live mode.
- The bad-key / bad-address typed connect error was not captured on the emulator (the code path maps
  `FkException.Live` into kind/code/detail and is covered by unit-level types only; the offline banner
  and signed-out block were exercised). Human review remains PENDING.
