# Round 28 — in-app third-party notices (L-06) + on-device shell-rule tests (L-08)

Date: 2027-01-01. Tree: mobile/android/mvp. The notices source `THIRD_PARTY_NOTICES.md` is the lead's R27 file (only a one-sentence "Bundled in the app (R28)" note added under its status line).
No web/TLS lab was started or used: the HTTPS/TLS walk was NOT repeated — R27 evidence stands; only the About card/dialog, the new asset and the androidTest class changed.

## 1. L-06 — in-app third-party notices (main deliverable)

**Asset.** New `app/src/main/assets/third_party_notices.txt`, generated as plain text from `THIRD_PARTY_NOTICES.md`:
- **12,157 bytes, 192 lines, sha256 `af18e6b51681a1e98b7b6eb5a33e4159702f220f81033d18eb37b1963b92aaef`**.
- Contents: title; what ships where (Android app / Swift host / web app not embedded / excluded `META-INF/AL2.0` + `META-INF/LGPL2.1` attribution); Android/Kotlin list (11 entries: Kotlin stdlib, AndroidX Core KTX, Activity Compose, Lifecycle, Compose BOM, JNA dual LGPL-2.1-or-later OR Apache-2.0 — Factkeep uses Apache-2.0, test-only deps, build tooling); Rust section (91 crates incl. 6 `factkeep-*`; licence summary with `Crates / Licence as declared` header for the 13 groups; copyleft notes for UniFFI MPL-2.0, JNA and aws-lc-sys; **all 91 crates** as aligned `name version — licence`); notices & attributions to keep; source footer.
- Neutral wording: `Legal review pending.` (the old “draft … bundle in a later build” framing and the stale Appendix A reference were removed; “license” normalised to “licence”).
- No home-folder path (grep 0; the markdown source also 0).
- The markdown stays the editable source; regenerate the .txt if dependency versions change (see `source-info.txt`; the generator was a one-off /tmp script and is not committed).

