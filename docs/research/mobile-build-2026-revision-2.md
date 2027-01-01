# Mobile for Factkeep — Revision 2: Rust core, native views

**31 December 2026 · Supersedes the PWA-first recommendation in [the first brief](mobile-build-2026.md) · Updated by [Addendum: the AI migration pipeline](mobile-build-2026-pipeline.md) · No implementation started**

> **Addendum (31 Dec 2026):** the owner’s pipeline thesis — AI + mapping + quality/testing layers making native migration cheap — is evaluated in [the pipeline addendum](mobile-build-2026-pipeline.md). It keeps the Rust-core + native-views target, shifts the first investment to a hybrid shell and a migration/verification harness, and treats “fully automated” as an earned mode rather than the starting point.

## 0. What changed, and why

The owner challenged the PWA-first proposal, and the challenge is right: **I optimized for the cost of building, not the cost of nobody using it.** A low build cost is not cheap if the result is a web shortcut nobody installs, no store listing, no notifications, and no native presence. PWA-first was the wrong recommendation for a product that needs adoption.

What the evidence actually shows:

- **Full PWAs are rare.** HTTP Archive’s 2025 Web Almanac (published January 2026) reports 19.2% of sites use a service worker and about 9% have a web app manifest, but only **3.5% of mobile sites and 3.3% of desktop sites have both** — a complete PWA. ([Web Almanac 2025: PWA](https://almanac.httparchive.org/en/2025/pwa))
- **I could not find a current leader choosing a PWA as its primary mobile product.** [Atlassian published a PWA case study in 2026](https://www.atlassian.com/blog/how-we-build/building-real-time-pwa-atlassians-own-stack), but it describes a real-time tool on its own stack, not a leader replacing its mobile app with a PWA. The familiar PWA examples — Starbucks, Pinterest, Uber — are mostly 2017–2020 reach/emerging-market plays, not the current flagship strategy.
- **The leaders are moving the other way, toward a shared core with native views.** 1Password’s 1Password Core is a shared backend written primarily in Rust; 1Password 8 for iOS is “written primarily with SwiftUI and Rust,” and Android is native. ([1Password Core](https://1password.com/blog/1password-8-the-story-so-far), [1Password 8 iOS](https://1password.com/blog/1password-8-ios-early-access)) Signal’s `libsignal` is Rust behind Swift and Java clients. ([libsignal](https://github.com/signalapp/libsignal)) Discord’s Phoenix is a Rust rewrite with native mobile UI, per press reports. ([Discord patch notes](https://ptb.discord.com/blog/discord-patch-notes-december-14-2026)) Shopify is moving back to Swift and Kotlin. ([Shopify](https://shopify.engineering/back-to-native))

So the PWA branch is withdrawn as a product strategy. The existing browser app stays available for emergency access; **do not spend the mobile budget packaging it as a PWA.**

## 1. The revised recommendation

**Choose the Rust core with native views.** Build a focused native companion — SwiftUI on iOS, Jetpack Compose on Android — over a shared Rust mobile core exposed through UniFFI. Use web views only where they buy something concrete: the Tiptap editor and the graph. Keep the existing web client for desktop and full editing; the mobile app is the product surface people carry, not a wrapper around the website.

**If full current UI in the stores is mandatory before native can be built, use the Rust core with a web view through Tauri 2 mobile — not a PWA.** That is a bridge, not the destination. Tauri aligns with Rust, reuses the React UI and can ship to both stores; Readest is an existence proof that Tauri v2 ships on iOS and Android. But it inherits the WebView product risks below.

| If the priority is… | Choose | Why |
| --- | --- | --- |
| A phone app people choose from the store and keep using | **Rust core + native views** | Native navigation, keyboard, accessibility, push, share and keychain; no thin-wrapper review risk. |
| Keeping the current React UI in stores quickly | **Rust core + web view (Tauri 2 mobile)** | Reuses the full UI and Rust; faster than two UIs; but a WebView app with plugin gaps and 4.2 risk. |
| The web app is enough for occasional phone access | Keep the browser app | No new mobile product; no store listing; no PWA packaging. |
| One shared UI with no Rust/native-core constraint | Flutter or React Native | Reasonable greenfield choices, but they do not answer the Rust-core + native-view question. |

**Why native views over a web view, if the goal is adoption:**

- A native shell makes the things people download an app for feel right: navigation, lists, keyboard, sheets, sharing, notifications, secure storage, widgets and App Intents. A WebView can imitate some of this, but the shell remains a browser and the app remains a website inside it.
- Native push and share extensions are first-class. Tauri has no official remote push plugin; its official notification plugin is local-only, and remote push needs a custom or community plugin. Folder picking is still not implemented on mobile. ([Tauri notifications](https://v2.tauri.app/plugin/notification/), [remote push issue](https://github.com/alookai/alook/issues/277), [folder-picker limits](https://github.com/tauri-apps/plugins-workspace/pull/3869))
- Apple’s Guideline 4.2 still treats a repackaged website as a risk; Google Play’s Spam policy restricts low-functionality webviews. A native app removes that uncertainty. ([Apple guidelines](https://developer.apple.com/app-store/review/guidelines/), [Play Spam](https://support.google.com/googleplay/android-developer/answer/9899034))
- The Rust core makes the “two native UIs” cost smaller than it used to be: domain rules, API transport, auth and future caching live once in Rust; SwiftUI and Compose own only the view. This is the 1Password pattern, and it is the natural shape for Factkeep.

**Why not all-native, which would mean rewriting Tiptap and the graph?** Because that is the expensive part with the least product gain. Keep those two as bundled local web-view islands, with a small typed bridge. That is native views for the app shell and web views only for the components that are genuinely web technology. Do not load the remote website in those islands.

## 2. Why this is concrete for Factkeep

The Rust core is not a slogan; the repository already has most of a client-side Rust stack:

- `factkeep-core` is pure rules with no I/O; `factkeep-contract` holds the shapes. Both are natural UniFFI candidates. ([core](../../crates/core/Cargo.toml), [contract](../../crates/contract/Cargo.toml))
- `factkeep-store-remote` is already a Rust HTTP client for a server, with a Bearer key, `ureq`, `rustls` and the platform certificate verifier. ([client.rs](../../crates/store-remote/src/client.rs))
- `factkeep-app` runs operations over any store, including `RemoteStore`; `factkeep-team` runs team work; the CLI’s team office already uses `RemoteStore`. ([app Cargo](../../crates/app/Cargo.toml), [team office](../../crates/cli/src/team/office.rs))

So a new `factkeep-mobile` crate can wrap a slim subset — contract, core, remote store, app/team operations — and expose it to Swift and Kotlin through UniFFI. **It is not a finished mobile SDK**: the current code is a CLI/server codebase, `factkeep-app` pulls in SQLite and vault stores, and there is no mobile target in CI. A two-week build spike is needed to prove the dependency subset, cross-compilation and bindings. But this is a credible shared core, not a greenfield rewrite.

**Server and auth.** The server remains the authority. A native client talks HTTPS with `Authorization: Bearer`; the API already accepts it, a Bearer request is not treated as a browser cookie request, and the existing `store-remote` client already sends it. Auth is a **hand-made per-device key for a person** (not an agent key or a computer login) with the right role and an expiry, stored in Keychain/Keystore. The server needs no new auth protocol. Approval rules that require a person still need that person’s own key. ([caller.rs](../../crates/server/src/caller.rs), [keys.rs](../../crates/server/src/keys.rs))

**What is new server work.** Push device registration and delivery (APNs/FCM), an explicit notification-content policy, and revocation. Start with a content-free “something waits for a yes” notification; fetch after unlock. Do not put fact text in a lock-screen notification. Keep cookies and the web app unchanged.

**What is explicitly out of v1.** No server on the phone. No offline cache: an edge is one-way, and a device copy needs the owner’s decision about pages remaining after access ends. No full editor/graph rewrite. No flagships for admin, trust and multi-space setup; those stay in the web app. (the open-in-a-window design (`knowledge/changes/open-in-a-window/design.md`, not tracked on this branch))

**What the desktop Tauri shell contributes.** Little. It starts a Mac child process and loads pages from that server; it is not a mobile shell. The reusable asset is the Rust crates, not `desktop/`. (`desktop/src/main.rs` (not tracked on this branch))

## 3. Rust core + native view vs Rust core + web view

| Criterion | Rust core + native views (SwiftUI + Compose) | Rust core + web view (Tauri 2 mobile) |
| --- | --- | --- |
| Product feel and adoption | **Best.** Native navigation, keyboard, sheets, accessibility, share, push, widgets. | Web-like; can be good, but a browser in a frame; thin-wrapper risk. |
| Existing UI reuse | Low for the shell; Tiptap/graph reused as local WebView islands. | **High.** The whole React UI can be reused. |
| Rust core reuse | **High** via UniFFI; core owns logic, API, auth, future cache. | **High** via Tauri commands; core owns logic and native work; UI still calls through a bridge. |
| Native capabilities | **First-class.** APNs/FCM, share extension, Keychain/Keystore, background tasks, widgets. | Push needs custom/community plugin; folder picker missing; background limited. |
| Speed to store | Slowest; two UIs and native review. | Faster; one UI, one shell; still needs auth work and store review. |
| Main risks | Two codebases; Rust mobile build; native expertise; AI parity cost. | Guideline 4.2; WebView performance/keyboard/a11y; Tauri mobile plugin gaps; 3.0 alpha. |
| Evidence | 1Password, Signal, Discord, Shopify’s native move. | Readest (Tauri v2 on iOS, Android, App Store), Tauri 2.13. |
| Verdict | **The product choice.** | **The bridge/fallback** when full parity is non-negotiable now. |

**On Tauri specifically.** Tauri 2.13 shipped 7 December 2026, and Readest shows a Tauri v2 app can ship on iOS and Android. That is real. But for a client-only app it is not the safest product bet: official remote push is missing, mobile folder picking is a known gap, and 3.0 was still alpha in December 2026. Tauri becomes more compelling when the **Rust core runs on the device** (local files, sync, an on-device vault); that is a later product decision, not v1. ([Tauri 2.13](https://tauri.app/blog/tauri-2.13/), [Readest](https://github.com/readest/readest))

**On web view generally.** A webview is the right answer for a component that is inherently web (Tiptap, graph) or for a temporary full-parity shell. It is the wrong answer for the whole product when adoption and native capabilities are the point. PWA is simply the weakest version of that answer: no store presence, no native capabilities, and no leader evidence.

## 4. What about Flutter and React Native?

- **Flutter** renders its own UI and brings its own runtime; it does not give native views. It can call Rust through FFI, but the architecture becomes “Rust core + Flutter-rendered view,” not “Rust core + native view,” and the 43k-line React UI is still rewritten in Dart. Flutter is a good answer for a greenfield cross-platform product with one custom UI; it is not this thesis. ([Flutter 3.50](https://flutter.dev/blog/whats-new-in-flutter-3-50))
- **React Native** is a JS runtime plus native view bridge. It can bind Rust through native modules/JSI, but it adds a layer between the Rust core and the native views, and the web UI is still not reusable. Shopify’s move away at scale is a warning, not a prohibition; it remains a reasonable middle path if the team’s React capacity dominates and two native UIs are unaffordable. It is not the cleanest expression of “Rust core + native view.” ([RN 0.89](https://reactnative.dev/blog/2026/12/09/react-native-0.89))
- **Capacitor** is a JS/WebView shell. It reuses the UI but not the Rust core directly, needs a JS bridge, and carries the same 4.2 class of risk. Tauri is the better webview option here because Rust is already the team’s language. ([Capacitor 9](https://ionic.io/blog/capacitor-9-now-generally-available))
- **PWA** is withdrawn. The browser app remains; packaging it is not the mobile strategy.

## 5. Architecture and scope

```text
SwiftUI (iOS)        Jetpack Compose (Android)
      │ UniFFI                  │ UniFFI
      └────────────┬────────────┘
        factkeep-mobile (Rust)
        contract · core · store-remote · app/team subset
                   │ HTTPS + Bearer
            Factkeep server

Tiptap editor / graph: bundled local WebView islands
  native shell ⇄ typed bridge ⇄ local HTML/JS; no remote site, no key in the page
```

**Rust core owns:** API transport and auth, fact/page/team domain operations, staleness/review rules, DTOs, error mapping, future cache/sync boundary. **Native views own:** sign-in, Today, approvals/refusals, Inbox, page reading/comments, search, quick capture, share extension, push, settings/account. **Web islands own:** Tiptap editing and the graph only, loaded from bundled assets, fed serializable props/commands, never given the API key.

**Sign-in.** Enter the server URL and a device key (or a short-lived enrollment code if the server adds one). Store it in Keychain/Keystore. The Rust client sends Bearer. No cookie/Origin/CORS work for the native app. Add a “sign out / revoke this device” path from day one.

**Threading and shape.** UniFFI supports async Swift/Kotlin; keep the Rust surface small (an app facade, not raw stores) and test cancellation, because UniFFI has no built-in cancellation. Pin UniFFI 0.32.x. ([UniFFI](https://mozilla.github.io/uniffi-rs/latest/))

**Build.** Rust for iOS as a static library/XCFramework; Android via `cargo-ndk` with NDK r28+ for 16 KB page alignment; SwiftUI/Compose projects; CI on macOS and Linux; TestFlight and Play internal. Check the built `.so` alignment and the TLS path. `factkeep-store-remote` uses `rustls` + `aws-lc-rs` and the platform verifier; verify that the chosen mobile targets build and trust the system roots before committing. ([platform verifier](https://github.com/rustls/rustls-platform-verifier), [16 KB pages](https://developer.android.com/guide/practices/page-sizes))

**Indicative effort.** A two-week architecture spike, then roughly **3–6 months** for a focused two-platform companion with shared Rust core, native review and store submissions. That is a planning range, not a measurement; it assumes AI-assisted work and a narrow v1. Shopify’s 12-week Shop rebuild is not comparable: it had six core engineers, feature teams and a custom migration system. Native is not cheap; it is the more expensive path that can produce an app people actually use.

**Spike checklist (two weeks, before committing):**

1. Compile a `factkeep-mobile` facade (contract + core + remote store) for one iPhone and one Android device; sign in with a personal key; read a page; list Today; approve/refuse one item. Confirm TLS with system roots.
2. Build one native screen and one local Tiptap WebView island; pass a page in, edit, save; test VoiceOver/TalkBack, keyboard/IME, long document.
3. Register one push token, send a content-free notification from a test server, tap to deep-link; test a revoked key.
4. Measure cold start, memory, binary size, 16 KB alignment; run a store build dry run. Check the reviewer story for the native app (no remote website).

**Fallback trigger:** if the Rust mobile build or UniFFI surface proves too costly, or there is no native reviewer, switch to the Tauri webview shell — **not PWA**. If full parity must ship immediately and the team cannot fund two UIs, Tauri is the honest bridge; plan to move high-frequency screens native later if adoption demands it.

## 6. Cost and risks, stated plainly

- **The cost of native is real:** two UIs, native build/release work, a Rust mobile toolchain, a native reviewer, and months rather than weeks. The answer is not to pretend it is cheap; it is to narrow the v1 scope and share the core. The web app remains the full editor/admin surface.
- **The cost of PWA is also real:** no store discovery, weak notifications and sharing on iOS, no native integrations, and a product that feels like a website. A cheap build that users do not adopt is the most expensive outcome. That was the error in Revision 1.
- **The risk of native + Rust:** factkeep’s crates are not yet a mobile SDK; the dependency subset, cross-compilation, TLS and bindings must be proven. Keep the facade small; do not compile the server or all stores into the app.
- **The risk of Tauri fallback:** 4.2 review, WebView performance, remote push plugin, missing folder picker. It is a bridge, not a forever architecture.
- **Push and privacy:** device registration, notification content, opt-out and key revocation are product/security decisions before code. Start content-free.
- **Offline:** a separate project and owner decision; the Rust core makes it possible later, not automatic. Do not promise it in v1.

## 7. Decision requested

1. **Approve the architecture:** Rust mobile core, native SwiftUI/Compose shell, local WebView islands for Tiptap/graph. Yes or no?
2. **Fund the two-week spike** (iOS + Android build, one native flow, one web island, one push). If it fails, take Tauri webview, not PWA.
3. **Approve the v1 scope:** Today, approvals, Inbox, read/comment, search, share capture, push. Full editor/graph/admin stay in the browser web app.
4. **Pick the native owner/reviewer and store accounts:** Apple 99 USD/year, Google 25 USD; personal Play accounts need 12 testers for 14 days. One owner plus a native reviewer is the minimum credible setup.
5. **Decide push content and device-key policy** before building notifications.

**Bottom line:** the insight is right. The core is the moat; the view should be native where adoption and platform capabilities matter. Build the Rust core once, put native views on it, and keep WebView for the two places where web technology is genuinely the best tool. Do not build a PWA and call it mobile.

## Sources

**Factkeep**: [store-remote client](../../crates/store-remote/src/client.rs) · [core](../../crates/core/Cargo.toml) · [app](../../crates/app/Cargo.toml) · [team office over RemoteStore](../../crates/cli/src/team/office.rs) · [caller.rs](../../crates/server/src/caller.rs) · [keys.rs](../../crates/server/src/keys.rs) · `desktop/src/main.rs` (not tracked on this branch) · the open-in-a-window design (`knowledge/changes/open-in-a-window/design.md`, not tracked on this branch) · [limits](../limits.md).

**Evidence for the correction**: [Web Almanac 2025 PWA](https://almanac.httparchive.org/en/2025/pwa) · [1Password 8 Core story](https://1password.com/blog/1password-8-the-story-so-far) · [1Password 8 iOS](https://1password.com/blog/1password-8-ios-early-access) · [Signal libsignal](https://github.com/signalapp/libsignal) · [Discord patch notes](https://ptb.discord.com/blog/discord-patch-notes-december-14-2026) · [Shopify back to native](https://shopify.engineering/back-to-native) · [Shop app migration](https://shopify.engineering/shop-app-migration) · [Notion/SwiftUI](https://www.macrumors.com/2026/06/12/notion-is-migrating-to-swiftui/).

**Tauri and mobile**: [Tauri 2.13](https://tauri.app/blog/tauri-2.13/) · [Tauri notifications](https://v2.tauri.app/plugin/notification/) · [remote push issue](https://github.com/alookai/alook/issues/277) · [folder-picker limits](https://github.com/tauri-apps/plugins-workspace/pull/3869) · [Readest](https://github.com/readest/readest).

**Rust mobile tooling**: [UniFFI](https://mozilla.github.io/uniffi-rs/latest/) · [rustls-platform-verifier](https://github.com/rustls/rustls-platform-verifier) · [16 KB page sizes](https://developer.android.com/guide/practices/page-sizes) · [Tauri 2.13](https://tauri.app/blog/tauri-2.13/).

**Frameworks and stores**: [Flutter 3.50](https://flutter.dev/blog/whats-new-in-flutter-3-50) · [React Native 0.89](https://reactnative.dev/blog/2026/12/09/react-native-0.89) · [Capacitor 9](https://ionic.io/blog/capacitor-9-now-generally-available) · [Apple App Review Guidelines](https://developer.apple.com/app-store/review/guidelines/) · [Google Play Spam policy](https://support.google.com/googleplay/android-developer/answer/9899034) · [Google Play testing requirements](https://support.google.com/googleplay/android-developer/answer/14151465).
