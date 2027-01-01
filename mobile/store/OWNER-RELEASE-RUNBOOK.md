# Owner release runbook — from the R28 build to a signed 1.0.0 submission

**For the owner / release owner. Draft for the owner's use; this is the practical order of work that turns the verified R28 tree into a store submission.** Every “not met” row in the [owner hand-off](../../docs/research/mobile/owner-signoff-package.md) (Hand-off C) is covered below. Nothing here has been done in the session: the accounts, keys, host, devices and legal sign-off are the owner's. Companion documents: [RELEASE.md](../android/mvp/RELEASE.md) (Android release detail), [STORE-LISTING-DRAFT.md](STORE-LISTING-DRAFT.md), [PLAY-DATA-SAFETY-DRAFT.md](PLAY-DATA-SAFETY-DRAFT.md), [PRIVACY-POLICY-DRAFT.md](PRIVACY-POLICY-DRAFT.md), [RELEASE-NOTES-0.2.0-web.md](RELEASE-NOTES-0.2.0-web.md), [THIRD_PARTY_NOTICES.md](../android/mvp/THIRD_PARTY_NOTICES.md), [owner hand-off](../../docs/research/mobile/owner-signoff-package.md).

## 0. Before you start — accounts, host, devices, time

- [ ] Apple Developer Program + App Store Connect + a Mac with Xcode (for iOS) — or a recorded iOS deferral/waiver.
- [ ] Google Play Console account + Play App Signing; note that new personal accounts need a closed test with 12 testers for 14 days.
- [ ] A public domain + HTTPS certificate for the staging and production Factkeep server; a **demo workspace + reviewer key** for store review.
- [ ] Physical Android phone + iPhone (walking, TalkBack/VoiceOver, 200%, perf).
- [ ] Counsel for the notices/privacy/Data safety pass; the release owner + native reviewer named (bar A).

## 1. Verify the tree on a normal host (not the sandboxed build session)

