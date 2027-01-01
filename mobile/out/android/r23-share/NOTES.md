`# Android share target → web capture — round 23 evidence (task-76, 2026-12-31)

**Status: PASS on the Android 16 / API 36 arm64-v8a emulator (emulator-5554); debug APK walked;
R8 release built (not walked this round).** Round 23 makes Factkeep an Android share target for
plain text. An `ACTION_SEND` `text/plain` share becomes the web app's capture route
`/new?text=<encoded>` and travels through the round-22 pending / deep-link machinery: signed-in
web mode navigates the WebView to the capture route (the route creates a page and opens it in the
Tiptap editor); cold start, native mode, signed-out and fixture hold the capture as pending and
apply it after the next successful sign-in / connect / native→web switch. No web,
build.gradle, wrapper, CI, tokens/design/harness/spec/core/uniffi/root-doc edits.

## Files

- **New `web/WebShare.kt`** — pure share helper: `pathFor(text)` → `/new?text=<encoded>` or null
  for blank; `encode(text)` (pure equivalent of `android.net.Uri.encode`); `isCapturePath(path)`;
  `redact(value)` for logs; `MAX_TEXT_CHARS = 20_000`.
- **New `web/WebShareTest.kt`** — **10 JVM tests**: spaces → `%20` (never `+`), newlines → `%0A`,
  `& ? # + % / : =` encoded, unreserved `A-Za-z0-9-_.!~*'()` kept, Unicode UTF-8 percent-encoded,
  blank/whitespace-only → null, trim, 20,000-char cap (and no split surrogate pair), redaction
  removes shared words. JVM total 168 → **178**.
- **`AndroidManifest.xml`** — third intent-filter on MainActivity: `ACTION_SEND` +
  `CATEGORY_DEFAULT` + `<data android:mimeType="text/plain"/>`. The launcher filter and the R22
  `factkeep://` VIEW/BROWSABLE filter are unchanged; `launchMode="singleTop"` was already set.
  `EXTRA_SUBJECT` is ignored (the shared text already carries what was shared).
- **`MainActivity.kt`** — one `handleIntent(intent)` called from `onCreate` and `onNewIntent`
  (after `setIntent`): `ACTION_SEND` reads `getCharSequenceExtra(EXTRA_TEXT)` (`ClassCastException`
  safe, so a Spanned share works) → `viewModel.shareText(text)`; anything else →
  `viewModel.openDeepLink(intent.dataString)`.
- **`state/AppViewModel.kt`** — `shareText(text)`: blank → log `share ignored (blank text)` and no
  navigation; otherwise `pendingIsShare = true`, `pendingDeepLink = WebShare.pathFor(text)`, log
  `share: pending capture (N chars)`, then the existing `routeDeepLink()`. `pendingIsShare` only
  changes the Connect notice and the log word (`share` vs `deep link`); the routing is identical
  to R22 (signed-in web → immediate generation-aware load; stored key → native sign-in or
  native→web switch; fixture/signed-out → Connect form with pending; applied in `onWebPageSeen` /
  `launchWebSignIn` / `onSignInPageSeen`; cleared on sign-out, change server, disconnect and
  Native screens). All log sites use `WebShare.redact` so the shared words never reach logcat.
  **New `onWebLocation(url)`**: same-origin observed WebView URL into `state.url` **without**
  bumping generation (see the rotation safeguard below).
- **`ui/web/WebAppScreen.kt`** — new `onWebLocation: (String) -> Unit` through the host;
  `LaunchedEffect(generation)` now loads `startUrl` on a generation change only (first load still
  by the layout listener); `onPageFinished` reports the same-origin URL to the ViewModel; a
  `DisposableEffect(Unit)` reports `webView?.url` on dispose (rotation/recreation).
- **`FactkeepApp.kt`** — passes `onWebLocation = viewModel::onWebLocation`.
- Docs: README round-23 section, top status, table rows/debt/tests/summary, `PERF-A11Y.md` row,
  this NOTES.

