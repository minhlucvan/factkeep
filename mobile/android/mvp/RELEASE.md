# Releasing the Factkeep Android app

Status: **R22 release engineering is in place; the store release is owner-blocked** (upload key, Play
Console, public HTTPS server, privacy-policy URL, listing assets). The current tree builds a
**debug-signed dry-run only** until the owner's key is configured. Nothing here is a store submission.

Package `dev.factkeep.mobile.mvp` · `versionCode 2` · `versionName 0.2.0-web` · minSdk 26 · target/compileSdk 36.

## What ships

One app, two modes. **Fixture** is native Compose over the shared Rust core with the invented
Larkmoor data (offline, no server). **Live** opens the current Factkeep web app inside a native
WebView shell: native Keystore sign-in, native `POST /sign-in` + cookie, error/Retry, shell menu,
and the existing native live screens. The Rust core (`mobile/uniffi`) is bundled as
`libfactkeep_mobile_uniffi.so` for `arm64-v8a`, `armeabi-v7a`, `x86_64`; JNA ships `libjnidispatch.so`.
`INTERNET` is the only permission; cleartext is allowed **only** for `127.0.0.1` / `localhost`
(lab loopback) and every other host is HTTPS-only (`res/xml/network_security_config.xml`).

## Toolchain

- JDK 17+ (the lab uses Temurin **JDK 21**); Android SDK **platform 36**, **build-tools 36.0.0**, platform-tools.
- Gradle **8.13** via the committed wrapper (`gradlew`, `gradlew.bat`, `gradle/wrapper/`), AGP 8.13.2, Kotlin 2.3.10.
- For the native libraries: NDK r27+ (lab: `27.3.13750724`), Rust 1.99.0 with `aarch64-linux-android`,
  `armv7-linux-androideabi`, `x86_64-linux-android` (`scripts/build-rust.sh`). The `.so` files are git-ignored
  under `app/target/jniLibs/` — build them before a release (`scripts/build-rust.sh`, not run by R22).
- Lab host: `source /tmp/fk-android-toolchain/env-android-rust.sh` (JDK/SDK/NDK/Rust homes under `/tmp`).

## Build

```sh
cd mobile/android/mvp
./gradlew --version                              # Gradle 8.13, JVM 17+

# Native libraries first if they are missing/stale (git-ignored):
scripts/build-rust.sh                            # arm64-v8a, armeabi-v7a, x86_64; 16 KB-aligned

./gradlew :app:assembleDebug                     # app/build/outputs/apk/debug/app-debug.apk
./gradlew :app:testDebugUnitTest --no-daemon     # JVM tests against the host UniFFI dylib
./gradlew :app:assembleRelease                   # R8 + resource-shrunk APK
./gradlew :app:bundleRelease                     # Play upload artifact (AAB)
./gradlew :app:signingReport                     # which key each variant will use
```

Outputs: `app/build/outputs/apk/release/app-release.apk`,
`app/build/outputs/bundle/release/app-release.aab`, R8 mapping
`app/build/outputs/mapping/release/mapping.txt`, JVM report
`app/build/reports/tests/testDebugUnitTest/index.html`. Add `--no-daemon --console=plain` and
`-Pkotlin.compiler.execution.strategy=in-process` in sandboxes where the Kotlin daemon cannot start.

The native libraries are git-ignored: if `app/target/jniLibs/` is absent (as it was at the start
of R24), run `scripts/build-rust.sh` before the release build — otherwise the APK/AAB ships without
`libfactkeep_mobile_uniffi.so` and cannot start. Since R26 the script remaps the repository root to
`/factkeep` (`--remap-path-prefix` in the three Android RUSTFLAGS), so the `.so` carry no
home-folder paths (L-01).

Release signing is selected at configuration time; see the next section. Without owner keys the
release/bundle tasks print a `RELEASE SIGNING FALLBACK ... DRY-RUN ONLY, NOT STORE-READY` banner and
sign with the **Android debug key** so an emulator can install the artifact. **Do not upload that AAB.**

## Release walk (rounds 24–28 — done on the current tree)

