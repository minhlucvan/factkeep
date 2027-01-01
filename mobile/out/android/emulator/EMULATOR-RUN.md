# Android emulator run — first runtime evidence (task-19, 2026-12-31)

Status: **RUST-CORE APK RUNS, no crash.** Emulator left running (AVD `fk-api36`, serial `emulator-5554`).
Runtime proof of the Rust core: Settings shows `State engine: Rust core (UniFFI)`; Approve changes
Rust-core state (Inbox 5 -> 4 waiting; Settings Waiting 4 / News 5 / Approved 1; Today 4 waiting +
news "Approved by you"). No repo edits were made by this task.

## AVD / emulator

| Item | Value |
| --- | --- |
| AVD name | `fk-api36` (Pixel 6 profile, 1080x2400, 4 cores, 2 GB data partition) |
| System image | `system-images;android-36;default;arm64-v8a` (Android 16 / API 36, **arm64-v8a**) |
| AVD home | `/tmp/fk-android-toolchain/avd` (`fk-api36.avd/`, `fk-api36.ini`) |
| Emulator | 37.3.10 (`/tmp/fk-android-toolchain/sdk/emulator`), Hypervisor.Framework accel |
| Serial | `emulator-5554` |
| Emulator PID | `86433` (`/tmp/fk-android-toolchain/emulator.pid`), alive at wrap-up |
| Boot | kernel log: `Boot completed in 23871 ms`; `sys.boot_completed=1`; wall-clock ~30-40 s incl. startup |
| adb state | `emulator-5554 device`; a stale `emulator-5562 offline` entry may also be listed -> always use `-s emulator-5554` |

Installed with sdkmanager (licenses accepted): `emulator`, `system-images;android-36;default;arm64-v8a`.

### Boot workaround (important in this sandbox)

First `emulator` launch died with:
`FATAL | Failed to create jwk directory ~/Library/Caches/TemporaryItems/avd/running/48741/jwks/...`
(sandbox blocks `~/Library`). Launching the emulator with `HOME=/tmp/fk-android-toolchain/home` and
`TMPDIR=/tmp/fk-android-toolchain/tmp` moves jwks/running state under `/tmp` and it boots. This is
baked into `run-emulator.sh`.

### Restart

```sh
/tmp/fk-android-toolchain/run-emulator.sh --wait    # starts AVD fk-api36 detached, waits for boot
```

The script sets JAVA/ANDROID homes, `ANDROID_USER_HOME`, `ANDROID_AVD_HOME`, the HOME/TMPDIR redirect,
uses `-no-window -no-audio -no-boot-anim -gpu swiftshader_indirect -no-snapshot -no-metrics -accel on`,
writes PID to `/tmp/fk-android-toolchain/emulator.pid` and logs to `emulator.log`.

## APK installed

- `~/Documents/factkeep/mobile/out/android/target/app-debug-rust.apk` (24 MB, SHA-256
  `bde4f9a6b7b448187343c2e123c232ab2be2cc6613fe3803e1c0c965563630b8`).
- `adb install -r` -> `Performing Streamed Install` / `Success`; on device: `versionName=0.1.0-mvp`,
  `versionCode=1`, `primaryCpuAbi=arm64-v8a`, `codePath=/data/app/.../dev.factkeep.mobile.mvp-...`.
- Bundled for arm64-v8a: `libfactkeep_mobile_uniffi.so` (4,628,064 B), `libjnidispatch.so` (176,520 B),
  `libandroidx.graphics.path.so`; JNA's other-ABI dispatch libs are also in the APK.

## Exact commands

```sh
source /tmp/fk-android-toolchain/env-android-rust.sh
export ANDROID_AVD_HOME=/tmp/fk-android-toolchain/avd
ADB="$ANDROID_HOME/platform-tools/adb -s emulator-5554"
$ADB install -r ~/Documents/factkeep/mobile/out/android/target/app-debug-rust.apk
$ADB shell am start -W -n dev.factkeep.mobile.mvp/.MainActivity   # cold: TotalTime 942 ms; PID 2541
$ADB exec-out screencap -p > /tmp/fk-android-toolchain/screens/today-rust.png
$ADB shell uiautomator dump /sdcard/window-today.xml && $ADB exec-out cat /sdcard/window-today.xml > today-rust-ui.xml
$ADB logcat -d -v time > /tmp/fk-android-toolchain/screens/logcat-final.txt
```

Warm relaunch after Back: `am start -W` TotalTime 261 ms. Approve flow was done by `input tap` at
UI-dump bounds: Inbox tab (405,2198), first row (540,545), Approve (867,2030), Today tab (135,2198).

## What was verified in the UI

- **Today (initial):** `Today`, `Good morning, Me`, `Thursday 31 December`, `Waiting for you` +
  `5`; rows: Chioggia (Price, just now), Say what is sown in March (Agent, 12 min), Red Kuri (Note,
  26 min), Germination test (Page, 41 min), labels (Agent, 1 h); Inbox badge `5`; tab bar
  Today/Inbox/Capture/Settings. Tasks/news are below the fold (visible after scroll).