## Share handling

| Input | Result |
| --- | --- |
| `"Shared from Android: follow up with the seed supplier"` | one-line capture: title = the text; body paragraph = the text |
| Multi-line text + `EXTRA_SUBJECT` | title = first non-empty line; every non-empty line a paragraph (first line also a paragraph in the doc); subject ignored |
| Lead/trail whitespace | trimmed; blank or whitespace-only → ignored, no navigation |
| `> 20,000` chars | cut at 20,000 (never mid surrogate pair), trailing whitespace trimmed |
| Unicode | UTF-8 percent-encoded; walked only via JVM tests (not on device) |

Encoding (JVM-tested + device-verified for `&`/`?`/newlines): unreserved characters
`A-Za-z0-9-_.!~*'()` stay; space → `%20`; newline → `%0A`; CR → `%0D`; `& ? # + % / : =` and
every other byte → upper-case `%XX` of the UTF-8 bytes.

Routing (same semantics as a `factkeep://` link):

- **Signed-in web mode** → `routeDeepLink` bumps generation and loads `{origin}/new?text=…` at
  once, even when a web page is already open (the WebView navigates; the route creates the page).
- **Cold start with a saved key** → pending; auto sign-in; `launchWebSignIn` SignedIn opens
  `{origin}/new?text=…`; capture creates the page.
- **Native mode with a saved key** → native live is closed, view mode switches to web, native
  sign-in runs, then the pending capture opens.
- **Signed-out / fixture / no key** → Connect form (Settings) with the notice
  **"Sign in to capture what you shared."**; the capture is applied after Connect (or after an
  in-page sign-in that reaches the web app).
- **Pending reset** on sign-out, change server, disconnect and Native screens (same teardown
  sites as R22; `pendingIsShare` reset alongside `pendingDeepLink`).

Logs (shared text redacted to `/new?text=…`; JVM-tested):

```
share: pending capture (53 chars)
share: loading http://127.0.0.1:4882/new?text=…
share pending until sign-in: /new?text=…
share: applying pending /new?text=… after sign-in
web sign-in: signed in, opening http://127.0.0.1:4882/new?text=…
share ignored (blank text)
```

**Rotation / recreation safeguard.** A capture ends on `/pages/share-…` (the SPA navigates there
after the save). Without observing that URL the shell would still hold `/new?text=…` and a
rotation/recreation would reload it and create a second page. `onWebLocation` records the URL the
WebView actually reached, so a recreated WebView reloads the open page. Verified: landscape and
portrait rotation and a shell-menu **Reload** kept 8 pages (no new capture) and the created page
stayed on screen; no `share: loading` log during rotation/reload.

## Walk (fresh lab 4882 from `/tmp/fk-r23-share-live`; web binary 22:11:54 with `/new?text=`; emulator-5554; debug APK `116a3e93…`)

Server truth was read from the live lab with the agent CLI
(`FACTKEEP_STORE=http://127.0.0.1:4882 FACTKEEP_KEY=<person.key> factkeep artifact get <key> --into … --json`)
and cross-checked with the server's own HTTP API (`GET /v1/pages`, `GET /api/page?key=…`) — the raw
responses are saved as `server-pages-*.json` and `server-truth-*-page.json`.

