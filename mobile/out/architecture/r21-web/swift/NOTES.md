# Round 21 — Swift `--web` shell (task-71)

Owner direction: **the mobile app presents the current web app** (the full product — every
screen, Tiptap editor, search, history — already phone-aware) inside the native shell;
native stays native for platform services (sign-in now; Keychain/push/share later). This
round adds `--web URL` to the macOS host: a **WKWebView shell** at 390×844 hosting the web
app served by the same Factkeep server (`mobile/live/serve.sh` / the lab). The macOS
WKWebView host is the testable proxy for an iOS WKWebView shell (no iOS build here).

Final binary **39,652,720 bytes** (21:03), **33 Swift files** under `mobile/swift/Mvp/`.
Flag **default off**: the native host (fixture/live/UiTree), every native smoke, the 26+48
PNG sets and the 97-entry baseline are unchanged. No core/live/uniffi/android/harness/spec/
tokens/baseline/root-doc edits by this task (the lead updated `fixture-only-clean` in
`mobile/harness/mvp-gates.mjs` for the round-21 allowlist).

## Files

- **new** `mobile/swift/Mvp/WebShell.swift` (832 lines): `fkWebOrigin`, key loading, native
  sign-in `fkWebSignIn`, `FKWebController` + `FKWebHost` + `FKWebLoadingView` +
  `FKWebErrorView`, `fkWebInstallMenu`/`FKWebMenuTarget`, `FKWebAppDelegate`, `fkRunWebGUI`,
  `fkRunWebSnapshots`, JS probe/pump helpers.
- `mobile/swift/Mvp/main.swift`: `--web` parsed into `webURL`; help text; `fkMain` dispatches
  `--web` + window/`--gui-smoke` → `fkRunWebGUI`, `--web` + `--snapshot` → `fkRunWebSnapshots`,
  help; other modes print a message and exit 2.
- `mobile/swift/Mvp/run.sh`: `-framework WebKit` link flag; cases `web URL [KEYFILE]
  [appearance] [--remember]`, `web-snapshot DIR URL [KEYFILE] [--remember]`,
  `web-gui-smoke URL [KEYFILE] [seconds]`; usage lines.
- `mobile/swift/Mvp/README.md`: round-21 intro, quick start, flags, files rows, Round 21
  section, verification bullet, scope, NOT-verified bullet.
- `mobile/out/architecture/r21-web/swift/`: this evidence directory.

## Evidence (10 PNGs + 25 check files)

PNGs were captured with `WKWebView.takeSnapshot` at 390×844 content; the PNGs are 780×1688
(2× backing). All probes are read-only DOM/location/media reads; the key and cookie are
never injected into JavaScript.

| PNG | Loaded | Probe |
| --- | --- | --- |
| `web-signin-light/dark.png` | server sign-in page (`/`, non-persistent store, no key) | title `Sign in to Factkeep`, `signInForm:true`, nodes 0, `dark` false/true |
| `web-today-light/dark.png` | `/today` (signed-in) | title `Today · Factkeep`, nodes 102, `signInForm:false`, no editor, light `bodyBg rgb(255, 255, 255)` / dark `rgb(25, 25, 25)` |
| `web-page-light/dark.png` | `/pages/notes/chioggia` | title `Chioggia · Factkeep`, nodes 69, **`editor:true`** (Tiptap `.ProseMirror` in the DOM) |
| `web-search-light/dark.png` | `/pages?find=chioggia` | title `Found · Factkeep`, nodes 42, `find:true` |
| `web-error-light/dark.png` | bad key (`fk_wrongkey_…`, key not real) | native error view “Couldn’t open the web app”, Retry / Open sign-in page |

