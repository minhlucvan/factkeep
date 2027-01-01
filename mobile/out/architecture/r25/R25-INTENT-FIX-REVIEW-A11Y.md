# Round 25 — intent-replay fix + release security review + web-shell a11y/perf evidence (2026-12-31)

**Status: PASS — the R24 rotation/intent-replay finding is fixed and regression-walked on the release artifact built from a fresh AAB (including a deeper process-death replay path found during the walk); `__Host-factkeep` cookie hardening is JVM-tested; the release security review found **0 open High/Critical** (5 Medium, 8 Low, 6 Info — recorded, not fixed); and the first web-shell accessibility/performance evidence was recorded on the release artifact (two a11y gaps: 200% system font does not scale web text; several web hit areas < 48 dp). NOT a store release: release signing is the debug-key dry-run fallback; owner upload key/Play account, public HTTPS host/certificate, iOS and physical devices remain owner-blocked. Owner sign-off PENDING; goal active 20/28; 1.0 NOT complete. Native baseline unchanged (97/97, no re-record).**

On the web-mobile shell path ([decision](../../../../docs/research/mobile/web-mobile-shell-decision.md), [R24](../r24/R24-RELEASE-WALK-TLS.md)), this round fixed the R24 replay finding, reviewed security for the release gate, and measured the web shell on the emulator.

## A. Intent-replay fix + HTTPS cookie hardening (mvp-android, task-79)

- **Fix:** new pure `web/IntentOnce.kt` — `signature(action, data, type, text)` (`send|type|text`, `view|data`, empty otherwise), `fingerprint(signature)` = SHA-256 hex (64 chars even for a 20k share), `shouldHandleOnCreate(handled, current)`, `remember(handled, fp)` (bounded to 32). `MainActivity` keeps a bounded list of **handled-intent fingerprints** in `onSaveInstanceState`; `onCreate` handles the current intent only when its fingerprint is not in the list; `onNewIntent` still `setIntent` + handles + remembers. The pending machinery, share/deep-link semantics, `onWebLocation` and the debug `gallery`/`ui_tree` extras are unchanged.
- **Why a list, not the last signature:** the first version saved only the last signature; process-death probes showed a recreated Activity can be given the task's **base** intent — an old share handled long ago — so a plain relaunch re-captured it (observed duplicate `share-mybriutr-bmc3`, “Cold share two: water the ferns”, total 10). The fingerprint set fixes that: the final build's plain relaunch stayed at 7 pages with only `web sign-in … /today`.
- **HTTPS cookie hardening:** `WebSignIn.pickSetCookie` now recognises `__Host-factkeep` (the `--behind-tls-proxy` cookie; it does not contain `factkeep-`) explicitly alongside `factkeep-<port>`; the contract doc comment records the `Secure` HTTPS name. `WebSignInTest` +1 (13).
- **Tests:** `IntentOnceTest` 7 + `WebSignInTest` 13 → **JVM 186/186** in 31 classes (178 + 7 + 1); 32 XMLs. Instrumented **4/4** from R23, not re-run (no androidTest change).
- **New artifacts on the fixed tree (debug-key dry run; not store-ready):**

| Artifact | Size | sha256 |
| --- | --- | --- |
| AAB (evidence `r25-intent-fix/app-release.aab`; raw home paths 0) | **10,400,885 B** | `0408da8b715b3616a447e51380063081f16982a6a3d8ac422431e0a0384fc6a9` |
| R8 release APK (`target/app-release-r8.apk`) | **17,851,564 B** | `d928b69e3d9a35d91c4fcbf96730ba1f45c8cd5176ebbab961d752eded6bc372` |
| Universal APK from the AAB (`target/app-release-aab-universal.apk`, installed for the walk) | **17,864,162 B** | `7fe7fda4c85cfbea45e0bc98ac17a1e61f772b879d28adc3f583a972f1b4af1b` |
| Debug APK (`target/app-debug-live.apk`) | **29,325,772 B** | `522b93c9711d8839c35b4d5948d841172be70b5f3a7af05156231a18e745a926` |

  R24 artifacts (`524fdad2…` / `709847ee…` / `d3497a4b…`) are superseded. `jniLibs` had been wiped again → rebuilt with `scripts/build-rust.sh` (the 3 `.so` are in both APK and AAB); `bundletool validate` PASS; `versionCode 2` / `0.2.0-web`; universal APK installed cleanly, not debuggable, `run-as` refused.

