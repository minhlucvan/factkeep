# Store listing — draft (Play Store + App Store notes)

> **Draft.** Fill the owner's name/contact/URLs; capture final screenshots from a store-signed build on physical devices; the listing copy needs the owner's product sign-off.

## App identity

- **Name:** Factkeep `[owner confirm]`
- **Package:** `dev.factkeep.mobile.mvp`; **versionCode 2 / versionName 0.2.0-web** (owner sets the final 1.0.0 version and upload key).
- **Category:** Productivity (primary); `[owner confirm]` tags: work, notes, knowledge base.
- **Requires:** Android 8.0+ (minSdk 26); a **Factkeep server** reachable over HTTPS (the user's own or their organisation's). The app is a companion shell for the current Factkeep web app; it is not usable without a server and a person key.
- **Contact:** `[OWNER EMAIL]`; **Privacy policy:** `[PUBLIC URL]` (draft in this folder).

## Short description (Play, ≤ 80 chars)

“Your Factkeep workspace — today, pages, tasks and capture — in a native shell.”

## Full description (Play, ≤ 4000 chars)

Factkeep is a fact layer for people and AI agents: what is true, who said so, and what needs a yes. This app puts your existing Factkeep workspace in a fast, phone-aware native shell.

• Today, Inbox, Review, Pages, Tasks, Search, Journal, Graph, Members and Trust — the full current web app, then wrapped in a native shell for your phone. 
• **Sign in with a device key** issued by your Factkeep server; the key is stored encrypted with Android Keystore, and sessions renew once automatically when they expire. 
• **Share to capture:** share text from any app and it becomes a new page in your workspace, opened for editing. 
• **Deep links:** `factkeep://` links open the matching page or view. 
• **Edit in place:** the same Tiptap editor as the web app. 
• **Dark mode, rotation and keyboard support** for the web content. 
• **HTTPS-only in release builds**; no analytics, ads or trackers; no third-party SDKs.

Factkeep needs your own Factkeep server (self-hosted or your organisation's) and a person key from it. Workspaces, content and permissions live on that server — this app is a client for it.

## Review-access plan (needed for both stores)

Reviewers cannot use the app without a server and a key. The owner must provide: 
1. A **public HTTPS demo Factkeep server** with a seeded workspace; 
2. A **demo person key** (and instructions: open the app → Settings → enter `https://…` + key → Connect); 
3. A note that the app connects only to the address entered, and a list of the flows to try (Today → Look at it; open Chioggia; share text from another app; `factkeep://pages/notes/chioggia`; Settings → Sign out).

## Screenshots to capture (final set from a store-signed build on a device)

Phone (1080×2400-class), light + dark where useful: (1) web Today over HTTPS; (2) a Page in the Tiptap editor; (3) the shell menu (Reload / Open web app / Native screens / Sign out / Change server); (4) share capture result page; (5) a deep-linked page; (6) the Connect form with HTTPS address; (7) Tasks view; (8) 200% text scale. The R24–R27 emulator PNGs (`mobile/out/android/r24-tls/`, `r25-web-a11y-perf/`, `r26-hardening/`) are placeholders only — Play/App Store require store-build screenshots and the owner's design sign-off. Feature graphic + icon: `[OWNER ASSETS]`.

## Content rating questionnaire (notes)

- No violence, sex, profanity, gambling, drugs, alcohol, tobacco, weapons; no user-generated content from the public (the workspace content comes from the user's own server; comments exist inside a workspace); no social/chat features with strangers; no ads; no in-app purchases; no location sharing. Suggested: everyone / lowest age band `[owner confirm]`; the app is a workplace tool.

## Apple App Store notes (if/when iOS is built)

- **Guideline 4.2 (minimum functionality):** a web-shell app risks rejection; the native sign-in, Keystore/Keychain device key, deep links, share extension and Secure session handling are the native-value story — owner decides whether to submit or seek a waiver. The iOS build does not exist yet (needs Xcode + Apple account).
- **Privacy:** App Privacy answers mirror the Data safety draft; privacy policy URL required; no tracking (no ATT prompt needed).

## Play policy notes

- **WebView / minimum functionality:** the app is a companion to a server-hosted workspace and includes native auth, encrypted key storage, share target, deep links and shell navigation; the reviewer demo server/key is mandatory. Document in the review notes.
- **Background/location/permissions:** none beyond INTERNET; explain in review notes that no other permissions are used.
- **Closed testing:** new personal Play accounts need 12 testers / 14 days — the owner starts this early; current build is debug-key signed, so the owner's upload key + Play App Signing come first.

## Release checklist (owner)

1. `[OWNER]` upload key + `keystore.properties` (or env) → `./gradlew :app:bundleRelease` signs with the owner key; `jarsigner -verify` shows the owner certificate (see `mobile/android/mvp/RELEASE.md`).
2. Bump version to 1.0.0 (owner), build, archive the R8 mapping, install the **Play-delivered** build on a physical device and repeat the R24–R27 walks (HTTPS, sign-in, share, Tiptap, deep link, session expiry, sign-out).
3. Host the privacy policy + demo server/key; fill the forms from these drafts; upload screenshots from that build; run closed testing.
4. Record the owner sign-off + waivers (`docs/research/mobile/owner-signoff-package.md`).
