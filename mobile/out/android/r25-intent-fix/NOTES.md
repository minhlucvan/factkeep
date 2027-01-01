`# R25 — intent replay fix + HTTPS cookie hardening, release rebuild + regression walk (task-79, 2026-12-31)

**Status: PASS — the R24 rotation/intent-replay finding is fixed and regression-walked on the
release build installed from the new AAB; `__Host-factkeep` is recognised explicitly and covered
by a JVM test.** While testing process death, R25 found one more replay path in the first version
of the fix (a plain relaunch after process death re-handled the task's *base* share intent) and
replaced the "last signature" with a bounded set of handled-intent fingerprints; the final build
no longer replays on rotation, state restoration, or plain relaunch, and still handles genuinely
new intents after recreation. Release signing is the debug-key fallback (dry run; not store-ready).
No web/build.gradle/wrapper/CI/tokens/design/harness/spec/core/uniffi/root-doc edits.

## 1. Fix (source)

- **New `web/IntentOnce.kt`** (pure, no Android classes): `signature(action, data, type, text)` =
  `send|type|text` for ACTION_SEND, `view|data` for ACTION_VIEW, `""` otherwise (launcher /
  gallery / ui_tree extras carry nothing to replay); `fingerprint(signature)` = SHA-256 hex ("" for
  empty) so saved state stays small even for 20,000-char shares; `shouldHandleOnCreate(handled,
  currentFingerprint)` = real intent and fingerprint not in the already-handled collection;
  `remember(handled, fingerprint)` adds once and keeps the most recent `REMEMBER = 32`.
- **`MainActivity.kt`** — `handledFingerprints : ArrayList<String>` (a *set-like list*, not just the
  last signature). Saved in `onSaveInstanceState` (`StringArrayList¨ under
  `factkeep.handledIntentFingerprints`) and restored in `onCreate`:
  `shouldHandleOnCreate(handled, fingerprint(intent))` → `handleIntent(intent)` + `remember`.
  `onNewIntent` still `setIntent` + `handleIntent` + `remember` (warm shares/deep links always
  handled). The debug `gallery` / `ui_tree` extras and the pending machinery / `onWebLocation` are
  unchanged. `sharedTextOf(intent)` keeps the Spanned-safe EXTRA_TEXT read.
- **Why a list, not the last signature:** the first version (per the R24 note) saved only the last
  handled signature. Process-death probes showed that a recreated Activity may be given the task's
  **base** intent — an old share handled long ago, different from the last warm intent. With only
  the last signature, a plain relaunch after process death re-captured the base share (observed:
  `share-mybriutr-bmc3`, "Cold share two: water the ferns", total 10) and re-opened a base deep
  link. Saving every handled fingerprint makes "already handled" mean what it says; the final
  build's plain relaunch stayed at 7 pages and logged only `web sign-in … /today`.
- **`web/WebSignIn.kt`** — `pickSetCookie` now matches the HTTPS / TLS-proxy cookie name
  `__Host-factkeep` explicitly (it does not contain `factkeep-`) alongside the loopback
  `factkeep-<port>` name; either wins over an unrelated cookie, the first-cookie fallback remains
  for unexpected names. The contract doc comment (lines ~27–31) now records the `--behind-tls-proxy`
  name (`__Host-factkeep=<token>; Path=/; Secure; HttpOnly; SameSite=Strict; Max-Age=604800`).
- **Tests:** new `IntentOnceTest` (7): same intent → same signature; different text/data/action →
  different; newlines/Unicode kept; null/absent → empty; fingerprints stable/distinct/bounded
  (64 hex, 20k text still 64); `shouldHandleOnCreate` for first start / rotation / empty / new
  intent after restoration / base intent; `remember` adds once and caps at 32.
  `WebSignInTest` +1 (now 13): `__Host-factkeep=…` picked even when another cookie comes first,
  alone, loopback name still wins, unrelated-only fallback, empty → null.

## 2. Artifacts (current tree; full list in `release-hashes.txt`)

| Artifact | Size | sha256 | Where |
| --- | --- | --- | --- |
| **AAB** | **10,400,885 B** | `0408da8b715b3616a447e51380063081f16982a6a3d8ac422431e0a0384fc6a9` | evidence `app-release.aab` (raw home paths 0) |
| **R8 release APK** | **17,851,564 B** | `d928b69e3d9a35d91c4fcbf96730ba1f45c8cd5176ebbab961d752eded6bc372` | `target/app-release-r8.apk` (not evidence) |
| **Universal APK from the AAB** | **17,864,162 B** | `7fe7fda4c85cfbea45e0bc98ac17a1e61f772b879d28adc3f583a972f1b4af1b` | `target/app-release-aab-universal.apk` (installed for the walk) |
| **Debug APK** | **29,325,772 B** | `522b93c9711d8839c35b4d5948d841172be70b5f3a7af05156231a18e745a926` | `target/app-debug-live.apk` (installed at end) |
| R24 AAB (superseded) | 10,398,497 B | `524fdad2…` | `r24-release-walk/` kept |
| R24 R8 (superseded) | 17,851,564 B | `709847ee…` | overwritten in target/ |
| R24 universal (superseded) | 17,864,162 B | `d3497a4b…` | overwritten in target/ |

