`# R24 — Android release-artifact walk (task-77, 2026-12-31)

**Status: PASS with findings — fresh release AAB + R8 APK built on the current tree, an APK built
FROM the AAB installed on emulator-5554, and the web shell walked on the release build.** The walk
covered install facts, Connect/sign-in, web Today, a `factkeep://` deep link, Tiptap edit + save
(server truth v1→v2) + Reload, the R23 share target, session-expiry re-auth, the shell menu and
rotation. Two findings were found and are reported, not patched: **(1) Activity recreation
re-handles the retained intent — a rotation right after a share creates a duplicate page (three
copies after two rotations);** **(2) WebView DevTools is reachable on the release app on this
userdebug emulator although the R8 dex passes `false`.** Release signing is the debug-key dry-run
fallback (no owner key); nothing is store-ready. No web/build.gradle/wrapper/CI/tokens/design/
harness/spec/core/uniffi/root-doc edits; no source edits at all in R24.

## 1. Artifacts (current tree; hashes in `release-hashes.txt`)

| Artifact | Size | sha256 | Where |
| --- | --- | --- | --- |
| **AAB** `app-release.aab` | **10,398,497 B** | `524fdad2a2bc87e0c76252c4e66d627cea13badeefa4f8110e2c4ceb5ef025f6` | evidence `app-release.aab` (raw bytes: 0 home paths) |
| **R8 release APK** `app-release-r8.apk` | **17,851,564 B** | `709847ee30506a7f46a55890ec0e193f2b3b7ce372c34a79889676a9e43aa75a` | `mobile/out/android/target/` (NOT evidence — §5) |
| **Universal release APK from the AAB** (@mode=universal, debug-keystore signed) | **17,864,162 B** | `d3497a4bdb242e98231988104f96aab722da673a40cb7a42504658e770735fef` | `mobile/out/android/target/app-release-aab-universal.apk` (the APK installed for the walk) |
| R22 AAB (superseded, untouched) | 10,395,259 B | `3296d33f7b8fcc884a27cd1d7f421333caa090670196c721a2e42152297a85b9` | `mobile/out/android/r22-release/` |
| R23 R8 APK (recorded in R23; overwritten in target/ by this rebuild) | 17,851,564 B | `524c0139a2e4386b1b13cd2b9cb58e3ce874ec2e7b278cb944e2bfd3df2a0c8c` | — |

- **AAB grew vs R22 by 3,238 B** (10,398,497 vs 10,395,259) — the R23 share-capture code
  (extra SEND intent-filter + MainActivity/AppViewModel/WebAppScreen/WebShare changes).
- **R8 APK is the same size as R23's but a different hash** (`709847ee…` vs `524c0139…`). It is a
  fresh, clean R8 build; the three `libfactkeep_mobile_uniffi.so` inputs are byte-identical to R22's
  and R23's (`33fdbfad…`), so the difference is R8/build metadata (not bit-reproducible). The walk
  below is what verifies this build's behaviour.
- **Native libraries were missing at the start of R24:** `app/target///jniLibs` (git-ignored) had
  been removed since R23 (app/target absent; no `libfactkeep_mobile_uniffi.so` anywhere in
  `mobile/`). The first `:app:bundleRelease :app:assembleRelease` produced a **2,499,493 B APK /
  4,071,776 B AAB with no Rust library** (would crash at launch; log kept as
  `build-release-no-nativelibs-DISCARDED.log`). Fixed by running the documented
  `mobile/android/mvp/scripts/build-rust.sh` (`build-rust.log`): arm64-v8a **5,622,896 B**,
  armeabi-v7a **3,345,840 B**, x86_64 **6,343,376 B** (40 UniFFI symbols each), then rebuilding.
  The native build is a fresh 80 s build; its `.so` hashes equal R22/R23's byte for byte.
