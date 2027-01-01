# Round 28 — in-app third-party notices (L-06) + on-device shell-rule tests (L-08) (2027-01-01)

**Status: PASS — the third-party notices are now bundled inside the app (plain-text asset in every artifact) and shown from Settings → About in a scrollable dialog (row measured 80 dp; dialog text equals the asset exactly); 8 new on-device instrumented tests cover the security rules (connectedDebugAndroidTest **12/12** with the existing 4). JVM **197/197** unchanged. NOT a store release: debug-key dry-run signing; legal pass for L-06, sign-out WebView cache clearing as a manual check (L-08), L-04 accepted residual, and the owner-blocked items remain. Owner sign-off PENDING; goal active 23/28; 1.0 NOT complete. Native baseline unchanged (97/97, no re-record). The HTTPS/TLS walk was not repeated (only About/asset/androidTest changed — R27 stands).**

On the web-mobile shell path ([decision](../../../../docs/research/mobile/web-mobile-shell-decision.md), [R27](../r27/R27-FRAGMENT-NOINPAGE-TEXTZOOM.md)), this round finished the in-app notices and added on-device test coverage for the rules hardened in R25–R27.

## A. L-06 — third-party notices in the app (mvp-android, task-83)

- **Asset:** `mobile/android/mvp/app/src/main/assets/third_party_notices.txt` — plain text generated from `THIRD_PARTY_NOTICES.md`: **12,157 B, 192 lines, sha256 `af18e6b51681a1e98b7b6eb5a33e4159702f220f81033d18eb37b1963b92aaef`**, **91 crates** as aligned `name version — licence`; what ships where (Android app / Swift host / web not embedded / excluded `META-INF/AL2.0` + `META-INF/LGPL2.1` attribution); Android/Kotlin list (11 entries, JNA dual LGPL-2.1-or-later / Apache-2.0 — used under Apache-2.0); licence summary (13 groups); copyleft notes (UniFFI MPL-2.0, JNA, aws-lc-sys); notices to keep; neutral “Legal review pending.”; **0 home paths**.
- **UI (`SettingsScreen.kt`):** `AboutCard` keeps all existing content and adds a divider + `SettingsActionRow` **“Third-party notices”** (icon, subtitle, chevron; merged contentDescription “Third-party notices. Open-source licences for the app and its Rust crates”, role Button) — **80 dp tall (210 px), clickable**; `ThirdPartyNoticesDialog`: 94%×86% card using `FkTheme` tokens, title, asset read from `LocalContext.assets` in monospace (`FkType.helper` + `FontFamily.Monospace`) with `verticalScroll`, full-width **Close at 48 dp (126 px)**; works in fixture and live Settings (both call `AboutCard`).
- **Verified:** asset present with identical bytes/hash in **AAB, R8, universal and debug**; the dialog's scrollable text node **equals the asset exactly** (11,929 chars; all 91 crates); scroll diffs; **Close and hardware Back** both dismiss with About intact; screenshots + UI XML (`about-fixture`, `notices-dialog`, `notices-dialog-scrolled/-mid`, `notices-dialog-closed`, `notices-back-dismissed`).
- `THIRD_PARTY_NOTICES.md` got a one-sentence “Bundled in the app (R28)” note. **Still owner/counsel:** legal pass (JNA election, MPL-2.0 source-offer wording, Play notice link, full SBOM/licence scan); the `.txt` is generated from the markdown and must be regenerated with it.

## B. L-08 — on-device automated coverage

- New `mobile/android/mvp/app/src/androidTest/java/dev/factkeep/mobile/mvp/ShellRulesInstrumentedTest.kt` (plain JUnit4 + `AndroidJUnit4`, **8 tests**): `externalAbsoluteLocationIsRejectedAndFallsBackToToday`, `sameOriginAbsoluteLocationIsAccepted`, `relativeLocationIsResolvedAgainstTheOrigin`, `pickSetCookiePrefersHostHttpsCookieThenPortCookie`, `sharePathUsesTheFragmentNeverTheQuery`, `redactHidesSharedAndCaptureText`, `aRefusedStoredKeyNoticeIsShownOnTheNativeConnectForm`, `webTextZoomFollowsTheSystemFontScale`.
- **`connectedDebugAndroidTest`: 12/12 PASS** on the final debug build (4 existing `FactkeepUiTest` + 8 new; 10.7 s; `androidTest-shell-rules.xml`, `instrumented-tests.txt`, `connected-tests.log`). `FactkeepUiTest` unchanged and green.
- **JVM 197/197** (33 classes) unchanged; 34 JVM XMLs + 1 androidTest XML in `test-results/`.
- **Sign-out WebView cache/history clearing remains a manual check** (R26 measurement: cache 1992→112 KB, cookies/prefs/Keystore cleared) — no reliable server-less test-only WebView assertion was written; stated as such.
- Gate note: the suffix-host URL in the on-device test is written `127.0.0.1.evil.example/today` so `fixture-only-clean` passes (reserved `*.example` allowed in tests); the JVM keeps the port+suffix case.

## C. Artifacts (final R28 build; an earlier R28 build with a pre-polish asset was superseded)

