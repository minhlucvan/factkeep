# Round 23 — share capture: web `/new?text=` route + Android share target (2026-12-31)

**Status: PASS — web capture route built and verified at the repo level (153 files / 902 web tests, embedded web app and server binary rebuilt), and the Android share target walked end-to-end on the Android 16 emulator with server truth. NOT a store release: the R8 release APK is built but not walked, the AAB remains debug-signed (owner upload key/Play account needed), iOS is not built, HTTPS staging, push and physical-device evidence remain owner-blocked. Owner sign-off PENDING; goal active 18/28; 1.0 NOT complete. Native baseline unchanged (97/97, no re-record).**

On the web-mobile shell path ([decision](../../../../docs/research/mobile/web-mobile-shell-decision.md), [R22](../r22/R22-WEB-ADAPTERS-RELEASE.md)), this round closed the share-capture gap: another Android app can share plain text to Factkeep, and the shared text becomes a new page opened in the web app's Tiptap editor.

## A. Web capture route `/new?text=…` (lead; task-75 agent mvp-dx failed mid-run — see process note)

`/new?text=<urlencoded text>` creates a page from the shared text and opens it; `/new` without text keeps the existing Tasks behaviour. When signed out the server shows its sign-in page and the Android shell keeps the intended URL and navigates back after sign-in (R22 pending deep link), so the web app needs no redirect change.

- **`web/app/sharing/words.ts`** — plain text in, page content out: `SHARED_TITLE` = `Shared note`, `TITLE_MOST` = 80; `paragraphsOf` normalises CRLF/CR, trims and drops empty lines; `paragraphOf` builds a plain-text paragraph node (no markdown, HTML or marks); `titleOf` = first non-empty line (Unicode code points, ≤ 80 chars, trailing space trimmed) or the fallback; `leftOf` = one paragraph per non-empty line; `sharedTextOf` / `hasSharedText` read the query; `shareKey` = `share-<time base36>-<4 random base36>` (a new top-level key).
- **`web/app/sharing/saving.ts`** — `saveShared(space, text, go)`: `POST /api/page/save` with `{ key, title, left }` (the same API the web app already uses to make pages), then `go(folderAddress(key))`. A taken key retries up to `TRIES` = 8 with `-N` suffixes; any other refusal is thrown for the UI to show.
- **`web/app/sharing/capture.tsx`** — `ShareCapture({ text })`: a `Page` that says **Saving…** while the page is made, saves **once** per text (StrictMode double-effect guarded by a ref), and on failure shows the server's reason with **Retry** and **Go to Today**. `sharing.css` styles the notice.
- **`web/app/sharing/index.ts`** — the feature front; `web/app/app.tsx` imports the query helpers from it and routes `path === "/new" && hasSharedText(query)` to `<ShareCapture text={sharedTextOf(query)} />`; `web/app/rest/index.tsx` re-exports `ShareCapture` from it. (The first build tripped the `web` folder rule on direct cross-feature imports; the front file fixed it — `cargo xtask check` 14/14.)
- **Tests** — `words.test.ts` + `saving.test.ts` added to the suite: **153 test files / 902 tests passed** (was 151 / ~890 in R21).
- **Build** — `cargo xtask app` ran tsc views, vitest and Vite and updated `crates/review/built/**` (121 files) and `crates/review/src/built.rs`; new asset `main-nvOg8AOR.js` (`crates/review/built/list.rs`). `cargo xtask app --check` exit 0. `cargo build --bin factkeep` rebuilt the server binary that embeds the web app: `target/debug/factkeep` **263,660,424 B**, sha256 `6f5ba81e025e3554b240f6a29274e0a89af258d05ed6107a3b4c069367269274` (22:11:54).
- **Lab verification** — fresh lab (port 4891): sign-in `POST /sign-in` → 303 `/today`; `/today` 200 serving `main-nvOg8AOR.js`; `/new?text=Shared%20from%20Android%3A%20hello` → 200 SPA. The actual creation path was walked on the emulator (section B).
- **Process note** — `mvp-dx` (task-75) started at 22:01 and failed at ~22:04 when the root rebuild filled the disk to 100%; it left the complete capture implementation in the tree. The lead freed disk (`target/debug/incremental`, `target/web-app`), fixed the two cross-feature imports, ran `cargo xtask app`, rebuilt the binary, verified the route and archived the logs. Evidence: [NOTES.md](../r23-web-share/NOTES.md) + `mobile/out/architecture/r23-web-share/checks/` (`webapp2`, `bin2`, `appcheck`, `xtask2`; sanitised).