- **Bundletool 1.18.3:** `validate --bundle` PASS (exit 0, `aab-validate.txt`);
  `dump manifest` → package `dev.factkeep.mobile.mvp`, `versionCode="2"`, `versionName="0.2.0-web"`
  (`aab-manifest.xml`); `aab-listing.txt`. The AAB has all three `base/lib/…/libfactkeep_mobile_uniffi.so`.
- **Signing:** no `FACTKEEP_ANDROID_*` env vars and no `mobile/android/mvp/keystore.properties` →
  the loud `RELEASE SIGNING FALLBACK … DRY-RUN ONLY, NOT STORE-READY` banner
  (`build-release.log`); AAB/APK signed with the Android Debug key; the bundletool universal APK is
  signed with the local debug keystore (`apk-universal-signer.txt`: CN=Android Debug,
  SHA-256 `dd186468…`). **Not store-ready.**

## 2. Install from the AAB (the store-artifact path, walked)

`java -jar bundletool.jar build-apks --bundle=app-release.aab --output=/tmp/fk-r24.apks --mode=universal --overwrite`
→ `unzip universal.apk` → `adb uninstall dev.factkeep.mobile.mvp` → `adb install universal.apk`.

- Install **Success**; package facts (`package-facts.txt`): `versionCode=2`, `versionName=0.2.0-web`,
  `pkgFlags=[ HAS_CODE ALLOW_CLEAR_USER_DATA ]` — **no DEBUGGABLE**; `run-as` refuses:
  “package not debuggable: dev.factkeep.mobile.mvp”. Badging (`apk-universal-badging.txt`):
  `versionCode='2' versionName='0.2.0-web'`, targetSdk 36, only `INTERNET` +
  `DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION`. WebView DevTools finding in §4.
- So the AAB → universal APK → emulator path installs and runs the current release build.

## 3. Walk on the release build (emulator-5554; fresh lab 4885; debug signed-from-AAB APK)

Lab: `mobile/live/serve.sh --dir /tmp/fk-r24-release-live --port 4885` (fresh; person/agent keys
kept out of logs/screenshots), `adb reverse tcp:4885 tcp:4885`. Person key never logged; logcat
redacted (no key, no home paths).

| Flow | Result | Evidence / truth |
| --- | --- | --- |
| Fresh install → launch | Fixture Today (“Today / Good morning, Me / Waiting for you 5”) | `release-fixture-today.png/-ui.xml` |
| Connect (Settings: address `http://127.0.0.1:4885` + person key) → sign-in | `web sign-in: signed in, opening http://127.0.0.1:4885/today`; WebView shows Today (“Good evening, Ana”, 1 thing waits “How we work here”) | `release-today.png/-ui.xml`; logcat-r24.txt |
| Deep link `factkeep://pages/notes/chioggia` | `deep link: /pages/notes/chioggia` → `deep link: loading http://127.0.0.1:4885/pages/notes/chioggia`; Chioggia page (heading + body) | `release-deeplink-chioggia.png/-ui.xml` |
| Tiptap edit + autosave | Appended “Release walk saved from the R8 build.” to the body → page text shows it; server truth `/api/page` **version 1 → 2**, doc contains the sentence; CLI get → version 2, markdown has it | `truth-chioggia-before.json`, `truth-chioggia-after.json`, `truth-chioggia-cli.json`, `truth-chioggia-after.md`, `release-tiptap-saved.*` |
| Shell menu → **Reload web app** | Reloaded; the sentence persisted (text still present) | `release-reload.png/-ui.xml` |
| Share target (R23) | SEND “Release share: follow up with the seed supplier” → `share: pending capture (47 chars)`, `share: loading http://127.0.0.1:4885/new?text=…` → new page opened in the Tiptap editor (title = the shared text; body paragraph) | page `share-mybqgl42-ewct`; `truth-share-page.json` (doc = paragraph), `truth-share-cli.json` / `truth-share.md` (v1), `truth-pages-after-share.json`; `release-share-created.*` |
| Session expiry → re-auth | Restarted the lab (in-memory sessions lost); deep link to `/pages/notes/chioggia` → `session expired: sign-in page at /pages/notes/chioggia; re-signing in once` → `session re-auth ok; reloading http://127.0.0.1:4885/pages/notes/chioggia` → page loaded again with the saved edit; one attempt only (no loop; 3 s later still the page) | `release-reauth-after.*`, `release-reauth-still.*`; logcat-r24.txt |
| Shell menu | Opened by system Back when WebView `canGoBack()` is false (took 2 Backs from the current history root; Back navigates web history first). Items: Web app · **Reload web app** · **Open web app** · **Native screens** · Session · **Sign out on this device** · **Change server (Connect)** | `release-shell-menu.png/-ui.xml` (dump contains page window + menu dialog nodes) |
| Rotation (on a deep-linked page) | Landscape and back to portrait: same Chioggia page with the edit, sidebar in landscape; no new page (3 total at that point) | `release-rotation-landscape.*`, `release-rotation-portrait.*` |
| Rotation **after a share** | **BUG — see §4:** share created `share-mybqkc6u-plr2` (total 4); landscape → **new** `share-mybqklrq-2k28` (total 5); portrait → **new** `share-mybqkswt-xus2` (total 6). Log after rotation: `share: pending capture (36 chars)` / `share: loading …/new?text=…` | `release-share-before-rotation.*`, `release-rotation-after-share.*`, `truth-pages-after-rotation-share.json`, `finding-rotation-replays-intent.txt` |

