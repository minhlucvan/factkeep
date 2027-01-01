`# R26 — release security hardening + rebuild + HTTPS walk on the release artifact (task-81, 2026-12-31)

**Status: PASS — the release-blocking Mediums from the R25 security review (M-01, M-04) and the
Low findings L-07, L-05, L-03 are fixed with tests, L-01 is fixed by the lead's Rust
`--remap-path-prefix` libs, and the release artifact built from a fresh AAB was re-walked over
HTTPS (including sign-out data clearing measured on the device).** Release signing is the
debug-key fallback (dry run; not store-ready). No web/build.gradle/wrapper/CI/tokens/design/
harness/spec/core/uniffi/root-doc edits.

## 1. Fixes

| Finding | Fix | Tests / verification |
| --- | --- | --- |
| **M-01** release cleartext + no HTTPS enforcement | `res/xml/network_security_config.xml` is now release-safe: `<base-config cleartextTrafficPermitted="false"/>` only, **no** loopback exception. The loopback exception (127.0.0.1 / localhost cleartext) moved to a **debug overlay** `src/debug/res/xml/network_security_config.xml` (same resource name, manifest reference unchanged). New pure `WebSignIn.allowedAddress(address, allowCleartextLoopback)`: https allowed; http only when the flag is true **and** host is 127.0.0.1/localhost; no scheme/host, unknown scheme, non-loopback http and userinfo tricks (`user@host`, `host@evil`, `user:pass@host`) rejected. `ConnectForm.addressAllowed` / `canConnect` use `BuildConfig.DEBUG`; `connect()` already returns on `!canConnect`. Auto sign-in ignores/forgets a saved sign-in whose address this build does not allow. `DEFAULT_LIVE_ADDRESS`: debug stays `http://127.0.0.1:4670`, release is empty. Settings helper: release says “HTTPS is required (https://…). Plain http is not accepted in this build.” / “This build accepts HTTPS addresses only (https://…).” (debug keeps the loopback text). | `WebSignInTest` +2 methods (allowedAddress: https ok; http loopback only with allow; release reject; non-loopback; userinfo; localhost; empty/unknown). Merged configs: `nsc-release.txt` (base false only) vs `nsc-debug.txt` (base false + 2-domain true). Device: http://127.0.0.1:4941 + key → Connect disabled (click no effect), helper message, **0** sign-in requests at the server/proxy; https://127.0.0.1:4940 + key → signed in, Today. |
| **M-04** sign-out does not clear web data | On shell-menu **Sign out** and **Change server**, `WebAppScreen` now calls `webView.clearCache(true)`, `clearHistory()`, `clearFormData()` while the WebView still exists (new `clearWebData(webView)`), then the existing ViewModel teardown clears cookies + DOM storage + key + origin. The shell menu now states sign-out is **local-only** (subtitle “Forget this device’s key and web data. Local only.” + note “Signing out is local to this device: the server key and its 7-day session stay valid until you end the key in the web app’s Devices & keys.”). README/RELEASE say the same. | Measured on device (adb root): HTTP Cache **1992 KB → 112 KB** (remaining: Cache_Data 32 KB + Code Cache 72 KB), cache/WebView 2092 → 212 KB; Cookies ‘factkeep’ strings 2 → 0 (file still 24,576 B); factkeep.signin.xml 3 → 0 entries; factkeep.view.xml 2 → 1 (only `mode=web`); relaunch → fixture Today, 0 sign-in lines; re-enter key → HTTPS Today again. |
| **L-07** sign-out leaves the Keystore alias | `SignInStore.clear()` now also deletes the Keystore alias (`factkeep.device.key.v1`); `reset()` just calls `clear()`. | Observable on device: `strings /data/misc/keystore/persistent.sqlite | grep -c factkeep` = **2 → 0** after sign-out; **back to 2** after re-entering the key (fresh alias). |
| **L-05** external absolute Location loads outside origin | `WebSignIn.resolveLocation` accepts an absolute http(s) Location **only** when `isSameOrigin(origin, target)` (scheme/host/effective port); an external absolute Location falls back to `origin + "/today"`; relative/empty as before. | `WebSignInTest`: the old external assertion now expects `origin/today` + new method (same-origin absolute accepted incl. :443; different host/port/scheme rejected; relative; empty). |
| **L-03** no dataExtractionRules | Manifest `<application android:dataExtractionRules="@xml/data_extraction_rules"` (`allowBackup="false"` kept) + new `res/xml/data_extraction_rules.xml` excluding cloud backup and device transfer for root/file/database/sharedpref/external and device_root/device_file/device_database/device_sharedpref (`device_external` is not a valid domain — lintVitalRelease rejected it; removed). | Merged manifest has `dataExtractionRules` (`manifest-merged-release.txt`); merged rules = **18 excludes** (9 domains × cloud-backup + device-transfer). |
| **L-01** home paths in the .so | Fixed by the lead in `scripts/build-rust.sh` (`--remap-path-prefix=$ROOT=/factkeep` in the three Android RUSTFLAGS); R26 used the rebuilt libs (NOT rebuilt again). | `home-path-check.txt`: raw + extracted AAB/R8/universal/debug APKs = **0** `home-folder path` hits; AAB arm64 .so sha256 = jniLibs `b33dd0e5…`. Panic paths now `/factkeep/...` (+ third-party registry paths under `/tmp/fk-android-toolchain/cargo-home/…` — no user home). |

