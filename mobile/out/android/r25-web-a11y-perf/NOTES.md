# Round 25 — web-shell accessibility + performance evidence on the release artifact (lead)

**Status: evidence recorded on the release artifact built from the R25 AAB (`7fe7fda4…`, debug-key dry run), on the Android 16 / API 36 emulator; NOT a physical-device claim; TalkBack is not installed on this AOSP image; web-content contrast and speech/focus order are NOT measured. Two a11y gaps found: system 200% font does not scale the web content text, and several web hit areas are under 48 dp (the web app's own CSS, shared with the web product). The R25 rotating/intent fix held while switching states (no replay logs; no pending intent during these states).**

This complements the native-screen evidence in `mobile/out/android/perf-a11y/PERF-A11Y.md` (round 5/R17–R18) with the first web-shell measurements, now that the product path is the web app in a native shell.

## Environment (`env.txt`)

- Emulator-5554: `Android SDK built for arm64`, Android **16 / API 36**, `ro.build.type=userdebug`, `ro.debuggable=1`, `ro.hardware.egl=emulation`, `ro.hardware.vulkan=ranchu`, 1080×2400 @ **420 dpi (2.625×)**, `/proc/meminfo` MemTotal 2,531,868 kB (AVD `hw.ramSize=2G`), software GPU (SwiftShader).
- App: **universal APK built from the R25 AAB** (`7fe7fda4…`), `versionCode 2` / `versionName 0.2.0-web`, not debuggable, debug-key dry-run signing. Lab `http://127.0.0.1:4887` through `adb reverse`; saved Keystore key (auto sign-in on relaunch). R25 tree (intent-replay fix + `__Host-factkeep` hardening).
- Not a physical device; no thermal/battery/network variation; software GPU for all frame numbers.

## Startup (`perf.txt`)

Release artifact, `am force-stop` → `am start -W -n dev.factkeep.mobile.mvp/.MainActivity` (cold, 5 runs); Home → `am start -W` (warm, 3 runs). `TotalTime` = Activity displayed; the two other columns are host-clock deltas to the app's first `web sign-in: signed in` log and first `viewport units` log (WebView layout shim running).

| Run | `TotalTime` (ms) | to web sign-in log | to first viewport log |
| --- | --- | --- | --- |
| cold 1 | 375 | 418 ms | 1031 ms |
| cold 2 | 342 | 379 ms | 988 ms |
| cold 3 | 320 | 368 ms | 1037 ms |
| cold 4 | 224 | 267 ms | 943 ms |
| cold 5 | 530 | 571 ms | 1196 ms |
| warm 1–3 | 48 / 124 / 56 | — | — |

Cold `TotalTime` median **342 ms** (range 224–530); time to first web viewport **~0.94–1.20 s** (median ~1.03 s). Plan gate F's cold-launch bar (p50 ≤ 2.0 s mid Android) is met on this emulator, but this is **emulator + software GPU + release-from-AAB with the debug key** — not a named physical device or Play-delivered build. Warm resume 48–124 ms.

## Memory (`meminfo-today.txt`; values from `dumpsys meminfo`)

- Web Today loaded: **TOTAL PSS 84,505 KB** (RSS 249,680 KB).
- Chioggia page open in the Tiptap editor with the IME up: **TOTAL PSS 85,821 KB** (RSS 253,868 KB).
- No leak/soak run, no background/foreground cycling, no baseline-profile claim.

## Frames (`gfxinfo.txt`)

- `dumpsys gfxinfo … reset` then two swipe scrolls on web Today: **10 frames rendered, 7 janky (70.00%)**, 7 slow issue-draw-commands, 2 missed vsync, 1 slow UI thread.
- **Caveat: a 10-frame sample from two synthetic swipes on SwiftShader** — not a scroll/jank measurement of any quality; recorded as-is. No Macrobenchmark/baseline profiles, no 120 Hz, no physical device.

## Accessibility — what was checked

**The WebView's DOM is exposed to Android accessibility.** `uiautomator dump` on web Today yields 70 nodes with text, content-desc and bounds (`ui-today-tree.xml`, `a11y-tree-analysis.txt`):
- **Labels present:** icon buttons carry labels — `Show or hide the list of pages`, `Back`, `Forward`, `Where you are`; day cells are labelled with the full date (`Thursday 31 December, something waits`); `Look at it`, `How we work here`, `Everything` have content-desc or text; headings/body are text nodes. No unlabelled icon button was found in the Today tree.
- **Touch targets:** of **15 clickable web elements, 15 are under 48 dp in at least one dimension**: toolbar buttons 35–36 dp; day toggles 43–44×60 dp (width < 48); `Look at it` 96×37 dp; `New task` 101×34 dp; `How we work here` 124×19 dp; `Everything` 75×26 dp. This is the **current web app's CSS** (shared with the web product); it is a real finding for a store release, not fixed here (a web-CSS change would change the web product).
- **Native shell menu** (`ui-shell-menu.xml`, `shell-menu.png`): all actions are labelled via content-desc and ≥ 48 dp — `Reload web app` 376×61 dp, `Open web app` 376×61 dp, `Native screens` 376×80 dp, `Sign out on this device` 376×61 dp, `Change server (Connect)` 376×61 dp.
- **Dark mode works in the web shell:** `cmd uimode night yes` → the web Today renders dark (background/foreground, light-blue primary button), not just the system bars (`today-dark.png`).
- **Rotation:** landscape (`user_rotation 1`) renders the web app's desktop-style layout with the page-list sidebar (`today-landscape.png`); portrait restored afterwards. No intent-replay logs (R25 fix; no pending intent in this pass).
- **IME / editor:** tapping the Chioggia body opens the Tiptap editor with the IME; the caret stays visible above the keyboard (`editor-ime.png`); save over the editor was verified in R22/R24 (v1→v2 truth).
- **200% system font — GAP:** `settings put system font_scale 2.0` scales the system UI (status-bar clock visibly larger) but **the web content text does not scale** (`today-font200.png` vs `today-baseline.png`: same heading/body sizes). The WebView text zoom stays at 100 and the shell exposes no text-size control; system font scale does not reach the web app. This fails the “resize text 200%” bar for the web shell as built — needs a product decision (e.g. `WebSettings.textZoom` following `fontScale`, pinch-zoom on, or in-app text size). Recorded, not fixed.

## NOT run / limitations

- **TalkBack is not installed** on this AOSP `default` image (`pm list packages` → only `com.android.systemui.accessibility.accessibilitymenu`): no speech, focus-order, Switch Access or gesture walk. VoiceOver: no Xcode/iOS. The label/target audit above is from the accessibility tree, not a screen-reader session.
- **Contrast** of the rendered web content not measured (the token-pair audit in `PERF-A11Y.md` is for the native design system, not this web UI); no axe/DOM contrast audit; no reduced-motion check.
- Web-content audit covers **Today** only (plus the shell menu and the Chioggia editor); not Inbox/Review/Page/History/Search/Capture/Settings/Dialogs; no keyboard-only walk on the web app; no 200%/dark walk beyond Today.
- Performance: emulator + SwiftShader + debug-key release AAB; 10-frame sample; no physical device, no thermal/battery, no network variation, no Tiptap typing latency, no soak/leak test, no startup on cold storage after reboot.
- Not covered: public HTTPS host, physical devices, iOS, owner upload key/Play upload/split APKs, production user-build DevTools. Human design/a11y review PENDING.

## Files

`env.txt`, `perf.txt`, `meminfo-today.txt`, `meminfo-editor.txt`, `gfxinfo.txt`, `ui-today-tree.xml`, `ui-shell-menu.xml`, `a11y-tree-analysis.txt`, `today-baseline.png`, `today-font200.png`, `today-dark.png`, `today-landscape.png`, `editor-ime.png`, `shell-menu.png`.

## Suggested next steps

1. Decide and implement web text scaling for 200% (shell `textZoom`/pinch zoom or web CSS), and review the sub-48 dp web hit areas with the web product owner (shared CSS).
2. Install/sideload TalkBack on a test image or use a physical device for a real screen-reader walk; run a DOM contrast audit.
3. Continue the R25 security findings (release cleartext, sign-out cache/history, `.so` home paths, Swift `__Host-factkeep`) — see `mobile/out/architecture/r25/SECURITY-REVIEW.md`.