## B. Android share target → `/new?text=…` (mvp-android, task-76)

- **Manifest** — third intent-filter on `MainActivity`: `ACTION_SEND` + `CATEGORY_DEFAULT` + `<data android:mimeType="text/plain"/>`; the launcher and R22 `factkeep://` VIEW/BROWSABLE filters and `launchMode="singleTop"` are unchanged.
- **`MainActivity`** — one `handleIntent` in `onCreate` + `onNewIntent` (after `setIntent`): `ACTION_SEND` reads `EXTRA_TEXT` as a `CharSequence` (Spanned-safe) → `viewModel.shareText(text)`; other intents keep `openDeepLink(intent.dataString)`. `EXTRA_SUBJECT` is ignored.
- **`web/WebShare.kt`** (new) — pure helper: `pathFor(text)` → `/new?text=<encoded>` or null for blank; `encode` (pure equivalent of `Uri.encode`: unreserved `A-Za-z0-9-_.!~*'()` kept, space `%20` never `+`, newline `%0A`, `& ? # + % / : =` and UTF-8 bytes upper-case `%XX`); `isCapturePath`; `redact` for logs; `MAX_TEXT_CHARS` = 20,000 (never splits a surrogate pair). `WebShareTest.kt` **10 JVM tests**.
- **`state/AppViewModel.kt`** — `shareText`: blank → `share ignored (blank text)`, no navigation; else `pendingIsShare = true`, `pendingDeepLink = WebShare.pathFor(text)`, existing `routeDeepLink()`. The R22 pending machinery applies it after sign-in / connect / native→web switch; cleared on sign-out, change server, disconnect and Native screens; all log sites redact the shared words. New `onWebLocation` records the same-origin WebView URL into `state.url` with **no** generation bump.
- **`ui/web/WebAppScreen.kt` + `FactkeepApp.kt`** — `onWebLocation` callback; load effect keyed on `generation` only (first load by the layout listener); URL reported on `onPageFinished` and on dispose. This makes rotation/recreation and Reload load the created `/pages/<key>` instead of replaying `/new?text=…` — **no duplicate page**.
- **Walk (fresh lab 4882, debug APK; server truth via CLI + `/api/page` + `/v1/pages`; 68 evidence files, 0 FATAL in `logcat-r23.txt` 392 lines)**
  - Signed-in web share → `share-mybph13t-rkrp`, title “Shared from Android: follow up with the seed supplier”, doc = the full paragraph, editor opened (`share-created.png`).
  - Multi-line + subject → `share-mybphfgn-7jag`, title + 3 paragraphs, `50 EUR & delivery?` decoded exactly, subject ignored (`share-multiline.png`).
  - Cold start → `share-mybpi0ol-hwhi`; native mode → switch to web → `share-mybpirwl-m9tk`; signed-out → Connect notice → `share-mybplos4-8a9l`; fixture → Connect notice → `share-mybpmuvx-378m`.
  - Blank → ignored, page count unchanged; rotation landscape/portrait and Reload kept 8 pages, no duplicate, no capture replay; re-share → new page `share-mybpp1kr-0d7t` (expected, no dedupe).
  - Logs: `share: pending capture (N chars)`, `share: loading …/new?text=…`, `share pending until sign-in: /new?text=…`, `web sign-in: signed in, opening …/new?text=…`, `share ignored (blank text)` — shared text never logged.
  - Web-route findings: no key collision/route error; single-line markdown from `artifact get` shows only the title while `/api/page` and the editor hold the body paragraph (not data loss — first line is the title); rotation/reload duplicate guard is shell-side URL observation.