**Round 28 (current tree) — in-app third-party notices + on-device shell rules.** L-06 in-app
done (legal pass still pending): `app/src/main/assets/third_party_notices.txt` (12,157 B, sha256
`af18e6b51681a1e98b7b6eb5a33e4159702f220f81033d18eb37b1963b92aaef`; 192 lines; 91 Rust crates +
Android/Kotlin list + MPL-2.0/JNA notes; generated from `THIRD_PARTY_NOTICES.md`) is shown from the
About card's new “Third-party notices” row (80 dp) in a scrollable monospace dialog with a 48 dp
Close (fixture + live Settings; Close and Back dismiss). New artifacts (debug-key dry run): AAB
**10,414,905 B**, sha256 `a6332df917b5aa8bec44c9d9ec4d016b68c1516403dc31bbb37e8674df305bc8`
(`mobile/out/android/r28-notices-inapp/app-release.aab`; supersedes R27's `b3c65705…`); R8
**17,855,440 B**, sha256 `bd103aec1f24aae4b193a41647e68216a0a7e1436876d8e26514d4f7b643b9be`;
universal from the AAB **17,864,317 B**, sha256
`52584c1be9ef59f54c513b5a820c191d163f55210002d3ad1faaeced249293da`; debug **29,064,278 B**, sha256
`1d6858f0…`. validate PASS; versionCode 2 / 0.2.0-web; universal installed cleanly, not
debuggable; asset present in AAB/R8/universal/debug with the same bytes/hash; home paths 0.
**Walk (fixture mode, universal APK from the final AAB; no web/TLS lab):** Today → Settings →
About → “Third-party notices” row (80 dp, clickable, labelled) → dialog (title; scrollable text
node equals the asset; 91 crates; Close 48 dp) → scrolls to the licence summary/copyleft notes and
the crate rows → Close → About → reopen → Back → About; screenshots + UI XML in evidence. L-08: new
`ShellRulesInstrumentedTest` (8 plain JUnit4 on-device tests: external absolute `Location` rejected →
`origin + "/today"`; same-origin absolute accepted; relative path; `pickSetCookie` `__Host-factkeep` /
`factkeep-<port>`; `WebShare.pathFor` fragment + redaction; refused-key `SignInFallback` notice;
`WebTextZoom` 1.0→100 / 2.0→200); `connectedDebugAndroidTest`: **12/12** (4 existing
`FactkeepUiTest` + 8 new) on the final debug build. JVM **197/197** unchanged (33 classes). Sign-out
cache/history clearing stays a manual WebView measurement (R26). The HTTPS/TLS walk was not repeated
(R27 stands; only About/dialog, the asset and androidTest changed). Detail:
`mobile/out/android/r28-notices-inapp/NOTES.md` + `walk-summary.txt` + `dialog-check.txt`. Still
open: L-04; legal pass for L-06; sign-out automation for L-08; M-05/L-02 fixed on the Swift host in
R26 (not open; `--web` over HTTPS and iOS unverified). The R27 and earlier blocks below are history.

**Round 27 (history) — fragment share, no in-page key entry, 200% web text.** M-03: `WebShare`
emits `/new#text=<encoded>` (fragment; the web app reads it, clears it with `history.replaceState`
and replaces the history entry); `isCapturePath`/`redact` cover the fragment and the old `?text=`;
logs read `share: loading …/new#text=…`. M-02: the WebView stays invisible until the sign-in probe
says app, and every sign-in failure path (no stored key, refused stored key, failed re-auth, manual
refusal) opens the native Connect form with a `SignInFallback` notice — the server's in-page key form
is never shown; auto re-auth with a stored key still works, refused stored keys are cleared,
intended paths are kept/restored as pending. 200%: `WebTextZoom` maps the system font scale to
`WebView.textZoom` (1.0→100, 2.0→200; clamp 50..200). New artifacts (debug-key dry run): AAB
**10,405,219 B**, sha256 `b3c657056d8676c36eb8c41100bc1daac49d219985ed81ee5b32e49f26fce622`
(`mobile/out/android/r27-fragment-noinpage-textzoom/app-release.aab`; supersedes R26's `958c8421…`);
R8 **17,852,076 B**, sha256 `57f4af166d02e8bc0a726f7778e4a00b851dac7107f75e728397480808ea9433`
(`target/`); universal from the AAB **17,864,241 B**, sha256 `6fa2805b0e400a6ab1d1eda33e8cd0b27627a74c774e4e95c5fdcc8f98ec5846`;
debug **29,128,689 B**, sha256 `087849e9…`. validate PASS; versionCode 2 / 0.2.0-web; universal
installed cleanly, not debuggable; home paths 0. **Walk (release build, HTTPS lab 4950→4951):**
share “R27 fragment share…” → page `share-mybtxun3-9mq5` (total 4), log `share: loading
https://127.0.0.1:4950/new#text=…`, proxy only `GET /new`, **0** shared-word/`text=` hits in
proxy+server logs; rotate → 4, 0 replay lines; Back → Today (capture entry replaced; no second
capture), Reload → Today (total 4; only two `GET /new` lines across both walk builds); 200% text
(title 84→171 px, body 320→561 px; reset 1.0); M-02 positive re-auth (server restart → intended
Chioggia page); refused stored key (ended the key + new key + restart) → native Connect notice, no
server form, `POST /sign-in 401` → new key opened the intended page; manual wrong key → native
Connect notice → correct key → Today. `logcat-r27.txt` 3,070 lines, 0 FATAL. JVM **197/197** (33
classes; WebShareTest 11, SignInFallbackTest 3, WebTextZoomTest 4); instrumented 4/4 from R23 (not
re-run). Detail: `mobile/out/android/r27-fragment-noinpage-textzoom/NOTES.md` + `walk-summary.txt`.
Still open: L-04, L-06, L-08 (M-05/L-02 fixed on the Swift host in R26 — not open). The R26 and earlier blocks below are history.

**Round 26 (history) — release security hardening + HTTPS walk.** R26 fixed the
release-blocking Mediums from the R25 security review and re-walked over HTTPS: M-01 (release NSC
has no cleartext / loopback; loopback exception moved to a debug overlay; `WebSignIn.allowedAddress`
gates ConnectForm — https only in release; `DEFAULT_LIVE_ADDRESS` empty in release; release helper
says HTTPS is required), M-04 (shell-menu Sign out / Change server clear WebView HTTP cache, history
and form data; sign-out local-only note in the menu/README/RELEASE), L-07 (`SignInStore.clear()`
deletes the Keystore alias), L-05 (`resolveLocation` same-origin absolute only), L-03
(`dataExtractionRules` + 18 excludes); L-01 fixed by the lead's Rust path remap (0 home paths in all
artifacts). New artifacts (debug-key dry run): AAB **10,402,853 B**, sha256
`958c8421360c255dbfbd553fae867a8311c4c995f713f8b61505fe986dda9fc5`
(`mobile/out/android/r26-hardening/app-release.aab`; supersedes R25's `0408da8b…`); R8
**17,852,076 B**, sha256 `8e096b250d292efc11600633b7a7d1cbba484c39d5ea3fae3986d06b73ab496b`
(`target/`, not evidence); universal APK from the AAB **17,864,241 B**, sha256
`cf757ae3932628d30a44c8beb7ba2b1e67bf2d7d86008f720a770d1c65d987f8`; debug **29,044,146 B**,
sha256 `b39bbd32…`. `bundletool validate` PASS; versionCode 2 / 0.2.0-web; universal APK installed
cleanly, not debuggable; all three `.so` in AAB/APK (lead-built remap libs). **HTTPS walk (fresh lab
on https://127.0.0.1:4940 → http://127.0.0.1:4941 --behind-tls-proxy; release app from the AAB):**
Connect form rejects `http://127.0.0.1:4941` + key in release (Connect no effect, **0** sign-in/POST
at the server/proxy) and accepts `https://127.0.0.1:4940` + person key → Today
(`__Host-factkeep` end-to-end); share → `share-mybsz8z4-dv9y` (total 3), rotate L/P → 3 pages, 0
replay log lines; deep link Chioggia; Tiptap edit → `/api/page` v1→v2; cold start auto sign-in over
HTTPS → Today; server 4941 restart → one re-auth → `reloading
https://127.0.0.1:4940/pages/notes/chioggia` (no loop); sign-out → measured HTTP Cache 1992 → 112 KB,
Cookies factkeep strings 2 → 0, signin prefs 3 → 0, Keystore alias 2 → 0; relaunch → fixture Today
(no auto sign-in); re-enter key → HTTPS Today (alias/prefs recreated). `logcat-r26.txt` 2,391 lines,
0 FATAL. JVM **189/189** (31 classes; WebSignInTest 16); instrumented 4/4 from R23 (not re-run).
Full detail: `mobile/out/android/r26-hardening/NOTES. **R27 moved the shared text into the URL fragment (M-03), removed the in-page key entry from the shell (M-02, native Connect fallback with notices) and made WebView text follow the system font scale (200% web text), then rebuilt and re-walked the release artifact over HTTPS** — `mobile/out/android/r27-fragment-noinpage-textzoom/NOTES.md`.md` and `walk-summary.txt`. **Still open from
the R25 review:** M-02 (in-page WebView key entry), M-03 (shared text in GET), M-05 (Swift
`__Host-factkeep`), L-02, L-04, L-06, L-08. The R25 and R24 blocks below are kept as history.

**Round 25 (history) — intent-replay fix + regression walk.** R25 fixed the R24 rotation /
intent-replay finding: `web/IntentOnce.kt` (signature + SHA-256 fingerprint), `MainActivity` keeps a
bounded list of handled-intent fingerprints in saved instance state and handles a launch intent only
when its fingerprint is not already there (`onNewIntent` keeps warm intents); `WebSignIn.pickSetCookie`
now recognises the HTTPS/TLS-proxy cookie `__Host-factkeep` explicitly. New artifacts (debug-key dry
run): AAB **10,400,885 B**, sha256
`0408da8b715b3616a447e51380063081f16982a6a3d8ac422431e0a0384fc6a9`
(`mobile/out/android/r25-intent-fix/app-release.aab`; supersedes R24's `524fdad2…`); R8
**17,851,564 B**, sha256 `d928b69e3d9a35d91c4fcbf96730ba1f45c8cd5176ebbab961d752eded6bc372` (`target/`,
not evidence; supersedes `709847ee…`); universal APK from the AAB **17,864,162 B**, sha256
`7fe7fda4c85cfbea45e0bc98ac17a1e61f772b879d28adc3f583a972f1b4af1b`; debug **29,325,772 B**, sha256
`522b93c9…`. `bundletool validate` PASS; versionCode 2 / 0.2.0-web; universal APK installed cleanly,
not debuggable (`run-as` refused); the three Rust `.so` are in the APK and AAB (native libs rebuilt
with `scripts/build-rust.sh` because `app/target` had been wiped). **Regression walk (fresh lab 4886,
release build from the AAB):** share → rotate landscape → portrait stayed at 3 pages with 0 replay
log lines (R24: 3→4→5→6); deep link → in-app Notes navigation → rotations stayed on Notes with 0
logs; warm/cold share & deep links & `pages?find=` work; after process death a plain relaunch stayed
at 7 pages (only `web sign-in … /today`; the base share was not replayed — the first “last
signature” version did replay it, observed duplicate `share-mybriutr-bmc3`, total 10, fixed with the
fingerprint set), a new SEND handled only its own 46-char text → `share-mybrrm2d-8dtm` (8), a new
VIEW → Chioggia (8); every share created exactly one page (total 11). `always_finish_activities=1`
does not destroy the Activity on this API 36 emulator (documented; process death exercised
recreation instead). `logcat-r25.txt` 2,635 lines, 0 FATAL. Full detail:
`mobile/out/android/r25-intent-fix/NOTES.md` and `walk-summary.txt`. **JVM 186/186** (31 classes);
instrumented 4/4 from R23 (not re-run). Residual limit: a new intent with exactly the same signature
as one already handled that arrives through recreation (not warm) is treated as already handled
(warm identical re-shares still work). The R24 findings below are kept as history; item 1 is fixed
in R25, item 2 remains (production user build not available here), item 3 remains.

**Round 24 (history).** R24 built the release variants on the current tree, made an installable
APK **from the AAB** with bundletool 1.18.3, installed it cleanly and walked the web shell on the
release build (emulator-5554, fresh lab 4885). No source changes were made in R24.

```sh
# 1. native libs (git-ignored; rebuild if app/target/jniLibs is absent)
./scripts/build-rust.sh
# 2. release artifacts (debug-key fallback unless owner signing is configured)
./gradlew :app:bundleRelease :app:assembleRelease --no-daemon --console=plain \
  -Pkotlin.compiler.execution.strategy=in-process
# 3. validate + build the universal APK from the AAB
java -jar bundletool.jar validate --bundle=app/build/outputs/bundle/release/app-release.aab
java -jar bundletool.jar build-apks --bundle=app/build/outputs/bundle/release/app-release.aab \
  --output=/tmp/fk-r24.apks --mode=universal --overwrite
unzip /tmp/fk-r24.apks universal.apk -d /tmp/fk-r24-univ
# 4. clean install from the store artifact
adb uninstall dev.factkeep.mobile.mvp; adb install /tmp/fk-r24-univ/universal.apk
```

- **R24 artifacts (superseded by R25):** AAB **10,398,497 B**, sha256
  `524fdad2a2bc87e0c76252c4e66d627cea13badeefa4f8110e2c4ceb5ef025f6`
  (`mobile/out/android/r24-release-walk/app-release.aab`; supersedes the R22 AAB
  `3296d33f…`, which stays untouched in `mobile/out/android/r22-release/`). R8 release APK
  **17,851,564 B**, sha256 `709847ee30506a7f46a55890ec0e193f2b3b7ce372c34a79889676a9e43aa75a`
  (`mobile/out/android/target/app-release-r8.apk`, in `target/` not evidence). Universal APK from
  the AAB **17,864,162 B**, sha256 `d3497a4bdb242e98231988104f96aab722da673a40cb7a42504658e770735fef`
  (`target/app-release-aab-universal.apk`). All debug-key signed (dry run; no owner key here).
  R8 size equals R23's but the hash differs (fresh R8 build; the Rust `.so` are byte-identical to
  R22/R23) — builds are not bit-reproducible.
- **Install facts:** `versionCode=2`, `versionName=0.2.0-web`; no `DEBUGGABLE` flag; `run-as`
  refused; only `INTERNET` + the dynamic-receiver permission; signed with the Android Debug cert.
- **Walked on the release build:** Connect (address + person key) → web `/today`; deep link
  `factkeep://pages/notes/chioggia` → Chioggia; Tiptap edit → server truth `/api/page` **v1→v2**,
  persisted through shell-menu Reload; share target → new page `share-mybqgl42-ewct` in the editor
  (CLI + `/api/page` truth); lab restart → one re-auth → intended `/pages/notes/chioggia` with the
  edit (no loop); shell menu items Reload web app / Open web app / Native screens / Sign out on
  this device / Change server (Connect); rotation on a deep-linked page kept the page; logcat
  0 FATAL. Full detail, screenshots, truth JSON and logs: `mobile/out/android/r24-release-walk/`.
- **R24 findings (R25 status: 1 fixed, 2 and 3 remain):**
  1. **[Fixed in R25 — see the R25 block above.] Rotation / Activity recreation re-handles the retained intent.** `MainActivity.onCreate`
     calls `handleIntent(intent)` unconditionally; Android redelivers the last intent on
     recreation, so a rotation after a share re-captures and created a duplicate page each time
     (3 copies after landscape + portrait), and a retained deep link is re-opened. Same R22/R23
     code (not release-only); R23's rotation check was masked by a blank share. Suggested fix:
     `if (savedInstanceState == null) handleIntent(intent)` (or track the handled intent) plus a
     regression walk. (R25 fixed it with the handled-fingerprint list; the regression walk passed. Kept here as history.)
  2. **WebView DevTools is reachable on the release app on this userdebug emulator** although the
     R8 dex calls `setWebContentsDebuggingEnabled(false)` and the package is not debuggable; the
     system WebView Browser Tester shows the same socket, so it is image/WebView behaviour.
     Production-user-build verification is still missing — treat “release never exposes
     WebView DevTools” as code-level only.
  3. **[Fixed in R26 — see the R26 block above.] Home paths** live in the Rust `.so` (5
     strings/ABI, inherited in byte-identical libs from R22/R23): raw AAB 0, extracted AAB 15, raw
     R8/universal APKs 15. R26 uses the lead's `--remap-path-prefix` libs: raw + extracted
     AAB/APKs = 0 home paths. (Kept here as history.)

## Owner signing (the only store path)

1. Create the **upload key** once, outside the repo, and back it up (Play App Signing keeps the app
   signing key; losing the upload key needs a Play Console reset):
   `keytool -genkeypair -v -keystore ~/secure/factkeep-upload.jks -alias factkeep-upload -keyalg RSA -keysize 4096 -validity 10000`
   (use a strong store/key password; never commit the keystore, `keystore.properties` or passwords).
2. Provide the four values **either** as env vars (they win value-by-value, suitable for CI secrets):
   `FACTKEEP_ANDROID_KEYSTORE_FILE`, `FACTKEEP_ANDROID_KEYSTORE_PASSWORD`,
   `FACTKEEP_ANDROID_KEY_ALIAS`, `FACTKEEP_ANDROID_KEY_PASSWORD`; **or** as an untracked
   `mobile/android/mvp/keystore.properties` (`storeFile`, `storePassword`, `keyAlias`, `keyPassword`).
   Relative `storeFile` paths resolve against `mobile/android/mvp/`. The file is in `.gitignore`.
3. Run `./gradlew :app:bundleRelease` and confirm the banner is **absent** and the log says
   `Release signing: OWNER key alias '...'`. `./gradlew :app:signingReport` shows the release config
   (keystore + certificate SHA-256) — check it is the upload key, not `Android Debug`.
4. Upload `app-release.aab` to Play Console (internal testing first), enroll in **Play App Signing**,
   and archive `mapping.txt` with the release.
5. Owner verification: `jarsigner -verify -verbose -certs app-release.aab` (AAB is signed with the
   upload key); `apksigner verify --print-certs app-release.apk` for the APK.

All four values or none: a partial configuration (or a missing keystore file) **fails the build**
with a message naming the missing values, rather than silently shipping a debug-signed artifact.

## Versioning

`versionCode` and `versionName` live in `app/build.gradle.kts` (`defaultConfig`); the current candidate is
`2` / `0.2.0-web` (unchanged in R24/R25/R26/R27). Play requires a strictly increasing `versionCode` on every upload, and it can never
be reused. **The owner sets the final store version** (bump both, update README/CHANGELOG, and keep
the iOS `CFBundleVersion` in step). Tag the release commit and record the AAB SHA-256 in the hand-off.

## R8 / keep rules

`release` has `isMinifyEnabled = true` + `isShrinkResources = true`; `proguard-rules.pro` keeps the
UniFFI-generated Kotlin and JNA (`uniffi.factkeep_mobile_uniffi.**`, `com.sun.jna.**`, `Structure`
fields, `Library`/`Callback` members, annotations/signatures), and `-dontwarn`s JNA's desktop-only
AWT/Swing references. Re-read those rules whenever the generated bindings or JNA change, and re-walk
fixture + live + web sign-in on the release artifact. Keep `mapping.txt` for every release and upload
it to Play Console (deobfuscates crash stack traces; it contains class/member names, no keys). R22
built the release variants but did not walk the web shell on a release APK; **R24 rebuilt the
release variants on the current tree and walked the release app installed from the AAB** (Connect,
web Today, deep link, Tiptap save + Reload, share, session re-auth, shell menu, rotation) — see the
release walk section and `mobile/out/android/r24-release-walk/NOTES.md`. **R25 fixed the rotation/
intent-replay finding it found (handled-intent fingerprints in `web/IntentOnce.kt` + `MainActivity`)
and re-walked the release build from the new AAB** (rotation, deep link + in-app navigation,
warm/cold share and deep links, process death, new intent after recreation) —
`mobile/out/android/r25-intent-fix/NOTES.md`. **R26 hardened the release config (no cleartext,
loopback exception debug-only, address/Location policy), sign-out data clearing (WebView cache/
history/form data + Keystore alias) and data-extraction rules, and re-walked the release artifact
over HTTPS** (connect rejection/acceptance, share, Tiptap, deep link, session re-auth, sign-out
measurements) — `mobile/out/android/r26-hardening/NOTES.md`.

## Store submission checklist (Play)

- [ ] Play Console app + **Play App Signing**; upload key registered; package/version match the AAB.
- [ ] Data safety: app stores the server address + a sign-in key **locally on the device** — address,
  IV and AES-256-GCM ciphertext in app-private SharedPreferences (`factkeep.signin`), AES key in
  AndroidKeyStore (`factkeep.device.key.v1`); view mode / last origin in `factkeep.view`; the key is
  sent only to the user-configured Factkeep server. **No analytics, ads, crash-reporting SDK or
  third-party sharing** in the dependency list. Declare local credential storage and app functionality
  honestly; complete the form for the actual distributed build.
- [ ] Privacy policy URL (owner-hosted; required by Play) + Data safety contact.
- [ ] App access instructions for reviewers: the fresh install opens the **fixture demo offline**;
  live/web mode needs a Factkeep server URL + person key (bring-your-own-server) — state this.
- [ ] Content rating questionnaire (no ads, no in-app purchases, no public user-generated feed; the
  app renders the user's own workspace), target audience, ads declaration = no.
- [ ] Permissions: only `INTERNET`; cleartext loopback exception documented; no storage/camera/mic/location.
- [ ] WebView policy note: the WebView renders the user's own self-hosted Factkeep web app after a
  native Keystore sign-in; JS + DOM storage on, third-party cookies off, file/content access off,
  mixed content never, external links open the system browser, WebView debugging **off** in release.
  Play may scrutinise a WebView-centric app for minimum functionality — point to the native shell
  (Keystore sign-in, native POST `/sign-in` + cookie/session clearing, error/Retry, shell menu, native
  Compose screens + Rust core). Expect review questions; have the demo path ready.
- [ ] Assets: phone screenshots (1080×2400 captures exist under `mobile/out/android/`), 512×512 icon,
  1024×500 feature graphic, short/full description, category (Productivity), contact email.
- [ ] Internal testing → closed testing (Play's new-account testing requirements apply) → production;
  staged rollout. Not every checklist item can be done from this lab.

## Apple Guideline 4.2 / WebView risk (iOS shell)

The iOS shell is **not built** (no Xcode on this host). Its R21 `--web` mode has the same shape as
Android: a WKWebView around the web app plus native sign-in. **Apple Guideline 4.2 (Minimum
Functionality)** can reject an app that is mostly a website wrapper. Mitigations to ship before
submission: native sign-in/Keychain, native shell menu and error/retry, push or other native
capabilities, native screens, offline/signed-out states, and a review note explaining the self-hosted
server model. This risk is real and unresolved; the owner decides whether to ship the iOS shell,
add native functionality, or keep iOS out of 1.0.

## CI and evidence

- `.github/workflows/mobile.yml`: `mobile-rust` (cargo tests for core/live/uniffi + design-tokens
  check), `mobile-android-jvm` (Java 21, host UniFFI dylib, `./gradlew :app:testDebugUnitTest`),
  `mobile-swift-build` (macOS: Swift host build + headless `--smoke`). It does **not** sign, upload,
  run an emulator, or run gates that need git-ignored `mobile/out` renders (spec-gates evidence,
  check-snapshots, design-system gallery, mvp smoke screenshots stay local). The workflow has not
  been run on GitHub from this lab host; the same commands were run locally and are recorded in
  `mobile/out/android/r22-release/NOTES.md`.
- R28 evidence: `mobile/out/android/r28-notices-inapp/` — `app-release.aab` (current; supersedes R27's `b3c65705…`), `release-hashes.txt`, `aab-*`, `asset-check.txt`, `home-path-check.txt`, `package-facts.txt`, `dialog-check.txt`, `walk-summary.txt`, `source-info.txt`, screenshots + UI XML per step, `instrumented-tests.txt`, `androidTest-shell-rules.xml`, `connected-tests.log`, `build-release.log`, `gates.txt`, `NOTES.md`.
- R27 evidence: `mobile/out/android/r27-fragment-noinpage-textzoom/` — `app-release.aab` (superseded by R28; it supersedes R26's `958c8421…`), `release-hashes.txt`, `aab-*`, `build-release.log`, `package-facts.txt`, `home-path-check.txt`, `share-logs-grep.txt`, `walk-summary.txt`, per-step screenshots/UI XML, pages/truth JSON, `logcat-r27.txt`, `gates.txt`, `NOTES.md`.
- R26 evidence: `mobile/out/android/r26-hardening/` — `app-release.aab` (superseded by R27; it supersedes R25's `0408da8b…`), `release-hashes.txt`, `aab-manifest.xml`, `aab-validate.txt`, `aab-listing.txt`, `bundletool-build-apks.txt`, `build-release.log`, `package-facts.txt`, `home-path-check.txt`, `nsc-release.txt`, `nsc-debug.txt`, `manifest-merged-release.txt`, `extraction-rules-merged.txt`, `lab-requests.txt`, `walk-summary.txt`, `signout-before.txt`, screenshots + UI XML per step, pages/truth JSON/MD, `logcat-r26.txt`, `gates.txt`, `NOTES.md`.
  R25 evidence (previous): `mobile/out/android/r25-intent-fix/` — `app-release.aab` (superseded by R26; it supersedes the R24 AAB),
  `524fdad2…`), `release-hashes.txt`, `aab-manifest.xml`, `aab-validate.txt`, `aab-listing.txt`,
  `bundletool-build-apks.txt`, `build-release.log`, `build-rust.log`, `package-facts.txt`,
  `home-path-check.txt`, `walk-summary.txt`, `always-finish-probe.txt`, screenshots + UI XML per
  step, pages JSON per step, truth JSON/MD, `logcat-r25.txt`, `NOTES.md`.
- R24 evidence: `mobile/out/android/r24-release-walk/` — `app-release.aab` (superseded by R25's),
  `release-hashes.txt`,
  `aab-manifest.xml`, `aab-validate.txt`, `aab-listing.txt`, `bundletool-build-apks.txt`,
  `build-release.log`, `build-rust.log`, `package-facts.txt`, `apk-universal-badging.txt`,
  `apk-universal-signer.txt`, `home-path-check.txt`, `finding-rotation-replays-intent.txt`,
  `finding-webview-devtools.txt`, screenshots + UI XML, truth JSON/MD, `logcat-r24.txt`, `NOTES.md`.
- R22 evidence: `mobile/out/android/r22-release/` — `app-release.aab` (superseded by R24's on the
  current tree), `aab-sha256.txt`, `aab-listing.txt`, `gradle-bundle.log`, `wrapper-files.txt`,
  `mobile.yml`, this file, `NOTES.md`.
- Prior evidence: `mobile/out/android/r21-web/` (web shell walk, 154/154 JVM, 0 FATAL), `r18-design/`,
  `r17-live-devices/`, `mobile/out/android/perf-a11y/`, `mobile/android/mvp/README.md`.

## Owner-blocked / not covered

- **Owner-blocked:** upload key + Play Console + Play App Signing; a public HTTPS Factkeep server;
  hosted privacy policy; iOS build (no Xcode/Apple account) and the 4.2 decision; push credentials
  (no push in this build); final store version/listing text/screenshots.
- **Known gaps (after R28):** fixed in R28: L-06 in-app (plain-text asset 12,157 B / 192 lines /
  91 crates generated from THIRD_PARTY_NOTICES.md and bundled in the APK; About-card row + scrollable
  monospace dialog with a 48 dp Close; walked in fixture mode on the universal APK from the final
  AAB; asset hash identical in AAB/R8/universal/debug; home paths 0), L-08 on-device coverage
  (ShellRulesInstrumentedTest: 8 plain JUnit4 tests — Location/cookie/share/redaction/fallback/text
  zoom; connectedDebugAndroidTest 12/12 with the existing FactkeepUiTest 4). Residual: legal pass
  for L-06 still pending (JNA LGPL-vs-Apache election, MPL-2.0 source-offer wording, Play notice
  link, full SBOM/licence scan); sign-out cache/history clearing stays a manual WebView measurement
  (R26) — no reliable server-less test-only WebView assertion was written; the dialog wraps long
  licence expressions and crate columns at narrow widths (the asset text is intact); the asset is
  generated from the markdown and must be regenerated with it; the Swift host and web app notices
  are outside the Android asset; the R8 APK was built and asset-checked but the walk used the
  universal APK from the same AAB; the HTTPS/TLS walk was not repeated (R27 stands). M-05 and L-02
  were fixed on the Swift host in R26 (not open; --web over HTTPS and iOS unverified). Still open:
  L-04 (intent privacy edges); legal pass for L-06; sign-out automation for L-08; R24
  WebView-DevTools-on-userdebug; debug-key dry-run signing; non-reproducible R8 builds. Still not
  covered: Play upload / real owner key / split APKs, physical device, dark/TalkBack/contrast,
  release performance, iOS, process death during capture, R8 mapping use.
- **R27 (history) — known gaps after R27:** fixed in R27: M-03 (shared text now in the URL fragment; 0
  shared-word/`text=` hits in proxy+server logs; the web app clears the fragment and replaces the
  history entry), M-02 (no server sign-in page in the WebView: invisible until the probe says app;
  native Connect fallback with notices for no key / refused stored key / failed re-auth / manual
  refusal; intended path kept as pending), 200% web text (WebView.textZoom from the system font
  scale 1.0→100, 2.0→200). Residual: the WebView's own URL/history carries the fragment briefly in
  memory (never sent over the network; not claimed against a compromised WebView or a screen
  recorder); Back after a share lands on the previous page (Today), not /new Tasks — the capture
  entry is replaced, no second capture; the server's own sign-in page still exists for browsers
  (the shell cannot stop a user opening it in a browser); 200% web text reflows/scrolls, and sub-48
  dp web hit areas are not reworked; tested at 1.0 and 2.0 only. Still open from the R25 review:
  L-04 (intent privacy edges), L-06 (licence/notice files), L-08 (sign-out automated coverage —
  R27 adds JVM tests for fallback notices + text zoom; the walk is manual); M-05 and L-02 were fixed
  on the Swift host in R26 (not open; --web over HTTPS and iOS unverified); R24
  WebView-DevTools-on-userdebug; debug-key dry-run signing; non-reproducible R8 builds. Lab note: the fallback walk rotated the lab's
  people/ana key twice; /tmp/fk-r27-tls/person.key was updated to the valid key; the 4950 proxy and
  4951 server (new binary) were left running. Still not covered: Play upload / real owner key /
  split APKs, physical device, dark/TalkBack/contrast, release performance, iOS, process death
  during capture, R8 mapping.