- **Inbox:** `Inbox`, `5 waiting`, all five rows; `libjnidispatch.so` load from `base.apk!/lib/arm64-v8a`
  logged by nativeloader.
- **Review (Chioggia):** price/waits chips, by reporter - just now, title, summary, full body/props
  (Why/Touches/Saw), pinned Keep for later / Refuse / Approve.
- **Approve:** Inbox -> `4 waiting`, Chioggia row gone; Today -> `4` waiting, badge `4`, scrolled news
  shows `What a kilo of Chioggia costs us, in EUR` / `Approved by you` / `just now`; Settings Activity
  `Waiting 4, Tasks 3, News 5, Pages 3, Approved 1, Refused 0, Added 0`.
- **Settings > About:** `State engine: Rust core (UniFFI)` (screenshot).

## Evidence files (`/tmp/fk-android-toolchain/screens/`)

| Screenshot | Bytes | Shows |
| --- | --- | --- |
| `today-rust.png` | 207,137 | Today, 5 waiting, badge 5 |
| `inbox-rust.png` | 202,807 | Inbox, 5 waiting |
| `review-chioggia-rust.png` | 192,612 | Chioggia Review with 3 actions |
| `inbox-after-approve-rust.png` | 170,500 | Inbox, 4 waiting (Chioggia gone) |
| `today-after-approve-rust.png` | 197,383 | Today, 4 waiting, badge 4 |
| `today-after-approve-scrolled-rust.png` | 217,072 | tasks + news `Approved by you` |
| `settings-about-rust.png` | 166,641 | Activity 4/3/5/3/1 and `State engine: Rust core (UniFFI)` |

UI XML (same dir): `today-rust-ui.xml`, `inbox-rust-ui.xml`, `review-chioggia-rust-ui.xml`,
`inbox-after-approve-rust-ui.xml`, `today-after-approve-rust-ui.xml`,
`today-after-approve-scrolled-ui.xml`, `settings-about-rust-ui.xml`.

Logcat (same dir): `logcat-launch.txt` (first launch), `logcat-after-actions.txt`, `logcat-final.txt`.

## Caveats / notes

- **No app crash:** app PID 2541 has only a benign `E/ashmem: Pinning is deprecated` line. The two
  `FATAL EXCEPTION` entries in logcat are **uiautomator dump tooling collisions** (PIDs 2715 and 2962,
  `UiAutomationService ... already registered!`) caused by overlapping `uiautomator dump` calls; wait
  2-3 s between dumps. They are not the app.
- **Direct Rust-lib load evidence:** nativeloader logs `libjnidispatch.so`; JNA `dlopen`s
  `libfactkeep_mobile_uniffi.so` itself (no nativeloader line), and `run-as ... cat /proc/2541/maps`
  did not surface the app `.so`s in this run. Runtime proof is the UniFFI engine label + Rust-core
  state mutations (DemoCore is deleted in this APK).
- **Back button:** pressing Back finishes the activity; relaunching re-inits the in-memory Rust core
  from the fixture (Today back to 5 waiting). The approve evidence was captured without pressing Back.
- **Installed APK has stale About copy:** it shows `Next: the Rust core via UniFFI/JNI. The Kotlin
  mirror is demo-only debt.`; current source says `Next: live server mode on Android (the same core
  exposes LiveApp). No Kotlin mirror of the state machine.` The APK predates that copy change; lead
  will rebuild/reinstall.
- **ABI:** the image is arm64-v8a (not x86_64); the APK's arm64-v8a libs were the ones loaded
  (`primaryCpuAbi=arm64-v8a`).
- **Not exercised:** dark mode, rotation, 200% font scale, TalkBack, live server mode (fixture-backed
  demo), cold-start with warm cache, Release signing. The emulator was left on the Today screen
  scrolled to the news/tasks section after Approve.

## Addendum — final rebuilt APK (About copy fix), same emulator

The first Rust-core APK (`bde4f9a6…`) still had the stale About line "Next: the Rust core via
UniFFI/JNI…". The source was fixed to "Next: live server mode on Android…" and rebuilt at 06:43:
- APK: `mobile/out/android/target/app-debug-rust.apk` — **25,769,789 bytes**, sha256
  `588bbc02f3166af64408291b4280baeae5bfda760e4bf255574bf962ecf607bd`.
- Reinstalled on the same AVD with `adb install -r`; cold start `TotalTime: 975 ms`.
- Re-ran the flow on the final APK: Inbox 5 waiting → Review (Chioggia) → Approve → **Inbox 4 waiting**
  (evidence: `final-inbox.png`, `final-review.png`, `final-after-approve.png`).
- Settings About shows "State engine: Rust core (UniFFI)" and the new Next line (`settings-about.png`).
- Emulator was shut down after the run; restart with `/tmp/fk-android-toolchain/run-emulator.sh --wait`.