The R30 attempt on this machine got through `fmt`, `clippy -D warnings`, the 14 repository checks, the web app compare and `openspec validate` (64/64); the workspace tests then failed only on 50 root-project macOS agent-runner tests because the session sandbox refuses `/bin/ps`, `/usr/bin/sandbox-exec` and `openpty` ([VERIFY-NOTES](../out/architecture/r30/VERIFY-NOTES.md)). On a normal macOS host (or GitHub's `macos-latest`) those should run:

```bash
# from the repo root, on an unsandboxed host
CARGO_HOME=${CARGO_HOME:-$HOME/.cargo} cargo xtask verify
# expect: format, lint, checks (14), web app compare, tests (cargo test --workspace), specs (openspec validate --all --strict) -> "verify passed"
```

- [ ] Paste the printed output into the sign-off record (Hand-off H / E). If any test fails, do not release until triaged.

## 2. Migrate signing to the owner's upload key (Android)

```bash
# 1. Create the upload key once, outside the repo (never commit it):
keytool -genkeypair -v -keystore ~/secure/factkeep-upload.jks -alias factkeep-upload -keyalg RSA -keysize 4096 -validity 10000
# 2. Point the build at it — either env vars (CI-friendly) …
#    FACTKEEP_ANDROID_KEYSTORE_FILE=/abs/path/factkeep-upload.jks
#    FACTKEEP_ANDROID_KEYSTORE_PASSWORD=…  FACTKEEP_ANDROID_KEY_ALIAS=factkeep-upload  FACTKEEP_ANDROID_KEY_PASSWORD=…
# … or an untracked mobile/android/mvp/keystore.properties:
#    storeFile=/abs/path/factkeep-upload.jks   (relative paths resolve against mobile/android/mvp/)
#    storePassword=…  keyAlias=factkeep-upload  keyPassword=…
# 3. Build and check which key signed it:
cd mobile/android/mvp
./gradlew :app:signingReport --no-daemon
./gradlew :app:bundleRelease :app:assembleRelease --no-daemon --console=plain -Pkotlin.compiler.execution.strategy=in-process
jarsigner -verify -verbose -certs app/build/outputs/bundle/release/app-release.aab | tail -5   # owner cert, not "Android Debug"
```

- The build prints a loud **debug-key fallback** banner when no owner key is configured — **never upload that AAB**.
- Bump `versionCode` / `versionName` to the release version (owner decides; `1.0.0`) in `app/build.gradle.kts`; see [RELEASE.md](../android/mvp/RELEASE.md) §Versioning.
- Archive the outputs: AAB (`app/build/outputs/bundle/release/app-release.aab`), R8 mapping (`app/build/outputs/mapping/release/mapping.txt`) and their sha256 in `mobile/out/android/` (or the owner's release vault). Keep them out of the public repo.
- [ ] Signed AAB + mapping archived; `jarsigner` shows the owner certificate; `bundletool validate` PASS.

## 3. Google Play submission

1. Create the app (`dev.factkeep.mobile.mvp`), upload the **signed AAB** to closed testing (internal track first for a smoke install, then closed with 12 testers / 14 days for new personal accounts).
2. Fill the store listing from [STORE-LISTING-DRAFT.md](STORE-LISTING-DRAFT.md): name, short/full description, category, contact; upload 8 phone screenshots + feature graphic + icon (from the signed build on devices; owner design assets).
3. Privacy policy: fill the placeholders in [PRIVACY-POLICY-DRAFT.md](PRIVACY-POLICY-DRAFT.md), host at a public HTTPS URL, put the URL in Play Console.
4. **Data safety** from [PLAY-DATA-SAFETY-DRAFT.md](PLAY-DATA-SAFETY-DRAFT.md) — the self-hosted-server “collection” question is the one legal decision; encryption in transit = yes; deletion via server operator + local sign-out; no ads/analytics/crash SDK.
5. Content rating questionnaire (no violence/sex/etc.; workspace tool; owner confirms audience).
6. **App access** (review): give the reviewer the demo HTTPS server URL + demo person key + steps: Settings → enter `https://…` + key → Connect; Today → “Look at it”; open a page and edit; share text from another app; `factkeep://pages/notes/chioggia`. Without this, review cannot use the app.
7. Review notes for the WebView-policy / minimum-functionality question: the app is a native shell for the customer's own Factkeep server; it includes native sign-in, Keystore key storage, share target, deep links and the shell menu; the reviewer demo is required (see [RELEASE.md](../android/mvp/RELEASE.md) §Store submission checklist).
8. Upload the R8 mapping (App bundle explorer → deobfuscation) after the first release.
9. Roll out: internal → closed → production staged rollout; agree a halt/rollback rule with the release owner.

- [ ] Play listing/Data safety/content rating/app access complete; closed test running; R8 mapping to be uploaded.

## 4. Host the HTTPS server (staging → production) and add push if in 1.0

- Deploy a Factkeep server on a public host with a **valid certificate**; run it behind a TLS proxy with the existing server flag:

```bash
# on the server host (TLS terminates at your proxy — Caddy/nginx/etc.); the proxy must pass Host.
factkeep server run /data/team-copy --listen 127.0.0.1:4600 --behind-tls-proxy
curl -sS https://factkeep.example/healthz      # {"ok":true,"protocol":1}
```

  `--behind-tls-proxy` makes the origin check expect `https://<host>` and sets the `__Host-factkeep` Secure cookie (the R24/R26/R27 HTTPS loopback lab used the same flag behind a local proxy; see [live README](../live/README.md) §HTTPS loopback lab). Loopback HTTP is only for lab/debug builds.
- Create a workspace + person keys for the team, and a **demo workspace + reviewer key** for the store review.
- Privacy-policy page (owner-hosted) and support contact live on your infrastructure.
- **Push (optional 1.0):** not built. If you want it: FCM (Android: add Firebase messaging + `google-services.json`) / APNs (iOS), server-side device-token registration, opt-out, revocation and content-free payloads — an owner-funded piece of work; otherwise record a waiver (Hand-off E/F).
- [ ] HTTPS staging + production reachable; `healthz` ok; demo server + key created; cookie is `__Host-factkeep; Secure`; privacy policy hosted; push decided.

## 5. iOS (when Xcode + Apple account exist) — or record deferral

- The Swift `--web` WKWebView shell exists on the macOS host only (R21/R26); it accepts the TLS `__Host-factkeep` and loopback `factkeep-<port>` cookies (R26) but has not been built for iOS. Build it for iOS with Xcode, wire the Keychain item (accessibility class already set), sign, TestFlight; or record an iOS deferral/waiver in Hand-off E.
- Apple **Guideline 4.2** review: prepare the native-value statement (native sign-in/Keychain/deep links/share) or seek a waiver; record the decision.
- [ ] iOS build/TestFlight or recorded deferral.

## 6. Physical-device walk & quality evidence (Android + iPhone)

Install the **Play-delivered / signed** build on real devices and record screenshots + notes (the emulator walks in R24–R28 are the reference):

1. First run → Settings → enter `https://…` + key → Connect → Today; relaunch → Keystore auto sign-in.
2. Open a page → Tiptap edit → save (server truth v1→v2); reload; rotate.
3. Share text from another app → capture page opens; `factkeep://pages/notes/chioggia` deep link.
4. Session expiry (restart server) → one automatic re-sign-in → intended page; refused stored key → native Connect notice (no in-page key form).
5. Sign out on this device → local data cleared, relaunch stays signed out; the server key/session remain until ended in Devices & keys (local-only sign-out).
6. Dark mode, rotation, 200% font (web text scales), IME while editing.
7. **TalkBack / VoiceOver** walk of the core flows, focus order, touch targets (the web hit areas under 48 dp are a known web-CSS item — see §7), rendered contrast; TalkBack was not installed on the test image, so this is the first real screen-reader evidence.
8. Performance on the device (cold/warm start, Today open, memory, scroll), ≥ 10 runs; compare with the emulator numbers (R25: cold 342 ms, first viewport ~1.0 s, PSS 84–86 MB — emulator + SwiftShader, not a device claim).
9. Record: device model/OS, build sha, screenshots, server truth, logcat 0 FATAL, notes — and any P1.

- [ ] Physical device walks done on both platforms; a11y/perf evidence recorded; no unwaived P1.

## 7. Known items you may want to fix or waive before shipping

- **Contrast (web CSS):** two below-AA placeholders — **C-1** `#title::placeholder` uses `--line` → **1.25:1 / 1.37:1** (suggested `var(--soft)` 5.30/6.19); **C-2** the Tiptap empty-editor placeholder `.tiptap .is-empty::before` uses `--soft` at `opacity:.75` → **3.18:1 / 4.05:1** (remove the opacity or darken) — [R31 contrast audit](../out/android/r31-web-contrast/CONTRAST-AUDIT.md). 20 pairs: 18 pass AA, 2 below; 7 opacity-state selectors unassessed; computed-from-CSS only — not a rendered-text or human audit.
- **Touch targets:** 15/15 clickable web Today elements were under 48 dp in one dimension (R25) — shared web CSS; fix or waive.
- **TalkBack/contrast on real devices** (above).
- **Legal:** notices (in-app dialog + [THIRD_PARTY_NOTICES.md](../android/mvp/THIRD_PARTY_NOTICES.md); JNA election, MPL-2.0 source-offer wording, Play notice link, full SBOM), privacy policy, Data safety.
- **Security residuals to accept or fix** ([R25 review](../out/architecture/r25/SECURITY-REVIEW.md) §9): L-04 (hashed intent fingerprints; fragment in WebView URL/history in memory only), L-08 (sign-out cache clearing measured manually; instrumented 12/12 cover pure rules), builds not bit-reproducible, userdebug DevTools (production user build to verify), no pinning (system trust), no crash reporting (privacy decision).
- **CI:** enable `.github/workflows/mobile.yml` on GitHub and record the first run; local-equivalent evidence is in the round records.

## 8. Sign-off and close-out

1. Fill the **Hand-off E checklist** in the [owner hand-off](../../docs/research/mobile/owner-signoff-package.md) (name/date against each line), including the accepted residuals/waivers in Hand-off F.
2. Confirm the final version, tag `1.0.0`, release notes ([RELEASE-NOTES-0.2.0-web.md](RELEASE-NOTES-0.2.0-web.md) updated), listing text, screenshots.
3. Paste the `cargo xtask verify` output, Play/Apple submission IDs, physical-device evidence links, and the demo server/key handover note.
4. The goal can then be called complete by the owner — **not before**: the session's own evidence is emulator-only, debug-key signed, loopback-HTTPS, and has no store or human sign-off.

## Quick map of what the owner still has to do (from Hand-off C)

| Bar | Still to do |
| --- | --- |
| A scope & owner | name release owner + native reviewer; sign scope/waivers |
| B builds & stores | owner key + signed AAB; Play upload/App Signing/closed testing/listing/screenshots; iOS build or waiver |
| C transport & security | public HTTPS host/cert; Keychain round-trip; production user-build DevTools check; legal pass |
| D functional & device | physical-device walks; push decision (not built) |
| E accessibility | TalkBack/VoiceOver walk; contrast/touch-target fixes or waivers |
| F performance | device (≥ 10 runs), typing latency, baseline profiles; R25 numbers are emulator-only |
| G release ops | CI on GitHub; crash-reporting decision; support contact; rollback plan; compatibility matrix; R8 mapping upload; 1.0.0 version/tag |
| H docs & sign-off | `cargo xtask verify` on a normal host; owner sign-off recorded |