| Artifact | Size | sha256 |
| --- | --- | --- |
| AAB (`r28-notices-inapp/app-release.aab`; asset inside; home paths 0) | **10,414,905 B** | `a6332df917b5aa8bec44c9d9ec4d016b68c1516403dc31bbb37e8674df305bc8` |
| R8 release APK (`target/app-release-r8.apk`) | **17,855,440 B** | `bd103aec1f24aae4b193a41647e68216a0a7e1436876d8e26514d4f7b643b9be` |
| Universal APK from the AAB (`target/app-release-aab-universal.apk`, walked) | **17,864,317 B** | `52584c1be9ef59f54c513b5a820c191d163f55210002d3ad1faaeced249293da` |
| Debug APK (`target/app-debug-live.apk`, connected tests + installed at end) | **29,064,278 B** | `1d6858f06977886cf4a44aced31f6880eea3a603d2b9c07e5fc1457b3b60704b` |

  R27 artifacts (`b3c65705…` / `57f4af16…` / `6fa2805b…` / `087849e9…`) superseded. R8 mapping archived at `target/app-release-r8-mapping.txt` (33,422,543 B; not in evidence). `bundletool validate` PASS; `versionCode 2` / `0.2.0-web`; universal installed cleanly from the AAB, not debuggable (`run-as` refused); `.so` remap libs untouched; home paths **0** raw+extracted. AAB/universal stayed byte-identical after a test-only URL edit; R8/debug rebuilt with the same size but different hash (**not bit-reproducible**).

## D. Walk (fixture, universal APK from the final AAB; no web/TLS lab started)

Clean install → Today → Settings → About → **Third-party notices** row (80 dp) → dialog → scrolled through licence summary/copyleft notes/crate rows → Close → reopen → hardware Back → About intact. Screenshots + UI XML per step (`walk-summary.txt`, `dialog-check.txt`). **HTTPS/TLS walk not repeated this round** — only the About card/dialog, the asset and androidTest changed; R26/R27 HTTPS walks stand.

## E. Findings status (appended to the R25 review as §9)

`mobile/out/architecture/r25/SECURITY-REVIEW.md` §9 now records the status of every R25 finding after R26–R28: M-01/M-04/M-05(Android+Swift cookie name)/L-01/L-02/L-03/L-05/L-07 fixed; M-02/M-03 fixed in R27; L-06 in-app done (legal pending); L-08 partial (instrumented 12/12; sign-out clearing manual); L-04 accepted residual; I-02 owner-blocked; I-03 accepted; I-04 userdebug/production check; I-05/I-06 verified Info.

## Verification

| Check | Result |
| --- | --- |
| L-06 in-app | asset 12,157 B (91 crates) in AAB/R8/universal/debug; About row 80 dp; dialog scrolls text equal to asset (11,929 chars); Close/Back dismiss |
| L-08 | **instrumented 12/12** (4 existing + 8 new on-device shell-rule tests); JVM 197/197 unchanged |
| Artifacts | AAB 10,414,905 B `a6332df9…`; R8 17,855,440 B `bd103aec…`; universal-from-AAB 17,864,317 B `52584c1b…`; debug 29,064,278 B `1d6858f0…`; mapping archived |
| Home paths | 0 raw+extracted in AAB/R8/universal/debug; asset 0 |
| Gates | tokens sync; design 7/7; spec 7/37/238/244; snapshot 97/97; smoke 20/0/4/1; `cargo xtask check` 14/14; lab 12/12 |
| Evidence | `r28-notices-inapp/` **37 files**; security review §9 appended |

## Honest limits / still open

- **L-06 legal pass pending** (owner/counsel): JNA election, MPL-2.0 source-offer wording, Play notice link, full SBOM/licence scan; the in-app `.txt` is generated from the markdown and must be kept in sync manually; Swift/web notices are outside the Android asset (the asset notes their scope).
- **L-08 sign-out cache/history clearing remains manual** (no automated assertion); instrumented tests cover pure rules only (no WebView/server flow).
- Dialog wraps long licence expressions / aligned crate columns at phone width (full asset intact and scrolls).
- HTTPS/TLS walk not repeated on the R28 artifact (R27 stands; R26/R27 walked releases over TLS).
- **Still open:** L-04 (accepted residual), L-06 legal, L-08 sign-out automation; a11y (sub-48 dp web hit areas, TalkBack absent, rendered contrast unmeasured — 200% text fixed in R27); owner-blocked: upload key/Play upload/Play App Signing/policy/listing, public HTTPS host/cert, iOS/Xcode, Keychain proof, physical devices, push credentials + server work, Tiptap conflict banner, CI on GitHub, `cargo xtask verify` NOT COMPLETED, human review PENDING; debug-key dry-run signing; builds not bit-reproducible.

## Next

R29: comprehensive **owner hand-off refresh** — bring the owner sign-off package's parity matrix / evidence index / checklist up to the R19–R28 web-shell reality, verify the final artifact links and gates, and record the remaining owner-blocked items and accepted residuals. Then the last rounds keep the goal active until real device/store evidence and owner sign-off exist.
