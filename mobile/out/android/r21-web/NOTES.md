`# Android web-app mode — round 21 evidence (task-72, 2026-12-31)

**Status: PASS on the Android 16 / API 36 arm64-v8a emulator (emulator-5554), debug APK walked,
release APK spot-checked.** The live workspace now opens the current Factkeep web app (the full
product, already phone-aware) inside a WebView in the native shell; the native Compose live
screens remain reachable (shell menu > Native screens / native Settings > Open web app); fixture
mode is unchanged native. No core/uniffi/tokens/design/harness/spec/baseline edits;
`scripts/build-rust.sh` not run. The lead updated `mvp-gates.mjs` for the round-21 allowance.

## Files

- **New `web/WebSignIn.kt`** — the native sign-in contract: `originOf`, `isSameOrigin`,
  `resolveLocation`, `cookieHeader`, `pickSetCookie`, `parseSignInResponse` (pure, JVM-tested) and
  `post` (HttpURLConnection, no redirect following, 5 s connect / 8 s read, off-main).
- **New `web/WebSession.kt`** — CookieManager `installCookie` (full server Set-Cookie + flush),
  `flushCookies`, `clearCookies` (removeAllCookies + WebStorage.deleteAllData), no key material.
- **New `state/ViewModeStore.kt`** — persisted view mode (`web` default, `native`) and the last web
  origin (cookie-only sessions).
- **New `ui/web/WebAppScreen.kt`** — Compose `AndroidView(WebView)`: full screen inside the
  safe-drawing insets; JS + DOM storage + database on; cookies first-party only
  (`setAcceptThirdPartyCookies(false)`); no file/content access; mixed content never; text zoom 100,
  pinch-zoom controls off; first-load spinner only; native error state with Retry / Change server
  for main-frame load errors; external links (not same origin) → system `ACTION_VIEW`; system Back
  → `goBack()` or the native shell menu at the root. The native **shell menu**: Reload web app ·
  Open web app (Today) · Native screens · Sign out on this device · Change server (Connect).
- **`state/AppViewModel.kt`** — new `AppUiState.Web(origin, url, error, signingIn, generation)`;
  web sign-in / auto sign-in / retry / openWebApp / openNativeScreens / signOutWeb /
  changeServerFromWeb; cookie clearing in disconnect; origin persistence.
- **`MainActivity.kt`** — `WebView.setWebContentsDebuggingEnabled(BuildConfig.DEBUG)` (true in
  debug, explicit false in release); the round-20 `ui_tree` extra still works.
- **`FactkeepApp.kt`** — routes `AppUiState.Web` to `WebAppScreen`, passes `onWebPageSeen`.
- **`ui/screens/SettingsScreen.kt`** — native live Settings layer: **Open web app** row at the top
  of Live session (fixture/native screens unchanged otherwise).
- **New `web/WebSignInTest.kt`** — 12 JVM tests for origin/location/cookie/response parsing.
- Docs: README round-21 section/top/rows/debt/tests/summary, PERF-A11Y round-21 APK row.
- Cleartext: manifest unchanged — `usesCleartextTraffic="false"` + network security config allows
  cleartext only for `127.0.0.1` / `localhost`; the WebView (and the native sign-in POST) therefore
  work on the loopback lab and stay HTTPS-only for every other host.

## Flow (as walked)

1. **Connect** (fixture Settings, existing form). In web mode `connect()` does NOT build a native
   LiveApp: it POSTs `/sign-in` natively with the typed key, validates the answer, and:
   - **303 + Location + Set-Cookie** → saves the sign-in in the Android Keystore (as before), installs
     the cookie in WebView, opens `{origin}{Location}` (`/today`; a `/{space}/today` Location is
     kept). Log: `web sign-in: signed in, opening http://127.0.0.1:4882/today`.
   - **401/403** → shows the server's own sign-in page in the WebView (`{origin}/`) so the user can
     paste a person's key there; no Keystore key is saved.
   - **unreachable / server error** → native error state "The server didn’t answer" with the
     friendly message, the origin, **Try again** (retries the native sign-in; the typed key is held
     in memory only until retry/leave) and **Change server** (Connect form).
