# R22 — Android release engineering + CI (task-74) — NOTES

**Status: R22 deliverables built and verified locally.** Gradle wrapper 8.13 committed;
owner-signing config + version bump (`versionCode 2`, `versionName 0.2.0-web`); dry-run signed AAB
and R8 APK built; `RELEASE.md`; `.github/workflows/mobile.yml` (YAML validated, not run on GitHub).
**Owner-blocked:** real upload key, Play Console/Play App Signing upload, public HTTPS server,
privacy-policy URL, iOS build (no Xcode), Apple 4.2 decision. **One local gate failure is not R22's:**
`mvp-gates`/`smoke.sh` fail on `fixture-only-clean` because the concurrent task-73 file
`app/src/main/java/dev/factkeep/mobile/mvp/web/DeepLink.kt` (added 21:33) contains `https://evil.test`
and `java.net.`; mvp-android owns that file and R22 did not edit Kotlin/XML/manifest. Emulator was
not used and `scripts/build-rust.sh` was not run. No Swift/core/uniffi/tokens/harness/spec/root-doc edits.

## Scope / files changed

- `mobile/android/mvp/gradlew` (exec, 8,752 B), `gradlew.bat` (2,966 B), `gradle/wrapper/gradle-wrapper.jar` (43,705 B), `gradle/wrapper/gradle-wrapper.properties` (unchanged, Gradle 8.13 bin).
- `mobile/android/mvp/app/build.gradle.kts` — signing config, `versionCode 2` / `versionName 0.2.0-web`, R8/shrink unchanged.
- `mobile/android/mvp/RELEASE.md` (new, 153 lines).
- `.github/workflows/mobile.yml` (new, 145 lines); `.github/workflows/verify.yml`/`release.yml` untouched.
- `.gitignore` — one line: `/mobile/android/mvp/keystore.properties` (verified with `git check-ignore -v`).
- `mobile/out/android/r22-release/` — this evidence set (git-ignored `mobile/out`).
- **Not edited:** Kotlin/XML/manifest/resources, tokens/design/harness/spec/core/uniffi, root docs, README, `proguard-rules.pro`, `scripts/build-rust.sh`.

## 1. Gradle wrapper

Generated with the toolchain Gradle: `source /tmp/fk-android-toolchain/env-android-rust.sh && cd mobile/android/mvp && /tmp/fk-android-toolchain/gradle/gradle-8.13/bin/gradle wrapper --gradle-version 8.13 --no-daemon --console=plain`.
`./gradlew --version` **works** and downloaded `gradle-8.13-bin.zip` from services.gradle.org
(145 MB in `GRADLE_USER_HOME`), reporting Gradle 8.13 / JVM 21.0.13.1. Wrapper files are not ignored
(`git check-ignore` returns nothing). No `distributionSha256Sum` was added (Gradle default output).

## 2. Signing + versioning (`app/build.gradle.kts`)

- Values: env `FACTKEEP_ANDROID_KEYSTORE_FILE`, `..._KEYSTORE_PASSWORD`, `..._KEY_ALIAS`, `..._KEY_PASSWORD`
  (each wins) or untracked `mobile/android/mvp/keystore.properties` (`storeFile`, `storePassword`,
  `keyAlias`, `keyPassword`; relative `storeFile` resolves against `mobile/android/mvp/`).
- All four present + keystore exists → `signingConfigs.create("release")` used by `release`.
- None present → **debug signing fallback** with a loud banner on release/bundle/signingReport tasks:
  `RELEASE SIGNING FALLBACK ... ANDROID DEBUG KEY -> DRY-RUN ONLY, NOT STORE-READY. Do NOT upload this AAB/APK.`
- Partial configuration or missing keystore → configuration **fails** with a message naming what is missing/wrong.
- `versionCode = 2`, `versionName = "0.2.0-web"` (R22 candidate; owner sets the final store version — documented in RELEASE.md).
- Proven with a throwaway test key under `/tmp` (deleted after tests; not the owner key): env path built a
  release AAB signed `CN=Factkeep Release Test`; `keystore.properties` path resolved the same release config;
  fallback AAB/APK carry `CN=Android Debug`. Details: `signing-config.txt`.

## 3. Builds and artifacts

Commands (wrapper, `--no-daemon --console=plain -Pkotlin.compiler.execution.strategy=in-process`):
`./gradlew :app:bundleRelease` (56 s), `./gradlew :app:assembleRelease :app:testDebugUnitTest` (53 s).

| Artifact | Where | Size | SHA-256 |
| --- | --- | --- | --- |
| AAB (dry-run, debug-signed) | `mobile/out/android/r22-release/app-release.aab` | 10,395,259 B | `3296d33f7b8fcc884a27cd1d7f421333caa090670196c721a2e42152297a85b9` |
| R8 APK (dry-run, debug-signed) | `/tmp/fk-android-toolchain/r22-artifacts/app-release-r8.apk` (moved out of evidence — see caveat) | 17,851,476 B | `80e5abeebc0c980c5e6f55898d884990ed04f410a191e334f5e8e0a89b33f552` |