Logcat: `logcat-r24.txt` — **4,008 lines, 0 FATAL**, no person key, no `<home>` paths. Font 1.0,
night no; rotation reset to 0.

## 4. Findings (reported, not patched)

### 4.1 Rotation / Activity recreation re-handles the retained intent → duplicate share page
`finding-rotation-replays-intent.txt`. `MainActivity.onCreate` calls `handleIntent(intent)`
unconditionally; Android redelivers the Activity's last intent on recreation, so `ACTION_SEND` is
re-processed by `shareText()` and `ACTION_VIEW` by `openDeepLink()`:
- after a real share, each rotation created **another page** with the same text (3 copies after
  landscape + portrait; log `share: pending capture` / `share: loading …/new?text=…` after
  rotation) — total 3 → 4 → 5 → 6;
- after a deep link, each rotation logged `deep link: /pages/notes/chioggia` again
  (22:44:12/22:44:19, right after `WindowManager: finishDrawing of relaunch` + configuration
  change); harmless when it is the same page, but it would pull the user back to the linked page
  if they had navigated elsewhere first.
Not release-only: the same MainActivity/AppViewModel code is in the R23 debug APK. R23's rotation
check missed it because its last intent was the blank share (`"   "`), which is ignored.
Suggested fix: only handle the launch intent on a fresh start (`if (savedInstanceState == null)
handleIntent(intent)` in `onCreate`), or remember the handled intent and skip it on recreation;
`onNewIntent` still covers warm delivery. Needs a regression check (share → rotate → no new page;
deep link → navigate away → rotate → stays). **No source change made in R24** (task: report first).

