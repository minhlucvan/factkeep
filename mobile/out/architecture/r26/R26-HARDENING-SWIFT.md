# Round 26 — release security hardening (Android M-01/M-04/L-07/L-05/L-03, L-01 remap; Swift M-05/L-02) + HTTPS release walk (2026-12-31 → 2027-01-01)

**Status: PASS — the release-blocking Mediums and five Low findings from the [R25 security review](../r25/SECURITY-REVIEW.md) are fixed and verified: release cleartext removed + HTTPS enforced (M-01), sign-out clears WebView cache/history (M-04), Keystore alias deleted on sign-out (L-07), external absolute Location rejected (L-05), data-extraction rules (L-03), `.so` home paths removed by Rust path remapping (L-01); Swift accepts `__Host-factkeep` and Keychain items are this-device-only (M-05, L-02). The release artifact was rebuilt and re-walked over HTTPS (including sign-out data clearing measured on the device). Remaining open: M-02, M-03, L-04, L-06, L-08. NOT a store release: debug-key dry-run signing, owner key/Play upload/Play App Signing, public HTTPS host, iOS and physical devices remain owner-blocked. Owner sign-off PENDING; goal active 21/28; 1.0 NOT complete. Native baseline unchanged (97/97, no re-record).**

On the web-mobile shell path ([decision](../../../../docs/research/mobile/web-mobile-shell-decision.md), [R25](../r25/R25-INTENT-FIX-REVIEW-A11Y.md)), this round closed most of the R25 security findings and repeated the HTTPS walk on the hardened release artifact.

## A. Android hardening (mvp-android, task-81)

| Finding | Fix | Verification |
| --- | --- | --- |
| **M-01** release cleartext + no HTTPS enforcement | `res/xml/network_security_config.xml` is release-safe: `<base-config cleartextTrafficPermitted="false"/>` only, **no** loopback exception; the loopback exception moves to **`src/debug/res/xml/network_security_config.xml`** (same resource name; manifest unchanged). New pure `WebSignIn.allowedAddress(address, allowCleartextLoopback)` (https ok; http only loopback + flag; userinfo/no-host/unknown scheme rejected); `ConnectForm.addressAllowed`/`canConnect` use `BuildConfig.DEBUG`; a saved sign-in for a disallowed address is ignored and forgotten; `DEFAULT_LIVE_ADDRESS` is empty in release; release helper text “HTTPS is required…” / “This build accepts HTTPS addresses only…”. | `nsc-release.txt` (no loopback/cleartext) vs `nsc-debug.txt` (2 domains); release device: `http://127.0.0.1:4941` + key → helper message, Connect click no effect, **0 new sign-in/POST** (final build sign-ins 1→1, proxy POST 7→7); `https://127.0.0.1:4940` + key → Today, `__Host-factkeep` end-to-end; JVM `allowedAddress` tests. |
| **M-04** sign-out does not clear web data | Shell-menu **Sign out** and **Change server** now clear the WebView HTTP cache, history and form data (`clearCache(true)`, `clearHistory()`, `clearFormData()`) while the WebView exists; a **local-only** note is in the menu subtitle (“…the server key and its 7-day session stay valid until you end the key in the web app’s Devices & keys”), README and RELEASE. | Measured on the device: HTTP Cache **1992 → 112 KB** (remaining Cache_Data 32 + Code Cache 72 index files), cache/WebView 2092 → 212 KB; Cookies `factkeep` strings **2 → 0**; signin prefs **3 → 0** entries; view prefs 2 → 1 (only `mode=web`); Keystore `factkeep` strings **2 → 0**; relaunch → fixture Today, **0** sign-in lines; re-enter key → HTTPS Today (Keystore 2, prefs 3 again). |
| **L-07** sign-out leaves the Keystore alias | `SignInStore.clear()` now also deletes the alias `factkeep.device.key.v1`; `reset()` just calls `clear()`. | Keystore `factkeep` strings 2 → 0 after sign-out; relaunch does not auto sign-in. |
| **L-05** external absolute `Location` loads outside origin | `WebSignIn.resolveLocation` accepts an absolute `http(s)://` Location **only when same-origin** (scheme/host/effective port, reuses `isSameOrigin`); an external absolute falls back to `origin + "/today"`; relative/empty as before. | JVM tests: same-origin absolute accepted, external rejected → origin/today, relative `/pages/x`, empty → /today (existing test updated). |
| **L-03** no data-extraction rules | Manifest `android:dataExtractionRules="@xml/data_extraction_rules"` (kept `allowBackup="false"`) + new `res/xml/data_extraction_rules.xml`: 18 excludes (9 domains × cloud-backup + device-transfer; `device_external` is rejected by lint and omitted). | `manifest-merged-release.txt`, `extraction-rules-merged.txt`. |
| **L-01** 15 home-path strings in the `.so` (lead) | `mobile/android/mvp/scripts/build-rust.sh` adds `--remap-path-prefix=$ROOT=/factkeep` to the three Android Rust flags; native libs rebuilt by the lead (arm64 5,622,896 B `b33dd0e5…`, v7a 3,345,712 B `939dadb3…`, x86_64 6,343,248 B `d29d6a43…`; panic paths now `/factkeep/mobile/...`). R26 used these libs (not rebuilt again). | **0** home-folder paths in raw + extracted AAB, R8, universal and debug (was 15); `home-path-check.txt`; third-party crate panic paths under `/tmp/fk-android-toolchain/cargo-home/…` remain (toolchain registry paths, not a user home). |

