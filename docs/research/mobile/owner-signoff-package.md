# Owner sign-off package — Factkeep mobile 1.0 (web-mobile shell path)

**1 January 2027 · Goal `goal-da8d012f-47ae-4837-a2c7-ae51c2b68bfe` · Rounds 19–33 (goal round 28/28) · Status: goal BLOCKED (round 28/28) — NOT complete; owner action required. Owner sign-off PENDING; desktop go/no-go RECORDED (31 Dec 2026): Tauri is the desktop path.**

**Revision:** 1 Jan 2027 — R29 hand-off with the independent audit corrections applied (`r29/OWNER-HANDOFF-REVIEW.md`: 1 error, 4 omissions, 7 nits, 0 material overclaims); R30 `cargo xtask verify` attempt recorded — environment-blocked (`r30/VERIFY-NOTES.md`); R31 web-shell contrast audit + owner release runbook (`r31/`); **R32 independent audit of R31 applied** (`r32/AUDIT-REPORT.md`: 4 errors, 1 overclaim, 3 omissions, 2 nits; corrections: C-2 + opacity modelling → 20 pairs / 18 pass / 2 below, runbook cookie wording, links, `user-home paths 0` qualification, dev-server-binary hash note); **R33 `cargo xtask verify` PASSED on a normal host (1 Jan 2027, 06:52)**; one docs table row in the roadmap fixed (`pages_stay` 4/4); goal blocked at round 28/28 on the owner-only gate (`r33/HOST-VERIFY-PASS.md`, `r33/R33-FINAL-CLOSE-OUT.md`); **mobile work committed `a5949765` and pushed to `origin/add-past-views` (1 Jan 2027)**.

This is the owner hand-off for the **web-mobile shell** direction chosen on 31 Dec 2026 (“make the mobile like current web mobile”): the mobile apps are native shells around the current web app. It supersedes, for current status, the round-16 native-app package that follows in the historical section. The owner must verify the store/device/account items and record the waivers before the goal can be called complete.

## Hand-off A — Direction and what the product is now

The mobile app is the **current Factkeep web app inside a native shell** ([decision](web-mobile-shell-decision.md)). Android (`dev.factkeep.mobile.mvp`) and the macOS Swift host (`--web` WKWebView; iOS not built) load the web app only from the server address the user enters. The native layer supplies: sign-in (native `POST /sign-in` → session cookie → cookie store), the person key stored in Android Keystore (AES-256-GCM; Keychain on Apple platforms, unproven), the shell menu (Reload / Open web app / Native screens / Sign out / Change server), `factkeep://` deep links, the `ACTION_SEND` share target, the session-expiry auto re-auth, and release hardening. **There is no JS bridge or native WebView island**; the web screens are the web product. The earlier native screens, design system and Rust headless-UI core are retained as a fallback (Android **Native screens**, Swift `--live`; flags off) and are not the 1.0 path.

## Hand-off B — Delivered and verified (R19–R33)

| Round | What was delivered | Record |
| --- | --- | --- |
| R19–R20 | Design system (tokens → Swift/Kotlin; 24-block kit; gallery; gate 7/7) + Rust headless-UI walking skeleton (additive UniFFI bridge; `UiTree` renderers Today/Devices behind flags) — fallback path | [R19](../../../mobile/out/design-system/R19-DESIGN-SYSTEM.md), [R20](../../../mobile/out/architecture/r20/R20-WALKING-SKELETON.md) |
| R21 | Web shell: Android WebView web-app mode (native sign-in → cookie → `CookieManager` → `/today`; Keystore auto sign-in; shell menu; Tiptap editing in WebView) + Swift `--web` WKWebView shell | [R21](../../../mobile/out/architecture/r21-web/R21-WEB-MOBILE.md) |
| R22 | `factkeep://` deep links; session-expiry auto re-auth; Tiptap save verified; Gradle wrapper; release signing config (owner key via env/`keystore.properties`, debug-key dry-run fallback); AAB; R8; `RELEASE.md`; CI workflow (3 jobs; not run on GitHub) | [R22](../../../mobile/out/architecture/r22/R22-WEB-ADAPTERS-RELEASE.md) |
| R23 | Share capture: web `/new` route + Android `ACTION_SEND` → page created and opened in the editor; 7 fresh pages with server truth | [R23](../../../mobile/out/architecture/r23/R23-SHARE-CAPTURE.md), [web notes](../../../mobile/out/architecture/r23-web-share/NOTES.md) |
| R24 | Release artifact walked: fresh AAB, APK built from the AAB installed and walked (sign-in, deep link, Tiptap v1→v2, share, session re-auth, shell menu); HTTPS/TLS loopback lab walked on the release artifact | [R24](../../../mobile/out/architecture/r24/R24-RELEASE-WALK-TLS.md) |
| R25 | Rotation/intent-replay fix (regression-walked incl. process death); **release security review** (0 High/Critical; 5 Medium, 8 Low, 6 Info); web-shell a11y/perf evidence | [R25](../../../mobile/out/architecture/r25/R25-INTENT-FIX-REVIEW-A11Y.md), [security review](../../../mobile/out/architecture/r25/SECURITY-REVIEW.md) |
| R26 | Security hardening: release cleartext removed + HTTPS enforced (M-01); sign-out clears WebView cache/history (M-04); Keystore alias deleted (L-07); same-origin `Location` only (L-05); data-extraction rules (L-03); `.so` user-home paths 0 (L-01; third-party toolchain registry paths remain); Swift `__Host-factkeep` + Keychain this-device-only (M-05/L-02; Swift cookie name accepted — `SameSite` not representable, Origin check mitigates); HTTPS walk | [R26](../../../mobile/out/architecture/r26/R26-HARDENING-SWIFT.md) |
| R27 | Share text in the URL fragment + history replace (M-03; 0 share words in proxy/server logs); native Connect fallback — no in-page key entry (M-02); 200% web text zoom; notices file + store drafts | [R27](../../../mobile/out/architecture/r27/R27-FRAGMENT-NOINPAGE-TEXTZOOM.md) |
| R28 | In-app third-party notices (91-crate asset in every artifact + Settings → About dialog, 80 dp row); 8 on-device shell-rule tests → instrumented 12/12; R8 mapping archived | [R28](../../../mobile/out/architecture/r28/R28-NOTICES-INAPP-TESTS.md) |
| R29–R30 | Owner hand-off A–J + independent audit (corrections applied); `cargo xtask verify` attempted — environment-blocked only (fmt/clippy/checks/app compare/openspec pass; 50 macOS agent-runner tests need `ps`/`sandbox-exec`/`openpty`) | [R29 record](../../../mobile/out/architecture/r29/R29-OWNER-HANDOFF.md), [R30 verify](../../../mobile/out/architecture/r30/VERIFY-NOTES.md) |
| R31 | Web-shell **contrast audit** from the app CSS + **owner release runbook** (R32-revised: 20 pairs; 18 pass AA; C-1 `#title::placeholder` 1.25/1.37 and C-2 Tiptap placeholder `--soft` at opacity .75 3.18/4.05 below; 7 opacity-state selectors unassessed) | [R31](../../../mobile/out/architecture/r31/R31-CONTRAST-RUNBOOK.md), [contrast audit](../../../mobile/out/android/r31-web-contrast/CONTRAST-AUDIT.md), [runbook](../../../mobile/store/OWNER-RELEASE-RUNBOOK.md) |
| R32 | **Independent audit of R31** (4 errors, 1 overclaim, 3 omissions, 2 nits — all applied): contrast tool models same-rule opacity (C-2 counted), runbook/link fixes, final sweep & gates | [R32 record](../../../mobile/out/architecture/r32/R32-AUDIT-SWEEP.md), [audit report](../../../mobile/out/architecture/r32/AUDIT-REPORT.md) |
| R33 | **Final close-out (round 28/28): `cargo xtask verify` PASSED on a normal host** (format, lint, 14 checks, 903 web tests, app compare, all workspace tests, openspec 64/64); one roadmap table row fixed (`pages_stay` 4/4); goal **blocked** at round 28/28 on the owner-only gate | [R33 close-out](../../../mobile/out/architecture/r33/R33-FINAL-CLOSE-OUT.md), [host verify pass](../../../mobile/out/architecture/r33/HOST-VERIFY-PASS.md) |