- **AAB manifest** (`bundletool 1.18.3 dump manifest`, `validate` ok): package `dev.factkeep.mobile.mvp`,
  `versionCode=2`, `versionName=0.2.0-web`, minSdk 26, target/compileSdk 36, `allowBackup=false`,
  `usesCleartextTraffic=false`, `networkSecurityConfig`, permissions `INTERNET` + AndroidX's
  `DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION`. Signed by `CN=Android Debug` (fallback), `jarsigner -verify`: `jar verified.`
- **AAB contents:** `base/dex/classes.dex` 2,588,608 B; `base/assets/fixture.json` 8,827 B; native libs
  `libfactkeep_mobile_uniffi.so` arm64-v8a 5,622,896 B / armeabi-v7a 3,345,840 B / x86_64 6,343,376 B;
  `libjnidispatch.so` + JNA's extra ABI entries; `libandroidx.graphics.path.so`; `BUNDLE-METADATA/.../proguard.map`
  33,298,023 B (mapping embedded); `base/manifest/AndroidManifest.xml` 6,741 B. Full list: `aab-listing.txt`.
- **R8 APK** (`aapt2 dump badging`): versionCode 2 / 0.2.0-web, launchable `MainActivity`, native-code all ABIs;
  `apksigner verify`: Verifies (v2), debug cert; permissions INTERNET + AndroidX internal. R8 mapping was
  generated at `app/build/outputs/mapping/release/mapping.txt` (32 MB) and cleaned with `app/build` (not archived —
  it is a dry-run build; regenerate with `:app:bundleRelease`).
- **R8/minify unchanged:** `isMinifyEnabled=true`, `isShrinkResources=true`; `proguard-rules.pro` untouched
  (its header comment still says "signed with the debug key" — now conditional; out of R22 scope).
- `app/target/jniLibs` and `mobile/uniffi/target/release` were already current; `scripts/build-rust.sh` not run.

## 4. `RELEASE.md` (153 lines)

Build (debug / R8 / AAB / wrapper / toolchain), owner signing (keytool, Play App Signing, env vs
keystore.properties, fail-fast partial config, verification), versioning, R8 keep rules + mapping upload,
Play submission checklist (Data safety: local Keystore AES-256-GCM + prefs address/origin, no analytics/ads/crash
SDK, INTERNET-only, cleartext loopback only, WebView policy/minimum-functionality risk, content rating,
screenshots/listing), **Apple Guideline 4.2 / WebView risk for the iOS shell**, CI/evidence, owner-blocked
items and known gaps (task-73 adapters, Tiptap save/conflict, a11y/perf, no physical device, no push).

## 5. CI — `.github/workflows/mobile.yml`