- **Regression walk on the release build from the new AAB (fresh lab 4886; 11 pages total = handbook + notes + 9 share pages):**
  - **Share → rotate landscape → portrait:** total 2 → 3 (`share-mybrmri6-x1pk`); landscape → 3; portrait → 3; **0 FactkeepWeb log lines after each rotation** (R24: 3→4→5→6). **Fixed.**
  - **Deep link → navigate elsewhere → rotate:** `factkeep://pages/notes/chioggia` → Chioggia; in-app **Notes** breadcrumb → Notes; landscape → Notes; portrait → Notes; **0 log lines**, pages 3. **Fixed.**
  - **Warm/cold:** warm share `share-mybrocof-cwhn` (4); warm Chioggia + `pages?find=chioggia` → Found; cold share `share-mybrp205-duij` (5, auto sign-in); cold deep link → Chioggia.
  - **Process death:** base share `share-mybrpzjn-vsj8` (6), warm `share-mybrqf0m-u892` (7); Home → `am kill` → plain relaunch → **7 unchanged**, only `web sign-in … /today`; **new SEND** → `share-mybrrm2d-8dtm` (8); **new VIEW** → Chioggia (8); consolidated run `share-mybrt0v1-12px` (10) + rotations 0 lines + plain relaunch sign-in only + new SEND after death `share-mybru779-b89n` (11).
  - **`always_finish_activities=1`** does **not** destroy the Activity on this API 36 emulator (same pid, 0 finish logs, SEND delivered `LAUNCH_SINGLE_TOP`) — reported honestly; process death exercised the same “restored state + new intent” path.
  - `logcat-r25.txt`: **2,635 lines, 0 FATAL**, no key, no home paths. Evidence `mobile/out/android/r25-intent-fix/` **86 files** (hashes, manifest/validate/listing, walk summary with counts/keys/logs per step, screenshots + UI XML, truth JSON/MD, always-finish probe, logcat, gates). Android README round-25 section (1,362 lines, 39/39 anchors) + `RELEASE.md` updated (new hashes, supersede, fix status, regression).
- **Residual limits:** a new intent with exactly the same signature as one already handled that arrives through recreation (not warm) would be treated as already handled (e.g. the same text shared again right after process death) — warm identical re-share works; not exercised on device, documented. Home paths remain in the Rust `.so` (inherited; raw AAB 0, extracted/APK 15 → APKs stay in `target/`). WebView DevTools on the release app on this `userdebug` emulator unchanged from R24. `always_finish_activities` not effective here. R8 not bit-reproducible.

## B. Release security review (mvp-reviewer, task-80; read-only)

[SECURITY-REVIEW.md](SECURITY-REVIEW.md) — gate C: **0 open High/Critical; 5 Medium, 8 Low, 6 Info** (all Open; owner triage needed). Read-only review, not a penetration test.