| Flow | What happened | Server truth / evidence |
| --- | --- | --- |
| Signed-in web share (from web Today) | `am start -W -a android.intent.action.SEND -t text/plain --es android.intent.extra.TEXT "Shared from Android: follow up with the seed supplier" dev.factkeep.mobile.mvp` → `share: pending capture (53 chars)`, `share: loading …/new?text=…` → WebView opened the capture page in the editor (title + body paragraph, "Draft, only you wrote here") | key `share-mybph13t-rkrp`, title `Shared from Android: follow up with the seed supplier`; `/api/page` doc = one paragraph with the full text; `server-truth-share.json/.md/server-truth-share-page.json`; `share-created.png/-ui.xml`, `web-today.*` |
| Multi-line + subject | text `Seed supplier follow-up\nCall Ines about the March order\nCheck price: 50 EUR & delivery?` plus `--es android.intent.extra.SUBJECT "Subject is ignored"` → editor showed the 3 paragraphs; subject absent | key `share-mybphfgn-7jag`, title `Seed supplier follow-up`, doc = 3 paragraphs: `Seed supplier follow-up`, `Call Ines about the March order`, `Check price: 50 EUR & delivery?` (text, via the exact line split: see `server-truth-multiline*.json/.md`); `share-multiline.png/-ui.xml` |
| Cold (force-stop → share) | `am force-stop` then SEND → `share: pending capture (50 chars)` → `web sign-in: signed in, opening …/new?text=…` → capture page in editor | key `share-mybpi0ol-hwhi`, title `Cold shared note: check the rain gauge after lunch`, doc = paragraph; `server-truth-cold.*`; `share-cold.png/-ui.xml` |
| Native mode → share | shell menu → Native screens (native live Today) → SEND → app left native live, signed in and opened the capture page | key `share-mybpirwl-m9tk`, title `Native share: water the seedlings tomorrow`; `server-truth-native.*`; `native-today.*`, `share-native.*` |
| Signed out → share | sign out → "You’re signed out" → SEND → Connect form with **Sign in to capture what you shared.** and log `share pending until sign-in: /new?text=…`; Connect → pending applied → editor | key `share-mybplos4-8a9l`, title `Signed out share: call the mill about Friday`; logs `share: pending capture (44 chars)`, `share pending until sign-in`, `web sign-in: signed in, opening …/new?text=…`; `signedout.*`, `share-signedout.*`, `share-signedout-after.*`, `server-truth-signedout.*` |
| Fixture → share | signed out → Back to demo (fixture Today) → SEND → same Connect form + notice → Connect → capture applied → editor | key `share-mybpmuvx-378m`, title `Fixture share: talk to the co-op about seeds`; `fixture-today.*`, `share-fixture-connect.*`, `share-fixture-after.*`, `server-truth-fixture.*` |
| Empty text | SEND with `--es android.intent.extra.TEXT "   "` → screen stayed on the current created page; log `share ignored (blank text)`; page count unchanged (8) | `server-pages-after-blank.json`; `share-empty-ignored.*` |
| Rotation / reload | landscape (`user_rotation 1`) and back to portrait: the created page stayed on screen, 6 share pages / 8 total before and after, no `share: loading` log; shell-menu **Reload**: same page, 8 total | `rotation-landscape.*` (shows the created page + sidebar with all captures), `rotation-portrait.*`, `reload-after.*` |
| Re-share while on a page | same fixture text sent again → a **new** page was created and opened (expected: a share is a new capture; random keys); total 9, 7 share pages | key `share-mybpp1kr-0d7t`; logs `share: pending capture (44 chars)`, `share: loading …/new?text=…`; `share-reshare.*`, `server-pages-after-reshare.json` |

All captures landed at the top level (keys `share-…`) as separate pages; no key collision, no
error, no duplicate page was produced by rotation or reload. Saved logcat buffer
(`logcat-r23.txt`, from the re-share flow onwards; earlier buffers were cleared per flow):
**392 lines, 0 FATAL**; no crash was observed in any flow. Font 1.0, night no.

## Web capture route findings (for the lead / web agent)

- The rebuilt web app's route works end to end from the Android WebView: `/new?text=<encoded>` →
  `ShareCapture` saves via `POST /api/page/save` (no `saw` → the server only makes a new page) and
  navigates to `/pages/<key>`; page key format `share-<base36 ms>-<4 letters>`; title = first
  non-empty line; paragraphs = non-empty lines.