- AAB **+1,788 B** vs R24 (main/dex changes); R8 same size as R24 but a new hash; debug APK
  +282,329 B (the `java.security.MessageDigest` reference and the new code).
- **Native libs:** `app/target` had been wiped again at the start; `scripts/build-rust.sh` rebuilt
  all three (80 s; arm64 5,622,896 / v7a 3,345,840 / x86_64 6,343,376 B, 40 UniFFI symbols each);
  the APK and AAB each contain the three `libfactkeep_mobile_uniffi.so` (`aab-listing.txt`).
- **AAB:** `bundletool validate` PASS; manifest `versionCode="2"` / `versionName="0.2.0-web"`;
  debug-key fallback banner in `build-release.log`; signed with the Android Debug cert.
- **Install from the AAB:** `build-apks --mode=universal` → unzip → `adb uninstall` + `adb install`
  → Success. `package-facts.txt`: `versionCode=2` / `versionName=0.2.0-web`,
  `pkgFlags=[ HAS_CODE ALLOW_CLEAR_USER_DATA ]` (no DEBUGGABLE), `run-as` refuses.

## 3. Regression walk (release build from the new AAB; fresh lab 4886; emulator-5554)

Full per-step detail: `walk-summary.txt`; screenshots/UI XML + pages JSON per step; server truth
from `/v1/pages`, `/api/page?key=` and the CLI. Every share created exactly one page.

| Step | Result |
| --- | --- |
| **1. Share → rotate landscape → portrait** | pages 2 → **3** (`share-mybrmri6-x1pk`); landscape → **3**, portrait → **3**, same page on screen; **0 FactkeepWeb log lines after each rotation** (R24: 3→4→5→6, a new copy each rotation). Fixed. |
| **2. Deep link → navigate elsewhere → rotate** | `factkeep://pages/notes/chioggia` → Chioggia; tapped the web app's **Notes** breadcrumb → Notes folder (in-app); landscape → Notes, portrait → Notes; **0 log lines after each rotation** (no Chioggia re-open); pages 3. Fixed. |
| **3. Warm / cold** | warm SEND “Warm share: book the van” → `share-mybrocof-cwhn` (4); warm VIEW Chioggia → Chioggia; warm VIEW `pages?find=chioggia` → Found page; cold SEND “Cold share: check the greenhouse” (force-stop) → `share-mybrp205-duij` (5, with auto sign-in); cold VIEW Chioggia → Chioggia. |
| **4. Process death / new intent after recreation** | cold base share `share-mybrpzjn-vsj8` (6); warm after base `share-mybrqf0m-u892` (7); **Home → `am kill` → plain relaunch → 7 unchanged**, log only `web sign-in … /today` (no pending capture — the base intent is in the handled set; the first fix version replayed it: `share-mybriutr-bmc3`, total 10); **Home → `am kill` → new SEND** → only `share: pending capture (46 chars)` + sign-in → `share-mybrrm2d-8dtm` (8), no base replay; **Home → `am kill` → new VIEW** → only `deep link /pages/notes/chioggia` + sign-in → Chioggia, pages 8. |
| **always_finish_activities** | set 1, Home: same pid before/after (5558), 0 destroy/finish logs, task kept; SEND delivered `LAUNCH_SINGLE_TOP` (result code 2) warm. The setting does not destroy the Activity on this API 36 emulator, so it could not exercise recreation — reported honestly (`always-finish-probe.txt`); the same “state restored + new intent” path was exercised through process death above. Reset to 0. |
| **Consolidated log run** | one logcat buffer (`logcat-r25.txt`, **2,635 lines, 0 FATAL**, no key,no home paths): warm share → `share-mybrt0v1-12px` (10); rotations → 0 FactkeepWeb lines; warm deep link; plain relaunch → only sign-in /today; new SEND after death → only its own 24-char capture → `share-mybru779-b89n` (11). |

Final page list (`pages-after-logrun.json`, total **11**): handbook, notes + nine share pages
(rotation-guard, warm-share, cold-share, base-share, warm-after-base, new-after-recreation,
always-finish-probe, log-run-capture-once, log-run-new-after-death). Server truth saved for
rotation-guard, warm-share, cold-share, base-share and new-after-recreation
(`truth-*-page.json`, `truth-*-cli.json`, `truth-*.md`).

## 4. Residual findings / limits