### 4.2 WebView DevTools is reachable on the release app on this userdebug emulator
`finding-webview-devtools.txt`. Package: not debuggable; R8 dex `MainActivity.onCreate`:
`const/4 v9, #int 0` → `invoke-static {v9}, Landroid/webkit/WebView;->setWebContentsDebuggingEnabled:(Z)V`
(the only call site). Yet on this emulator (`ro.build.type=userdebug`, `ro.debuggable=1`) the
release app exposes `@webview_devtools_remote_2253` and
`curl /json/version` via `adb forward` returns `Android-Package: dev.factkeep.mobile.mvp`,
Chrome/133.0.6943.137. Control: launching the system WebView Browser Tester
(`org.chromium.webview_shell`, SYSTEM, not debuggable) produced the same socket (pid 2626).
So this is the userdebug image/WebView behaviour, not a Factkeep code regression; on a production
user build the documented default (off) should apply but **cannot be verified on this emulator** —
treat “release never exposes WebView DevTools” as code-level only. (Side benefit: the release
WebView can be inspected via the socket during the lead's next HTTPS walk.)

### 4.3 Home paths: raw AAB clean, compressed AAB entries not
`home-path-check.txt`. Raw-byte home-path occurrences: AAB **0**, R8 APK **15**, universal-from-AAB
APK **15**. Extracted entries: AAB **15** and R8 APK **15** — 5 strings per ABI in
`libfactkeep_mobile_uniffi.so` (Rust panic-location paths in `mobile/core/src/app.rs`,
`mobile/core/src/presenters/{settings,devices,today}.rs`, `mobile/live/src/lib.rs`). The `.so` are
**byte-identical to R22's AAB and R23's debug APK** (`33fdbfad…`), so this is inherited, not new:
R22 measured the raw AAB bytes (0) and moved the R8 APK out because its uncompressed `.so` expose
the paths to a raw grep — same in R24. AAB stays in evidence (raw scan passes); R8/universal APKs
stay in `target/`. Removing the strings would need Rust `--remap-path-prefix` (not changed).

## 5. Tests / gates / cleanup

- Gates after cleanup (`gates.txt`): design-tokens in sync; design-system-gate **7/7**;
  spec-gates **238/238**; check-snapshots **97/97**; mvp-gates/smoke **PASS 20/0/4/1**;
  `cargo xtask check` **14/14** (the evidence AAB with raw 0 home paths passes the private-path
  scan; the two APKs live in `target/`). No new tests in R24: JVM **178/178** (30 classes) and
  instrumented **4/4** are unchanged from R23; 31 XMLs in `test-results/`.
- Artifacts in `mobile/out/android/target/`: `app-debug-live.apk` (R23 build, 29,043,443 B,
  `116a3e93…`, unchanged), `app-release-r8.apk` (R24, 17,851,564 B, `709847ee…`),
  `app-release-aab-universal.apk` (R24, from the AAB, 17,864,162 B, `d3497a4b…`),
  `app-debug-rust.apk` (earlier, unchanged).
- `app/target/rust` + `app/target/jniLibs` (git-ignored) rebuilt by `scripts/build-rust.sh`;
  after the walk the 2.5 GB cargo intermediates (`app/target/rust`) were removed and
  `app/target/jniLibs` (15 MB) kept, so a later release build does not need to recompile Rust.
- Cleanup: lab 4885 stopped; emulator left on fixture Today (R23 debug target APK reinstalled —
  installed hash verified — so the emulator is in the usual pre-walk state for the HTTPS walk;
  the release-from-AAB APK is at `target/app-release-aab-universal.apk`); `user_rotation 0`,
  `accelerometer_rotation 0`; font 1.0; night no; `app/build`, `.gradle`, `.kotlin`, `app/.kotlin`
  removed.
- R24 evidence: this dir — **56 files**: AAB, hashes, manifest/validate/listing/badging/signer/
  package facts, build logs (release, native, discarded no-lib build), home-path check, two
  finding notes, screenshots + UI XML for every flow, server-truth JSON/MD, `logcat-r24.txt`,
  `gates.txt`, this NOTES.

## 6. Not covered

Production (user-build) verification that WebView DevTools is off; a fix + regression walk for the
rotation/intent replay (reported for the owner); Play upload / real owner key / Play App Signing
(the AAB is debug-key dry-run signed); Play-delivered split APKs (only the universal APK from the
same AAB was installed and walked); a physical device; HTTPS/TLS (lead's next walk); 200% font,
dark web beyond R21 Today, TalkBack/focus order, rendered contrast; performance of the release
build; iOS; process-death recreation with a pending share; R8 mapping archived/uploaded; the R22
AAB left untouched (superseded here). Human review PENDING.