2. **Relaunch with a saved sign-in** (web is the persisted default): no fixture, no typing — the
   app shows the native "Opening the web app…" spinner, POSTs `/sign-in` on Dispatchers.IO, installs
   the cookie and loads the Location. Daemon log: `web sign-in: signed in, opening
   http://127.0.0.1:4882/today`. If the key is refused the saved key is forgotten and the server
   sign-in page loads; if the server is unreachable the native error with Retry shows.
3. **Sign in inside the WebView form** (the server's sign-in page, e.g. after the wrong-key path):
   the form is a normal `POST /sign-in` inside the WebView; the cookie lands in the WebView store.
   Because there is no Keystore key for this path, the shell remembers the **last web origin**; the
   next launch reopens `{origin}/today` without typing. If the session cookie has ended, the server
   itself serves the sign-in page for `/today`. Verified: `web-signin-via-web` → force-stop →
   `web-cookie-relaunch` (web Today, no typing).
4. **Sign out on this device** (shell menu): clears WebView cookies + DOM storage and the stored
   key/origin, closes the native LiveApp, and shows the **existing signed-out block** ("You’re
   signed out", the address, "No workspace data is shown while signed out.", "Back to demo").
   "Back to demo" (disconnect) also clears cookies and returns to the native fixture.
5. **Native screens** (shell menu): persists native mode and opens the existing native live UI with
   the saved key (LiveApp auto sign-in). If there is no saved key (WebView-form sign-in), the native
   Connect form opens with a notice. Native live Settings now has **Open web app**, which closes
   the native live session and returns to the web app (native sign-in with the saved key, or the
   server sign-in page when there is none).
6. **Change server (Connect)**: clears cookies/key/origin and opens the native fixture Settings
   connect form (old address prefilled) so a different server/key can be entered.
7. **Server down**: auto sign-in unreachable → native error with Retry; a main-frame WebView load
   error → native "The web app didn’t load" with Retry (reload) / Change server. Restarting the lab
   and tapping Try again recovers the web Today.

## Cookie / sign-in behaviour

- Server answer (verified with curl and in the app): `303 See Other`, `Location: /today`,
  `Set-Cookie: factkeep-4882=<64 hex>; Path=/; HttpOnly; SameSite=Strict; Max-Age=604800`.
  Wrong key: `401` + sign-in page; agent/non-person key: `403` + sign-in page.
- The app hands the **full Set-Cookie value** (pair + attributes) to
  `CookieManager.setCookie(origin, header)` and calls `flush()`. The WebView sends the cookie on the
  next load (authenticated `/today` renders). Attribute retention cannot be read back from the
  app (`getCookie` returns only `name=value`); the same-origin session works and survives
  force-stop (cookie-only relaunch). Cookies are first-party only; third-party cookies are off.
- No key is ever put in the WebView, a URL, a log or a preference: the key goes only into the
  native POST body; the cookie is the browser session. The DOM storage/cookies are cleared on
  sign-out, disconnect and change-server.
- Cleartext: only loopback; other hosts HTTPS-only (manifest/security config unchanged).

## WebView viewport-unit shim (emulator bug)

On this AVD's WebView 133 (Android 16, userdebug) **all CSS viewport units compute to 0**:
`100vh / 100dvh / 100svh / 100lvh` → 0 while `innerHeight` = 818 (also on a `data:` URL and in the
AOSP WebView Browser Tester, so it is the WebView/system image, not the app or the web CSS). The web
app's `main{height:100dvh}` therefore collapsed to 0 and only the frame bar painted (screenshots
from that state were removed). The shell now injects a small shim on `onPageFinished` (and on
layout resize): it probes `100vh`; if it is positive (real devices) it does nothing; if it is 0 it
rewrites the CSSOM rules that use vh/dvh/svh/lvh to px from `innerHeight` (15 rules here; original
values remembered so a resize recomputes). Log: `viewport units: "shimmed 13"` (15 in dark). No
DOM content, key or network is touched. With the shim the web app renders correctly, light and
dark. NOTE: this is a compatibility shim for the broken emulator WebView; on a normal device it is
a no-op.

## Release debug check

- Debug: MainActivity passes `true` → DevTools socket present (used for the CDP investigation).
- Release R8: package is not debuggable (flags `HAS_CODE ALLOW_CLEAR_USER_DATA`), manifest has no
  android:debuggable; the dex contains one `setWebContentsDebuggingEnabled` reference (the explicit
  call with `BuildConfig.DEBUG == false`). The earlier release build that had no call at all
  behaved the same.
- On this emulator (`ro.build.type=userdebug`, `ro.debuggable=1`) the WebView still exposes
  `webview_devtools_remote_<pid>` and answers `/json` for the release app — with or without the
  app's call, i.e. the debug system image enables WebView DevTools system-wide. The app's own
  release flag is off; a production user build defaults off and the app passes false. See
  `release-check.txt`.

## Evidence (46 files)

PNG + UI XML: `web-today` (web Today), `web-auto-today` (relaunch auto sign-in, no typing),
`web-dark-today` (system dark → web dark), `web-page-chioggia` + `web-page-edited` (Tiptap page,
body text edited in the WebView: "…a little salty.Tiptap works in WebView."; the earlier walk's
edit had already been saved so the text appears twice), `web-pages-list`, `web-find-empty`,
`web-search-results` (Find "chioggia" → Chioggia in Notes, 1 page; New page / Ask options),
`web-review` (What waits: How we work here, approve text, whole text, touches),
`web-shell-menu`, `native-screens-today` (native live Today after Native screens),
`web-reopened` (back to web via native Settings > Open web app), `web-error-retry` (native error,
server down), `web-error-recovered` (Try again), `web-signout` (existing signed-out screen),
`web-signin-page` (server sign-in page in the WebView after a wrong key), `web-signin-via-web`
(signed in through the WebView form), `web-cookie-relaunch` (relaunch after cookie-only sign-in),
`web-change-server` (fixture Connect form), `final-fixture-today`. Also `release-web-today.png`/
`release-web-today-ui.xml` (earlier release build), `release-web-today-final.png` (final release),
`release-check.txt`, `logcat-r21.txt` (0 FATAL EXCEPTION), `NOTES.md`.

## Tests / gates / APKs

- **154/154 JVM** (27 classes: 142 + `WebSignInTest` 12), **4/4 instrumented**; 28 XMLs in
  `mobile/out/android/test-results/` (27 JVM + 1 instrumented).
- **Debug APK** `app-debug-live.apk` **29,304,033 B**, sha256
  `65b11a8b6a6fcab1172f02a79e0ed90ee936de95d399ba26e899418d48edaa4f` — walked; installed hash matched.
- **R8 release** `app-release-r8.apk` **17,851,336 B**, sha256
  `131af71edb4a2de1ef8cdb1949f1747cd49bfcb27442d9672100061d8e7c1606` — built; web mode works on it
  (fixture Settings → Connect → web Today, 134,211 non-white body pixels); ignores `ui_tree`/`gallery`
  as before. Earlier intermediate builds: debug `fedeecdf…` 29,304,033 B, release `0878b322…`
  17,851,336 B.
- Gates: see README round 21 for the final numbers; design-tokens in sync, design-system-gate 7/7,
  spec-gates 238/238, check-snapshots 97/97 (fixture/baseline unchanged), cargo xtask 14/14.

## Not covered

- Pinch zoom: WebView default (`builtInZoomControls=false`, `supportZoom=true`, `textZoom=100`) —
  no pinch-zoom controls; system font scale does not scale web text (not 200%-tested).
- External links → system browser: implemented with `shouldOverrideUrlLoading` + `ACTION_VIEW`, not
  exercised on the walked pages (no external link was tapped; the AOSP image may have no browser).
- A sign-in made inside the WebView form stores no Keystore key; relaunch works only while the
  cookie lasts (then the server's sign-in page shows). The Keystore-saved path is the native POST.
- Dark captured only for Today (light for editor/search/review); no 200%/rotation/long-text web
  walk; IME resize re-applies the shim but was not captured.
- Release DevTools socket is served by the userdebug emulator system-wide (see above).
- TalkBack/focus order, rendered contrast, physical device, HTTPS/TLS, iOS, performance, Swift
  side (mvp-swift), human review (PENDING).
- Clean-up: fresh lab 4882 stopped; app data cleared; emulator left on legacy fixture Today with
  the final debug APK; font 1.0, night no; Gradle build dirs cleaned; APKs/XMLs copied out.