`checks/web-snapshot.json` is the `--web --snapshot` report (`ok:true`, `signedIn:true`,
`location:"/today"`, `signIn` cookie facts, 8 scenario entries with probes and pixel sizes);
`checks/web-gui-smoke.json` is the real-window check (`ok:true`, `state:"ready"`,
`windowVisible:true`, `contentWidth:390`, `contentHeight:844`, probe path `/today`, nodes 102,
`dark:true` — the OS is in dark mode, `--appearance` default `system`);
`checks/web-gui-smoke-remember.json` is `--web … --remember --gui-smoke` (`ok:true`, state
ready — the Keychain save failed non-fatally, see below).

## Sign-in + cookie (native; the key is never in the WebView or JS)

The server flow (curl recon at 20:53, saved under `checks/web-http-*` with the cookie value
redacted):

1. `GET /` with `Accept: text/html` → `200`, sign-in page (`<form method="post"
   action="/sign-in">`, hidden `to`, `<input id="key" name="key" type="password">`).
2. `POST /sign-in` with `Origin: http://127.0.0.1:4880`, `Accept: text/html`,
   `Content-Type: application/x-www-form-urlencoded`, body `key=<key>` → `303 See Other`,
   `Location: /today`, `Set-Cookie: factkeep-4880=<token>; Path=/; HttpOnly;
   SameSite=Strict; Max-Age=604800`.
3. `GET /today` with the cookie → `200` SPA HTML: `viewport width=device-width, initial-scale=1`,
   `color-scheme light dark`, `<div id="app">`, `/built/main-*.js`, `/built/main-*.css`.

`fkWebSignIn` repeats step 2 natively on a background queue: ephemeral `URLSession` with
`httpShouldSetCookies = false`, no cookie storage, and a `URLSessionTaskDelegate` that returns
`nil` from the redirect callback (so the `303` itself is read). It sends the three headers
and the form body (`key` percent-encoded with RFC 3986 unreserved characters), reads the
`Location` and `Set-Cookie` response headers, builds an `HTTPCookie` via
`HTTPCookie.cookies(withResponseHeaderFields:for:)` and returns `(cookie, location)` or a
clear failure message. It never logs, prints or stores the key (the key is read only from
`--key-file` — which wins — or a Keychain entry saved for this origin by `--remember`).

`FKWebController.start()` then sets the cookie on
`webView.configuration.websiteDataStore.httpCookieStore` (`WKWebsiteDataStore.default()`,
shared across the shell) and loads `{origin}{location}`. Snapshot report: cookie name
`factkeep-4880`, path `/`, `httpOnly:true`, `secure:false` (loopback HTTP), `expires:true`
(Max-Age), `location:"/today"`; the signed-in probes land on `/today` with no sign-in form,
which is the proof the cookie is being sent. **SameSite=Strict is not representable in
Foundation `HTTPCookie`** — the stored cookie has no SameSite attribute. All SPA requests are
same-origin, and the server still checks `Origin` on writes; this is a documented gap
(`HTTPCookie` has no SameSite property on this SDK).

No key available (no `--key-file`, no saved Keychain entry for this origin) → `{origin}/` is
loaded in the WebView so the server sign-in page is shown and a key can be pasted there
(the HTML form posts straight to `/sign-in`; the server sets the cookie in the WebView).
`checks/web-snapshot-nokey.json` shows the snapshot in that state: only
`web-signin-{light,dark}` (identical bytes to the main `web-signin` pair; not duplicated at
top level).

## Error / loading handling

- Native sign-in failure, HTTP error or unreachable server → native `FKWebErrorView` overlay:
  title “Couldn’t open the web app”, the message, the origin, **Retry** (sign in again /
  retry) and **Open sign-in page** (loads `/` with auto sign-in off).
- Bad key: `authFailure:true`, message “The key wasn’t accepted. Check the key file or sign in
  with another key.” → `web-error-{light,dark}.png`. Unreachable server: `authFailure:false`,
  “The server didn’t answer: Could not connect to the server.” → `web-error-{light,dark}.png`.
  (`checks/web-snapshot-badkey.json`, `checks/web-snapshot-unreachable.json`.)