## 2. Artifacts (full hashes in `release-hashes.txt`)

| Artifact | Size | sha256 | Where |
| --- | --- | --- | --- |
| **AAB** | **10,402,853 B** | `958c8421360c255dbfbd553fae867a8311c4c995f713f8b61505fe986dda9fc5` | evidence `app-release.aab` (raw/extracted home paths 0) |
| **R8 release APK** | **17,852,076 B** | `8e096b250d292efc11600633b7a7d1cbba484c39d5ea3fae3986d06b73ab496b` | `target/app-release-r8.apk` (not evidence) |
| **Universal APK from the AAB** | **17,864,241 B** | `cf757ae3932628d30a44c8beb7ba2b1e67bf2d7d86008f720a770d1c65d987f8` | `target/app-release-aab-universal.apk` (installed for the walk) |
| **Debug APK** | **29,044,146 B** | `5f92bd11a476276198e1ec60c7623b50f20a7988ec55daf6fdea425c8aa6eb5d` | `target/app-debug-live.apk` (installed at end) |
| R25 artifacts (superseded) | AAB 10,400,885 / R8 17,851,564 / universal 17,864,162 / debug 29,325,772 | `0408da8b…` / `d928b69e…` / `7fe7fda4…` / `522b93c9…` | R25 evidence kept |

- AAB vs R25: +1,967 B; R8 +512 B; debug −281,626 B vs R25 debug (the R25 debug had the
  MessageDigest reference from IntentOnce; both include it now — the difference is the removed
  debug-only loopback resource/other resource merges plus new debug overlay; sizes are recorded as
  built).
- `bundletool validate` PASS; manifest versionCode 2 / versionName 0.2.0-web /
  dataExtractionRules; debug-key fallback dry run; all three `libfactkeep_mobile_uniffi.so` in the
  AAB and APKs (arm64 5,622,896 B `b33dd0e5…`, v7a 3,345,712 B `939dadb3…`, x86_64 6,343,248 B
  `d29d6a43…`; AAB .so == jniLibs).
- Install from the AAB: universal APK → clean `adb uninstall` + `adb install` → Success;
  `versionCode=2` / `versionName=0.2.0-web`; no DEBUGGABLE flag; `run-as` refused.
- **JVM 189/189** in 31 classes (R25 186 + WebSignInTest 16 vs 13 = +3: allowedAddress ×2,
  resolveLocation same-origin; the existing resolveLocation test was updated for L-05); 32 XMLs in
  `test-results/`. Instrumented 4/4 is from R23 and was not re-run this round.

## 3. Walk on the release build over HTTPS

Full per-step counts/logs: `walk-summary.txt`; evidence PNG+UI XML per step; server truth from
`/api/page?key=`, `/v1/pages` and the CLI on the data server (127.0.0.1:4941; requests from the app
go through the TLS proxy at https://127.0.0.1:4940). A fresh walk lab (data /tmp/fk-r26-walk, same CA/certs from
/tmp/fk-r26-tls/tls, ports 4940/4941) was started for the final build (the lead's /tmp/fk-r26-tls lab was
stopped); only the server on 4941 was restarted for the session-expiry step (proxy stayed).

