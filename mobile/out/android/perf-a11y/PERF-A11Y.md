# Android performance + accessibility + release evidence — round 5 (task-27, 2026-12-31)

**Scope:** measured on the headless **Android 16 / API 36 arm64-v8a** emulator `fk-api36`
(`emulator-5554`), **debug APK** unless stated. This is **emulator + debug-build evidence**, not a
physical-device, release-performance or TalkBack claim. No Rust/.so was rebuilt (`scripts/build-rust.sh`
not run); the existing `app/target/jniLibs` libraries were used.

## Environment / artifacts

| Item | Value |
| --- | --- |
| Host | macOS arm64, Temurin JDK 21, Gradle 8.13, Android SDK 36; toolchain under `/tmp/fk-android-toolchain` |
| Emulator | AVD `fk-api36`, Android 16 / API 36, arm64-v8a, 1080×2400, **density 420 (2.625 px/dp → 48 dp = 126 px)**, headless, SwiftShader software GPU |
| Debug APK (measured build, pre-comments) | `app-debug-live.apk` — **25,821,854 bytes**, sha256 `1fd7210093f00edf5ed2f593121dfb6b4cb96af179699abff29931f8e736a141` |
| Release APK (measured build, pre-comments R8 demo) | `app-release-r8.apk` — **14,905,236 bytes**, sha256 `6285d986621484fb642167c6fa62000d6d01dd8353503092e06140a83180ec41` |
| **Final APKs after the round-11 trust rebuild (31 Dec, 09:55)** | Debug `app-debug-live.apk` **27,027,873 bytes**, sha256 `c745a2667d90f24049324dcc524e6748281f9b677de65de1884e3e979d467626`; release R8 `app-release-r8.apk` **16,117,652 bytes**, sha256 `c2d1c237db5a450529b34e8d49888a181ffbdc67d9a7520de2fff494f2ced556`. Lead re-ran JVM **75/75** + instrumented UI **4/4**; installed APK hash matched; live Trust walk on the emulator with server truth (0 FATAL). No perf numbers were re-measured on this build — the tables below remain the pre-comments debug-build measurements. |
| **Final APKs after the round-17 devices/sign-in rebuild (31 Dec, 12:44)** | Debug `app-debug-live.apk` **28,067,678 bytes**, sha256 `2b523226682df7e84919ab4e291cec509b332f1d8c60b4632d0a896dcd323bda`; R8 release `app-release-r8.apk` **17,035,156 bytes**, sha256 `b95438fdc56bb87dca69fcede9679a7d8f8d82161fc7951357f2a48f9b8c2655`; Gradle debug + release + `testDebugUnitTest` + `connectedDebugAndroidTest` all pass; JVM **128/128**, UI **4/4**. |
| **Final APKs after the round-18 design rebuild + follow-up (31 Dec, 19:31)** | Debug `app-debug-live.apk` **28,445,573 bytes**, sha256 `3899bf0e82852b8d0dcd56185fe67bf272c8d8cb10c4264d9493396f1a67adb7`; R8 release `app-release-r8.apk` **17,100,692 bytes**, sha256 `d55e70e171dc945497e7f58a141527b05c9e5ae72d869eb9a0801560bf5437c0`; Gradle debug + release + `testDebugUnitTest` + `connectedDebugAndroidTest` all pass; JVM **128/128**, UI **4/4**; round-18 design pass + follow-up walk (cards/tools strip/Devices/Settings, dark, 200%, signed-out, ended key, empty Inbox) in `mobile/out/android/r18-design/`. Earlier round-18 builds: first 28,313,451 B `efa10063…` / 17,084,308 B `118cfca6…`; follow-up intermediate 28,444,364 B `9b888141…` / 17,084,308 B `4018f17a…`. No perf numbers were re-measured on this build — the tables below remain the pre-comments debug-build measurements. |
| **Final APKs after the round-19 design-system rebuild (31 Dec, 20:24)** | Debug `app-debug-live.apk` **28,329,709 bytes**, sha256 `bf7507da4499f54585c1624d432182bc0fc0da1e25ae50c746140cab4b8ad193`; R8 release `app-release-r8.apk` **17,100,692 bytes**, sha256 `6d7f7aab6e187aeb7c7a74819e4cc0e9d982f7d6eb41450d0b4c1385de0138`; Gradle debug + release + `testDebugUnitTest` + `connectedDebugAndroidTest` all pass; JVM **132/132** (incl. ThemeTokensTest 4), UI **4/4**; theme now generated from tokens.json (zero visual change: Today/Settings 0 differing pixels vs r18); debug-only Design Gallery captured (68 PNG + 68 XML) in `mobile/out/design-system/android/`; earlier r19 build 28,335,179 B `c6e2a7fd…` / 17,100,692 B `37b2e6fe…`. No perf numbers were re-measured on this build — the tables below remain the pre-comments debug-build measurements. |
| **Final APKs after the round-20 UiTree walking-skeleton rebuild (31 Dec, 20:39)** | Debug `app-debug-live.apk` **29,136,289 bytes**, sha256 `b8ade45e6c634f34645362db8dd5f3dc8846022d034b8de5a460bad8414b8216`; R8 release `app-release-r8.apk` **17,805,204 bytes**, sha256 `eff0fc12cffd5acdf8e7f8e2df05880a502f3374eece3cdb28c3e48ea21b0f63`; Gradle debug + release + `testDebugUnitTest` + `connectedDebugAndroidTest` all pass; JVM **142/142**, UI **4/4**; round-19 snapshots re-checked **97/97** (baseline untouched); round-20 walk: debug-only `--ez ui_tree true` renders Today + Devices from the Rust UiTree (legacy vs tree parity: Today fixture 0 differing pixels above the fold, live Today bounds identical, Devices except the golden's missing Reload; listener -> refreshAsync wake proven in logcat), fresh lab 4882; 0 FATAL; evidence in `mobile/out/architecture/r20/android/`. No perf numbers were re-measured on this build — the tables below remain the debug-build measurements. |
| **Final APKs after the round-21 web-app-mode rebuild (31 Dec, 21:26)** | Debug `app-debug-live.apk` **29,304,033 bytes**, sha256 `65b11a8b6a6fcab1172f02a79e0ed90ee936de95d399ba26e899418d48edaa4f`; R8 release `app-release-r8.apk` **17,851,336 bytes**, sha256 `131af71edb4a2de1ef8cdb1949f1747cd49bfcb27442d9672100061d8e7c1606`; Gradle debug + release + `testDebugUnitTest` + `connectedDebugAndroidTest` all pass; JVM **154/154**, UI **4/4**; snapshots **97/97** (baseline untouched); round-21 walk: the live workspace opens the current web app in a WebView (native POST /sign-in + cookie, auto sign-in, Tiptap editor text edited, Find, review, dark Today, shell menu, Native screens round-trip, sign-out, WebView sign-in page, cookie-only relaunch, server-down error + Retry recovery), fresh lab 4882, 0 FATAL; evidence in `mobile/out/android/r21-web/` (46 files). No perf numbers were re-measured on this build — the tables below remain the earlier debug-build measurements. |
| **Final APKs after the round-22 web-shell adapters rebuild (31 Dec, 21:49)** | Debug `app-debug-live.apk` **29,026,979 bytes**, sha256 `e9182db67d4cc6c9df8f1837362d58f4e8cffd80b1018ec56f9a2a15d5d8062a`; R8 release `app-release-r8.apk` **17,851,476 bytes**, sha256 `11663ab41c14361d1ccbf5ce6a9b375ea14bd87b570f3ffb864b1cd033727eec`; Gradle debug + release + `testDebugUnitTest` + `connectedDebugAndroidTest` all pass; JVM **168/168** (29 classes), UI **4/4**; snapshots **97/97** (baseline untouched); round-22 walk: `factkeep://` deep links (warm/cold/native/fixture), session-expiry auto re-auth (intended path + Reload), cookie-only no-key sign-in page, refused re-auth no-loop, Tiptap autosave + server truth (v1→v2) and merge on concurrent edit (no conflict banner reached); fresh lab 4882; 0 FATAL; evidence in `mobile/out/android/r22-adapters/` (70 files). No perf numbers were re-measured on this build — the tables below remain the earlier debug-build measurements. |
| **Final APKs after the round-23 share-target rebuild (31 Dec, 22:22)** | Debug `app-debug-live.apk` **29,043,443 bytes**, sha256 `116a3e93925f0405d759c841dfb5a5f77ac65cc99f273112b02d4b3adb518dac`; R8 release `app-release-r8.apk` **17,851,564 bytes**, sha256 `524c0139a2e4386b1b13cd2b9cb58e3ce874ec2e7b278cb944e2bfd3df2a0c8c`; Gradle debug + release + `testDebugUnitTest` + `connectedDebugAndroidTest` all pass; JVM **178/178** (30 classes), UI **4/4**; snapshots **97/97** (baseline untouched); round-23 walk: `ACTION_SEND` text/plain → web `/new?text=` capture (signed-in, multi-line + subject, cold, native, signed-out, fixture, blank), server truth (6 pages via CLI + `/api/page` + `/v1/pages`), rotation/Reload no duplicate, re-share new page; fresh lab 4882; 0 FATAL; evidence in `mobile/out/android/r23-share/` (68 files incl. NOTES). Release signing is the fallback debug-key dry run (no `keystore.properties`); wrapper jar/scripts committed (R22). No perf numbers were re-measured on this build — the tables below remain the earlier debug-build measurements. |
| **Final APKs after the round-14 page-editor rebuild (31 Dec, 11:32)** | Debug `app-debug-live.apk` **28,037,378 bytes**, sha256 `e61e12a4b37f6cf43b28a384defc2937be3d62fbbff4241cf9e6475c7b8bbf46`; R8 release `app-release-r8.apk` **16,871,316 bytes**, sha256 `9a05d4794d6974c398459c91085af61d0e327cb5d2532458dff55253f3ecfe82`; Gradle debug + release + `testDebugUnitTest` + `connectedDebugAndroidTest` all pass; JVM **111/111**, UI **4/4**. |
| **Final APKs after the round-13 tasks rebuild (31 Dec, 11:01)** | Debug `app-debug-live.apk` **27,765,153 bytes**, sha256 `0b89daf01817f12ce43e43043d92e6980d16667e06b4afc98986399ff9786bc7`; R8 release `app-release-r8.apk` **16,822,164 bytes**, sha256 `5e1026fe9e776a2283c58bffbad95f9f13ff59090bcec0a0186c46cd86186e5c`; Gradle debug + release + `testDebugUnitTest` + `connectedDebugAndroidTest` all pass; JVM **99/99**, UI **4/4**. |
| **Final APKs after the round-12 page-history rebuild (31 Dec, 10:35)** | Debug `app-debug-live.apk` **27,158,945 bytes**, sha256 `0348670dfd74b0eb168716dc98c3219fcffbc40bbd615c4bb82f2400fa9f36c1`; R8 release `app-release-r8.apk` **16,248,724 bytes**, sha256 `d7288364ec818828f508ad0f908615d1c34349848a96bf41d15ebe79e09ef444`; Gradle debug + release + `testDebugUnitTest` + `connectedDebugAndroidTest` all pass after the core freshness fix. |
| **Round-10 members rebuild APKs (31 Dec, 09:34)** | Debug `app-debug-live.apk` **26,732,961 bytes**, sha256 `ecd1e9d53f64a2a3796addeb12bae61822578eb744f14b6c98fe1550de3ba768`; release R8 `app-release-r8.apk` **15,839,124 bytes**, sha256 `5811ff0b6693659984c33af38dd4f752bbea438baa53d549d078401c9a4ca730`. Lead re-ran JVM **64/64** + instrumented UI **4/4**; installed APK hash matched; live Members walk on the emulator with server truth (0 FATAL). No perf numbers were re-measured on this build — the tables below remain the pre-comments debug-build measurements. |
| **Round-9 graph rebuild APKs (31 Dec, 09:13)** | Debug `app-debug-live.apk` **26,487,201 bytes**, sha256 `28f2c8e2b0da4a26e21ce99d510dbac64d8ffd1237bac49e7c8871853f3723d9`; release R8 `app-release-r8.apk` **15,593,364 bytes**, sha256 `81f029165be33108c23cd86e7d36c1f27c474601a65d306d096b687e3da0d5fb`. Lead re-ran JVM **54/54** + instrumented UI **4/4**; installed APK hash matched; live Graph walk on the emulator with server truth (0 FATAL). No perf numbers were re-measured on this build — the tables below remain the pre-comments debug-build measurements. |
| **Round-8 journal rebuild APKs (31 Dec, 08:51)** | Debug `app-debug-live.apk` **26,290,593 bytes**, sha256 `4a31341035b573c9eb082a304040c512f8405e418bdc1641f72a10019a9ae506`; release R8 `app-release-r8.apk` **15,413,140 bytes**, sha256 `9138fe2d2c367917f1ea68ee9c6cf85b5a89b9fd15d06d63cbf84d5370daacf9`. Lead re-ran JVM **43/43** + instrumented UI **4/4**; installed APK hash matched; live Journal walk on the emulator with server truth (0 FATAL). No perf numbers were re-measured on this build — the tables below remain the pre-comments debug-build measurements. |
| **Round-7 search rebuild APKs (31 Dec, 08:25)** | Debug `app-debug-live.apk` **26,061,217 bytes**, sha256 `3963a8f3ab622c2761107a24f9ae802ad8cf09379cf528ddda8211108a343764`; release R8 `app-release-r8.apk` **15,200,148 bytes**, sha256 `ac775df5bc67886a928c3b0052dbe77d714e1dae3328b8e4d5208d2ab5381fea`. Lead re-ran JVM **35/35** + instrumented UI **4/4**; installed APK hash matched; live Search walk on the emulator with server truth (0 FATAL). No perf numbers were re-measured on this build — the tables below remain the pre-comments debug-build measurements. |
| **Round-6 thread-actions rebuild APKs (31 Dec, 08:00)** | Debug `app-debug-live.apk` **25,930,145 bytes**, sha256 `62a5f1dc0d1c946be62b0a09ebec4afafd6661f6956e38a41f417ff3bdfbe86a`; release R8 `app-release-r8.apk` **15,085,460 bytes**, sha256 `b3161b85daeceaa040f1010f9045434b0173bf5c2e05e51eb8f41516d436c46d`. Lead re-ran JVM **26/26** + instrumented UI **4/4**; installed APK hash matched; live thread actions walked on the emulator with server truth. No perf numbers were re-measured on this build — the tables below remain the pre-comments debug-build measurements. |
| **Round-5 rebuild APKs (lead, 07:44)** | Debug `app-debug-live.apk` **25,815,457 bytes**, sha256 `8ff700ad128646bf13b6bbcbaf0b622edac920613c617fbb6c2662681639a6cc`; release R8 `app-release-r8.apk` **14,987,156 bytes**, sha256 `138d8e4c544b2f92616a267a725c2c41dfdb16f0352b7ea2e376fda9747b91f3`. Same Kotlin + new `.so` (page comments). Re-checked on the emulator: JVM 22/22, UI 4/4, live connect + live Page with **Comments (3)** (`mobile/out/android/r5-live-comments/`), installed APK hash `8ff700ad…`. Cold-start re-measure on the final debug APK: 908, 912, 909, 945, 947 ms → min 908 / median 912 / max 947 (5 runs; emulator noise vs the 813–882 table below — not a regression claim). The other tables in this file were measured on the pre-comments APK; no Rust/.so change affects the Kotlin a11y audit. |
| History | round-4 APK 25,733,537 B `931e3cc5…`; round-3 APK 25,836,495 B `699e488a…`; round-2 fixture APK `app-debug-rust.apk` 25,769,789 B `588bbc02…` |
| Lab server | `127.0.0.1:4690` (left running), `adb reverse tcp:4690 tcp:4690`, key `/tmp/fk-r5-live/person.key` (never copied/logged) |
| Tests (final debug build) | JVM **22/22** (`RustCoreTest` 12, `LiveJsonTest` 6, `LiveCallGateTest` 4); instrumented Compose `FactkeepUiTest` **4/4**; fixture `smoke.sh` **20 pass / 0 fail / 4 not run / 1 pending**; `cargo xtask check` all 14 |
| **Round-12 re-run (fresh lab 4775)** | JVM **83/83** (17 XMLs), instrumented Compose **4/4**; debug APK `0348670d…` installed and walked by the lead (History (1) → person edit → Search reopen v2 + History (2); 0 FATAL). Startup/perf numbers were not re-measured for History. |
| **Round-13 re-run (fresh lab 4812)** | JVM **99/99** (20 XMLs), instrumented Compose **4/4**; debug APK `0b89daf0…` installed by the lead and walked (Today `All tasks` → Tasks 3 groups → detail → Back → Today; 0 FATAL). Startup/perf numbers were not re-measured for Tasks. |
| **Round-14 re-run (fresh lab 4845)** | JVM **111/111** (22 XMLs), instrumented Compose **4/4**; debug APK `e61e12a4…` installed by the lead and walked (live Page `Edit page` → editor → body replaced → Save → page + History (2) current → re-edit → Back; 0 FATAL). Startup/perf numbers were not re-measured for the editor. |
| **Round-17 re-run (fresh lab 4875)** | JVM **128/128** (25 XMLs), instrumented Compose **4/4**; debug APK `2b523226…` installed by the lead and walked: connect once → force-stop + relaunch **auto sign-in** (Keystore-saved) → Settings → Devices & keys → End writer (writer key 401) → Sign out on this device → relaunch fixture; 0 FATAL. Startup/perf numbers were not re-measured for Devices/saved sign-in. |
| Code change | `FkTextField` label association (a11y, see below); release build block + `proguard-rules.pro` (R8 demo). No product-state/logic change. |

## 1. Startup (debug APK, 5 cold / 3 warm)

Method: `adb shell am force-stop dev.factkeep.mobile.mvp; adb shell am start -W -n dev.factkeep.mobile.mvp/.MainActivity`
(cold, 5 runs); warm: HOME then `am start -W` (3 runs). Raw: `raw/startup-cold.txt`, `raw/startup-warm.txt`.

| Metric (ms) | runs | min | median | max |
| --- | --- | --- | --- | --- |
| Cold `TotalTime` | 882, 879, 843, 833, 813 | **813** | **843** | **882** |
| Cold `WaitTime` | 884, 880, 844, 834, 813 | 813 | 844 | 884 |
| Warm (HOT) `TotalTime` | 35, 54, 88 | **35** | **54** | **88** |
| Warm (HOT) `WaitTime` | 36, 55, 93 | 36 | 55 | 93 |

Post-comments rebuild note: the final debug APK (above) was cold-started 5 times: 908, 912, 909, 945,
947 ms (median 912) — the table's 813–882 ms was the pre-comments build; treat the range as emulator
noise for a debug build, not as a regression finding.

Caveats: debug build (no AOT/R8, debuggable), headless emulator on SwiftShader; the process is not
killed for warm starts (HOT, activity recreated/foregrounded), and the fixture is in-memory; not
comparable with the web baseline or a release device number. Release R8 APK cold starts (2 runs,
same method): **463 ms / 312 ms** — an observation only (n=2, different build, not a controlled
comparison).

## 2. Memory (`dumpsys meminfo dev.factkeep.mobile.mvp`)

Raw: `raw/meminfo.txt` (App Summary `TOTAL PSS` / `TOTAL RSS`).

| State | TOTAL PSS | TOTAL RSS |
| --- | --- | --- |
| Today idle (fixture, after warm start) | **76,837 KB** (~75.0 MiB) | 201,332 KB (~196.6 MiB) |
| Review (Chioggia open) | 76,695 KB | 202,692 KB |
| Page (Chioggia open) | 79,335 KB | 205,632 KB |

Caveats: PSS/RSS include the Compose runtime + JNA + the Rust core (~4.6 MB .so mapped), ART
baseline, and the debug build; one snapshot per screen, not a leak/soak test. Review/Page deltas are
small (+0 / +2.5 MB PSS over idle); no conclusion about leaks or device memory is drawn.

## 3. Frame stats (`dumpsys gfxinfo dev.factkeep.mobile.mvp`)

Method: `dumpsys gfxinfo <pkg> reset` → scripted walk of ~12 interactions (Today day select → Inbox
→ Review → Refuse dialog open/Cancel → Back → Today → Settings → Capture → Today + two scrolls)
via `input tap`/uiautomator-driven taps, 1–2 s apart → `dumpsys gfxinfo <pkg>`. Raw:
`raw/gfxinfo.txt`.

| Metric | Value |
| --- | --- |
| Total frames rendered | **509** |
| Janky frames | **80 (15.72%)** |
| Janky frames (legacy) | 225 (44.20%) |
| 50th percentile | **23 ms** |
| 90th percentile | 46 ms |
| 95th percentile | 48 ms |
| 99th percentile | 61 ms |
| Missed vsync / slow UI thread / slow draw / deadline missed | 9 / 31 / 71 / 80 |

Caveats: **headless emulator with SwiftShader software GPU and a debug (non-minified) build**;
`gfxinfo` on an emulator is a regression signal at best, not device frame performance. The walk
includes navigation pushes, dialog open/close and scrolls; jank percentages are expected to be much
higher than on hardware. **No physical-device frame, jank, cold-start, memory or battery claim is
made.** Baseline profiles / Macrobenchmark were not run.

## 4. APK size breakdown (compressed entry bytes, python zipfile)

| APK | total | lib (native) | dex | other (arsc/manifest) | res | assets |
| --- | --- | --- | --- | --- | --- | --- |
| Debug `app-debug-live.apk` | 25,821,854 B | 12.92 MiB | **11.00 MiB** | 0.47 MiB | 0.01 MiB | <0.01 MiB |
| Release R8 `app-release-r8.apk` | **14,905,236 B** (−42.3%) | 12.92 MiB | **1.04 MiB** | 0.11 MiB | <0.01 MiB | 0.01 MiB |

Native libs are 3 × `libfactkeep_mobile_uniffi.so` (x86_64 5.21 MB, arm64-v8a 4.63 MB, armeabi-v7a
2.71 MB uncompressed) + JNA `libjnidispatch.so` for several ABIs — unchanged by R8. R8 shrinks dex
from 11.0 MiB to 1.04 MiB.

## 5. Release / R8

**What was done** (in `app/build.gradle.kts` + `app/proguard-rules.pro`, kept in the repo):
`release { isMinifyEnabled = true; isShrinkResources = true; signingConfig = signingConfigs.getByName("debug") }`
plus keep rules for the UniFFI-generated Kotlin and JNA:
`-keep class uniffi.factkeep_mobile_uniffi.**`, `-keep class com.sun.jna.**`,
`-keepclassmembers class * extends com.sun.jna.Structure`, Library/Callback implementors, annotation
attributes, and `-dontwarn` for desktop-only JNA references.

**Result: PASS (demo release, debug-key signed).**
- `:app:assembleRelease` → **BUILD SUCCESSFUL** (1m 05s, R8 task ran; only a sandbox warning about
  `~/.android/analytics.settings` being unwritable, no missing-class/R8 failure).
- Output `app-release.apk` = **14,905,236 bytes**, sha256 `6285d986…`; `apksigner verify`: **Verifies**
  (APK Signature Scheme v2, debug key — same key as debug, so it installs over the debug app).
- Installed on the emulator and launched: **fixture Today works** ("Good morning, Me", 5 waiting —
  proves JNA + UniFFI dynamic proxy + RustBuffer survived R8); connected live to
  `http://127.0.0.1:4690`: **live Today works** (Live chip, "Good morning, Ana", 1 waiting, Chioggia);
  **0 app FATAL/AndroidRuntime** lines in `raw/logcat-release.txt`; screenshots/XML
  `raw/release-fixture-today.*`, `raw/release-live-today.*`; cold starts 463/312 ms (`raw/release-startup.txt`).
- Debug build was rebuilt afterwards and **22 JVM + 4 instrumented tests still pass**; debug APK
  restored on the emulator (final state: debug `1fd72100`, fixture Today).

**Not claimed / blockers:** this release is **not store-ready** — it is signed with the **debug**
key, `isMinifyEnabled` keep rules are minimal (only verified by fixture + live read Today; live
write flows on the R8 build were not re-walked), no real release signing config, no app bundle, no
baseline profiles, no post-R8 crash/ANR soak. If a real release key is added, change
`signingConfig` and re-run the full live walk.

## 6. Accessibility audit (real UI XMLs, final debug APK)

Method: fresh `uiautomator dump` XMLs — 8 fixture states (Today, Inbox, Review, Refuse dialog, Page,
Capture, Settings, toast) and 4 live states (Today, Review, Refuse dialog, Settings) → 12 XMLs in
`raw/a11y-*.xml`; scripted audit (`raw/a11y-audit.txt`). TalkBack status checked:

```sh
adb shell settings get secure enabled_accessibility_services   # null
adb shell settings get secure accessibility_enabled            # 0
adb shell pm list packages | grep -i -E 'talkback|accessibility'
# only com.android.systemui.accessibility.accessibilitymenu
```

**TalkBack is not installed and no accessibility service is enabled → TalkBack speech, focus order
and real screen-reader behaviour are NOT RUN; no claim is made.**

### 6.1 Labels
- **73 non-field clickable nodes across the 12 dumps → 0 unlabelled** (each has text in its subtree
  or a contentDescription): tabs "Today"/"Inbox, N waiting"/"Capture"/"Settings" (selected state
  exposed: selected=true), day cells full date + checked state, waiting rows composite label,
  Back "Back", action buttons via their text, toast label "Approved “…”", dialog buttons via text.
- **Text fields (found gap):** before the fix every `EditText` had `content-desc=""` and the visible
  label above was only a separate TextView. **Fix applied** in `FkTextField`:
  `.semantics(mergeDescendants = true) { contentDescription = label }`. After the fix, uiautomator
  shows a labelled semantics node with the **same bounds** as each field: "Title", "Note" (Capture),
  "Server address", "Key" (Settings), "What is wrong" (live Refuse dialog). **Honest residual:** the
  raw `EditText` node itself still reports `content-desc=""` in uiautomator; because TalkBack is not
  installed, whether the label is spoken with the field is **NOT VERIFIED**. A full fix would use a
  Material label slot or a custom BasicTextField decoration with merged semantics; not claimed as done.

### 6.2 Touch targets (bounds px ÷ 2.625 → dp; 48 dp = 126 px)
- All non-field clickables **≥ 48 dp** except one: the **8th day cell** ("Wednesday 6 January") is
  clipped by the horizontal day strip at the screen edge — visible `74×152 px = 28.2×57.9 dp`,
  full cell 126 px = 48 dp wide when scrolled into view. The strip scrolls horizontally by design
  (8 × 48 dp does not fit 354 dp); recorded, not treated as a target-size defect.
- Measured examples: Back 48×48 dp; tab items 103×58 dp; Review action buttons ≥ 48 dp tall;
  Refuse-dialog buttons ≥ 48 dp; toast dismiss target 61.7 dp tall; text fields 56 dp tall.
- See `raw/a11y-audit.txt`.

### 6.3 Focus / keyboard / IME (emulator, hardware key events)
- **Capture:** typing in Title then `input keyevent 66` (ENTER → IME Next) moved focus to Note
  (`focused=true` on the second EditText) — PASS (`raw/kbd-capture-enter.xml`). `input keyevent 61`
  (TAB) inside the multiline Note inserted a tab character (`text='\t'`) rather than moving focus —
  expected for a multiline editor, so TAB is not a traversal key there.
- **Refuse dialog:** `input keyevent 4` (BACK) dismissed the dialog without deciding
  (`raw/kbd-dialog-back.xml` shows the Inbox root, dialog absent). Reason typing + enabled Refuse
  confirmed in round 4.
- **Hardware TAB focus traversal across Compose buttons/day cells:** `uiautomator` exposes **no**
  `focused=true` node for non-text Compose controls after TAB (`raw/kbd-today-tab.xml`), and TalkBack
  is not installed, so focus order/visible focus ring could not be verified. **NOT RUN / NOT VERIFIED.**
- IME on-screen keyboard, IME Next/Done, tab-order, Escape and D-pad were not exercised beyond the
  key events above; no on-device keyboard/IME claim.

### 6.4 Contrast (WCAG 2.1 formula from actual `FkLightPalette`/`FkDarkPalette` tokens)
Raw: `raw/contrast.txt`. Light/dark:

| Pair | Light | Dark | Verdict |
| --- | --- | --- | --- |
| ink on bg (body) | 16.06 | 14.11 | PASS (AAA) |
| soft on bg (secondary text) | 5.30 | 6.19 | PASS |
| soft on side | 4.95 | 5.74 | PASS |
| soft on hover | 4.58 | 5.12 | PASS |
| act on bg (links/selected tab) | 6.09 | 7.90 | PASS |
| on on act (primary button) | 6.09 | 7.43 | PASS |
| ink on sel (selected day) | 13.07 | 9.58 | PASS |
| act on sel | 4.96 | 5.36 | PASS |
| ink on yellow/green/teal/red/grey/orange chips | 12.75–13.92 | 8.24–9.70 | PASS (AAA) |
| bg on ink (toast) | 16.06 | 14.11 | PASS |
| **soft on sel** | **4.31** | **4.21** | **below 4.5** — not used: design forbids soft-on-sel; selected day uses ink/act |
| **line on bg** (divider/outline) | 1.25 | 1.37 | below 3:1 — **decorative only**; inputs use the soft border (5.30/6.19) and focus uses act (6.09/7.90) |

Rendered-pixel spot checks: dark screenshot background = `#191919`, dark primary button fill =
`#7FB0F5` — both match the token values; full rendered-text anti-aliasing contrast was not measured
(computed from tokens instead).

## 7. Fixed / not fixed

- **Fixed (code):** `FkTextField` now emits a label semantics node for every text field (Title/Note/
  Server address/Key/What is wrong), same bounds as the field — partial, TalkBack unverified as above.
- **Fixed (build):** release build now R8-minified + resource-shrunk, debug-key signed, keep rules
  for UniFFI/JNA; 25.8 MB → 14.9 MB; fixture + live Today pass on the emulator.
- **Not fixed / recorded:** the clipped 8th day cell (scrollable strip; full 48 dp when revealed);
  label-on-raw-EditText residual; focus-order verification; trimmed live-write walk on the R8 build;
  release signing/store readiness.

## 8. NOT RUN / limitations

Physical device (any perf, memory, frame, battery, startup claim); release performance claims;
TalkBack/VoiceOver speech, focus order, Switch Access, real touch/gesture input; IME on-screen
keyboard behaviour; Dynamic Type beyond the round-4 200% screenshots; contrast of rendered
anti-aliased text pixels; memory leak/soak; baseline profiles/Macrobenchmark; live writes on the R8
build; real release signing, Play/App Store packaging; HTTPS/TLS; iOS. Emulator + debug build is
**not** a physical-device or release-performance claim. Human review remains PENDING.
