# Android device-quality checks (emulator) — round 3, 31 December 2026

**Device:** headless AVD `fk-api36` — Android 16 / API 36, arm64-v8a, 1080×2400 @420 dpi (`wm size` 1080x2400, `wm density` 420).
**App under test:** round-2 fixture Rust-core APK (`mobile/out/android/target/app-debug-rust.apk`, 25,769,789 bytes, sha256 `588bbc02…`), engine `RustCore` over UniFFI/JNA. Fixture data only (no server).
**Method:** `adb` taps + `uiautomator dump` + `screencap`; settings changed via `adb shell settings`/`cmd uimode`. Not a physical device; not TalkBack.

| Check | Result | Evidence / notes |
| --- | --- | --- |
| Baseline light Today (cold start) | **PASS** | `light-today.png`; `TotalTime 944 ms`; Today / Good morning, Me / Thursday 31 December / Waiting for you 5 |
| Dark mode (`cmd uimode night yes`) — Today, Settings, Inbox | **PASS** | `dark-today.png`, `dark-settings.png`, `dark-inbox.png`: dark palette readable; cards, chips, rows, tab bar and activity card all hold; selected-day pill uses the Android `sel` blue (kept light/dark) |
| 200% font scale (`settings put system font_scale 2.0`) | **FAIL → FIXED in round 3** | Initial run (`font200-today.png`, `font200-settings.png`): (1) day-strip numbers **clipped** at the bottom of the pill (fixed cell height); (2) Settings rows broke badly (“Worksp/ace”, “Demo fixture” one syllable per line). Both were fixed in round 3 — day cells use `heightIn(min = 58.dp)` and Settings rows stack at `fontScale > 1.3`; re-checked on the emulator at 2.0 (no clipped numbers, no mid-word wrap): `../live-emulator/15-font200-today.png`, `../live-emulator/16-font200-settings.png`. |
| Rotation to landscape (`user_rotation 1`, auto-rotate off) — Settings | **PASS (usable, not optimised)** | `landscape-settings.png`: single-column card stretches wide; tab bar intact; no crash. Phone landscape is not a designed layout (expected); multi-window/foldable NOT RUN. |
| System Back from Review | **PASS** | Inbox → open first row → Review → Back → **Inbox (5 waiting)**; `review-before-back.png`; pid alive. Back on a tab root finishes the activity (documented in README); relaunch re-initialises the fixture. |
| Rotation restores to portrait | **PASS** | App relaunches in portrait at 1080×2400; state is in-memory only (relaunch shows fixture start) |
| Touch targets | **Not measured** | Static: 48 dp target token in theme (gate); real hit-rect measurement not done |
| TalkBack / focus order / content descriptions at runtime | **NOT RUN** | Static gate counts 18 `contentDescription` sites; no TalkBack walk (emulator has no practical TalkBack walk in this pass) |
| Keyboard/IME, haptics, safe areas/notches | **NOT RUN** | No text-entry flow exercised here; gesture nav bar shown, insets looked fine on 1080×2400 |
| Contrast measurement of rendered pixels | **NOT RUN** | Dark/light reviewed by eye; no pixel contrast audit |
| Physical device | **NOT RUN** | Emulator only |

## Findings to carry

- **A-01 (P1, 200% font scale): day-strip numbers clip** — found in round 3; **fixed** (`heightIn(min = 58.dp)`), re-checked at `font_scale 2.0` (`../live-emulator/15-font200-today.png`).
- **A-02 (P1, 200% font scale): Settings workspace rows collapse** — found in round 3; **fixed** (label/value/chip stack when `fontScale > 1.3`), re-checked (`../live-emulator/16-font200-settings.png`).
- **A-03 (P2, consistency): selected-day pill blue on Android** while the Swift host uses the reference grey (`p.grey`); a platform difference, not recorded as a waiver. Decide whether Android matches the reference or keeps its own accent.
- **A-04 (P2): root Back exits the app** (standard Android) and state is in-memory only; with live mode coming, a relaunch must re-connect/reload — document and test.
- Dark mode, Back-from-detail and routine rotation passed; no crash in any run.

Screenshots in this folder are 1080×2400 PNGs (or 2400×1080 for the landscape capture). The emulator was stopped after the round; restart with `/tmp/fk-android-toolchain/run-emulator.sh --wait`.