- `--web URL --gui-smoke` against a dead port → exit 1,
  `{"ok":false,"state":"error: The server didn’t answer: Could not connect to the server.",
  "windowVisible":true,…}`.
- Invalid `--web` URL → exit 2 message; `--web` with a native smoke → exit 2 message. The key
  appears in no JSON/log/err file (scanned; a bad test key was grepped: 0 hits).
- Loading: plain native spinner (`FKWebLoadingView`) over the WebView on the **first** load
  only (`didStartProvisionalNavigation` sets loading only while `!hasLoadedOnce`); SPA route
  changes do not re-trigger it. `didFailProvisionalNavigation`/`didFail` (except
  `NSURLErrorCancelled`) switch to the native error view; `didFinish` → ready (a later load
  does not clear an error state).

## Shell semantics

- Window: 390×844 content, titled `Factkeep — web`, native title bar/closable/minimizable;
  the content is one WKWebView — **no native topbar, tabbar or kit chrome** around the web app.
- Navigation policy (`decidePolicyFor`): same-origin (`scheme://host[:port]` == origin) is
  allowed; any other origin, and `target=_blank`/`window.open` (also
  `createWebViewWith` → nil), is opened with `NSWorkspace.shared.open(url)` and cancelled in
  the WebView (`http`/`https`/`mailto` only). `about:blank` is allowed. Exercised at
  code level only.
