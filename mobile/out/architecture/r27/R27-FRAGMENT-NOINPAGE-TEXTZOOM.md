# Round 27 — share via URL fragment (M-03), native Connect instead of in-page key entry (M-02), 200% web text zoom + notices/store drafts (2027-01-01)

**Status: PASS — M-03 (share text no longer in the GET query; it travels in the URL fragment and is cleared from history), M-02 (the server's in-page key-entry form is never shown: no/refused/failed sign-in goes to the native Connect form) and the R25 accessibility gap for 200% text (web content now follows the system font scale) are implemented, tested and walked on the release artifact over HTTPS. JVM 197/197 (33 classes). L-06 is partly done (third-party notices file written; legal pass + in-app bundling pending); store/release drafts are in `mobile/store/`. Still open from the R25 review: L-04, L-06 (legal/bundling), L-08. NOT a store release: debug-key dry-run signing; owner key/Play upload/Play App Signing, public HTTPS host, iOS and physical devices remain owner-blocked. Owner sign-off PENDING; goal active 22/28; 1.0 NOT complete. Native baseline unchanged (97/97, no re-record).**

On the web-mobile shell path ([decision](../../../../docs/research/mobile/web-mobile-shell-decision.md), [R26](../r26/R26-HARDENING-SWIFT.md)), this round closed the remaining share/key-entry privacy findings and the 200% text gap.

## A. Web side — fragment capture + history replace (lead)

- `web/app/sharing/words.ts`: `textFromHash(hash)` parses `#text=<encoded>` (a fragment never leaves the browser — it is not sent to the server or a proxy log); `captureTextOf(query, hash)` / `hasCaptureText(query, hash)` take the fragment first and keep the older `?text=` query as a fallback for old links.
- `web/app/app.tsx`: `/new` routes to `ShareCapture` when the fragment **or** query carries words.
- `web/app/sharing/capture.tsx`: once the words are read, the history entry is **replaced** (`history.replaceState(history.state, "", location.pathname)`) so Reload/Back cannot replay the capture or leave the shared words in the WebView history; the page is created through the existing `POST /api/page/save` body.
- **Tests/build:** 153 files / **903 tests** (new fragment/priority test); `cargo xtask app` OK; new asset `main-DOUSsXe-.js`; `target/debug/factkeep` rebuilt 263,660,424 B sha256 `2b490e18d5580324fc26e2c817ca5f058c9161abb3612063e644c9144e105174`; lab server on 4951 restarted on it; `/new` is served with the new SPA.

## B. Android — M-03, M-02, text zoom (mvp-android, task-82)

- **M-03 (fragment):** `WebShare.pathFor` → **`/new#text=<encoded>`** (encoding/cap/trim unchanged); `isCapturePath` covers `/new#text=` and old `/new?text=`; `redact` covers both (logs `/new#text=…`). `WebShareTest` 11 (asserts no `?`/`?text=`, old links recognised, redaction).
- **M-02 (no in-page key entry):** new pure `SignInFallback` (4 notices + `whyForSignInPage` / `whyForAuthFailure`; 3 JVM tests). `AppViewModel.onSignInPageSeen` / `launchWebSignIn` AuthFailed / re-auth failures now open the **native Connect form** for the same origin with a notice (no saved key → “Sign in with your key to open the web app.”; stored key refused → key cleared + “The server didn't accept the stored key. Enter it again.”; manual key refused → “The server didn't accept that key. Check it and try again.”; unreachable → server-didn't-answer notice), clearing cookies, resetting the re-auth guard and **keeping the intended path pending** (`showConnectFallback`); `WebAppScreen` keeps the WebView **invisible until the sign-in probe says it is the app**, so the server sign-in form is never displayed. Session-expiry auto re-auth with a stored key, pending deep link/share applied after Connect, Change server, sign-out and first-run Connect still work.
- **200% web text (R25 a11y gap):** new pure `WebTextZoom.zoomFor(fontScale)` = `round(fontScale*100).coerceIn(50, 200)` (NaN/≤0 → 100; 1.0 → 100, 2.0 → 200; 4 tests), applied to `webView.settings.textZoom` on WebView creation and via `LaunchedEffect(fontScale)`. The web content now follows the system font scale (previously only the system bars scaled).
- **Tests:** **JVM 197/197** in 33 classes (R26 189 + `WebShareTest` +1 + `SignInFallbackTest` 3 + `WebTextZoomTest` 4); UI 4/4 from R23 (not re-run).
- **Artifacts (final R27 build; one earlier iteration superseded — all walk evidence from this build):**

| Artifact | Size | sha256 |
| --- | --- | --- |
| AAB (`r27-.../app-release.aab`; raw+extracted home paths 0) | **10,405,219 B** | `b3c657056d8676c36eb8c41100bc1daac49d219985ed81ee5b32e49f26fce622` |
| R8 release APK (`target/app-release-r8.apk`) | **17,852,076 B** | `57f4af166d02e8bc0a726f7778e4a00b851dac7107f75e728397480808ea9433` |
| Universal APK from the AAB (`target/app-release-aab-universal.apk`, walked) | **17,864,241 B** | `6fa2805b0e400a6ab1d1eda33e8cd0b27627a74c774e4e95c5fdcc8f98ec5846` |
| Debug APK (`target/app-debug-live.apk`) | **29,128,689 B** | `087849e90c4cbe4831c536f1188c2c96c665c97efbc03dac596219cd92d087fd` |

  R26 artifacts (`958c8421…` / `fbe0db0e…` / `7a73c0ed…` / `b39bbd32…`) superseded. `bundletool validate` PASS; `versionCode 2` / `0.2.0-web`; universal installed cleanly from the AAB, not debuggable (`run-as` refused); `.so` remap unchanged; home paths **0** in AAB (raw+extracted), R8, universal and debug.

## C. HTTPS walk on the release artifact from the final AAB

TLS lab `https://127.0.0.1:4950` → `http://127.0.0.1:4951` (`--behind-tls-proxy`; the new binary; CA trusted for this boot), fresh app state.

- **M-03 (share):** share text → `share: pending capture (52 chars)` → **`share: loading https://127.0.0.1:4950/new#text=…`** → page **`share-mybtxun3-9mq5`** (total 4; the lab already held a pre-rebuild share page) + truth doc/CLI; the TLS proxy log shows only **`GET /new HTTP/1.1`** (no query, no fragment); `grep -c` for `fragment`, `seed supplier`, `R27`, `text=`, `?text=` in proxy.log/server.log/server-new.log = **0**; rotate landscape/portrait → total 4, **0 replay log lines**; **Back → Today** (the capture history entry was replaced, so `/new` is skipped; no second capture, total 4); **Reload → Today** (total 4); only **2** `GET /new` lines across both walk builds, never with text.
- **200% font:** `font_scale 2.0` → force-stop/relaunch → auto sign-in → Today + editor screenshots; editor title node **84 → 171 px**, body **320 → 561 px** (wraps/scrolls); font scale reset to 1.0.
- **M-02 (positive):** 4951 restarted → deep link → `session expired: sign-in page at /pages/notes/chioggia; re-signing in once` → `session re-auth ok; reloading https://127.0.0.1:4950/pages/notes/chioggia` → Chioggia.
- **M-02 (stored key refused):** ended the `people/ana` key + added a new key + restarted 4951 → deep link → `session re-auth refused (key not accepted); opening native Connect (no in-page sign-in)` → **native Connect** with notice “The server didn't accept the stored key. Enter it again.”, **no server sign-in-form text on screen**, server `POST /sign-in 401` → new key → `web sign-in: signed in, opening https://127.0.0.1:4950/pages/notes/chioggia` → **the intended page** (pending kept; the first iteration opened Today — fixed mid-round).
- **M-02 (manual wrong key):** Change server → wrong key → `web sign-in: key refused; opening native Connect (no in-page sign-in)` → Connect notice “The server didn't accept that key. Check it and try again.”, no server form → correct key → Today.
- `logcat-r27.txt`: **3,070 lines, 0 FATAL**, 0 key hits, 0 home paths. Evidence `mobile/out/android/r27-fragment-noinpage-textzoom/` **58 files** (AAB, hashes, aab dumps, build log, package facts, home-path check, `share-logs-grep.txt`, walk summary, PNG+UI XML per step, pages/truth JSON, logcat, gates, NOTES). Android README round-27 (1,491 lines, 39/39 anchors) + `RELEASE.md` updated; lead addendum noted M-05/L-02 fixed on Swift in R26.

## D. L-06 (partial) + store/release drafts (lead)

- **[THIRD_PARTY_NOTICES.md](../../android/mvp/THIRD_PARTY_NOTICES.md)** (new, draft for legal): Android/Kotlin dependencies (AndroidX/Compose/Kotlin Apache-2.0; JNA 5.17.0 dual LGPL-2.1-or-later / Apache-2.0 — Factkeep elects Apache-2.0, flagged for counsel; test-only deps) + **91 shipped Rust crates** with licences from their `Cargo.toml` (incl. UniFFI 6 crates MPL-2.0; aws-lc/rustls/ring; the 6 `factkeep-*` MIT OR Apache-2.0); notes the excluded `META-INF/AL2.0`/`LGPL2.1` attribution and the Swift (system frameworks + same Rust staticlib) and web (served, not embedded) scope. **Remaining:** legal pass; bundle it in APK assets + About screen.
- **`mobile/store/`** (drafts; nothing filed): `PRIVACY-POLICY-DRAFT.md` (data map, device storage, local-only sign-out, placeholders for owner/legal), `PLAY-DATA-SAFETY-DRAFT.md` (form answers; flag: the self-hosted-server “collection” question needs owner/legal; encryption in transit; deletion; no ads/analytics/crash), `STORE-LISTING-DRAFT.md` (name, descriptions, review-access plan with demo server/key, screenshot list, content rating, Apple 4.2 note, release checklist), `RELEASE-NOTES-0.2.0-web.md` (what this build is, highlights, verified evidence, known limits, install/upgrade), `README.md` index.

## Verification

| Check | Result |
| --- | --- |
| M-03 | `/new#text=…` fragment; proxy/server logs: `GET /new` only, **0** share words; Back → Today (no recapture); Reload → Today; rotate total unchanged, 0 replay logs |
| M-02 | auto re-auth still works; refused stored key → native Connect (notice, no server form, `POST /sign-in 401`), new key → intended page; manual wrong key → Connect notice |
| 200% text | editor title 84→171 px, body 320→561 px; reset to 1.0 |
| JVM / UI | **197/197** (33 classes); UI 4/4 from R23 (not re-run) |
| Artifacts | AAB 10,405,219 B `b3c65705…`; R8 17,852,076 B `57f4af16…`; universal-from-AAB 17,864,241 B `6fa2805b…`; debug 29,128,689 B `087849e9…`; home paths 0 |
| Web | 153 files / 903 tests; asset `main-DOUSsXe-.js`; binary 263,660,424 B `2b490e18…` |
| Gates | tokens sync; design 7/7; spec 7/37/238/244; snapshot 97/97; smoke 20/0/4/1; `cargo xtask check` 14/14; lab 12/12 |
| Evidence | `r27-fragment-noinpage-textzoom/` 58 files; notices + 5 store docs |

## Honest limits / still open

- **Still open from the R25 review:** **L-04** (intent-handling privacy edge; fingerprints are SHA-256), **L-06** legal pass + in-app bundling (repo notices drafted), **L-08** (no Android instrumentation assertion for sign-out clearing; R27 adds JVM tests for fallback notices + text zoom; Swift cookie smoke from R26). M-05/L-02 were fixed on the Swift host in R26 (not open; `--web` over HTTPS, iOS and the Keychain round-trip remain unverified).
- **M-03 residual:** the fragment is briefly in the WebView's own URL/history in memory before the entry is replaced (never sent to the server; not a claim against a compromised WebView or screen recorder); the server still has its own sign-in page for browsers; Back from the created page lands on **Today** (the capture entry was replaced), not `/new` Tasks.
- **M-02 residual:** the server's in-page sign-in form still exists for browsers (the shell never displays it; WebView is kept invisible until the probe says “app”); “no saved key” fallback exercised via the refused-key and manual-wrong-key paths (a pure no-key expiry path is covered by the same `showConnectFallback` code + JVM tests, not separately walked on device).
- **200% text:** scales the whole web page (text zoom); layout reflows/scrolls; tested at 1.0 and 2.0 only; **sub-48 dp web hit areas remain** (shared web CSS; not changed this round); TalkBack absent on the AOSP image; rendered contrast not measured.
- Not a store build: debug-key dry-run signing; no owner key/Play upload/Play App Signing; universal APK only (not Play-delivered splits); R8 mapping not archived; builds not bit-reproducible; physical device, production-user-build DevTools, full dark/TalkBack/contrast pass, release performance, iOS, process death during capture not covered; `cargo xtask verify` **NOT COMPLETED**; human review PENDING.

## Next

R28: remaining L-08 (instrumented sign-out coverage) / L-04, L-06 in-app notices + legal, then push groundwork or file upload/download; final rounds: refresh the owner sign-off package + release docs with the R27 build, and keep the owner-blocked list explicit (upload key/Play, public HTTPS host, iOS/Xcode, physical devices, push credentials, sign-off). Goal active 22/28; 1.0 NOT complete.