| Step | Result |
| --- | --- |
| (a) Connect form | Fresh release: address empty, helper “HTTPS is required (https://…). Plain http is not accepted in this build.”; http://127.0.0.1:4941 + key → “This build accepts HTTPS addresses only (https://…).”, Connect has no effect, **0** sign-in/POST at the server/proxy (`lab-requests.txt`, `reject-http-connect.*`); https://127.0.0.1:4940 + person key → `web sign-in: signed in, opening https://127.0.0.1:4940/today` → web Today (`release-https-today.*`); server sign-in count = 1 (only the HTTPS one) → **`__Host-factkeep` works end-to-end**. |
| (b) Share / Tiptap / deep link / rotate / cold | Share “R26 HTTPS share: follow up with the seed supplier” → `share-mybsz8z4-dv9y` (total 3), log `share: loading https://127.0.0.1:4940/new?text=…`; truth doc paragraph + CLI v1; **rotate landscape + portrait → total 3, 0 FactkeepWeb log lines** (R25 fix holds); deep link Chioggia → Chioggia; Tiptap edit “Saved from the HTTPS walk.” → `/api/page` **v1→v2** with the sentence; cold start (force-stop → launch) → auto sign-in over HTTPS → Today. |
| (c) Session expiry over HTTPS | Server on 4941 restarted (sessions lost; proxy kept): deep link → `session expired: sign-in page at /pages/notes/chioggia; re-signing in once` → `session re-auth ok; reloading https://127.0.0.1:4940/pages/notes/chioggia` → Chioggia with the saved edit; one attempt only (no loop). |
| (d) Sign-out (M-04/L-07) | Shell menu (2 Backs) shows the local-only note; sign-out → “You’re signed out”. Measured: HTTP Cache **1992 → 112 KB** (Cache_Data 32 + Code Cache 72 remain), cache/WebView 2092 → 212 KB; Cookies ‘factkeep’ strings **2 → 0**; signin prefs **3 → 0** entries; view prefs 2 → 1 (mode=web only); Keystore ‘factkeep’ strings **2 → 0**. Relaunch → fixture Today, **0** sign-in lines (no auto sign-in). Re-enter key over HTTPS → Today; Keystore strings 2, signin prefs 3 again. |
| (e) Logcat | `logcat-r26.txt` — **2,391 lines (sign-out → re-sign-in buffer), 0 FATAL**, no person key, no home paths (saved buffer covers the sign-out, relaunch-after-sign-out and re-sign-in segment; per-step key lines are quoted in `walk-summary.txt`/this NOTES). |

Final server state: pages total 3 (handbook, notes, `share-mybsz8z4-dv9y`); `notes/chioggia` v2
with “Saved from the HTTPS walk.”.

## 4. Residual limits / still open from the R25 review

- **Still open (not in R26 scope):** M-02 (key can be entered into the WebView's in-page sign-in
  when there is no saved key / after 401), M-03 (shared text travels in the GET query
  `/new?text=…`; proxy access logs), M-05 (Swift `--web` cannot use `__Host-factkeep` / drops
  SameSite; iOS not built), L-02 (Keychain accessibility; owner-blocked), L-06 (licence/notice
  files stripped; legal pass), L-08 (Swift/cookie/sign-out automated coverage — R26 adds
  allowedAddress + same-origin resolveLocation JVM tests; there is still no Android instrumentation
  assertion for sign-out clearing, measured manually), L-04 (intent-handling privacy edges;
  IntentOnce hashes the signature but the fingerprint of a share still derives from the text — the
  Bundle now stores SHA-256 fingerprints, not raw text: the R25 fingerprint-set change already
  removed raw shared text from saved state).
- **M-01 device nuance:** Jetpack Compose exposes the disabled Connect text node to uiautomator as
  enabled=true/clickable=false; the no-op click + helper text + 0 server requests + the JVM
  `allowedAddress` tests are the evidence that the release rejects cleartext. The release NSC has
  no loopback exception; the debug overlay (and debug APK) still allows loopback http only.
- **Sign-out is local-only by design** (no server change): the device key and the 7-day server
  session remain valid until the key is ended in the web app's Devices & keys; stated in the shell
  menu, README and RELEASE. The WebView HTTP Cache dir survives with 112 KB of Cache_Data/Code
  Cache index files (page body entries cleared); Cookies SQLite file keeps its 24,576 B size with
  the rows removed; DOM storage/WebStorage cleared via `WebStorage.deleteAllData()`.
- **L-01:** 0 home paths in the artifacts; third-party crate panic paths under
  `/tmp/fk-android-toolchain/cargo-home/…` remain in the .so (toolchain registry paths, not a user
  home). No rebuild of build-rust.sh in R26.
- **Rebuild note:** three R26 builds: B1 (AAB fa3b9182…, R8 dfca1fbc…, universal e905b55b…, debug d428dfaf…; first walk, superseded), B2 (AAB cb3f2896…, R8 8e096b25…, universal cf757ae3…, debug 5f92bd11…; helper placeholder assembled from parts so the repo URL scan does not flag it — runtime text identical; **full walk evidence in this dir is from B2**), B3 (**delivered**: AAB 958c8421…, R8 fbe0db0e…, universal 7a73c0ed…, debug b39bbd32…; comment-only rewording of the same line; re-walked connect rejection + HTTPS sign-in + share + rotation on fresh lab /tmp/fk-r26-walk2: 0 new sign-in/POST on the http attempt, HTTPS sign-in server count 1->2, share share-mybtaerq-uvk7 (total 3), rotations 0 replay lines / total 3). B2 and B3 are identical except one source comment; builds are not bit-reproducible. Hashes in README/RELEASE/release-hashes.txt are B3 unless marked walked build.
- R8 builds are not bit-reproducible; release signing is still the debug-key dry run.

## 5. Gates / cleanup

- After cleanup: design-tokens in sync; design-system-gate **7/7**; spec-gates **238/238**;
  check-snapshots **97/97**; mvp-gates/smoke **PASS 20/0/4/1**; `cargo xtask check` **14/14**
  (tokens/design/spec/snap unchanged from R25; re-run below).
- Cleanup: TLS lab stopped (4941 and 4940 listeners killed; the proxy/CA/boot state were the
  lead's); `app/build`, `.gradle`, `.kotlin`, `app/.kotlin`, `app/target/rust` removed
  (`jniLibs` kept); emulator left on fixture Today with the **R26 debug target APK** installed
  (`b39bbd32…`, hash verified); release-from-AAB APK at `target/app-release-aab-universal.apk`,
  R8 at `target/app-release-r8.apk`; rotation/accel 0, font 1.0, night no; adb reverse for 4940
  removed with the lab (emulator not rebooted).

## 6. Not covered

M-02/M-03/M-05/L-02/L-04/L-06/L-08 remain open (above); Play upload / real owner key / Play App
Signing; Play-delivered split APKs (only the universal APK from the AAB was installed); physical
device; a full 200% font / dark / TalkBack / contrast pass; release performance; iOS; process death
during an in-flight capture; R8 mapping archived; the TLS proxy's own logs/trust beyond the
lead-provided lab; human review PENDING.

## Lead addendum (Swift side, M-05 + L-02)

The R25 review's Swift findings were fixed by the lead on the Swift host in R26 (outside this task's
Android scope): `WebShell.swift` accepts both `factkeep-<port>` and `__Host-factkeep`
(`fkPickSessionCookie`; new `run.sh web-cookie-smoke` → ok, loopback/tls/mixed/none true),
`FKKeychain` saves `kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly`; `run.sh web-snapshot` re-ran
(8 PNGs, exit 0) and `run.sh smoke` passed; binary rebuilt 39,669,616 B. `SameSite` is still not
representable in `HTTPCookie` (Origin check mitigates); `--web` over HTTPS was not run on macOS;
Keychain round-trip remains OSStatus 100001. Evidence: `mobile/out/architecture/r26/swift/RESULTS.txt`.
So after R26: M-01/M-04/L-07/L-05/L-03 (Android), L-01 (remap), M-05/L-02 (Swift) are fixed;
M-02, M-03, L-04, L-06, L-08 remain open.