- **Mediums:** **M-01** release build still permits cleartext to loopback (`network_security_config.xml`), `DEFAULT_LIVE_ADDRESS` is `http://127.0.0.1:4670`, `originOf`/Connect never enforce HTTPS; **M-02** the key can be entered into the WebView after all — the server's in-page sign-in fallback (the shell never injects it); **M-03** shared text travels in a GET query (`/new?text=…`) → WebView history/any standard reverse-proxy or CDN access log (app logcat is redacted, server's matched-route log omits the query); **M-04** “Sign out on this device” clears cookies/DOM/key/origin but not WebView HTTP cache/history, and is local-only (server key + 7-day session stay valid); **M-05** Swift `--web` only accepts `factkeep-` cookies → rejects `__Host-factkeep` (the production TLS shape); SameSite dropped (Origin check mitigates).
- **Lows (selected):** L-01 15 home-path strings in the shipped `.so`; L-02 Keychain item has no explicit accessibility class, round trip unproven; L-03 no `dataExtractionRules`; L-04 `IntentOnce` full-text signature (now hashed in R25) / custom-scheme hijack; L-05 external absolute `Location` can load outside the origin in the initial load; L-06 licence/notice files stripped, no third-party notices file; L-07 sign-out leaves the Keystore alias; L-08 security regression tests missing (some now added in R25).
- **Verified:** AES-256-GCM Keystore key with address AAD, key never plaintext in prefs; no `addJavascriptInterface`/typed bridge (no island in this build), WebView loads only the configured server origin, CSP from the server; 24 logcat files scanned → 0 key-like, 0 cookie values, 0 home-folder paths, 0 unredacted `/new?text=`; only `INTERNET` permission, `allowBackup=false`, `usesCleartextTraffic=false`, not debuggable; `__Host-factkeep; Secure; HttpOnly; SameSite=Strict; Max-Age=604800` + `check_origin`; R25 rotation regression verified in evidence (pages 2 → 3 → 3 → 3, same `share-mybrb75z-60jb`); R25 AAB `0fefcaf7…` at review time (superseded by `0408da8b…` after the process-death fix).
- **Could not verify:** public HTTPS host/cert/DNS/HSTS and production reverse-proxy logging; physical devices; production user-build DevTools off; iOS build / real Keychain round trip; Play upload/owner key/Play App Signing/Data Safety/closed test; route-by-route CSRF audit of the whole server; dependency licences against resolved artifacts (no SBOM); no dynamic/MITM/fuzz testing.
- **Recommendations (priority):** (1) make loopback cleartext debug-only + enforce HTTPS in release; remove/hide in-page key entry or record a waiver; add `__Host-factkeep` to Swift. (2) Clear WebView cache+history on sign-out; move share text out of the URL query; hash the `IntentOnce` signature (done in R25); delete the Keystore alias on sign-out; document local-only sign-out. (3) `--remap-path-prefix` for the `.so` home paths; Keychain `…ThisDeviceOnly`; `dataExtractionRules`; third-party notices; R25 R8 walk/home-path scan/archived tests.
- Note: the review's own scan-summary sentence contained a literal home-folder token at line 12; `cargo xtask check`'s `private` scan flagged it, and the sentence was reworded (no finding changed).

## C. Web-shell accessibility + performance evidence (lead)

[NOTES.md](../../android/r25-web-a11y-perf/NOTES.md) + 15 files in `mobile/out/android/r25-web-a11y-perf/` — on the release artifact from the R25 AAB (`7fe7fda4…`), emulator-5554 (Android 16/API 36 userdebug, 1080×2400 @ 420 dpi, 2 GB AVD, SwiftShader; lab 4887; saved Keystore key). **Not a physical-device claim.**

- **Startup:** cold `am start -W` TotalTime **224–530 ms** (median 342) over 5 runs; to first `web sign-in` log 267–571 ms; to first WebView viewport log **~0.94–1.20 s** (median ~1.03 s); warm resume 48–124 ms. Plan gate F's cold bar (≤ 2.0 s) is met on this emulator only.
- **Memory (PSS):** web Today **84,505 KB**; Chioggia page in the Tiptap editor with IME up **85,821 KB** (RSS 250–254 MB). No soak/leak test.
- **Frames:** two swipe scrolls: **10 frames, 7 janky (70%)**, 7 slow draw commands — a 10-frame SwiftShader sample, recorded as-is, not a quality verdict.
- **Accessibility — verified:** the WebView DOM is exposed via `uiautomator` (70 nodes); icon buttons are labelled (`Show or hide the list of pages`, `Back`, `Forward`, `Where you are`), day cells carry full-date labels, `Look at it`/`How we work here`/`Everything` have content-desc; native shell-menu buttons all have content-desc and are 376×61–80 dp (≥ 48 dp); **dark mode works in the web shell** (web Today renders dark); **rotation** renders the desktop-style layout with the page-list sidebar; tapping the Chioggia body opens the Tiptap editor with the IME and the caret stays visible.
- **Accessibility — gaps found (not fixed):** (1) **200% system font does not scale the web content** — `font_scale 2.0` enlarges the status bar only; WebView text stays at 100% and the shell exposes no text-size control (`today-font200.png` vs `today-baseline.png`) → “resize text 200%” fails for the web shell as built; needs `WebSettings.textZoom`/pinch zoom/in-app text size or a web-CSS change. (2) **15 of 15 clickable web elements are under 48 dp in at least one dimension** (toolbar 35–36 dp; day toggles 43–44×60 dp; `Look at it` 96×37 dp; `New task` 101×34 dp; `How we work here` 124×19 dp; `Everything` 75×26 dp) — the current web app's CSS, shared with the web product; flagged for a product/design decision, not changed here.
- **Not run:** TalkBack is **not installed** on this AOSP image (only the accessibility menu) → no speech/focus-order/Switch Access walk; no VoiceOver (no Xcode/iOS); rendered web-content contrast not measured; only Today + shell menu + Chioggia editor audited; no keyboard-only walk; no physical device; no Tiptap typing latency; no baseline profiles/Macrobenchmark.

