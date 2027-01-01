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

Release signing is selected at configuration time; see the next section. Without owner keys the
release/bundle tasks print a `RELEASE SIGNING FALLBACK ... DRY-RUN ONLY, NOT STORE-READY` banner and
sign with the **Android debug key** so an emulator can install the artifact. **Do not upload that AAB.**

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

`versionCode` and `versionName` live in `app/build.gradle.kts` (`defaultConfig`); the R22 candidate is
`2` / `0.2.0-web`. Play requires a strictly increasing `versionCode` on every upload, and it can never
be reused. **The owner sets the final store version** (bump both, update README/CHANGELOG, and keep
the iOS `CFBundleVersion` in step). Tag the release commit and record the AAB SHA-256 in the hand-off.

## R8 / keep rules

`release` has `isMinifyEnabled = true` + `isShrinkResources = true`; `proguard-rules.pro` keeps the
UniFFI-generated Kotlin and JNA (`uniffi.factkeep_mobile_uniffi.**`, `com.sun.jna.**`, `Structure`
fields, `Library`/`Callback` members, annotations/signatures), and `-dontwarn`s JNA's desktop-only
AWT/Swing references. Re-read those rules whenever the generated bindings or JNA change, and re-walk
fixture + live + web sign-in on the release artifact. Keep `mapping.txt` for every release and upload
it to Play Console (deobfuscates crash stack traces; it contains class/member names, no keys). R22
built the release variants; it did not walk the new web shell on a release APK (r21 spot-checked the
web app on the R8 APK).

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
- R22 evidence: `mobile/out/android/r22-release/` — `app-release.aab`, `aab-sha256.txt`,
  `aab-listing.txt`, `gradle-bundle.log`, `wrapper-files.txt`, `mobile.yml`, this file, `NOTES.md`.
- Prior evidence: `mobile/out/android/r21-web/` (web shell walk, 154/154 JVM, 0 FATAL), `r18-design/`,
  `r17-live-devices/`, `mobile/out/android/perf-a11y/`, `mobile/android/mvp/README.md`.

## Owner-blocked / not covered

- **Owner-blocked:** upload key + Play Console + Play App Signing; a public HTTPS Factkeep server;
  hosted privacy policy; iOS build (no Xcode/Apple account) and the 4.2 decision; push credentials
  (no push in this build); final store version/listing text/screenshots.
- **Known gaps:** R22 web-shell adapters (factkeep:// deep links, session-expiry re-auth, Tiptap
  save/conflict verification) are concurrent work — do not cut a store build until they land and are
  walked; release APK walk of the new web shell; TalkBack, 200% text, rotation/IME over web content;
  no physical device; no offline/push; no baseline profiles/Macrobenchmark; performance of the
  release build not measured; R8 mapping not yet uploaded anywhere.