- **Tests** — **178/178 JVM** (30 classes: 154 + DeepLink 7 + SessionReauthGuard 7 + WebShare 10), 0 failures; instrumented **4/4**; 31 XMLs in `mobile/out/android/test-results/`.
- **APKs** — debug `app-debug-live.apk` **29,043,443 B** sha256 `116a3e93925f0405d759c841dfb5a5f77ac65cc99f273112b02d4b3adb518dac` (walked; installed hash matched); R8 `app-release-r8.apk` **17,851,564 B** sha256 `524c0139a2e4386b1b13cd2b9cb58e3ce874ec2e7b278cb944e2bfd3df2a0c8c` (built, **not walked**; debug-key fallback signing).
- **Docs** — `mobile/android/mvp/README.md` round-23 section (1,253 lines, 39/39 anchors), `mobile/out/android/perf-a11y/PERF-A11Y.md` row added, `mobile/out/android/r23-share/NOTES.md` (15,077 B).

## Verification

| Check | Result |
| --- | --- |
| Web tests (`cargo xtask app`) | **153 files / 902 tests passed**; `cargo xtask app --check` exit 0 |
| Web build / embedded asset | 121 built files; `main-nvOg8AOR.js`; `factkeep` binary 263,660,424 B `6f5ba81e…` |
| `cargo xtask check` | **14/14** (web folder rule + private-path scan green after cleaning Android build dirs) |
| Android JVM | **178/178** (30 classes), 0 failures |
| Android instrumented | **4/4** |
| APKs | debug 29,043,443 B `116a3e93…` (walked); R8 17,851,564 B `524c0139…` (built, not walked) |
| Share walk | 7 new share pages + server truth + screenshots (20 PNGs + UI XMLs) + logcat 0 FATAL |
| Evidence | `mobile/out/android/r23-share/` **68 files**; `mobile/out/architecture/r23-web-share/` (NOTES + 4 logs) |
| Snapshot/spec/design/smoke gates | 97/97; 7/37/238/244; 7/7; 20/0/4/1 |

## Honest limits / not covered

- **Text only:** `ACTION_SEND` `text/plain`; no `ACTION_SEND_MULTIPLE`, no images/files, no other MIME types, no share-sheet/chooser UI walk (intents sent with `adb shell am start`), not from a real third-party app.
- **Title/body rules:** title = first non-empty line ≤ 80 chars; every non-empty line becomes a plain paragraph (including the first, which is also the title); no markdown/HTML/formatting survived; text > 20,000 chars cut; blank shares ignored; no dedupe on re-share.
- **No web hook for offline/queue:** the capture is a GET `/new?text=…` navigation; the page is created by the app's normal `POST /api/page/save` while signed in. Server-truth walk only on loopback HTTP lab.
- **Pending share via pure in-page sign-in** (not the native Connect form) was not walked; session expiry while a share is pending, kill mid-capture and rotation during the save are not covered.
- **On-device coverage gaps:** Unicode and the 20k cap are JVM-tested only; 200% text / dark / TalkBack / contrast / physical device / HTTPS-TLS / iOS / performance not covered.
- **R8 release APK** built but not walked; AAB remains debug-signed (owner upload key/Play account); CI workflow still not run on GitHub; `cargo xtask verify` **NOT COMPLETED**.
- **Storage state:** `mobile/core/target/debug`, `mobile/live/target`, `mobile/uniffi/target/debug` were deleted during this round to free disk for the root rebuild; the lab and core/live/uniffi tests were re-run from scratch (core 52, live 113, uniffi 18) and pass. `cargo xtask verify` not attempted.

## Next

Owner-blocked items remain: upload key + Play account + store policy/listing; iOS build (no Xcode); public HTTPS staging/production host; push credentials + server work; physical devices/a11y/perf evidence; human acceptance/sign-off. Next build work: push registration, file upload/download, Tiptap conflict banner, run the mobile CI workflow on GitHub, HTTPS staging test, release-APK adapter walk. Goal active 18/28; 1.0 NOT complete.
