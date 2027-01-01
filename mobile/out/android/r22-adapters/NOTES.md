`# Android web-shell adapters — round 22 evidence (task-73, 2026-12-31)

**Status: PASS on the Android 16 / API 36 arm64-v8a emulator (emulator-5554), debug APK walked;
R8 release built (not walked this round).** Round 22 adds the native web-shell adapters to the
R21 WebView web-app mode: `factkeep://` deep links, session-expiry auto re-auth, and Tiptap
save/conflict verification. Fixture mode and the native live screens are unchanged. No
build.gradle/wrapper/CI/tokens/design/harness/spec/baseline/core/uniffi/root-doc edits.

## Files

- **New `web/DeepLink.kt`** — pure mapping of a `factkeep://` link to a **same-origin relative
  path** for `{origin}{path}`: `pathOf(raw)`, `relativePathOf(origin, url)`, `isSignInPath(path)`.
- **New `web/SessionReauthGuard.kt`** — pure guard for the session-expiry re-auth (one attempt per
  navigation/epoch, only with a stored key, expected-reload suppression, no auto-retry after a
  failure, cleared by an app page).
- **New tests:** `DeepLinkTest` 7 + `SessionReauthGuardTest` 7 (JVM, no Android classes).
- **`AndroidManifest.xml`** — MainActivity `android:launchMode="singleTop"` and a second
  intent-filter: `ACTION_VIEW` + `CATEGORY_DEFAULT` + `CATEGORY_BROWSABLE` + `data android:scheme="factkeep"`
  (the launcher filter is unchanged; no clash).
- **`MainActivity.kt`** — `openDeepLink(intent?.dataString)` in `onCreate` and `onNewIntent`
  (singleTop warm links; `setIntent` kept current).
- **`state/AppViewModel.kt`** — `pendingDeepLink`, `openDeepLink`/`routeDeepLink`,
  `onWebPageSeen(origin, url)` (now also applies a pending link after the web app loads),
  `onSignInPageSeen(origin, url)` (session-expiry auto re-auth), `webAtSignInPage` (probe-fed, so a
  deep link waits for an in-page sign-in), guard resets; pending cleared on sign-out / change
  server / disconnect / Native screens; deep link from native mode with a stored key switches to
  web mode and signs in.
- **`ui/web/WebAppScreen.kt`** — `SIGN_IN_PROBE_JS` (form action /sign-in + input[name=key]) run on
  `onPageFinished` for same-origin pages, reporting `onSignInPageSeen` or `onWebPageSeen`;
  generation-aware reload (a deep link or the re-auth reload loads the new intended URL in the same
  WebView); callbacks now carry `(origin, url)`.
- **`FactkeepApp.kt`** — passes the new callbacks.
- **`androidTest/.../FactkeepUiTest.kt`** — the pre-launch rule now also clears the
  `factkeep.view` prefs (view mode + remembered origin) so the four fixture UI tests stay
  deterministic after a manual web session on the same device.
- Docs: README round-22 section/top/rows/debt/tests/summary, `PERF-A11Y.md` round-22 APK row.

## 1. Deep links (`factkeep://`)