- Esc: `canGoBack` → `webView.goBack()` (and the event is swallowed); otherwise the shell
  leaves (`NSApp.terminate`). Menu: Reload ⌘R, Back ⌘[, Quit ⌘Q, Edit cut/copy/paste/select
  all (so paste works on the sign-in page); no other native menus/chrome. Exercised at code
  level; `run.sh web URL KEY light` launched the window process and it stayed alive 4 s.
- Dark: `window.appearance` + `webView.appearance` from `--appearance` (system follows the
  OS) and `underPageBackgroundColor` from the palette. The web app’s `color-scheme: light
  dark` follows: probes show `dark:true` / `bodyBg rgb(25, 25, 25)` for dark and `dark:false`
  / `rgb(255, 255, 255)` for light, and the PNGs are dark/light accordingly. In snapshot
  mode each scenario sets the scheme explicitly per window; scenarios are captured
  scenario-outer so Today light and dark are back-to-back before the Page is opened (the web
  app marks its news “seen” when a page is read — an earlier order showed dark Today as
  “Nothing new.” after the light Page; not a shell bug).
- Keychain (`--remember` with `--web`): same `FKKeychain` item as `--live`. In this
  environment the Keychain refused (`OSStatus 100001: UNIX[Operation not permitted]`), printed
  on stderr as a non-fatal warning; sign-in still succeeded from the key file
  (`checks/web-gui-remember-keychain.txt`). A later `--web URL` with no key file reads a saved
  entry only when its saved address equals the origin; none is saved here, so that path shows
  the sign-in page.

## Verification (final binary, fresh labs; labs stopped afterwards)

- Binary **39,652,720 bytes** (21:03; rebuilt to the same size by `run.sh` at 21:03/21:07),
  33 Swift files.
- Fresh 4880 lab #1 (stopped, removed): `--web URL --key-file K --snapshot DIR` → 8 PNGs,
  `ok:true` (see table); `--web … --gui-smoke 2` → `ok:true`, `state:ready`, 390×844,
  `windowVisible:true`; bad-key snapshot → 2 error PNGs; no-key snapshot → 2 sign-in PNGs;
  unreachable-port (4885) snapshot → 2 error PNGs; `--remember` gui-smoke → ready + Keychain
  warning; `run.sh web-snapshot` → 8 PNGs `ok:true`; `run.sh web URL KEY light` → window
  process alive after 4 s, then cleaned up.
- Fresh 4880 lab #2: native `--live-snapshot` 48 PNGs, `ok:true`, `minInk 1094`; stopped.
- Fresh 4880 lab #3: clean web `--gui-smoke` JSON (`web-gui-smoke.json`); stopped.
- Native modes (no `--web`): `--smoke` 12/12; `--gui-smoke` `ok:true` (390×844, today,
  waiting 5); `--snapshot` 26 PNGs, min ink 2,531; `check-snapshots` **PASS 97/97, 0 drift**
  (baseline `mobile/reference/native-baselines.json` untouched — Swift fresh distances
  min/max/mean 0.00); `spec-gates` PASS 238/238 anchors, 244/244 evidence (`checks/spec-gates.log`);
  `mobile/mvp/smoke.sh` **20 PASS / 0 FAIL / 4 NOT RUN / 1 PENDING** — `host-source` 33 Swift
  files; `host-a11y-static` 55 labels / 17 header traits / 16 hidden icons / 21 hints;
  `host-nav-static` green (anchors kept); `host-binary` 39,652,720 bytes; `fixture-only-clean`
  green after the lead’s round-21 allowlist (123 files scanned, 0 remote URLs/keys/network
  APIs outside the allowlist); `docs` green.
- `cargo xtask check` at hand-off: **13 ok / 1 fail** — the `private` check flags **only**
  Android Gradle build output: `mobile/android/mvp/.gradle/8.13/executionHistory/executionHistory.bin`
  and `mobile/android/mvp/app/build/**` (manifest-merger reports, dex-renamer-state.txt,
  merged_res blame JSONs, file-map.txt) contain home-folder paths from a Gradle build at
  20:57–21:05. No Swift host file is flagged; this task did not edit Android or the harness.
  Reported to the lead and `mvp-android`; see `checks/xtask-check.txt`.

## Not covered / gaps

- **iOS WKWebView build/run**: not possible here (no Xcode/SwiftPM); the macOS WKWebView host
  is the proxy. No iOS device/simulator evidence.
- **Keychain `--remember` round-trip**: env-blocked (OSStatus 100001); non-fatal warning only.
- **Live interaction tests**: external-link opening, the menu items (Reload/Back/Quit/Edit),
  Esc-back and in-page SPA interactions were checked at code level / via page-load probes
  only. The Page was opened by URL, not by clicking through from Today; no Tiptap editing
  (typing/saving) was scripted — only `.ProseMirror` being present in the DOM (key proof that
  the editor loads).
- **200% Dynamic Type / VoiceOver over web content**: the web app is the UI; native a11y
  checks cover only the native overlay (loading/error views). Not audited.
- **Push/share, offline queue, re-authentication after expiry, public HTTPS/TLS**: later /
  not covered. The web app is served over loopback HTTP here.
- `SameSite=Strict` is not preserved in the `HTTPCookie` store (see above).
- WebKit prints benign “could not create directory … for future sandbox extension” stderr
  lines in this environment (cache folders under the user home folder); copies in `checks/`
  have the home folder name replaced with `<home>`. Snapshot rendering was unaffected.
- The web app is the full product, so the native Today/UiTree/etc. screens are not shown in
  `--web` mode; they remain the default host and their gates are unchanged.

## Reproduce

```bash
mobile/live/serve.sh --dir /tmp/fk-r21-live --port 4880 &
mobile/swift/Mvp/run.sh build
mobile/core/target/mvp/factkeep-mvp --web http://127.0.0.1:4880 --key-file /tmp/fk-r21-live/person.key --snapshot /tmp/r21-web
mobile/core/target/mvp/factkeep-mvp --web http://127.0.0.1:4880 --key-file /tmp/fk-r21-live/person.key --gui-smoke 2
mobile/core/target/mvp/factkeep-mvp --web http://127.0.0.1:4880 --snapshot /tmp/r21-web-nokey
mobile/core/target/mvp/factkeep-mvp --web http://127.0.0.1:4880 --key-file /tmp/r21-bad.key --snapshot /tmp/r21-web-err
# stop the lab (4880–4889; never 4790–4794/4814/4890+; verify the pid owns your /tmp dir first)
```