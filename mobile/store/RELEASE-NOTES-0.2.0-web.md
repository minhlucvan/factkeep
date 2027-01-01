# Factkeep mobile 0.2.0-web — release notes (DRAFT)

**Build:** Android `dev.factkeep.mobile.mvp`, `versionCode 2`, `versionName 0.2.0-web` · minSdk 26 (Android 8.0+) · target/compile SDK 36 · **debug-key dry-run signed — not store-ready**. Artifact hashes: see [R27 record](../out/architecture/r27/R27-FRAGMENT-NOINPAGE-TEXTZOOM.md) / `mobile/out/android/r27-fragment-noinpage-textzoom/release-hashes.txt` (AAB, R8 APK, universal-from-AAB APK, debug APK). The owner sets the final 1.0.0 version and upload key.

## What this build is

The current Factkeep web app, phone-aware, inside a native Android shell. The native layer supplies sign-in, device-key storage, the session cookie, the shell menu, deep links and the share target; the screens themselves are the web app.

## Highlights

- **Web app in a native shell:** Today, pages, the Tiptap editor, Tasks, Search, Journal, Graph, Members, Trust — the full current web app, loaded only from the server address you enter.
- **Native sign-in + encrypted key:** `POST /sign-in` over HTTPS from native code (the key is never put into the WebView or logs); the person key is stored with Android Keystore (AES-256-GCM, address bound as AAD); sessions renew once automatically on expiry and reopen the intended page.
- **Share to capture:** share plain text from another app → a new page is created from it (title = first non-empty line, one paragraph per line) and opened in the editor.
- **Deep links:** `factkeep://pages/notes/chioggia`, `factkeep://pages?find=chioggia`, `factkeep://today` open the same web page in the shell.
- **Intent-once:** the launch intent is handled once — rotation, state restoration, process death and plain relaunch no longer replay a share or deep link (R25 fix, re-verified on R26/R27).
- **HTTPS-only release:** release builds reject plain-HTTP server addresses and carry no cleartext network exception (loopback HTTP exists only in debug-lab builds); R26 walked the release artifact over TLS (`__Host-factkeep` Secure cookie).
- **Sign-out clears local data:** cookies, web storage, HTTP cache, history, form data, the saved address and the Keystore key (the server key and its 7-day session stay valid until ended in the web app's Devices & keys — sign-out is local-only, stated in the menu).
- **200% text:** the web content follows the system font scale (WebView text zoom; R27) — previously only the system bars scaled.
- **No analytics, ads, or crash SDKs;** `INTERNET` is the only permission; `allowBackup=false` + data-extraction rules.

## Security fixes in this cycle (R25 review → R26/R27)

- Fixed: release cleartext removed + HTTPS enforced (M-01); sign-out clears web cache/history (M-04); Keystore alias deleted on sign-out (L-07); absolute `Location` only same-origin (L-05); `dataExtractionRules` (L-03); `.so` home paths removed (L-01); Swift `__Host-factkeep` cookie + this-device-only Keychain (M-05/L-02); **share text moved out of the URL query into the fragment, cleared from history** (M-03, R27); **no in-page key entry — no saved key/refused/failed session goes to the native Connect form** (M-02, R27).
- Remaining from the review: L-04 (intent privacy edge; fingerprints are SHA-256), L-06 (third-party notices: draft written, in-app bundling pending), L-08 (automated sign-out coverage); see the [R25 security review](../out/architecture/r25/SECURITY-REVIEW.md).

## Verified evidence (emulator, release artifact from the AAB; not physical devices)

- R24: AAB → universal APK install → release walk (Connect → Today, deep link, Tiptap v1→v2, share, session re-auth, shell menu) and the HTTPS/TLS loopback lab walk.
- R25: intent replay fixed (share→rotate 2→3→3→3, 0 replay logs; deep link→navigate→rotate stays; process death); security review (0 High/Critical; 5 Medium, 8 Low, 6 Info); web-shell a11y/perf evidence (cold TotalTime median 342 ms, first web viewport ~0.94–1.20 s, PSS 84.5 MB Today / 85.8 MB editor+IME; dark/rotation/IME work).
- R26: hardening walked over HTTPS — HTTP rejected in release with 0 server requests; HTTPS sign-in + `__Host-factkeep`; Tiptap v1→v2; session re-auth; sign-out cache 1992→112 KB, cookies/prefs/Keystore cleared; 0 home paths; 2,391 logcat lines, 0 FATAL.
- R27: share via `#fragment` (no share text in proxy/server logs; Back → Tasks, no recapture), native Connect fallback for sign-in without a stored key, 200% web text; evidence in `mobile/out/android/r27-fragment-noinpage-textzoom/`.

## Known limits / not in this build

- Needs **your own Factkeep server** reachable over HTTPS and a person key; there is no hosted demo service from the developer.
- No push notifications; no file upload/download; share is plain text only (`ACTION_SEND` `text/plain`; no images/files/multiple); no offline cache; no pull-to-refresh.
- Not built/tested: iOS (no Xcode), physical devices, Play-delivered split APKs, 200%/TalkBack/contrast full pass (TalkBack absent on the test image; web hit areas below 48 dp are still the web app's CSS), release performance on devices, R8 mapping archive.
- On the userdebug emulator the system WebView DevTools socket is exposed even for the release app (release code disables it and the package is not debuggable; a production user build was not tested).
- Sign-out is local-only; server-side key revocation is done in the web app's Devices & keys.
- `cargo xtask verify` is not passed in the session sandbox (R30 attempt: fmt/clippy/14 checks/web app compare/openspec pass; only 50 macOS agent-runner tests needing `ps`/`sandbox-exec`/`openpty` fail — run it on a normal host before release; `mobile/out/architecture/r30/VERIFY-NOTES.md`); builds are not bit-reproducible. See the [owner sign-off package](../../docs/research/mobile/owner-signoff-package.md) for the full gap list and owner-blocked items.

## Install / upgrade

- Store upload: owner upload key + Play App Signing; build `./gradlew :app:bundleRelease`; the debug-key AAB in `mobile/out/` is a dry run and must not be uploaded.
- Manual install for testing: `adb install` the universal APK built from the AAB; enter the server's `https://…` address + person key in Settings → Connect.
- Upgrading from an earlier 0.2.0-web build keeps no data worth migrating (sign in again; the Keystore alias is per-install).

## Support

`[OWNER SUPPORT EMAIL / URL]` · Privacy policy: `[OWNER HOSTED URL]` (draft in this folder) · Third-party notices: [THIRD_PARTY_NOTICES.md](../android/mvp/THIRD_PARTY_NOTICES.md).