- **Re-sharing the same text creates a new page** (new key) — no dedupe by content; the two
  identical fixture shares became `share-mybpmuvx-378m` and `share-mybpp1kr-0d7t`. Expected for a
  capture route (and the route's `started.current === text` only guards re-renders of one mount),
  but worth stating for 1.0.
- **Single-line markdown quirk (not data loss):** for a one-line share, the stored
  `/api/page` doc and the editor contain the paragraph, while `artifact get`'s markdown view
  contains **only the title line** (the first line is the title; the multi-line markdown likewise
  does not repeat the first line). Use `/api/page` or the editor when checking a one-line capture;
  the raw markdown alone would look empty.
- **Rotation/reload duplicate guard is shell-side:** the SPA URL after a capture is
  `/pages/<key>`; without `onWebLocation` the shell would replay `/new?text=…` on recreation and
  create a second page. With the guard, landscape/portrait and Reload created nothing.
- No key collision or error surfaced; no retry needed. `EXTRA_SUBJECT` is ignored by design.
- Encoding decoded exactly on device for spaces, newlines, `&` and `?`. Unicode/emoji and the
  20,000-char cap were exercised only in JVM tests.

## Tests, gates, APKs

- **JVM 178/178** in 30 classes (154 + `DeepLinkTest` 7 + `SessionReauthGuardTest` 7 +
  `WebShareTest` 10), 0 failures/errors; **instrumented `FactkeepUiTest` 4/4** (fixture UI; the R22
  pre-launch rule clearing saved sign-in + `factkeep.view` prefs still applies). 31 XMLs in
  `mobile/out/android/test-results/`.
- **Gates:** design-tokens `--check` in sync; design-system-gate **7/7**; spec-gates **238/238**
  (7 specs, 37 states, 238 anchors); check-snapshots **97/97**; mvp-gates/smoke **PASS 20/0/4/1**;
  `cargo xtask check` **14/14** (build dirs cleaned first).
- **Debug APK:** `app-debug-live.apk` **29,043,443 bytes**, sha256
  `116a3e93925f0405d759c841dfb5a5f77ac65cc99f273112b02d4b3adb518dac` — walked; installed device
  APK hash matched the target; versionName `0.2.0-web` (android-build owns build.gradle/wrapper/CI).
- **Release APK:** `app-release-r8.apk` **17,851,564 bytes**, sha256
  `524c0139a2e4386b1b13cd2b9cb58e3ce874ec2e7b278cb944e2bfd3df2a0c8c` — built (R8 + resource
  shrinking) with the release-signing fallback (no owner env vars / no `keystore.properties`
  present here → debug-key-signed dry run, per build.gradle.kts); **not walked this round**.
- **README supersession note (R22/R23):** older README statements that the Gradle wrapper
  jar/scripts are not committed and that release is always debug-signed are superseded by the
  current tree: `gradlew`, `gradlew.bat` and `gradle/wrapper/gradle-wrapper.jar` are present;
  release signing comes from four `FACTKEEP_ANDROID_*` env vars or an untracked
  `mobile/android/mvp/keystore.properties` (all four unset → dry-run debug-key build, partial
  config fails; owner steps in `RELEASE.md`). R8 minify + resource shrink are on.
- **Cleanup:** lab 4882 stopped; emulator left on fixture Today with the final debug APK
  (hash verified), font 1.0, night no, `user_rotation 0`, `accelerometer_rotation 0`; build dirs
  (`app/build`, `.gradle`, `.kotlin`, `build`, `app/.cxx`) cleaned; `target/` and `test-results/`
  updated.

## Not covered

Release APK walk; the Android system share sheet / chooser UI (intents were sent with `adb shell
am start`, no app-to-app chooser step); sharing from a real app; `ACTION_SEND_MULTIPLE` or
non-text MIME types; `EXTRA_SUBJECT` (ignored by design); the 20,000-char cap and Unicode/emoji
on device (JVM-tested); a pending share applied through a pure in-page sign-in (captured via
native Connect only); session expiry while a share is pending; app killed mid-capture / retry;
rotation during the capture save itself; 200% font, dark web beyond R21 Today, TalkBack/focus
order, rendered contrast; physical device, HTTPS/TLS, iOS; performance. Human review PENDING.