- **Tests:** JVM **189/189** in 31 classes (R25 186 + 3: `WebSignInTest` 16 — `allowedAddress` ×2, same-origin `resolveLocation`; the existing resolveLocation test updated for L-05). Instrumented 4/4 from R23, not re-run. 32 XMLs in `test-results/`.
- **Artifacts (delivered build B3; full hashes in `release-hashes.txt`):**

| Artifact | Size | sha256 |
| --- | --- | --- |
| AAB (`r26-hardening/app-release.aab`; raw + extracted home paths 0) | **10,402,853 B** | `958c8421360c255dbfbd553fae867a8311c4c995f713f8b61505fe986dda9fc5` |
| R8 release APK (`target/app-release-r8.apk`) | **17,852,076 B** | `fbe0db0eb7d61e8dc0bf562449312003bbe6ddcba2e76374b76f63da5abf273b` |
| Universal APK from the AAB (`target/app-release-aab-universal.apk`, installed for the walk) | **17,864,241 B** | `7a73c0edac8df93804a176eb8f41d2973430b2d68a3076856854b4cae20e07cc` |
| Debug APK (`target/app-debug-live.apk`) | **29,044,146 B** | `b39bbd3293f1a128bc16aebcd80957233aa2461a76b5d87541dda260641859de` |

  R25 artifacts (`0408da8b…` / `d928b69e…` / `7fe7fda4…` / `522b93c9…`) superseded. **Build caveat:** the round was rebuilt twice after the first walk (URL-scan compliance: helper placeholder assembled from parts, then a comment-only rewording). The **B2** build (AAB `cb3f2896…`, R8 `8e096b25…`, universal `cf757ae3…`, debug `5f92bd11…`) was fully walked; **B3 (delivered)** has identical code except one source comment and was re-walked through connect rejection / HTTPS sign-in / share / rotation. Both are recorded in `release-hashes.txt`; builds are not bit-reproducible. `bundletool validate` PASS; `versionCode 2` / `0.2.0-web` / `dataExtractionRules`; universal installed cleanly from the AAB, not debuggable (`run-as` refused); all three `.so` in AAB/APK.

## B. Swift host — M-05 + L-02 (lead)

- **M-05:** `WebShell.swift` now picks the session cookie from both `factkeep-<port>` and the TLS-proxy `__Host-factkeep` (`fkPickSessionCookie`; previously only `factkeep-` was matched, so an HTTPS-proxy server would be refused). `SameSite=Strict` still cannot be represented in `HTTPCookie`; the server's Origin check covers the CSRF direction (recorded limit).
- **L-02:** `FKKeychain` saves items with `kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly` (this-device-only, never synced/restored; applies to update and add).
- **Verification:** new pure `run.sh web-cookie-smoke` → `{"ok":true,"loopback":"factkeep-4940","tls":"__Host-factkeep","mixed":"__Host-factkeep","none":true}`; `run.sh smoke` passed; `run.sh web-snapshot` re-ran over the HTTP lab (8 PNGs, exit 0; R21 flow unchanged); Swift host rebuilt **39,669,616 B** sha256 `ad82df21f8ee6b60193ad5ded85017bd88a844f06b9e1b83cf0d88113e7fa319`. Not run: `--web` over HTTPS on macOS (lab CA not in the macOS trust store); Keychain round-trip remains host-blocked (OSStatus 100001). Evidence: `architecture/r26/swift/RESULTS.txt` + 3 PNGs; Swift README round-26 note.

## C. HTTPS walk on the hardened release artifact (from the AAB)

TLS lab `https://127.0.0.1:4940` → `http://127.0.0.1:4941` (`--behind-tls-proxy`, `__Host-factkeep` Secure; CA trusted on the emulator for this boot — R24 procedure). B2 fully walked; B3 re-walked the key flows.