**UI (`SettingsScreen.kt`).**
- `AboutCard(engineName, live)` keeps the existing heading and text block (now in a 16 dp padded column of `FkCard(contentPadding = 0.dp)`), then a divider and a `SettingsActionRow`: icon `Info` on the grey tile, title **“Third-party notices”**, subtitle “Open-source licences for the app and its Rust crates”, chevron; merged `contentDescription` + `Role.Button` (the row component's existing semantics); `heightIn(min = FkSize.target)`; **measured 80 dp (210 px)**, clickable.
- New `ThirdPartyNoticesDialog`: `Dialog(properties = DialogProperties(usePlatformDefaultWidth = false))`; a 94% × 86% column on `FkTheme.colors.side`, `FkRadius.card`, 1 dp `FkTheme.colors.line` border, `FkSpace.md` padding; heading title (“Third-party notices”); the asset read from `LocalContext.current.assets` inside `remember` (fallback message if missing) shown with `FkType.helper.copy(fontFamily = FontFamily.Monospace)`, `verticalScroll(rememberScrollState())`, weight(1f); `FkPrimaryButton("Close")` full width — **clickable bounds 48 dp (126 px)**.
- Works from both fixture and live Settings (both call `AboutCard`); the rest of About is unchanged. Close and hardware Back both dismiss (verified).

**Walk (fixture, universal APK built from the final AAB; screenshots + UI XML in this directory).**
- Clean install of the universal APK, `pm clear`, fixture Today → Settings → scrolled to About (`about-fixture.png`) → tapped the row → dialog (`notices-dialog.png`) → swiped: licence summary/copyleft notes (`notices-dialog-mid.png`), crate rows hashbrown … linux-raw-sys (`notices-dialog-scrolled.png`) → Close (`notices-dialog-closed.png`) → reopened → Back (`notices-back-dismissed.png`).
- `dialog-check.txt`: the dialog's scrollable text node is **11,929 chars and equals the asset exactly**; all 91 crates present; row 80 dp; Close 48 dp; screenshot diffs confirm scrolling.
- `walk-summary.txt`: full step log; `package-facts.txt`: versionCode 2 / 0.2.0-web / DEBUGGABLE flag count 0 / `run-as` refused.

## 2. L-08 — on-device automated coverage

New `app/src/androidTest/java/dev/factkeep/mobile/mvp/ShellRulesInstrumentedTest.kt` (plain JUnit4 + `AndroidJUnit4`; **8 tests**; no Compose rule, no server, no WebView):
1. `externalAbsoluteLocationIsRejectedAndFallsBackToToday` — other host `https://evil.example`, other port `https://127.0.0.1:4951`, other scheme `http://127.0.0.1:4950`, suffix host `https://127.0.0.1.evil.example` → `origin + "/today"`.
2. `sameOriginAbsoluteLocationIsAccepted` — same-origin absolute page, `/today`, `/`.
3. `relativeLocationIsResolvedAgainstTheOrigin` — `/pages/x`, null and empty → `/today`.
4. `pickSetCookiePrefersHostHttpsCookieThenPortCookie` — `__Host-factkeep` wins over unrelated + old port cookie; `factkeep-4950` wins over unrelated; first-cookie fallback; null on empty.
5. `sharePathUsesTheFragmentNeverTheQuery` — `/new#text=…`, no `?text=`, no `?`; capture path recognised (fragment + old query); blank → null.
6. `redactHidesSharedAndCaptureText` — relative fragment, old query, absolute URL; shared words never survive; non-capture path unchanged.
7. `aRefusedStoredKeyNoticeIsShownOnTheNativeConnectForm` — exact STORED_KEY_REFUSED notice + `whyForSignInPage` both ways + all notices non-blank.
8. `webTextZoomFollowsTheSystemFontScale` — 2.0→200, 1.0→100, NaN→100.

- The suffix-host URL is written as `https://127.0.0.1.evil.example/today` so `mvp-gates` `fixture-only-clean` (reserved `*.example` hosts allowed in `Test.kt` sources; loopback URLs allowed) passes; the JVM `WebSignInTest` keeps the port+suffix variant.
- Existing `FactkeepUiTest` (4 tests) unchanged and still passes.
- **`./gradlew :app:connectedDebugAndroidTest` on emulator-5554 against the final debug build: 12/12 PASS** (4 `FactkeepUiTest` + 8 `ShellRulesInstrumentedTest`; 10.7 s): `instrumented-tests.txt`, `androidTest-shell-rules.xml`, `connected-tests.log`, `mobile/out/android/test-results/androidTest-emulator-5554-debug.xml`.
- **Sign-out cache/history clearing stays manual** (R26 measurement): it is a WebView platform call (`clearCache` / `clearHistory` / `clearFormData`); no reliable server-less test-only WebView assertion was written this round.
- JVM: **197/197 in 33 classes** (unchanged — no new JVM tests). 34 JVM XMLs + 1 androidTest XML in `mobile/out/android/test-results/`.

## 3. Artifacts (final build)

| Artifact | Bytes | sha256 |
| --- | --- | --- |
| AAB (evidence `app-release.aab`) | 10,414,905 | `a6332df917b5aa8bec44c9d9ec4d016b68c1516403dc31bbb37e8674df305bc8` |
| R8 release APK (`mobile/out/android/target/app-release-r8.apk`) | 17,855,440 | `bd103aec1f24aae4b193a41647e68216a0a7e1436876d8e26514d4f7b643b9be` |
| Universal from the AAB (`target/app-release-aab-universal.apk`) | 17,864,317 | `52584c1be9ef59f54c513b5a820c191d163f55210002d3ad1faaeced249293da` |
| Debug APK (`target/app-debug-live.apk`, installed at end) | 29,064,278 | `1d6858f06977886cf4a44aced31f6880eea3a603d2b9c07e5fc1457b3b60704b` |

- `bundletool validate` PASS; versionCode 2 / 0.2.0-web; universal installed cleanly from the AAB; DEBUGGABLE flag count 0; `run-as` refused; 3 `.so` in AAB/APK (remap libs untouched: arm64 `b33dd0e5…`, v7a `939dadb3…`, x86_64 `d29d6a43…`). R8 mapping saved at `mobile/out/android/target/app-release-r8-mapping.txt` (33,422,543 B).
- **Non-reproducible builds:** after a test-only URL-string change the AAB and universal stayed byte-identical, but the R8 and debug APKs rebuilt with the same byte sizes and different sha256 (R8 `0454ac9a…`→`bd103aec…`; debug `580f3266…`→`1d6858f0…`; debug size 29,064,330→29,064,278 B). The walk used the universal `52584c1b…` (identical bytes, from the final AAB `a6332df9…`); the connected tests ran on the final debug `1d6858f0…`. Earlier builds are recorded in `release-hashes.txt` as superseded.
- Asset check (`asset-check.txt`): present in AAB (`base/assets/third_party_notices.txt`), R8, universal and debug — each 12,157 B, sha256 `af18e6b5…` (matches the source asset).
- Home paths (`home-path-check.txt`): raw AAB/R8/universal/debug = 0; extracted = 0; asset + markdown = 0; no home-folder literal in any evidence text file.

## 4. Gates (after cleanup) and end state

- design-tokens `--check`: exit 0 (in sync); design-system-gate **PASS 7/7**; spec-gates **PASS** (7 specs, 37 states, 238 anchors, 227 evidence files); check-snapshots **PASS** (97 entries, tolerance 8); mvp-gates **PASS** (20 pass, 0 fail, 4 not run, 1 pending); `smoke.sh` **PASS**; `cargo xtask check` **14/14 ok**, exit 0.
- Emulator-5554 left on **fixture Today** with the **R28 debug target APK** installed (sha256 `1d6858f0…`, verified from the installed base.apk); font_scale 1.0, night no, rotation 0, accelerometer_rotation 0. `app/build`, `.gradle`, `.kotlin`, `app/.kotlin`, `app/.cxx`, `app/target/rust` removed; `app/target/jniLibs` kept (3 `.so`, 15 MB). No servers/labs started; none stopped.
- Evidence: **37 files** in this directory (including `NOTES.md` and `gates.txt`).

## 5. Residual / not covered

- **L-06 legal pass still pending** (owner/counsel): JNA LGPL-vs-Apache election, MPL-2.0 source-offer wording, whether the Play listing needs a notice link, full SBOM / resolved-artifact licence scan. In-app bundling itself is done (asset in all archives + About row/dialog).
- **L-08 sign-out cache/history clearing remains manual** (WebView platform call; R26 measurement stands). No automated assertion for it.
- The dialog wraps long licence expressions and the aligned crate columns at phone width (the full text/asset is intact and scrolls); the asset is plain text generated from the markdown and the two must be regenerated together when dependencies change; the Swift host and web app notices remain outside the Android asset (their own distributions).
- The R8 APK was built and asset/home-path checked; the walk and screenshots used the universal APK built from the same AAB (not the R8 APK itself). The universal was installed on a clean state; the R8/debug targets are saved in `mobile/out/android/target/`.
- HTTPS/TLS walk not repeated (R27 stands). Still open from the R25 review: **L-04** (intent privacy edges). M-05/L-02 were fixed on the Swift host in R26 (not open; `--web` over HTTPS and iOS unverified). R24 WebView-DevTools-on-userdebug; debug-key dry-run signing; non-reproducible R8 builds.
- Not covered: Play upload / real owner key / Play App Signing / split APKs, physical device, full dark/TalkBack/contrast pass, release performance, iOS, process death, R8 mapping use; human review PENDING.