## Verification

| Check | Result |
| --- | --- |
| Intent-replay fix | pages 2→3→3→3 after share+2 rotations, 0 replay log lines; deep link→navigate→rotate stays; process-death base-intent replay fixed |
| JVM / instrumented | **186/186** (31 classes); UI 4/4 from R23 (not re-run) |
| New artifacts | AAB 10,400,885 B `0408da8b…`; R8 17,851,564 B `d928b69e…`; universal-from-AAB 17,864,162 B `7fe7fda4…`; debug 29,325,772 B `522b93c9…` |
| Security review | 0 High/Critical; 5 Medium, 8 Low, 6 Info (open, documented) |
| Web-shell a11y/perf | startup/memory/frames numbers recorded; dark + rotation + IME verified; 2 a11y gaps recorded |
| Gates | tokens sync; design 7/7; spec 7/37/238/244; snapshot 97/97; smoke 20/0/4/1; `cargo xtask check` 14/14; lab 12/12; JVM 186/186 |
| Evidence | `r25-intent-fix/` 86 files; `r25-web-a11y-perf/` 15 files; `architecture/r25/` SECURITY-REVIEW.md + this record |

## Honest limits / not covered

- Not a store build: debug-key dry-run signing, no owner upload key/Play upload/Play App Signing, universal APK only, no R8 mapping archive; no physical device; production user-build DevTools unverified.
- HTTPS/TLS on-device walk was **not repeated** on the R25 artifact (R24's walk stands; the only sign-in change is `pickSetCookie`, now JVM-tested for `__Host-factkeep`; the R25 walk used the HTTP loopback lab). Public HTTPS host/certificate remains owner-blocked.
- Security Mediums/Lows are **open** (not fixed in R25): cleartext loopback in release, in-page key entry fallback, share text in the GET URL/history, sign-out not clearing cache/history and local-only, Swift `__Host-factkeep`, `.so` home paths, Keychain accessibility, notices, etc. Owner triage needed; see `SECURITY-REVIEW.md`.
- Accessibility: no TalkBack/VoiceOver, no contrast audit, only Today; 200% text does not reach web content; web hit areas below 48 dp; performance numbers are emulator/SwiftShader with a 10-frame sample; no soak; no iOS; `cargo xtask verify` NOT COMPLETED.
- Residual: identical-signature new intent after recreation treated as handled (warm same-text re-share works); `always_finish_activities` ineffective on this emulator.

## Next

R26 priorities: **release security hardening** — make loopback cleartext debug-only and enforce HTTPS in release (M-01), clear WebView cache+history on sign-out (M-04), delete the Keystore alias on clear (L-07), filter the initial `Location` to the same origin (L-05), `--remap-path-prefix` to remove `.so` home paths (L-01), `dataExtractionRules`/notices (L-03/L-06), Swift `__Host-factkeep` + SameSite (M-05); then web text scaling for 200% + sub-48 dp targets; push / file upload; owner-blocked items (upload key/Play, public HTTPS host, iOS/Xcode, physical devices, push credentials, sign-off). Goal active 20/28; 1.0 NOT complete.