Triggers: push `main`, pull_request, workflow_dispatch (path-filtered to mobile/**, crates/**, Cargo.*,
rust-toolchain.toml, mobile.yml); `permissions: contents: read`; concurrency `mobile-${{ github.ref }}`.

| Job | Runs on | Steps (essentials) |
| --- | --- | --- |
| `mobile-rust` | ubuntu-latest | checkout, rust-cache, node 24; `rustup toolchain install` (repo pin 1.99.0); `cargo test --locked` for `mobile/core`, `mobile/live`, `mobile/uniffi`; `node mobile/harness/design-tokens.mjs --check` |
| `mobile-android-jvm` | ubuntu-latest | checkout, setup-java temurin 21, rust-cache; `cargo build --locked --release --manifest-path mobile/uniffi/Cargo.toml` (host dylib/.so for JNA); sdkmanager install `platforms;android-36`, `build-tools;36.0.0`, `platform-tools` + licenses (ANDROID_HOME=/usr/local/lib/android/sdk); `cd mobile/android/mvp && ./gradlew :app:testDebugUnitTest --no-daemon --console=plain -Pkotlin.compiler.execution.strategy=in-process`; upload `app/build/test-results/testDebugUnitTest/` |
| `mobile-swift-build` | macos-latest | checkout, rust-cache, Rust toolchain; `mobile/swift/Mvp/run.sh build`; `./mobile/core/target/mvp/factkeep-mvp --fixture mobile/mvp/fixture.json --smoke` |

Pinned actions (all verified against the existing workflows or the GitHub API): checkout
`3d3c42e5…` v7.0.1, setup-node `8fccf151…` v7.2.0, rust-cache `d1527c8f…` v2.9.3, upload-artifact
`cf430e03…` v7.0.2 (all reused from verify.yml/release.yml), **setup-java `b6effb05…` v5.7.0** (tag v5.7.0).
YAML parsed OK with Ruby (`YAML.load_file`): jobs = mobile-rust, mobile-android-jvm, mobile-swift-build;
on-keys = push, pull_request, workflow_dispatch; no tabs. No unknown third-party actions.

**Local equivalents run (see `gates.txt`):** all three cargo test suites `--locked` (core 52, live 113,
uniffi 18), design-tokens check, Android `:app:testDebugUnitTest` (168/168) via `./gradlew`. Swift host
binary was current (21:03; no sources/staticlib newer) so it was not rebuilt; `smoke.sh` host `--smoke` exit 0.
**Not verified locally:** the workflow actually running on GitHub (Linux runner, setup-java, SDK layout)
and the macOS runner build. Comments in the workflow state that `mobile/out` is git-ignored so gates needing
checked-in evidence (spec-gates evidence, check-snapshots, design-system gallery, mvp smoke) stay local.

## 6. Verification summary (2026-12-31, local)

| Check | Result |
| --- | --- |
| `./gradlew --version` | PASS — Gradle 8.13, JVM 21.0.13.1 |
| `:app:bundleRelease` (fallback) | PASS — banner printed; AAB 10,395,259 B; bundletool validate ok |
| `:app:assembleRelease` | PASS — 17,851,476 B, Verifies (v2), debug cert |
| `:app:testDebugUnitTest` | PASS — 168/168, 29 classes, 0 failed/errors/skipped |
| real-key signing (throwaway `/tmp` key, env + keystore.properties) | PASS — AAB signed with test cert; partial/missing fail fast |
| cargo test core / live / uniffi (`--locked`) | PASS — 52 / 113 / 18 |
| design-tokens --check | PASS — 2 files in sync |
| `spec-gates.mjs` | PASS — 238/238 anchors, 244/244 evidence |
| `design-system-gate.mjs` | PASS — 7/7 (24 blocks, 94 gallery PNGs) |
| `check-snapshots.mjs` | PASS — 97/97, 0 drift, baseline untouched |
| `smoke.sh` / `mvp-gates.mjs` | **FAIL** — 19 pass, 1 fail (`fixture-only-clean`: `web/DeepLink.kt`), 4 not run, 1 pending; core tests PASS, host --smoke exit 0, binary not rebuilt |
| `cargo xtask check` after cleaning `app/build`, `build`, `.gradle`, `.kotlin` | PASS — 14/14 |

## 7. Caveats / handoff

- **R8 APK not in `mobile/out` evidence:** the APK embeds build-machine home paths (12 matches in
  `classes*.dex`/resources); `cargo xtask check`'s private-path scan scans `mobile/out` and failed on it.
  The AAB has none (verified raw + inside entries), so the AAB stays in evidence and the APK lives at
  `/tmp/fk-android-toolchain/r22-artifacts/app-release-r8.apk`. Rebuild with `:app:assembleRelease`.
- **`mobile/android/mvp/README.md` is stale for R22** (supplied by mvp-android; not edited here): it still says
  the wrapper is not committed and release signing is debug-only. Lead/mvp-android should update status, wrapper,
  version 0.2.0-web / code 2, R22 evidence pointer. Root docs not touched.
- **`mvp-gates`/`smoke.sh` failure is concurrent work:** `web/DeepLink.kt` (mtime 21:33) added by task-73;
  `fixture-only-clean` flags its `https://evil.test` and `java.net.`. Rerun after task-73 lands/local gate allowlist
  update; R22 did not weaken the gate. `android-build` remains NOT RUN (gate wants a complete debug-APK + JVM-test
  artifact set in `mobile/out/android`; R22 cleaned `app/build` and did not add a new debug APK).
- **Owner-blocked:** real upload key + Play Console/Play App Signing upload; public HTTPS Factkeep server; hosted
  privacy policy; Apple/iOS build (no Xcode) and the 4.2 minimal-functionality decision; push credentials; final
  store version/listing; release-APK walk of the web shell (r21 only spot-checked the R8 APK); no physical device.
- **Not covered:** GitHub run of `mobile.yml`; Linux-specific JNA/SDK differences in the JVM job; no
  distributionSha256Sum pin on the wrapper; R8 mapping not archived for the dry-run build; `proguard-rules.pro`
  header comment stale; no emulator use in R22; `scripts/build-rust.sh` not run.
- Disk note: cleanup of `app/build`/.gradle was required for `xtask check`; `/tmp` had ~3.1 GB free at end.

## 8. Evidence index (`mobile/out/android/r22-release/`)

`app-release.aab` · `aab-sha256.txt` · `aab-listing.txt` · `aab-manifest.xml` · `apk-release-badging.txt` ·
`gradle-bundle.log` (sanitized) · `gradle-release-tests.log` (sanitized) · `wrapper-files.txt` · `mobile.yml` ·
`RELEASE.md` · `signing-config.txt` · `jvm-tests.txt` · `gates.txt` · `smoke.log` (sanitized) · `NOTES.md`.
Logs are sanitized (home-folder paths → `<home>`, `/private/tmp/` → `/tmp/`); no home paths remain in evidence.