Mapping (first segment after `://` is the web app's first path segment, never a host):

| Link | Web path loaded |
| --- | --- |
| `factkeep://today` | `/today` |
| `factkeep://pages/notes/chioggia` | `/pages/notes/chioggia` |
| `factkeep://pages?find=chioggia` | `/pages?find=chioggia` |
| `factkeep://pages/notes/chioggia#comments` | `/pages/notes/chioggia#comments` |
| `factkeep://` / `factkeep:///` | `/today` (default) |
| `factkeep:///pages/notes/chioggia`, extra slashes | collapse to `/pages/notes/chioggia` |

Safety: the result always starts with exactly one `/` and is appended to the configured origin; a
result never carries a scheme, userinfo, port, backslash, dot segment or `//` prefix; query and
fragment are kept encoded and validated. Rejected (null, link ignored with a log): non-`factkeep`
schemes, `factkeep:today`, `factkeep://user@host/x`, `factkeep://host:8080/x`,
`factkeep://https://evil.test/x`, `..` segments, backslash, whitespace/control characters, `<`/`>`.
A host-looking segment (`factkeep://host.test/x`) is only a path on our own origin (`/host.test/x`).

Walked flows (debug APK, lab 4882):

- **Warm, signed-in web mode:** `am start -W -a android.intent.action.VIEW -d "factkeep://pages/notes/chioggia" dev.factkeep.mobile.mvp`
  → Chioggia page (title `Chioggia · Factkeep`, Notes/Chioggia crumbs, Tiptap body) — `deeplink-warm-chioggia`.
  Log: `deep link: /pages/notes/chioggia` → `deep link: loading http://127.0.0.1:4882/pages/notes/chioggia`.
  `factkeep://pages?find=chioggia` → the web app's Found page ("1 page") — `deeplink-warm-search`.
  Unknown `factkeep://nowhere/nothing` → the web app's own not-found page (`There is nothing here ·
  Factkeep`, "Perhaps the address has a wrong letter…", "Find a page", "Go to Today") — `deeplink-unknown`.
- **Cold (force-stop first):** the intent starts the app; auto sign-in with the saved key runs and the
  pending path is applied on success — `deeplink-cold-chioggia`; log `deep link: /pages/notes/chioggia`
  → `web sign-in: signed in, opening http://127.0.0.1:4882/pages/notes/chioggia`.
- **Native mode with a stored sign-in:** shell menu → Native screens (native live Today, `r22-native-screens`)
  then the same warm link → the shell closes the native live session, switches to web mode, signs in
  and opens Chioggia — `deeplink-from-native`.
- **Fixture / no saved key:** a deep link keeps the path pending and opens the native Connect form
  (fixture Settings, notice `Sign in to open the link.`) — `deeplink-fixture-connect`; log
  `deep link pending until sign-in: /pages/notes/chioggia`. Connecting (native POST) applies the
  pending path on success — `deeplink-after-connect` (Chioggia); log `web sign-in: signed in,
  opening …/pages/notes/chioggia`. A wrong key shows the server sign-in page; the path stays pending
  and is applied when the web app loads after an in-page sign-in (same `onWebPageSeen` path).
- Pending is cleared on sign-out, Change server, disconnect and Native screens.

## 2. Session expiry / cookie invalidation

**Detection.** The server keeps sign-in sessions in memory; after a server restart a cookie is no
longer valid, and the server answers **app paths** (e.g. `/today`, `/pages/notes/chioggia`) with its
own sign-in page: **HTTP 200 at the same URL** (verified with curl: `GET /today` no cookie → 200
"Sign in to Factkeep"), so the URL path cannot tell. On `onPageFinished` for same-origin pages the
shell runs `SIGN_IN_PROBE_JS`: `document.querySelector('form')?.getAttribute('action') === '/sign-in'
&& document.querySelector('input[name=key]')` → `'signin'` / `'app'`; the web app's own in-page
"You are signed out" view is not the sign-in page (it is the web app, so the probe says `app`).
The result selects `onSignInPageSeen(origin, url)` or `onWebPageSeen(origin, url)`.

**Re-auth.** In `onSignInPageSeen`, when a Keystore key is stored and the guard allows
(`SessionReauthGuard.onSignInPage(path, hasSavedKey=true)`), the shell POSTs `/sign-in` natively
once, installs the fresh cookie, and reloads **the URL that was in the WebView** (the intended
path, query and fragment kept) — not just /today. Logs (`FactkeepWeb`):
`session expired: sign-in page at /pages/notes/chioggia; re-signing in once` →
`session re-auth ok; reloading http://127.0.0.1:4882/pages/notes/chioggia`.
- **Intended path preserved:** lab restarted, warm deep link to `/pages/notes/chioggia` →
  sign-in page at that URL → auto re-auth → Chioggia page again — before `session-before`, after
  `session-reauth-after`, logcat above.
- **Reload:** cold start to /today with a saved key; lab restarted; the web app showed its in-page
  "You are signed out · Factkeep … Sign in, in a new tab" state (`session-reload-menu`), Back opened
  the shell menu, **Reload web app** → server sign-in page at /today → auto re-auth → web Today
  (`session-reload-after`, log `session expired: sign-in page at /today; re-signing in once` →
  `session re-auth ok; reloading …/today`).
- **Cookie-only session (no Keystore key):** sign-in inside the WebView form stores no key; after a
  lab restart a deep link to /today shows the server sign-in page and **stays** there (no auto
  re-auth, no loop; captured 3 s apart: `session-cookieonly-signin`, `session-cookieonly-signin-still`;
  logcat has no `session expired` line). Signing in there works (`r22-cookieonly-today`).
- **Re-auth failure (key ended on the server):** restart lab + `server key end --name people/ana`;
  deep link → sign-in page → one attempt → 401 → the stored key is forgotten and the server sign-in
  page stays; 3 s later it is still the sign-in page (no loop) — `session-reauth-refused`,
  `session-reauth-refused-still`; log `session expired: sign-in page at /today; re-signing in once`
  → `session re-auth refused (key not accepted); leaving the server sign-in page`.
  `server-keys-after-end.json` records the ended key.
- **Loop guard:** `SessionReauthGuard` (7 JVM tests) — at most one attempt per sign-in page and
  never while in flight; after a successful re-auth the reload of the same path is expected to show
  the sign-in page once and is skipped (no loop); a later user reload may try once again; an app
  page clears the expectation; failure does not auto-reload; a deliberately shown sign-in page
  (key refused at connect) is suppressed once. Resets on sign-out / change server / disconnect /
  Native screens / every new sign-in.

## 3. Tiptap save + conflict verification

Save mechanism found in the web app: the page body is a Tiptap contenteditable; edits autosave via
`POST /api/page/save {key, saw: newest, title, left: [nodes]}` (typing pause/blur); a stale `saw` can
produce the merge/conflict path (`web/app/page/editor/both.tsx`: "Someone else changed the same
part. Nothing is saved until you choose." / "Someone else changed the title too." with "Keep mine" /
"Take theirs", and "Your last words are not saved…").

Walked (Chioggia page, lab 4882, person key = Ana):

- **Edit + autosave:** appended `Saved from the web shell.` in the Tiptap body in the WebView
  (`tiptap-editor` before, `tiptap-saved` after; the text is in the contenteditable). **Server truth**
  v1 → **v2** with the new sentence: `server-truth-after-save.json` (`{"key":"notes/chioggia",…,
  "version":2}`) and `server-truth-after-save.md` (body contains `…a little salty.Saved from the web
  shell.`). No explicit "Saved" label is exposed in the page's accessible text; the saved state is
  proven by the server version/content and the reload.
- **Reload persists:** deep link reload of the page → the body still has the sentence
  (`tiptap-reloaded`; server v2 unchanged).
- **Concurrent edit → merge, no conflict banner (honest result):** with the editor open at v2, an
  external client changed the sentence on the server (`artifact edit notes/chioggia --saw 2 --old
  "Saved from the web shell." --new "Saved from the web shell. Edited on the server."` → v3,
  `server-edit-v3.json`). Typing `Conflict from the WebView.` in the WebView editor then saved as
  **v4 containing both edits** (`…Edited on the server.Conflict from the WebView.`) —
  `server-truth-conflict.json/.md`, `tiptap-conflict`; **no conflict banner appeared** (the web
  client's follow/merge path combined the two changes).
- **Title attempt:** external `artifact edit --saw 4 --old "# Chioggia" --new "# Chioggia Red"`
  (v5, `server-edit-title-v5.json`) then editing the title field in the WebView (and later
  replacing it with `Zucchini`) also did **not** show a conflict banner: the server kept version 6
  and 7 with the heading `# Chioggia Red` and all body edits (`server-truth-conflict-title.*`,
  `server-truth-conflict-final.*`, `tiptap-conflict-title`, `tiptap-conflict-title2`); the page
  title (metadata shown in the title field / browser title) and the markdown h1 are distinct, and
  `artifact get` returns the markdown. **The "Someone else changed the same part / title too"
  banner and "Keep mine"/"Take theirs" were not reached** with these additive/replacement edits in
  the timebox; the web client merged or kept both sides and saved. Reported honestly; the conflict
  UI exists in the web app (source + unit tests in `web/app/page/editor/both.test.tsx`) but needs a
  same-part clash that the follow/merge path cannot reconcile (e.g. an overlapping edit in one
  block) — not produced on the emulator here.

## 4. Build, tests, gates, APKs

- **168/168 JVM** (29 classes: 154 + `DeepLinkTest` 7 + `SessionReauthGuardTest` 7); **4/4
  instrumented** `FactkeepUiTest` (pre-launch rule now also clears `factkeep.view` prefs; without
  that, a device that had used web mode reopened the remembered web origin instead of the fixture).
- **Debug APK** `app-debug-live.apk` **29,026,979 B**, sha256
  `e9182db67d4cc6c9df8f1837362d58f4e8cffd80b1018ec56f9a2a15d5d8062a` (walked; installed hash matched
  after reinstall).
- **R8 release** `app-release-r8.apk` **17,851,476 B**, sha256
  `11663ab41c14361d1ccbf5ce6a9b375ea14bd87b570f3ffb864b1cd033727eec` (built; not walked this round).
  (android-build owns build.gradle/wrapper/CI; versionName now reads `0.2.0-web` from their config.)
- Evidence: see files below; `logcat-r22.txt` (703 lines, **0 FATAL EXCEPTION**).
- Gates: see README round 22 (design-tokens in sync, design-system-gate 7/7, spec-gates 238/238,
  check-snapshots 97/97, mvp-gates 20/0/4/1, smoke 20/0/4/1, cargo xtask 14/14).

## Evidence files (`mobile/out/android/r22-adapters/`)

Deep links (PNG + UI XML): `deeplink-warm-chioggia`, `deeplink-warm-search`, `deeplink-unknown`,
`deeplink-cold-chioggia`, `deeplink-from-native`, `deeplink-fixture-connect`,
`deeplink-after-connect`. Web shell context: `r22-web-today`, `r22-shell-menu`,
`r22-native-screens`, `r22-signout`, `r22-signin-page`, `r22-cookieonly-today`. Session expiry:
`session-before`, `session-reauth-after`, `session-reload-menu`, `session-reload-after`,
`session-cookieonly-signin` (+ `-still` PNG), `session-reauth-refused` (PNG + XML),
`session-reauth-refused-still`. Tiptap: `tiptap-editor`, `tiptap-saved`, `tiptap-reloaded`,
`tiptap-conflict`, `tiptap-conflict-title`, `tiptap-conflict-title2`, `tiptap-edited.png`.
Server truth: `server-truth-after-save.json/.md`, `server-truth-conflict.json/.md`,
`server-truth-conflict-title.json/.md`, `server-truth-conflict-final.json/.md`,
`server-edit-v3.json`, `server-edit-title-v5.json`, `server-keys-after-end.json`.
Also `final-fixture-today`, `logcat-r22.txt`, `NOTES.md`.

## Not covered / notes

- Conflict banner: not reached (merged/kept both sides; see above). Title vs markdown heading: the
  page title metadata is separate from the h1 returned by `artifact get`.
- Deep-link in-page sign-in path is implemented (pending applied by `onWebPageSeen` when the web app
  loads after the sign-in page) and was exercised for the native-connect path; a pure in-page
  sign-in with a pending deep link was not separately captured.
- The web app's own in-page "You are signed out" view can appear before a reload; the shell's
  probe only triggers on actual page loads (Reload/navigation/deep link), not on SPA state.
- Pinch zoom/200% web text, external-link intent, dark web screens beyond R21's Today, rotation/IME,
  release walk of the adapter flows, TalkBack/focus, rendered contrast, physical device, HTTPS/TLS,
  iOS, performance, Swift side (mvp-swift); human review PENDING.
- Clean-up: fresh lab 4882 stopped; app data cleared; emulator left on native fixture Today with
  the final debug APK; font 1.0, night no; Gradle build dirs handled for the shared build space.