Current artifacts (R28, **debug-key dry run — not store-ready**): AAB **10,414,905 B** sha `a6332df9…`; R8 APK **17,855,440 B** `bd103aec…`; universal APK built from the AAB **17,864,317 B** `52584c1b…`; debug 29,064,278 B `1d6858f0…`; R8 mapping archived; `.so` user-home paths 0 (third-party toolchain registry paths remain); Swift binary 39,669,616 B `ad82df21…`; web 153 files / 903 tests; dev server binary 263,660,424 B `2b490e18…` at R28 (rebuilt in place by the R30 test compile: same size, `c6870cee…`; builds are not bit-reproducible).

## Hand-off C — Status against the plan's completion bars (release gates)

| Bar (release-1.0-plan §3) | Status | Honest verdict |
| --- | --- | --- |
| **A. Scope & owner** | **NOT MET** | Web-shell direction recorded; **owner sign-off + waivers pending**; release owner/native reviewer not named. |
| **B. Builds & stores** | **PARTIAL** | Android AAB/R8 built, validated, and release-from-AAB walks on the emulator (R24–R27; R28 built the AAB/R8 and walked About/notices in fixture mode). **Not met:** owner upload key + Play App Signing, Play upload, Play-delivered split APK walk, closed testing (12 testers/14 days), store listing/screenshots from a store build, privacy-policy URL, Data safety/content rating submission, `versionName 1.0.0`, iOS build/TestFlight (no Xcode/Apple account). |
| **C. Transport & security** | **PARTIAL — loopback lab proven; public host owner-blocked** | HTTPS/TLS walked on the release artifact over a loopback TLS proxy with a local CA (R24/R26/R27): release accepts HTTPS only (no cleartext exception), `__Host-factkeep; Secure; HttpOnly; SameSite=Strict` (Android; Swift `--web` accepts `__Host-factkeep` but `HTTPCookie` cannot carry `SameSite=Strict` — the server's Origin check mitigates; `--web` over HTTPS on macOS and iOS unverified), Keystore AES-256-GCM key + address AAD, sign-out clears the keystore key, cookies, prefs and WebView storage and calls `clearCache(true)`/`clearHistory()`/`clearFormData()` (measured HTTP cache 1992→112 KB; a 112 KB cache/code-cache index remains) and is **local-only** — the device key and the 7-day server session stay valid until the key is ended in the web app's Devices & keys, no JS bridge, minimal manifest, no analytics/crash SDK. Internal security review: **0 open High/Critical** (R25; status of every finding in its §9). **Not met:** a deployed HTTPS staging/production host + publicly trusted certificate; Keychain round-trip (OSStatus 100001); third-party security review/pentest; certificate pinning (system trust only — accepted); production user-build DevTools check; push is not built. |
| **D. Functional & device evidence** | **PARTIAL — emulator release walks; no physical devices** | Walked on the release artifact from the AAB with server truth: sign-in/Keystore auto sign-in, Today, page + Tiptap edit/save (v1→v2), `factkeep://` deep link, session-expiry re-auth, share capture (fragment), rotation (no replay), sign-out → re-connect, 200% text, dark/rotation/IME; negative states: refused stored key → native Connect notice, wrong manual key → Connect notice, HTTP rejected in release (0 requests), blank share ignored (R23). **Not covered:** physical Android device or iPhone; push; offline banner / server-down / 409-conflict flows are not covered on the web shell (some evidence exists for the retained native screens); iOS; Tiptap conflict banner (edits merged by the web client); release performance. |
| **E. Accessibility** | **PARTIAL** | WebView DOM exposed to Android a11y: icon buttons/day cells labelled; native shell menu labelled, 376×61–80 dp; **200% text scales** (R27: WebView textZoom); dark mode works. **Gaps:** 15/15 clickable web elements under 48 dp in at least one dimension (the web app's shared CSS), TalkBack not installed on the AOSP test image (no speech/focus-order walk), computed contrast audit R31/R32: 20 CSS text/background pairs (18 opaque + 2 same-rule opacity), 18 pass AA; C-1 `#title::placeholder` 1.25/1.37 and C-2 Tiptap empty-editor placeholder `--soft` at opacity .75 3.18/4.05 below (both suggested fixes recorded); 7 opacity-state selectors unassessed, anti-aliased rendered-text contrast not measured, only Today + shell menu + editor audited; no VoiceOver; no human a11y review. |
| **F. Performance & reliability** | **PARTIAL — emulator only** | Cold `am start -W` TotalTime median **342 ms** (224–530, 5 runs); first web viewport **~0.94–1.20 s**; warm 48–124 ms; PSS **84.5 MB** Today / **85.8 MB** editor+IME; app size AAB 10.4 MB / R8 APK 17.9 MB (≤ 30 MB target on this build); 10-frame SwiftShader scroll sample (7 janky — caveat, not a quality verdict). Numbers measured on the R25 release artifact (`7fe7fda4…`), emulator + SwiftShader; not re-measured on R26–R28 builds. **Not done:** named physical devices (≥ 10 runs), cold launch on real storage, Tiptap typing latency, scroll jank properly measured, baseline profiles/Macrobenchmark, soak/leak, low-end device, iOS, network variation. Documented code/JVM-covered limits: an identical-signature new intent arriving through recreation is treated as already handled (warm same-text re-share works); the pure no-saved-key fallback shares the refused-key code path and was not separately walked on device. |
| **G. Release engineering & operations** | **PARTIAL** | Gradle wrapper; signing config with loud debug-key dry-run fallback; `RELEASE.md` (build, signing, Play checklist, Data safety notes, WebView-policy/Apple 4.2 note); R8 mapping archived; `versionCode 2` / `0.2.0-web`; CI workflow `mobile.yml` (mobile-rust / mobile-android-jvm / mobile-swift-build; YAML valid); release notes, privacy policy, Data safety and listing **drafts** in `mobile/store/`. **Not met:** owner key/Play App Signing/Play upload/closed testing; CI run on GitHub (local equivalents only); crash reporting (none by design — privacy decision/waivers); privacy-policy URL; support contact; `1.0.0` tag; rollback/staged rollout plan; server compatibility matrix. |
| **H. Documentation & sign-off** | **NOT MET** | Docs/records updated through R33; gates green (below); **`cargo xtask verify` PASSED on a normal host (1 Jan 2027)**: format, lint, 14 checks, app types, app tests 153 files / 903 tests, app compare, workspace tests all targets, openspec 64/64. Only the earlier in-sandbox R30 attempt was environment-blocked (50 host-sandbox tests need `ps`/`sandbox-exec`/`openpty`). **Pending:** owner sign-off + waivers, `1.0.0` tag, owner acceptance of known limitations, real device/store evidence. |

## Hand-off D — What the owner must provide or decide

A step-by-step [owner release runbook](../../../mobile/store/OWNER-RELEASE-RUNBOOK.md) gives the order of work: verify on a normal host (**done 1 Jan 2027**) → owner key/signing → Play submission → HTTPS host/push → iOS → physical-device walks → known items → sign-off.

1. **Apple / iOS:** Xcode + iOS build/signing, Apple Developer Program, App Store Connect, TestFlight; **Apple Guideline 4.2** review of the web shell (native-value statement) or a recorded waiver/deferral; Keychain round-trip is unproven on this host (OSStatus 100001).
2. **Google Play:** Play Console account; **upload key/keystore** + Play App Signing; store listing/screenshots (from a store-signed build on devices); privacy-policy URL; Data safety; content rating; closed testing. The current AAB is **debug-signed dry-run only** — never upload it; use `mobile/store/` drafts and `RELEASE.md`.
3. **Hosting & push:** a public **HTTPS staging + production URL** with a valid certificate (R24/R26/R27 proved HTTPS only as a loopback lab with a locally trusted CA on an emulator); a **demo workspace + reviewer key** for store review; **push** needs APNs key / FCM service account + server push work approval (push is not built).
4. **Devices:** a physical iPhone and Android phone for the device walk (web shell, sign-in, Tiptap editing/save, deep links, session expiry, share capture, TalkBack/VoiceOver, 200% text, performance). The release-artifact walks were on the emulator only.
5. **Product decisions:** push scope (or waive); offline (out of 1.0); file upload/download (out of 1.0 — browser stays); final version/listing/privacy wording; **web-shell accessibility** — sub-48 dp web hit areas (shared web CSS), **C-1 placeholder contrast** (`#title::placeholder` 1.25/1.37; R31 audit — suggested `--soft`) and **C-2 Tiptap empty-editor placeholder** (`--soft` at `opacity:.75` → 3.18/4.05; remove the opacity or darken; R32 audit), opacity states, TalkBack/rendered text contrast; **owner/counsel review** of the remaining R25 findings (L-06 legal pass for the in-app notices; L-08 sign-out WebView clearing remains a manual check; L-04 accepted residual) and of `mobile/store/` drafts; human design acceptance; waivers; final sign-off.
6. **Secrets:** keep the Android upload key/Play credentials and Apple keys out of the repo (`.gitignore` covers `keystore.properties`; env vars supported).
7. **Legal:** counsel pass on `THIRD_PARTY_NOTICES.md`/the in-app notices (JNA LGPL-vs-Apache election, MPL-2.0 source-offer wording, Play notice link, full SBOM), the privacy policy draft, and the Play Data safety answers (the self-hosted-server “collection” question).
8. **CI:** run `.github/workflows/mobile.yml` on GitHub (cannot be run from this lab) — or accept the local-equivalent evidence and note the limitation.
9. **Operations:** name the **release owner** and **native reviewer** (bar A); decide crash reporting (none by design — privacy decision/waiver, and beta crash-free data if added); support contact; rollback/staged-rollout plan; server compatibility matrix; upload the R8 mapping with the Play release.

## Hand-off E — Owner sign-off checklist (record name/date against each)

- [ ] Accept the **web-mobile shell scope** and waive native-parity items (native screens, design-system migration, native Tiptap island, native parity screens) — owner direction already recorded; confirm.
- [ ] **iOS:** build/TestFlight on Xcode + Apple account, or record a deferral/waiver; Apple 4.2 review.
- [ ] **Google Play:** upload key + Play App Signing; signed AAB; store listing/screenshots; privacy-policy URL; Data safety; content rating; closed testing.
- [ ] **Public HTTPS staging/production host + certificate**; demo workspace + reviewer key for store review.
- [ ] **Push:** credentials + server work, or a recorded waiver (not built).
- [ ] **Physical device walks** (Android + iPhone) incl. TalkBack/VoiceOver, 200%, contrast, performance; accept or fix the sub-48 dp web hit areas and the R31/R32 placeholder-contrast findings (C-1, C-2).
- [ ] **Residuals/waivers:** L-04 accepted residual; L-08 sign-out cache clearing manual; WebView DevTools on userdebug (production user build unverified); no certificate pinning; builds not bit-reproducible; CI not run on GitHub; `cargo xtask verify` **PASSED on a normal host (1 Jan 2027)** (R30 in-sandbox attempt was sandbox-blocked only); emulator-only evidence.
- [ ] **Legal:** notices (`THIRD_PARTY_NOTICES.md` / in-app dialog), privacy policy, Data safety answers.
- [ ] **Operations:** release owner + native reviewer named; crash-reporting decision/waiver; support contact; rollback/staged rollout; server compatibility matrix; R8 mapping upload.
- [ ] **Data deletion expectation:** acknowledge sign-out on a device is **local-only** — the device key and 7-day session stay valid until the key is ended in the web app's Devices & keys (the server operator handles server-side deletion; privacy policy/Data safety reflect this).
- [ ] **Final version 1.0.0**, tag, listing text, screenshots; human acceptance; **sign-off recorded (name/date)**.

## Hand-off F — Accepted residuals / suggested waivers (for the owner to confirm or reject)

1. **Web-shell architecture**: the mobile app is the current web app in a native shell (owner direction 31 Dec 2026) — native parity is not a 1.0 blocker; native screens/design system/Rust UI remain as fallback.
2. **No push** in 1.0 unless credentials + server work are funded; no file upload/download, offline cache, pull-to-refresh (browser stays full-featured).
3. **iOS not built** on this host (no Xcode/Apple account); Swift `--web` shell exists only as the macOS proxy (R21/R26).
4. **Physical devices** not exercised; all walk evidence is emulator (Android 16 API 36 userdebug, SwiftShader; release AAB with debug-key dry-run signing).
5. **Accessibility**: web-shell 200% text fixed (R27); R31/R32 computed contrast audit: 20 pairs, 18 pass AA, C-1 `#title::placeholder` 1.25/1.37 and C-2 Tiptap empty-editor placeholder `--soft` at opacity .75 3.18/4.05 (web CSS; 7 opacity-state selectors unassessed); sub-48 dp web hit areas, TalkBack speech/focus walk and anti-aliased rendered-text contrast remain open; only Today + shell menu + editor audited.
6. **Security residuals**: L-04 (intent privacy edge — intent fingerprints hashed; the share-text fragment never appears in a URL/request line, is briefly in WebView URL/history in memory before the entry is replaced, and the words are sent only as page content in the capture POST), L-08 (sign-out cache clearing is a manual check; a 112 KB cache/code-cache index remains), sign-out is local-only (the device key and 7-day session stay valid until ended in Devices & keys), no third-party security audit/pinning, production user-build DevTools unverified, builds not bit-reproducible; documented code/JVM-covered limits: an identical-signature new intent arriving through recreation is treated as already handled (warm same-text re-share works), and the pure no-saved-key fallback was not separately walked (the refused-key path was).
7. **Legal**: notices in-app + repo draft; counsel pass pending; privacy policy/Data safety drafts need owner/legal confirmation.
8. **Environment**: `cargo xtask verify` **PASSED on a normal host (1 Jan 2027, 06:52)** — format, lint, 14 checks, app tests 153 files / 903 tests, app compare, all workspace tests and openspec 64/64. The in-sandbox R30 attempt failed only on 50 macOS agent-runner/sandbox tests (`ps`/`sandbox-exec`/`openpty`; `Operation not permitted`), kept for the record (`r30/VERIFY-NOTES.md`); an earlier host run hit disk full and a `pages_stay` roadmap table row, both fixed in R33 (`r33/HOST-VERIFY-PASS.md`). CI workflow not run on GitHub; R8 mapping archived but not uploaded.

## Hand-off G — What remains before the goal can be called complete

**Owner (cannot be done in this session):** sign-off + waivers; Apple/Xcode/iOS; Play upload key + App Signing + account + closed testing + listing/Data safety; public HTTPS host/cert + reviewer demo server/key; physical devices; push credentials + server work; legal pass; final version/listing/screenshots.
**Buildable remaining (not blocking the direction, not done):** push (server registration/opt-out + APNs/FCM client, credentials needed); file upload/download; Tiptap conflict banner (edits currently merge in the web client); sub-48 dp web hit areas; C-1/C-2 placeholder-contrast fixes + opacity states + rendered-text contrast measurement; TalkBack/focus-order walk on a suitable image/device; CI on GitHub; production user-build DevTools check; L-08 sign-out automation; L-06 legal pass; R8 mapping upload; iOS when Xcode exists.
**The goal is BLOCKED at round 28/28 (rev 7) on the owner-only gate: real device/store evidence and owner sign-off do not exist; all buildable work is done and `cargo xtask verify` passed on a normal host. 1.0 is NOT claimed.**

## Hand-off H — Verification for this hand-off (R29 sweep + R30–R33 checks, R28 tree, 1 Jan 2027)

Full raw output: [r29/OWNER-HANDOFF-VERIFICATION.md](../../../mobile/out/architecture/r29/OWNER-HANDOFF-VERIFICATION.md).

Independent audit: [r29/OWNER-HANDOFF-REVIEW.md](../../../mobile/out/architecture/r29/OWNER-HANDOFF-REVIEW.md) — accurate with corrections (1 error, 4 omissions, 7 nits, 0 material overclaims); **all corrections applied in this revision** (goal round, local-only sign-out, checklist/operations gaps, SameSite/toolchain caveats, attribution and documented limits).

R33 host verify: [r33/HOST-VERIFY-PASS.md](../../../mobile/out/architecture/r33/HOST-VERIFY-PASS.md) — **`verify passed` on a normal host (1 Jan 2027)**, with the roadmap `pages_stay` fix. R30 in-sandbox attempt: [r30/VERIFY-NOTES.md](../../../mobile/out/architecture/r30/VERIFY-NOTES.md) — steps, failing-test list and logs in the same folder (kept for the record).

| Check | Result |
| --- | --- |
| `cargo test --locked` mobile/core | **52** (47 unit + 5 headless_golden) pass |
| `cargo test --locked` mobile/live | **113** pass |
| `cargo test --locked` mobile/uniffi | **18** pass |
| Android JVM (`:app:testDebugUnitTest`) | **197/197** in 33 classes; BUILD SUCCESSFUL |
| Android instrumented (`connectedDebugAndroidTest`) | **12/12** (4 `FactkeepUiTest` + 8 `ShellRulesInstrumentedTest`) — measured in R28 on the same tree |
| Swift host | fixture `--smoke` ok; `web-cookie-smoke` ok; binary `ad82df21…` |
| Web build check | `cargo xtask app --check` exit 0 (153 files / 903 tests at R27 build; asset `main-DOUSsXe-.js`; dev server binary at R28 `2b490e18…`; rebuilt by the R30 test compile in place, same size, now `c6870cee…`; not bit-reproducible) |
| Gates | tokens sync; design **7/7**; snapshot **97/97** (baseline untouched, 97 entries); spec **7/37/238/244** (227 unique); smoke **20/0/4/1**; lab 12/12; `cargo xtask check` **14/14** (gates re-run in the R32 sweep; smoke/lab from R29/earlier) |
| R31/R32 contrast audit | 20 CSS text/background pairs (18 opaque + 2 same-rule opacity): **18 pass AA, 2 below** (C-1 `#title::placeholder` 1.25/1.37; C-2 Tiptap empty-editor placeholder `--soft` at opacity .75 3.18/4.05); 7 opacity-state selectors listed and unassessed; flat-fill pixel spot checks match `--bg`/`--act`/`--on`; report mode exit 0, `--check` exit 1 while C-1/C-2 are open (`r31/CONTRAST-AUDIT.md`) |
| R32 independent audit | R31 audited read-only: **4 errors, 1 overclaim, 3 omissions, 2 nits — all applied** (C-2 + opacity modelling; runbook cookie wording; R31 tool link + 3 `mobile/README` links; `user-home paths 0` phrasing; R31 gate evidence); auditor link checks 31/31 owner, 27/27 roadmap, 9/9 plan, 9/9 decision, 12/12 spec, 10/10 store, 11/11 runbook; no “1.0 complete” claim (`r32/AUDIT-REPORT.md`) |
| Android artifacts (R28) | AAB 10,414,905 B `a6332df9…`; R8 17,855,440 B `bd103aec…`; universal 17,864,317 B `52584c1b…`; debug 29,064,278 B `1d6858f0…`; R8 mapping 33,422,543 B `2a03fd22…`; user-home paths 0 (third-party toolchain registry paths remain) |
| `cargo xtask verify` | **PASSED on a normal host (1 Jan 2027, 06:52)**: format ✓, lint ✓, 14 checks ✓, app types ✓, app tests 153 files / 903 tests ✓, app compare ✓, workspace tests all targets ✓ (934-test server target: 745 passed / 0 failed / 189 ignored; `pages_stay` 4/4 after the R33 roadmap table fix), openspec 64/64 ✓ → `verify passed` (`r33/HOST-VERIFY-PASS.md`). **R30 in-sandbox attempt:** fmt/clippy/checks/app compare/openspec pass; only 50 host-sandbox tests fail (`ps`/`sandbox-exec`/`openpty`; `Operation not permitted`) (`r30/VERIFY-NOTES.md`) |
| Not run | iOS; physical devices; Play upload; CI on GitHub |

## Hand-off I — Evidence index (R19–R33)

- **Records:** [R19 design system](../../../mobile/out/design-system/R19-DESIGN-SYSTEM.md), [R20](../../../mobile/out/architecture/r20/R20-WALKING-SKELETON.md), [R21](../../../mobile/out/architecture/r21-web/R21-WEB-MOBILE.md), [R22](../../../mobile/out/architecture/r22/R22-WEB-ADAPTERS-RELEASE.md), [R23](../../../mobile/out/architecture/r23/R23-SHARE-CAPTURE.md) + [web share notes](../../../mobile/out/architecture/r23-web-share/NOTES.md), [R24](../../../mobile/out/architecture/r24/R24-RELEASE-WALK-TLS.md), [R25](../../../mobile/out/architecture/r25/R25-INTENT-FIX-REVIEW-A11Y.md), [R25 security review](../../../mobile/out/architecture/r25/SECURITY-REVIEW.md) (with §9 findings status), [R26](../../../mobile/out/architecture/r26/R26-HARDENING-SWIFT.md) + [Swift results](../../../mobile/out/architecture/r26/swift/RESULTS.txt), [R27](../../../mobile/out/architecture/r27/R27-FRAGMENT-NOINPAGE-TEXTZOOM.md), [R28](../../../mobile/out/architecture/r28/R28-NOTICES-INAPP-TESTS.md), [R29 verification](../../../mobile/out/architecture/r29/OWNER-HANDOFF-VERIFICATION.md), [R29 audit](../../../mobile/out/architecture/r29/OWNER-HANDOFF-REVIEW.md), [R30 verify attempt](../../../mobile/out/architecture/r30/VERIFY-NOTES.md), [R31 record](../../../mobile/out/architecture/r31/R31-CONTRAST-RUNBOOK.md), [contrast audit](../../../mobile/out/android/r31-web-contrast/CONTRAST-AUDIT.md), [R32 record](../../../mobile/out/architecture/r32/R32-AUDIT-SWEEP.md), [R32 audit report](../../../mobile/out/architecture/r32/AUDIT-REPORT.md), [R33 close-out](../../../mobile/out/architecture/r33/R33-FINAL-CLOSE-OUT.md), [R33 host verify pass](../../../mobile/out/architecture/r33/HOST-VERIFY-PASS.md).
- **Android evidence:** `mobile/out/android/r21-web/`, `r22-adapters/` (70) + `r22-release/` (15, incl. AAB), `r23-share/` (68), `r24-release-walk/` (56) + `r24-tls/` (17), `r25-intent-fix/` (86) + `r25-web-a11y-perf/` (15), `r26-hardening/` (61), `r27-fragment-noinpage-textzoom/` (58), `r28-notices-inapp/` (37); final artifacts in `mobile/out/android/target/` (R8, universal, debug, R8 mapping) and `r28-notices-inapp/app-release.aab`.
- **Docs:** [release plan](release-1.0-plan.md) · [roadmap](full-app-roadmap.md) · [decision](web-mobile-shell-decision.md) · [mobile README](../../../mobile/README.md) · [Android README](../../../mobile/android/mvp/README.md) · [RELEASE.md](../../../mobile/android/mvp/RELEASE.md) · [THIRD_PARTY_NOTICES.md](../../../mobile/android/mvp/THIRD_PARTY_NOTICES.md) · [live README (HTTPS loopback lab)](../../../mobile/live/README.md) · [spec README](../../../mobile/spec/screens/README.md) · `mobile/store/` drafts ([index](../../../mobile/store/README.md), [owner release runbook](../../../mobile/store/OWNER-RELEASE-RUNBOOK.md)) · [owner documents above](#hand-off-c--status-against-the-plans-completion-bars-release-gates).
- **Specs/gates:** `mobile/spec/` (7 specs / 37 states / 238 anchors / 244 evidence, 227 unique), `mobile/reference/native-baselines.json` (97 entries, round-18 note), `mobile/harness/*` gates.

## Hand-off J — Not claimed / how to read the rest

**Not claimed:** store-ready 1.0; that the goal is complete; that the current AAB is uploadable (it is debug-signed dry run); that HTTPS was proven against a public host; that any physical device, iOS build, store listing, push notification or human acceptance exists. The goal is **blocked at round 28/28** (rev 7) on the owner-only gate: owner sign-off and real device/store evidence are missing. `cargo xtask verify` **passed on a normal host (1 Jan 2027)**; the R30 in-sandbox attempt was sandbox-blocked only (see Hand-off H).

The sections below (round-16 native-app package, §§1–11) are kept **for the record** — their numbers (tests, versions, file counts) are from round 16 and are superseded by this hand-off and the R19–R32 records.

---

## Historical section — round-16 native-app package (kept for the record; superseded by the hand-off above)

## 1. Where the goal stands

| Completion criterion (roadmap §1) | Status | Why |
| --- | --- | --- |
| 1. Full mobile parity with the web/desktop client, gaps implemented or explicitly owner-waived | **NOT MET — Partial** | Core flows + 8 live routes + Page editor exist on both shells; large areas remain (see §4): Tiptap/rich text, trust/tasks actions, agents, artifacts, admin, multi-space, files, graph drawing, history restore/diff, settings depth, push/native value. No waivers recorded yet. |
| 2. One Rust core, shared by both mobile apps, reachable from the desktop/web direction, via UniFFI; lab C ABI retired; Android `DemoCore` deleted | **MET for the mobile core** | `mobile/core` (fixture) + `mobile/live` (real `/v1` transport) over UniFFI 0.32.2 (`AppHandle`/`LiveApp`); Swift host and Android app both on generated bindings; lab C ABI retired (round 5); Android `DemoCore` deleted. The desktop trial uses the full server + web client, not the mobile core (evaluated round 15, §5). |
| 3. Live server transport: real auth, Bearer/device-key storage, TLS, multi-space, errors, retries, stale/version conflicts, session expiry; fixture tests/demo only | **PARTIAL** | Real Bearer transport over loopback lab HTTP; errors/retries/offline banner/signed-out/version conflicts (page editor `both`, freshness) implemented and tested. **TLS to a real non-loopback host NOT RUN; multi-space, key expiry/revocation, Keychain/Keystore storage, offline queue/outbox, pagination, push NOT DONE.** |
| 4. Every screen/state has reference capture, semantic spec and gates; interactions, accessibility, performance tested on real devices; no open P0, no dishonest gate | **PARTIAL** | 36 states / 216 anchors / 219 evidence files / 95-entry snapshot baseline; 7 spec files; 20/0/4/1 host gate; 111 JVM + 4 UI; live lab 12/12. **Real-device runs (physical Android, iOS) NOT RUN; TalkBack/VoiceOver not run; no web references for mobile-only states; R8 release not walked; host P1s H-02/H-03/H-04 open.** |
| 5. Owner sign-off and a recorded go/no-go on a native desktop shell | **Owner sign-off PENDING / desktop go/no-go RECORDED** | The owner recorded (31 Dec 2026, `tauri now is good`) that **Tauri is the desktop path** — the native SwiftUI shell is declined (round-15 recommendation accepted). Tauri trial Part 2 work and the owner's Part 2 decisions (Apple signing, updates key, offline copy, Windows/Linux) are not started; the WebKit history fault is still unfixed. Owner sign-off on the delivered mobile scope + waivers is still PENDING. |

## 2. What was delivered in the 16 rounds

| Round | Delivered |
| --- | --- |
| 1 | UniFFI bridge (fixture `AppHandle` + live slice `LiveApp`), Swift consumer, first Android build |
| 2 | First Rust-core Android app on an emulator (fixture), generated Kotlin compiled |
| 3 | Android live mode (connect, real server), first Compose UI tests, 200% font fixes |
| 4 | Android hardening (off-main gate, in-flight, errors), Swift host on UniFFI, E3 specs + snapshot gate, perf/a11y + R8 release |
| 5 | Lab C ABI retired; live page comments on both shells; Android perf/a11y report + R8 |
| 6 | Live thread actions (add comment, reply, resolve, reopen) with server truth |
| 7 | Live **Search** route (results → Page → back) |
| 8 | Live **Journal** route (day groups, row → Page) |
| 9 | Live **Graph** route (things + connections, list reading) |
| 10 | Live **Members** route (people + agents, roles, standing) |
| 11 | Live **Trust** route (approvers, policies, waiting, 36 rules in groups) |
| 12 | Live **Page History** (versions from `/v1/page/versions`) + version-freshness fix |
| 13 | Live **Tasks** route (board grouped by doer + task detail, read-only) |
| 14 | Live **Page editor** (title + whole Markdown, version-checked save; `both` conflict keeps the draft; History grows) |
| 15 | **Desktop evaluation** (Tauri trial re-verified offline; native SwiftUI shell reuse spike) → no-go for a native shell now; conditional GO for the Tauri trial Part 2; owner pending |
| 16 | Final verification + this owner sign-off package |

## 3. What exists today

- **Shared core + transport** (`mobile/core`, `mobile/live`, `mobile/uniffi`): fixture state + live `/v1` transport; **101 live tests + 12 core tests**; CLI `factkeep-live`; UniFFI 0.32.2; staticlib 139,890,248 B; generated Swift/Kotlin.
- **SwiftUI macOS host** (`mobile/swift/Mvp`, 25 Swift files, 9,600 lines; binary **32,415,968 B**): 14 screens — Today, Inbox, Review, Page, Capture, Settings + live-only Search, Journal, Graph, Members, Trust, Tasks, Task, Edit; comments/threads/refuse-reason sheets; fixture 26 snapshots; live route smokes (edit 14/14, tasks 11/11, history 7/7, trust 10/10, members 10/10, graph 15/15, journal 13/13, search 13/13, thread 17/17, live 11/11).
- **Android app** (`mobile/android/mvp`, Compose over the same core): the same 14 screens; **111/111 JVM tests (21 classes) + 4/4 instrumented UI**; debug APK **28,037,378 B** sha256 `e61e12a4…`, R8 release **16,871,316 B** sha256 `9a05d479…` (built, not walked); emulator walks through round 14 with server truth and 0 FATAL.
- **Specs/gates/evidence**: 7 spec files, **36 states, 216 anchors, 219 evidence files (202 unique)**; snapshot baseline **95 entries** (26 Swift fixture + 8 Android fixture quality + 9 Android live + 52 live-host); host `smoke.sh` **20 pass / 0 fail / 4 not run / 1 pending**; live `lab.sh` **12/12**; evidence under `mobile/out/` (live routes, Android round evidence, perf/a11y, desktop evaluation).
- **Desktop**: evaluation done ([desktop-shell-evaluation.md](desktop-shell-evaluation.md)); Tauri trial Part 1 re-verified (offline build 34.55 s, 4/4 packed tests); native SwiftUI reuse spike (25 files/9,600 LOC, 14 s build, 32.4 MB; phone layout only stretches at 1200×900).

## 4. Parity matrix — honest status

| Area (goal) | Today on mobile | Verdict | What is missing / needs a waiver |
| --- | --- | --- | --- |
| Auth, spaces, session | Server URL + key form; Bearer over loopback; signed-out state; errors/retry banner | **Partial** | TLS to real host, multi-space, key expiry/revocation, Keychain/Keystore, session-expiry UX, offline queue |
| Today / Inbox / Review | Waiting list, detail, approve, refuse with reason; news/tasks/day strip; fixture + live | **Partial** | Not all web states: evidence/sources, stale/out-of-date, undo/history, value approvals, more filters |
| Page reading | Title, meta, standing, properties, paragraphs, comments/threads, history | **Partial** | Links/backlinks, artifacts/files, as-of/public-by, kinds, trash/restore, decisions log, rich Markdown rendering |
| Editing | Edit page: title + whole Markdown, version-checked save, History (2), conflict keeps draft | **Partial** | **Tiptap/rich text**, formatting/tables/links, new-page parity, move, trash/restore, per-part merge/conflict-merge UI, drafts |
| Find / graph | Search (text, first page), Graph list (things + connection sentences) | **Partial** | Filters/views, graph drawing, activity, kinds, pagination |
| Work (tasks/agents/tips/playbooks/trust/people/logins/join) | Tasks list+detail (read-only), Members (read-only), Trust (read-only: approvers/policies/waiting/rules) | **Partial** | **No actions** (create/claim/assign/move/answer task; trust policy/mandate decisions), agents route, tips, playbooks/runs, people/role/key admin, joining, questions |
| Admin / setup | Settings = connection form + fixture caveats only | **Mostly missing** | Server/space settings, plugins, kinds, start, trash, import/folder state, limits |
| Multi-space | Single workspace/space | **Missing** | Spaces list/switch/join, per-space state |
| Files / artifacts | — | **Missing** | Download/open/share, artifacts, uploads (owner decision) |
| Native value | Native Compose/SwiftUI screens, sheets, dark/200%/rotation QA, 44/48 dp targets | **Partial** | Push, share/capture intents, deep links, biometric lock, offline read, widgets, voice |
| Reference / specs / gates | 36 states / 216 anchors / 219 evidence; 95-entry baseline; smoke 20/0/4/1 | **Done for what exists** | No web references for mobile-only states; no specs for unimplemented areas; QA renders are not pixel baselines |
| Real device / perf / a11y | Android 16 emulator (software GPU) walks; perf/a11y report (round 4/5); 200% QA | **Partial** | **No physical Android device; iOS NOT RUN (no Xcode); TalkBack/VoiceOver not installed; R8 not walked; no release/device performance; host P1s H-02/H-03/H-04** |
| Desktop | Evaluation done; Tauri trial stands; native shell no-go now | **Done (evaluation) / decision pending** | Owner reading/decisions; WebKit history fault fix; trial Part 2 + guards; signing/updates/offline/Windows-Linux |

## 5. Desktop evaluation (round 15) — for the owner's decision

- **Recommendation:** **NO-GO** for replacing the Tauri desktop with a native SwiftUI shell now; **conditional GO** to continue the Tauri desktop trial (Part 2). **Owner go/no-go RECORDED (31 Dec 2026): Tauri is the desktop path; the native SwiftUI shell is declined.** Tauri trial Part 2 work + the owner's Part 2 decisions (Apple signing, updates key, offline copy, Windows/Linux) are not started; the WebKit history fault is still unfixed.
- **Evidence:** Tauri trial re-verified offline today (release build 34.55 s; `pack.sh --trial`; **4/4** packed tests: launch + self sign-in + persistence, origin confinement, page-cannot-call-shell, quit stops server); recorded 29 Dec limits all within (start 533 ms/1,000; first page 32/100; again 9/32; 1,000 paragraphs 73/150; typing 9/16; memory **369/400 near**; 3-min soak up to 527 MB; 2-hour use NOT RUN; 182 Safari-engine walks: 126 pass, 44 cannot be judged, 12 fail; **WebKit history fault**: blank page after ~100 history changes in 10 s, affects Safari too, fix in the web client not done). Native spike: 25 files/9,600 lines reused, 14 s build, 32.4 MB binary, 19 desktop-size renders — the phone layout only stretches (no sidebar/reflow/menus); 14 screens vs the web's 24 routes; no local-server/sign-in/packaging layer; a11y/perf unmeasured.
- **Owner decision (recorded 31 Dec 2026): Tauri is the desktop path; the native SwiftUI shell is declined.** Still open (not started): the owner's Part 2 go + Apple signing account, updates key, offline copy, Windows/Linux; the WebKit history-fault fix in the web client; Part 2 (2.0–2.6) and guards (`cargo xtask verify` desktop checks, `docs/desktop.md`, `docs/limits.md`).
- Full detail: [desktop-shell-evaluation.md](desktop-shell-evaluation.md); evidence: `mobile/out/desktop-eval/`.

## 6. Verification for this package (final round)

- **`cargo xtask verify` — NOT COMPLETED (environment: disk)** — attempted twice on 31 Dec:
  - **Attempt 1:** `== format` PASS; `== lint` (clippy `-D warnings`) PASS; `== checks` 14/14 PASS; `== app types` / `== app types of the views` / `== app tests` / `== app` packing PASS; `== tests` (`cargo test --quiet --workspace --locked`) **FAILED — No space left on device** (root `target/debug` grew to 15 GB; the disk went to 0 free).
  - **Attempt 2** after deleting 9.2 GB of incremental cache and with `CARGO_INCREMENTAL=0`: the same stages passed; `cargo test --workspace` **FAILED again — `rustc-LLVM ERROR: IO failure on output stream: No space left on device`** (the ~11 GB free on this shared machine is not enough for the whole workspace test suite; the 29 Dec desktop verification reported the same). The `== specs` step (OpenSpec `validate --all --strict`) after tests was therefore not reached.
  - `cargo clean` then released 14.8 GB; `cargo xtask check` re-ran **14/14 PASS** on the fresh build, and the root `factkeep` debug binary was rebuilt (263,660,424 B, 1m 00s) for `lab.sh`.
  - **This is not a mobile failure**; the mobile gates below are independent and pass.
- `mobile/mvp/smoke.sh` — **PASS: 20 pass / 0 fail / 4 not run / 1 pending** (host binary 32,415,968 B; 25 Swift files; 111 JVM counted; the 4 not-run items are the Android build/emulator checks the standalone gate never runs).
- `node mobile/harness/spec-gates.mjs` — **PASS: 7 specs, 36 states, 216 anchors, 219 evidence (202 unique)**.
- `node mobile/harness/check-snapshots.mjs` — **PASS: 95 entries within tolerance 8; Swift fresh min/max/mean 0/0/0.00 over 26 scenarios**.
- `mobile/live/lab.sh` — **PASS: 12 pass, 0 fail**.
- `mobile/core` **12/12**, `mobile/live` **101/101**; `cargo xtask check` **14/14**; Android from the last build **111/111 JVM + 4/4 UI** (22 XMLs, round 14 — no Android code changed in rounds 15–16).
- Desktop evaluation (round 15): offline Tauri build/pack + **4/4** packed tests; speed harness NOT RE-RUN (environment); native spike 19 renders — see §5.

- **Android** (from the last build, round 14): JVM **111/111**, instrumented Compose **4/4** (22 result XMLs); final debug APK installed and walked by the lead on a fresh lab (`Edit page` → editor → body → Save → page + History (2) → re-edit → Back; 0 FATAL). No Android code changed in rounds 15–16.
- **Desktop evaluation** (round 15): offline Tauri build/pack + 4/4 packed tests; speed harness NOT RE-RUN (environment); native spike 19 renders. See §5.
- **Not run:** iOS build/run (no Xcode), physical Android device, real HTTPS/TLS host, TalkBack/VoiceOver, store signing, release/R8 walk, 2-hour desktop use, 120 Hz/older macOS, Electron, Windows/Linux, web test suite (not in `cargo xtask verify`).

**How to get from here to a store release:** [release-1.0-plan.md](release-1.0-plan.md) — recommended 1.0 scope, release gates, 16-week milestone plan (M0 decisions/environment → M1 transport/auth → M2 feature complete → M3 quality → M4 beta/store → M5 launch), first two weeks and owner decisions.

## 7. What must happen before the goal can be called complete

1. **Owner sign-off** on the delivered scope, with explicit waivers for anything not built (see the parity matrix; suggested waiver areas: Tiptap rich text, tasks/trust write actions, agents, artifacts, admin, multi-space, files, native value like push/biometrics/offline). Until then the goal is not complete.
2. **iOS:** a Mac with Xcode 27 + simulator/device; build and run the same core over UniFFI (the Swift host is macOS-only evidence). **iOS is NOT RUN.**
3. **Real transport:** HTTPS/TLS to a real non-loopback host (not only loopback HTTP over `adb reverse`), Keychain/Keystore key storage, key expiry/revocation, session expiry; multi-space if in scope.
4. **Device/quality:** physical Android device, TalkBack/VoiceOver + focus order + Dynamic Type on real devices, store signing/bundle, release/R8 walk, device performance; close host P1s H-02/H-03/H-04 or owner-waive them.
5. **Parity waves** (owner-prioritised): Tiptap/rich text; trust/tasks write actions; agents/questions; artifacts/admin/multi-space/files; graph drawing; history restore/diff; settings depth. Each wave: core + both shells + specs/evidence/baseline + device tests.
6. **Desktop (go/no-go recorded: Tauri):** the desktop decision is settled — Tauri is the desktop path, the native SwiftUI shell declined. Follow-ups, not started and not committed: fix the WebKit history fault; complete Part 1.4 + Part 2 (2.0–2.6) + guards (3.1–3.2); owner decisions on Apple signing, updates key, offline copy, Windows/Linux. Native only if ever revisited on evidence (a concrete measured win + a funded desktop layout/server/packaging layer).

## 8. Waivers / decisions the owner is asked to record

| # | Question | Recommendation |
| --- | --- | --- |
| W1 | Is the delivered mobile scope the accepted v1 baseline, with the unbuilt areas (Tiptap rich text, trust/tasks write actions, agents, artifacts, admin, multi-space, files, native value) waived for now? | Yes — the app is a working native subset; name the waiver list and revisit in a later programme |
| W2 | Build environment: which Mac/Xcode + Android device or CI for iOS + physical-device + store work? | Needed before iOS/physical-device/store can be claimed |
| W3 | Real HTTPS/TLS host for live transport tests + key storage/expiry scope | Needed before production transport can be claimed |
| W4 | Desktop: continue the Tauri trial Part 2 (and fix the WebKit history fault), keep web-only, or fund a native shell? | **Owner answered 31 Dec 2026: Tauri is the desktop path** (`tauri now is good`); native shell declined. Part 2 work and the owner's Part 2 decisions (Apple signing, updates key, offline copy, Windows/Linux) are not started; the WebKit history fault is still unfixed. |
| W5 | Push, biometric lock, offline read, uploads, agent execution on phone — product/security decisions | Defer/waive in v1 unless required |

## 9. Residual limits and known debt (honest)

- Android evidence is emulator-only (API 36 arm64, software GPU); WhatsApp/TalkBack/VoiceOver, keyboard/IME and physical-device performance are not measured. R8 release is built but not walked. Swift host a11y is source/label checks only; VoiceOver and 200% Dynamic Type are NOT RUN.
- Live tests run against loopback lab servers over HTTP; TLS/auth hardening, key storage, multi-space and offline queueing are not proven. Push/notifications are absent.
- Web references exist only for Today-empty; mobile-only/live states have no web pixel references. QA renders are evidence, not a baseline; dark/200% Android baselines are recorded hashes of existing emulator evidence, not a fresh run.
- Known bugs/debt: host P1s H-02 (Dynamic Type/fixed fonts), H-03 (focus ring), H-04 (page hierarchy); mobile-only pages render the summary and body first paragraph twice when equal (seen on Android Chioggia); relative timestamps age in snapshots; the editor edits raw stored Markdown (a seeded `# Title` heading is visible in the body field); merged `Versions A–B` and various non-To-do task states are unit-tested only; `more`/pagination is a note only; `joined` toast is core-tested only.
- Mobile fixes are in-tree working-tree files. **[R33 update: the owner asked to keep the mobile work on the branch and push it — committed as `a5949765` and pushed to `origin/add-past-views` (1 Jan 2027); `mobile/` and `docs/research/mobile/` are now tracked; other uncommitted work on the branch was left untouched.]**

## 10. How to reproduce this verification

```bash
# mobile gates (from the repo root)
CARGO_HOME=/tmp/fk-cargo-home cargo test --manifest-path mobile/core/Cargo.toml
CARGO_HOME=/tmp/fk-cargo-home cargo test --manifest-path mobile/live/Cargo.toml      # 101
node mobile/harness/spec-gates.mjs                                                # 7 / 36 / 216 / 219 (202 unique)
node mobile/harness/check-snapshots.mjs                                           # 95 entries
mobile/mvp/smoke.sh                                                               # 20 pass / 0 fail / 4 not run / 1 pending
mobile/live/lab.sh                                                                # 12 pass, 0 fail
CARGO_HOME=/tmp/fk-cargo-home cargo xtask check                                   # 14/14
CARGO_HOME=/tmp/fk-cargo-home cargo xtask verify                                  # final-round result in §6
```
- Android rebuild: `source /tmp/fk-android-toolchain/env-android-rust.sh; mobile/android/mvp/scripts/build-rust.sh` then Gradle `:app:assembleDebug :app:assembleRelease :app:testDebugUnitTest :app:connectedDebugAndroidTest --no-daemon` (JDK 21, Android SDK 36, Gradle 8.13, emulator `fk-api36`).
- Desktop evaluation: reproduce the offline Tauri build/pack/tests from `mobile/out/desktop-eval/README.md` (cached crates; `CARGO_HOME=$HOME/.cargo`, `CARGO_NET_OFFLINE=true`).
- Host binary rebuild: `mobile/mvp/run.sh --build-only` (staticlib is rebuilt when core/live/uniffi sources are newer).

## 11. Evidence index

- Roadmap + round logs: [full-app-roadmap.md](full-app-roadmap.md); MVP report [mvp-report.md](mvp-report.md); review [mvp-review.md](mvp-review.md); plan [plan.md](plan.md); desktop [desktop-shell-evaluation.md](desktop-shell-evaluation.md).
- Mobile: `mobile/core`, `mobile/live` (README + CONTRACT), `mobile/uniffi`, `mobile/swift/Mvp` (README), `mobile/android/mvp` (README), `mobile/spec/screens/`, `mobile/reference/native-baselines.json`.
- Evidence under `mobile/out/`: `mvp-live-{comments,threads,search,journal,graph,members,trust,history,tasks,edit}/` (round notes + renders), `mvp-live-shots/` (52 live-host renders), `android/{perf-a11y,r10-live-members,r11-live-trust,r12-live-history,r13-live-tasks,r14-live-edit}/`, `android/test-results/` (22 XML), `android/target/` (APKs), `desktop-eval/` (Tauri + SwiftUI spike).
- Round 12–14 notes: `mobile/out/mvp-live-history/R12-HISTORY.md`, `mobile/out/mvp-live-tasks/R13-TASKS.md`, `mobile/out/mvp-live-edit/R14-EDIT.md`; Android round notes `R12-LIVE-HISTORY.md`, `R13-LIVE-TASKS.md`, `R14-LIVE-EDIT.md`.