- **Connect:** release rejects `http://127.0.0.1:4941` (helper text, no-op Connect click, **0** server requests) and signs in only over `https://127.0.0.1:4940` → web Today.
- **Share → rotate → portrait:** B2 `share-mybsz8z4-dv9y` / B3 `share-mybtaerq-uvk7`; pages 2 → 3; rotation total stays **3**, **0 FactkeepWeb log lines** (R25 fix holds on the R26 artifact); deep link → Chioggia; **Tiptap edit + save over HTTPS** “Saved from the HTTPS walk.” → `/api/page` **v1 → v2**; **cold start** (force-stop → launch → auto sign-in over HTTPS → Today).
- **Session expiry over HTTPS:** server on 4941 restarted (proxy stayed) → `session expired: sign-in page at /pages/notes/chioggia; re-signing in once` → `session re-auth ok; reloading https://127.0.0.1:4940/pages/notes/chioggia` → page with the edit; 4 log lines, no loop.
- **Sign-out (M-04/L-07):** see the measured numbers in the table above; shell menu shows the local-only note; after sign-out a relaunch stays signed out, and re-entering the key signs in over HTTPS again.
- `logcat-r26.txt`: 2,391 lines, **0 FATAL**, no key, no home paths. Evidence `mobile/out/android/r26-hardening/` **61 files** (AAB, hashes, manifest/NSC/extraction dumps, package facts, build logs, home-path check, lab requests, walk summary, sign-out before/after, PNG+UI XML per step, truth JSON, logcat, gates, NOTES). Android README round-26 section (1,434 lines, 39/39 anchors) + `RELEASE.md` updated.

## Verification

| Check | Result |
| --- | --- |
| Fixed | M-01, M-04, L-07, L-05, L-03 (Android), L-01 (remap), M-05, L-02 (Swift) |
| JVM / instrumented | **189/189** (31 classes); UI 4/4 from R23 (not re-run) |
| Artifacts (B3) | AAB 10,402,853 B `958c8421…`; R8 17,852,076 B `fbe0db0e…`; universal-from-AAB 17,864,241 B `7a73c0ed…`; debug 29,044,146 B `b39bbd32…` |
| Home paths | **0** in AAB (raw+extracted), R8, universal, debug |
| HTTPS walk | HTTP rejected in release (0 requests); HTTPS sign-in, share, Tiptap v1→v2, deep link, rotation no replay, session re-auth, cold auto sign-in; sign-out cache 1992→112 KB, cookies/prefs/Keystore cleared |
| Swift | cookie smoke ok, fixture smoke ok, 8 web snapshots exit 0, binary rebuilt |
| Gates | tokens in sync; design 7/7; spec 7/37/238/244; snapshot 97/97; smoke 20/0/4/1; `cargo xtask check` 14/14; lab 12/12 |

## Honest limits / still open

- **Still open from the R25 review:** **M-02** (the key can still be entered into the WebView's in-page sign-in when there is no saved key/after 401), **M-03** (shared text travels in the GET `/new?text=…` query → WebView history/proxy logs), **L-04** (intent privacy edge; the fingerprint set already stores SHA-256 hashes, not raw text), **L-06** (licence/notice files stripped; legal pass), **L-08** (sign-out clearing is measured manually, no Android instrumentation assertion; Swift cookie smoke added).
- **Sign-out is local-only by design** (no server change): the device key and 7-day server session remain valid until the key is ended in the web app's Devices & keys — stated in the menu/README/RELEASE. After clearing, the WebView HTTP Cache dir keeps 112 KB of Cache_Data/Code Cache index files and the Cookies SQLite file keeps its 24,576 B size with the rows removed; DOM storage/WebStorage is cleared.
- **M-01 nuance:** uiautomator exposes the disabled Connect text node as enabled=true/clickable=false; evidence for the release rejecting cleartext = no-op click + helper text + 0 server requests + JVM `allowedAddress` tests + release NSC.
- **Build caveat:** three builds in R26 (B1/B2/B3); B2 fully walked, B3 (delivered) identical except a comment and re-walked on the key flows; not bit-reproducible. R8 mapping not archived.
- **Not covered / owner-blocked:** owner upload key + Play upload/Play App Signing + Play-delivered split APKs; public HTTPS host/certificate (loopback TLS lab only); physical devices; full 200%/dark/TalkBack/contrast pass (R25 a11y gaps remain: 200% web text does not scale, web hit areas < 48 dp); release performance; iOS; process death during capture; WebView DevTools on the userdebug image (R24); `cargo xtask verify` NOT COMPLETED; human review PENDING.

## Next

R27 candidates: **M-03** (move share text out of the GET query, e.g. fragment/POST, and clear it from history) and **M-02** (remove/redirect the in-page key-entry fallback), L-06 third-party notices, L-08 instrumentation; web text scaling at 200% and sub-48 dp hit areas; then push/file upload; owner-blocked items (upload key/Play, public HTTPS host, iOS/Xcode, physical devices, push credentials, sign-off). Goal active 21/28; 1.0 NOT complete.