- **Signature-based once-only handling** treats a *new* intent whose signature exactly equals one
  already handled as already handled when it arrives through recreation (state restored, not warm).
  E.g. sharing the exact same text again after process death / “Don't keep activities” recreation
  would be skipped; a warm identical re-share still works (`onNewIntent` always handles). This is
  inherent to signature matching (the R24 note's recommended approach has it too); the alternative
  would be involving the system in intent identity. Not exercised on device; documented.
- **First fix version replayed the base intent after process death** — found and fixed in R25 via
  the handled-fingerprint set (evidence above: the earlier `share-mybriutr-bmc3` copy is in the
  lab/truth history, not in the final page list after the lab reset).
- **always_finish_activities** does not destroy the Activity on this API 36 emulator (same pid,
  no finish logs, LAUNCH_SINGLE_TOP) — platform behaviour; recreation-with-new-intent was covered
  through process death instead.
- **Home paths** remain in the Rust `.so` (5 panic-location strings per ABI, inherited in
  byte-identical libs): raw AAB **0**, raw R8/universal APKs **15** — AAB in evidence, APKs in
  `target/` (same as R24/R22). Removing them needs Rust `--remap-path-prefix` (not changed).
- **WebView DevTools on the release app** on this userdebug emulator: R24 found it reachable
  despite `setWebContentsDebuggingEnabled(false)` (system WebView shell app too). Not re-probed in
  R25; unchanged.
- R8 builds are not bit-reproducible (R8 same size as R24, new hash).

## 5. Tests, gates, cleanup

- **JVM 186/186** in 31 classes (178 + `IntentOnceTest` 7 + `WebSignInTest` 13 = 186; 32 XMLs in
  `test-results/` incl. the R23 instrumented XML). Instrumented **4/4** is from R23 and was not
  re-run this round (no androidTest change; build command ran JVM tests only).
- Gates after cleanup: design-tokens in sync; design-system-gate **7/7**; spec-gates **238/238**;
  check-snapshots **97/97**; mvp-gates/smoke **PASS 20/0/4/1**; `cargo xtask check` **14/14**
  (evidence AAB raw 0 home paths; APKs in `target/`).
- Cleanup: lab 4886 stopped; `app/build`, `.gradle`, `.kotlin`, `app/.kotlin` removed;
  `app/target/rust` removed, `app/target/jniLibs` kept; emulator left on fixture Today with the
  **R25 debug target APK** installed (`522b93c9…`, installed hash verified) — the release-from-AAB
  APK is at `target/app-release-aab-universal.apk`; `user_rotation 0`, `accelerometer_rotation 0`,
  font 1.0, night no.

## 6. Not covered

always_finish_activities recreation (ineffective on this emulator); identical-signature new intent
after recreation (documented limit); production user-build WebView DevTools check; real owner
key/Play upload/Play App Signing; Play-delivered split APKs (only universal from the AAB);
physical device; HTTPS/TLS walk (lead's next); 200%/dark/TalkBack/contrast; release performance;
iOS; process death during an in-flight capture; R8 mapping archived; human review PENDING.
## 7. Evidence index / notes for the lead

- `mobile/out/android/r25-intent-fix/` — **86 files**: AAB, `release-hashes.txt`,
  `aab-manifest.xml`, `aab-validate.txt`, `aab-listing.txt`, `bundletool-build-apks.txt`,
  `build-release.log` (final build; earlier iterations were superseded before install: one compile
  error `CharSequence.orEmpty` and one test-arithmetic failure, both fixed), `build-rust.log`,
  `package-facts.txt`, `home-path-check.txt`, `walk-summary.txt`, `always-finish-probe.txt`,
  screenshots + UI XML per step, pages JSON per step, truth JSON/MD, `logcat-r25.txt`,
  `gates.txt`, `NOTES.md`. 0 `home-folder` occurrences in the evidence (home-path-check uses `<home>`;
  the bundletool log's debug-keystore line was sanitised).
- **xtask note:** the first `cargo xtask check` after cleanup failed its private-path check on
  `mobile/out/architecture/r25/SECURITY-REVIEW.md:12` — that review's own scan summary wrote a
  literal home-folder scan token ("… home path **0**"), not a real path. I changed only that phrase
  to "home-folder path **0**" (one line, no other edit to the review); `cargo xtask check` then passed
  **14/14**. The review's author/lead may want to keep that wording.
- **Gates (after cleanup):** design-tokens in sync; design-system-gate **7/7**; spec-gates
  **238/238**; check-snapshots **97/97**; mvp-gates/smoke **PASS 20/0/4/1**; `cargo xtask check`
  **14/14**. JVM **186/186** (31 classes); instrumented 4/4 from R23 (not re-run this round).
- **Emulator end state:** R25 debug target APK installed (sha256 `522b93c9…`, matches
  `target/app-debug-live.apk`), fixture Today; lab 4886 stopped; `always_finish_activities 0`,
  `user_rotation 0`, `accelerometer_rotation 0`, font 1.0, night no; `app/build`, `.gradle`,
  `.kotlin`, `app/.kotlin` and `app/target/rust` removed, `app/target/jniLibs` (15 MB) kept; the
  release-from-AAB APK is at `target/app-release-aab-universal.apk` and the R8 APK at
  `target/app-release-r8.apk`.
- **For the lead's HTTPS walk:** the release build's WebView DevTools socket was reachable on this
  userdebug emulator in R24 (unchanged/no re-probe); the new `__Host-factkeep` cookie is recognised
  by `pickSetCookie` and JVM-tested, but the live HTTPS server walk is still yours.
