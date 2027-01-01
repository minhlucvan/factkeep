# Mobile for Factkeep: research and recommendation

> **Superseded — 31 December 2026, Revision 2.** The owner challenged the PWA-first conclusion below; it is withdrawn. The current proposal is [Revision 2: Rust core, native views](mobile-build-2026-revision-2.md). Keep this page for the framework and leader research only.

**31 December 2026 · Research brief for the owner · No implementation started**

> **Scope assumed here.** Both Android and iOS are required. The first mobile release is a client of an existing Factkeep server (on this computer or reachable over HTTPS), not a standalone server on the phone. The team is one owner with Rust and TypeScript; the browser client is React 19 + Vite and already has phone-width layout and tests; the desktop shell is a Tauri 2 trial. Store distribution, push notifications and offline reading are not yet decided.
>
> If those assumptions change, the gates in [§6](#the-proposal) say which conclusion changes. All web sources were accessed on 31 December 2026.

## 1. The answer

**Do not rewrite Factkeep in Flutter, React Native or SwiftUI for the first mobile release.** The existing React client is the asset: it is already phone-aware, it already speaks the server’s security model, and it is far larger than any new mobile shell. The best proposal is staged:

1. **Now — ship a PWA from the existing web build.** Online-only, same origin, same cookie and CSRF rules. This gets Factkeep onto real phones in days or weeks, not months, and tests whether phone use is real before a new stack is funded.
2. **If a store app is justified — build a focused React Native + Expo companion**, not a port of the whole UI. Native screens for Today, approvals, Inbox, reading and capture; share TypeScript contracts, API logic and tests; leave full editing, the graph and administration in the PWA. This is the native framework choice for Factkeep.
3. **Only if a full-parity store app is mandatory now — use Capacitor 9 as a tactical shell**, after a one-week spike. It is the only option that reuses the whole existing UI, but it carries real store-review, WebView and auth-integration risk.
4. **Do not start with Flutter or SwiftUI + Jetpack Compose.** Flutter would mean rewriting the UI in Dart with no reuse; SwiftUI cannot serve Android, and two native UIs cost more than one owner can carry today. Revisit native SwiftUI + Compose + a shared Rust core only if mobile becomes the primary product.

| If the real constraint is… | Choose | Because |
| --- | --- | --- |
| Phones should use Factkeep soon, with app stores optional | **PWA now** | Zero UI rewrite; same-origin auth works unchanged; full feature parity; no review gate. |
| A store app with the full current UI, as soon as possible | **Capacitor 9 + PWA**, after a spike | Only option that ships the existing 43k-line UI to both stores; but plan for Apple 4.2 and WebView work. |
| A store app with native-quality daily flows, and there is time | **React Native + Expo** | Real native navigation and system APIs; shares TS logic, not the DOM UI; store-ready via EAS. |
| Mobile becomes the primary product and two platforms can be staffed | **SwiftUI + Compose + shared Rust** | Best native feel, accessibility and platform APIs; highest cost and longest path. |
| Greenfield mobile UI with no web client, and the team wants Dart | **Flutter** | Strong, mature cross-platform UI toolkit; the right answer to a different question. |
| Rust runs on the phone; local-first vault or standalone store | **Defer; evaluate Tauri mobile or native + UniFFI** | Only worth it once on-device core, offline and background sync are real goals. |

**Five conclusions that drive the recommendation:**

- **The cheapest mobile release is not a new app.** It is the existing React app, made installable and pleasant on a phone. A new framework would give us a second client to keep in step with a moving server and a 43k-line web product.
- **The 2026 leader moves are real, but they do not generalise to a one-owner team.** Shopify is moving React Native apps back to Swift and Kotlin because coding agents lowered the cost of building twice; its Shop rebuild still used a core group of six engineers, feature teams, a bespoke migration system and native expertise. Factkeep has none of that slack. The lesson is to share logic, make native cheap when mobile matters, and not rewrite on fashion.
- **React Native is the pragmatic native path; Flutter is not.** React Native shares TypeScript and React fluency and can reuse the API client and domain rules. Flutter shares neither the UI nor the language. Tiptap and Base UI cannot simply be lifted into React Native either, so a focused native companion is the honest scope.
- **A PWA is the only path that keeps the current auth model untouched.** The web app signs in with an HttpOnly, SameSite=Strict cookie and writes require `Origin` to equal the server origin. A native client can use the API’s existing `Authorization: Bearer` path with no CORS; a bundled WebView is the awkward middle and needs transport work.
- **Do not build a native app for features that do not exist yet.** Push, share-sheet capture and offline caching are separate product and security decisions. Mobile web should prove demand first; the native shell should earn its install with at least two real native capabilities.

## 2. Why Factkeep is not a greenfield mobile decision

| Fact in the repository | Consequence for the choice |
| --- | --- |
| About **43,000 non-test lines** in 374 TS/TSX/CSS files under `web/app`, `web/client`, `web/views` and `web/design`, with 151 test files. [web/package.json](../../web/package.json) pins React 19.3.1, Base UI 1.10.0, Tiptap 3.35.3 and Vite 8.4.4. | A rewrite is a second product, not a port. The existing UI is the main sunk asset; every non-reuse option pays for it again. |
| The stylesheet has 800/700px breakpoints, hover/touch media queries and reduced-motion rules; browser walks already read at 375px. [app.css](../../web/design/app.css) | Mobile web is already a designed target. The missing step is real-device verification, not a new architecture. |
| The team app spec says every act must be possible with the keyboard alone and on a phone. [team-app spec](../../knowledge/specs/team-app/spec.md). The limits page says only Chromium on macOS was used; no real phone or Safari. [limits.md](../limits.md) | We have phone-shaped evidence, not phone evidence. Phase 0 must test real devices and iOS 27. |
| Browser requests use same-origin relative URLs and cookies; writes check `Origin == scheme://host`. [caller.rs](../../crates/server/src/caller.rs), [wire.ts](../../web/client/wire.ts) | A PWA keeps this intact. A bundled shell must change transport; a native client can use Bearer. |
| The API already accepts `Authorization: Bearer` (agents use it today; a person’s key works the same way), and a Bearer request is not treated as a browser cookie request. [caller.rs](../../crates/server/src/caller.rs) | A native app needs no new auth protocol for reads or writes by a person’s key; writes that need a person still need that person’s own key (not an agent key or a computer login). Create a hand-made per-device key with the right role, store it in Keychain/Keystore and set expiry. |
| The server has no push-notification service and no offline cache. An edge is a one-way copy; the desktop design says a copy on the person’s disk needs its own decision because no page may remain after access ends. the open-in-a-window design (`knowledge/changes/open-in-a-window/design.md`, not tracked on this branch) | Do not choose a framework for offline or push in v1. Those are product and security decisions that come first. |
| The Tauri desktop shell starts a local `factkeep` child process, signs in with a cookie and uses macOS paths. `desktop/src/main.rs` (not tracked on this branch) | There is almost no desktop shell code to carry to mobile. Tauri is a team-skills advantage, not a code-reuse advantage. |
| Remote access requires a TLS proxy; the deploy docs say the Caddy/proxy path was not actually run. [server.md](../server.md), [serve.rs](../../crates/server/src/serve.rs) | Every mobile option is blocked on a reachable HTTPS server. Test that first; Tailscale or a real certificate is preferable to custom TLS exceptions. |
| The built web app has no manifest or service worker; the server serves only the assets it knows (`js`, `css`, `svg`, `txt`). [built.rs](../../crates/review/src/built.rs) | PWA work is small but not zero: manifest, icons, service worker and page links; keep facts out of the cache. |

**What the repository already promises:** the browser client is the primary way people read, write and decide; agents use the API; the server is the source of truth. A mobile app should serve that shape, not fork it. The strongest argument for a WebView shell is exactly this: one UI, one behaviour. The strongest argument against it is that a wrapped website must still clear store review and behave well on a phone.

## 3. What leaders did in 2026 — and what it means

| Who | 2026 move | What it shows for Factkeep |
| --- | --- | --- |
| **Shopify** | [Native is now the future of mobile](https://shopify.engineering/back-to-native) (10 Sep 2026): migrate all React Native apps to Swift and Kotlin. The [Shop app rebuild](https://shopify.engineering/shop-app-migration) took 12 weeks with a core group of six engineers plus feature teams and a custom agent migration system called Helix; native expertise remained essential. It reports 23% faster iOS and 50% faster Android cold start and a 109 MB smaller Android app. Shopify still calls React Native excellent and says its apps are fast. | AI can change the parity trade-off for a large org with native staff. It does not show that one owner can maintain two native apps. Do not copy the decision without the supporting machine. |
| **Discord** | [Patch notes](https://ptb.discord.com/blog/discord-patch-notes-december-14-2026) (14 Dec 2026): Phoenix, a Rust rewrite, reached Nitro early access on desktop, iOS and Android; press reports say mobile replaces React Native with native UI on a shared Rust core. | This is the natural long-term shape for Factkeep if mobile becomes core: native UI, shared Rust logic. It is a multi-year, multi-team effort, not a v1 plan. |
| **Notion** | [MacRumors](https://www.macrumors.com/2026/06/12/notion-is-migrating-to-swiftui/) (12 Jun 2026): Apple cited Notion migrating its UI to SwiftUI at WWDC; Notion had already moved most mobile rendering native except the editor. This is second-hand and Apple-framed. | A desktop-class web-based productivity app sees a quality ceiling in its stack. Factkeep’s web client is younger and smaller; don’t pay for a native rewrite before the ceiling is observed. |
| **The counterweight** | React Foundation took stewardship of React and React Native ([24 Feb 2026](https://react.dev/blog/2026/02/24/the-react-foundation)); React Native 0.89 and Expo SDK 58 shipped on schedule; Flutter 3.50 and Capacitor 9 shipped; Capacitor’s maintainers report 33M monthly downloads and Flutter cites BMW, Nubank and others. | There is no industry consensus to abandon cross-platform or WebView. The ecosystem is healthy enough for a small team to bet on. |

**The honest reading.** Leaders are raising the quality bar, not voting on a framework. Shopify and Discord can afford native because they have native organisations, mature product specs and agent pipelines. Factkeep should take two things from them: **(a)** keep the domain and API portable so a native UI is always possible; **(b)** use AI to lower the cost of native work when mobile truly matters. It should not take the third implicit lesson — that a rewrite buys quality regardless of team size. It does not.

## 4. The options in detail

### 4.1 Flutter — strong framework, wrong fit for this stage

**Current state.** Flutter 3.50 / Dart 3.14 shipped 11 Nov 2026, the fourth stable release of the year. Impeller is the only engine on iOS and the default on modern Android; the 2026 roadmap completes the Android migration and removes legacy Skia on Android 10+. Direct native interop (FFIgen/JNIgen, build hooks) is stable, and `flutter_rust_bridge` 2.x exists. That makes Flutter genuinely attractive for on-device Rust. ([Flutter 3.50](https://flutter.dev/blog/whats-new-in-flutter-3-50), [roadmap](https://flutter.dev/blog/flutter-darts-2026-roadmap), [interop docs](https://docs.flutter.dev/interop))

**Why not for Factkeep v1.** None of the 43k-line React UI, Base UI components, CSS or Tiptap editor crosses over. The team would write a second UI in a new language and keep a second design system in step with the web app. Flutter’s own Q2 2026 survey (3,500+ responses) puts Cupertino widgets at the lowest-rated area (61%) and notes platform/toolchain churn; 3.50 also moves Material/Cupertino to decoupled packages and no longer has first-party Liquid Glass. The toolchain moves quickly — AGP 9/Gradle 9, SwiftPM, Xcode 27, iOS 15 minimum. ([survey](https://flutter.dev/blog/flutter-q2-2026-survey))

**When it wins.** A greenfield mobile product with no web UI to preserve; a deliberately custom cross-platform look; or a local-first phone app where the Rust core runs on-device through FFI. Also a reasonable fallback if both React reuse paths fail and the owner wants to own a single rendered UI. **Score: 2.8/5 for v1; rises if the core moves onto the phone.**

### 4.2 React Native + Expo — the pragmatic native companion

**Current state.** React Native 0.89 shipped 9 Dec 2026; the New Architecture is the only architecture; Hermes V1 is default since 0.84; Swift Package Manager is default for new projects in 0.89. Expo SDK 58 (15 Oct 2026) pairs with RN 0.88, iOS 27 and iPhone Duo, and offers prebuilt native modules, config plugins, EAS Build/Submit and EAS Update. Expo is the recommended default path; use development builds, not Expo Go. ([RN 0.89](https://reactnative.dev/blog/2026/12/09/react-native-0.89), [Expo SDK 58](https://expo.dev/changelog/sdk-58), [New Architecture](https://docs.expo.dev/guides/new-architecture/))

**What actually shares with the web client.** TS contract types, validation, staleness rules, formatting, copy, design tokens, test fixtures, and the pure logic of the API client once it has a base-URL + Bearer adapter. It does **not** share Base UI, CSS, DOM focus/keyboard behaviour, or ARIA. Tiptap’s official mobile guide runs the editor in a WebView and is labelled experimental; Expo DOM components can host it, but that is a WebView island in a native shell. Shopify’s exit from React Native and its open-source libraries (Skia, Restyle) is a sponsorship signal worth watching; the React Foundation and Expo release cadence offset it. ([Base UI RN discussion](https://github.com/mui/base-ui/issues/2612), [Tiptap mobile](https://tiptap.dev/docs/guides/mobile-apps), [Expo DOM components](https://docs.expo.dev/guides/dom-components/), [RN 0.82](https://reactnative.dev/blog/2025/10/08/react-native-0.82))

**Why it fits.** It is the only option that is both cross-platform and genuinely native at the navigation/list/approval layer, while preserving TypeScript and React fluency. Native Bearer auth avoids CORS and the cookie/Origin tangle. EAS gives a credible store pipeline from day one. It is not a cheap way to reuse the current UI; scope the companion to the flows where native matters. **Score: 3.6/5 for v1, 3.8/5 when the requirement is a native store app.**

### 4.3 Fully native: SwiftUI + Jetpack Compose (with KMP optional)

**Current state.** iOS 27 / Xcode 27 and Swift 6.4 shipped in September 2026; SwiftUI gained document APIs, reorderable containers, AsyncImage caching and the refreshed Liquid Glass look. Compose is stable and fast on Android 17; the Compose November 2026 baseline reports metrics close to Views. Kotlin Multiplatform is stable for Android/iOS and Compose Multiplatform is stable, but UI-sharing with SwiftUI/UIKit still adds a third stack. Swift 6.3 shipped an official Swift SDK for Android, but there is no SwiftUI for Android; Android UI still means Kotlin/Compose. ([iOS 27](https://www.apple.com/newsroom/2026/09/major-updates-for-apples-software-platforms-are-now-available/), [Swift 6.4](https://www.swift.org/blog/swift-6.4-released/), [Compose Nov 2026](https://developer.android.com/blog/posts/jetpack-compose-november-2026-release), [KMP stability](https://kotlinlang.org/docs/multiplatform/supported-platforms.html), [CMP 1.13](https://kotlinlang.org/docs/multiplatform/whats-new-compose-113.html))

**Why not for Factkeep v1.** Two UIs, two languages, two release pipelines, two sets of accessibility and store work. Nothing from the React UI is reusable; only the API contract and (later) Rust via UniFFI. Apple’s Guideline 4.2 thin-wrapper concern disappears, but the cost is highest and the team has no iOS/Android owner. Native is the premium answer, not the first answer. **Score: 2.9/5 for v1; 3.6/5 when mobile is a strategic, staffed product.**

**Best long-term shape.** If mobile becomes core, native UI + a shared Rust core (UniFFI) is exactly what Discord is doing and fits Factkeep’s Rust architecture. KMP would add a third toolchain for little gain over a Rust core; skip it unless a Kotlin logic layer is independently justified. ([UniFFI](https://mozilla.github.io/uniffi-rs/latest/))

### 4.4 PWA — the immediate answer

**What it is.** The existing web build plus a web app manifest, icons, a service worker for the static shell, safe-area/touch polish and install instructions. It runs from the server origin, so the cookie, Origin checks, multi-space login and API all work unchanged. It requires HTTPS and real-device testing; the current app has no manifest or service worker.

**Limits to state plainly.** No App Store or Play listing. On iOS, Web Push works only after the app is added to the Home Screen (since 16.4; Declarative Web Push later), Background Sync is unavailable, storage is best-effort/evictable, and iOS 27 Home Screen web-app chrome has already produced safe-area/Liquid Glass bug reports. Native share extensions, widgets, App Intents and reliable background work are out of reach. ([WebKit push](https://webkit.org/blog/13878/web-push-for-web-apps-on-ios-and-ipados/), [WebKit 16.4](https://webkit.org/blog/13966/webkit-features-in-safari-16-4/), [MDN background sync](https://developer.mozilla.org/en-US/docs/Web/API/Background_Synchronization_API))

**Why it wins now.** It is the only option with zero UI rewrite and zero auth changes, and it delivers the full product rather than a subset. For a self-hosted team tool, “add to Home Screen” may be enough; if it is not, the same build becomes the beta and fallback for whichever store shell is chosen. **Score: 3.8/5 for v1; 3.3/5 if a store app is mandatory.**

### 4.5 Capacitor 9 — fastest full-parity store shell, with a review risk

**Current state.** Capacitor 9.0 reached GA on 30 Nov 2026 (9.2.1 on 22 Dec): Cordova compatibility is optional, Node 24, Xcode 27, iOS 16+, Android API 26+/target 37, SwiftUI as the iOS entry point, SPM-only distribution, R8 by default on Android. Its official plugin set covers push notifications, background runner, deep links, filesystem, screen reader and more; Preferences is not secure storage — use Keychain/Keystore or a secure-storage plugin. A recent embedded-frame bridge advisory was fixed in 9.2.0; stay current. ([Capacitor 9](https://ionic.io/blog/capacitor-9-now-generally-available), [push](https://capacitorjs.com/docs/apis/push-notifications), [security](https://capacitorjs.com/docs/guides/security), [advisory](https://github.com/ionic-team/capacitor/security/advisories/GHSA-7h4g-wwcm-g79w))

**The hidden cost.** A bundled shell loads from its own origin, so the server’s strict-origin cookie flow fails. You need a server-URL + Bearer mode and a narrow CORS allowlist, or a native HTTP bridge; the existing `Wire` client has neither. Loading remote server pages avoids that, but loses offline and raises the thin-wrapper risk. The hybrid research therefore recommends bundling assets and treating auth as a design item, not a configuration flag.

**Store risk.** Apple Guideline 4.2 targets apps that merely repackage a website; thin WebView wrappers are a known rejection category. Push, location and sharing alone have not always been enough. Google Play’s Spam policy also restricts low-functionality webviews. A Capacitor app can pass with real native value (approval push, share capture, biometric unlock, deep links) and reviewer notes — but do not assume a bundled website is automatically accepted. OTA updates must stay inside the stores’ rules (JS/asset fixes, not feature changes). ([Apple guidelines](https://developer.apple.com/app-store/review/guidelines/), [4.2 discussion](https://developer.apple.com/forums/thread/806726), [Play Spam](https://support.google.com/googleplay/android-developer/answer/9899034))

**When it wins.** The owner needs the full current UI in both stores quickly, accepts the WebView and review risk, and can commit at least two meaningful native capabilities. It is the bridge from the web product, not the destination. **Score: 3.7/5 for v1, 3.6/5 when a store app is required.**

### 4.6 Tauri 2 mobile — defer, unless on-device Rust becomes the point

**Current state.** Tauri 2.13 shipped 7 Dec 2026; 3.0 was in alpha in December 2026. Mobile support is real and improves each release, but its official notification plugin is local notifications; remote push/background support is not first-class, and folder picking on Android/iOS is a gap. Capacitor’s ecosystem and mobile track record are larger, and the Tauri updater does not install on mobile. ([Tauri 2.13](https://tauri.app/blog/tauri-2.13/), [notifications](https://v2.tauri.app/plugin/notification/), [dialog](https://v2.tauri.app/plugin/dialog/))

**For Factkeep.** The desktop shell’s Mac-specific server-child design does not transfer, and the web client still needs the same auth/transport work as Capacitor. The genuine Tauri advantage arrives only when a Rust core runs on the phone — local files/SQLite, sync, an on-device vault — which is a separate product decision and a separate project. **Score: 2.9/5 for v1; revisit when standalone Rust-on-device is committed.**

## 5. Scorecard

Weights are explicit because “best” depends on the constraint. Scores are judgement from the evidence above, not measurements; use them to expose disagreement, not to replace a spike.

| Criterion | Weight: v1 / native store app | PWA | Capacitor 9 | React Native + Expo | Flutter | SwiftUI + Compose | Tauri mobile |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Reuse of existing UI and team skills | 25 / 10 | 5 | 4 | 2.5 | 1 | 1 | 3.5 |
| Time to first useful release | 20 / 15 | 5 | 4 | 3.5 | 2 | 1.5 | 2 |
| Native UX, performance and accessibility | 20 / 25 | 2 | 3 | 4 | 4 | 5 | 3 |
| Native capabilities and store readiness | 10 / 20 | 2 | 4 | 4.5 | 4 | 5 | 3 |
| Build/release/CI simplicity | 10 / 10 | 5 | 3.5 | 4 | 4 | 2.5 | 2.5 |
| Long-term maintenance and ecosystem | 10 / 10 | 3 | 3.5 | 4 | 3 | 4 | 3 |
| Security and compliance risk | 5 / 10 | 3.5 | 3 | 3.5 | 4 | 4 | 3 |
| **Weighted total (v1 / native store)** | **100 / 100** | **3.8 / 3.3** | **3.7 / 3.6** | **3.6 / 3.8** | **2.8 / 3.3** | **2.9 / 3.6** | **2.9 / 2.9** |

**How to read it.** For “get Factkeep onto phones with the least new product risk”, PWA leads, with Capacitor next and React Native close behind. For “ship a native store app”, React Native leads, with fully native next and Capacitor a close third; Flutter and Tauri are behind on reuse and time. Capacitor is the only option that is competitive in both rankings — which is why it is the right fallback if full parity in the stores is non-negotiable, and why it is not the default outright. The scores for Flutter and fully native are capped by reuse and delivery time, not by quality; if mobile became the primary product, those weights would change and native would rise.

## 6. The proposal

### Phase 0 — make the web client a first-class phone app (now; indicative 1–3 weeks)

**Do first, before any framework decision:**

- **Real-device matrix.** iPhone Safari and Home Screen web app on iOS 26/27; Android Chrome on a mid-range device; 360/375/390px widths. Walk: sign-in, multi-space switching, Today, approve/refuse, read/comment, Tiptap editing (IME, paste, undo, long document), graph pan/zoom, downloads, live updates, session expiry. Measure cold start, open-page time, typing latency and memory. [limits.md](../limits.md) says none of this has been tried.
- **PWA shell.** Add manifest, icons, theme colour, apple-touch-icon, install hint; service worker caching the static app shell only; never cache `/api` responses or facts; offline page. Extend the server’s built-asset handling for the manifest/service worker and link them from the app page. [built.rs](../../crates/review/src/built.rs) currently knows only `js`, `css`, `svg` and `txt`.
- **iOS 27 polish.** Safe areas, dynamic viewport units, keyboard insets, Liquid Glass/scroll-edge quirks, standalone status bar. Test reduced motion, dark mode, large text and VoiceOver/TalkBack. Do not assume the Chromium 375px walks transfer.
- **Reachable HTTPS.** Test the real access path (Caddy/real certificate or Tailscale/zero-trust). Do not ship self-signed TLS exceptions. Check Android 17’s local-network permission and iOS’s local-network prompt for LAN servers. [server.md](../server.md) admits the proxy path was not run.
- **Keep the security model.** Same-origin cookie, Origin checks, no CORS for the PWA. Do not add native auth yet. Scope this phase as online-only.

**Exit criteria:** a real iPhone and a real Android phone complete the core flows; no fact data is cached beyond the existing browser behaviour; page open and typing are acceptable; the owner can demonstrate the phone use case. If this fails, fix the web client or reconsider native; do not skip to a rewrite.

### Gate between Phase 0 and Phase 1

Move to a native companion only if at least one is true:

- Real users use the PWA on phones and ask for a store icon, push notifications or share-sheet capture;
- A native-only feature is central to the next product step (approval notifications, quick capture, widgets/App Intents, offline reading);
- A store listing is a hard business requirement.

And all are true: the owner can fund 8–16 weeks of build plus ongoing review; a named reviewer can cover iOS and Android; the server can add device registration/push and an offline policy if needed; the first release scope is agreed. If only the third gate is true and full parity is required, take the Capacitor branch instead of React Native.

### Phase 1A — React Native + Expo companion (the native default)

**Scope the first release to the phone jobs, not parity:** Today, approvals/review, Inbox, page reading/commenting, quick capture from the share sheet, push for something that waits. Leave the full editor, the graph, trust/policies, admin and multi-space setup in the PWA. If editing is essential, use a DOM component for Tiptap and treat it as a WebView compromise, or defer editing to the PWA until the editor is proven.

**Shape:** add `mobile/` with Expo SDK 58 (RN 0.88) or the next stable SDK after verifying its RN pairing; Expo Router; development builds on physical devices. Extract a shared TS package from `web/client` for contract types, rules and a Bearer/base-URL transport; do not try to render the DOM UI. Use SecureStore/Keychain/Keystore, deep links, push, and a per-device key with an expiry and a revocable name. Native fetch uses Bearer with no CORS; the existing API already supports it. For streaming news, verify React Native’s stream support and fall back to polling if needed.

**Server work:** a device-key convention (for example a key per phone with role `approve` or `work` and a 90-day expiry), push-token registration and delivery, and an explicit decision on what a notification may reveal. Start with “something waits for a yes” without content, then let the person open the app. Add a notification opt-out and server-side revocation. Keep the cookie flow for the web.

**Build and release:** EAS Build/Submit → TestFlight and Play internal testing; development builds, not Expo Go. Budget Apple’s 99 USD/year and Google Play’s 25 USD one-time fee; EAS has paid tiers (Free, 19 USD/month Starter, 199 USD/month Production at the time of research), and local builds are the fallback for queue or cost. New personal Play accounts need 12 testers for 14 days. EAS Update is for JS/asset bug fixes and styling only; features, permissions and native code go through review. Test release builds, not just debug. ([Play testing](https://support.google.com/googleplay/android-developer/answer/14151465), [Expo pricing](https://expo.dev/pricing), [Expo Update](https://docs.expo.dev/eas-update/introduction/))

**Effort:** 8–16 weeks for one engineer is a planning range for a focused companion plus first store submissions, not a measured estimate; it excludes content, design beyond reuse and a long beta. The PWA remains the full-feature surface. **Success looks like:** crash-free, fast approval actions, notification opt-in used, no key leaks, and a clear answer on whether native adds enough to justify the second surface.

### Phase 1B — Capacitor 9 fallback, only for a full-parity store app now

**Use when** the owner requires the existing full UI in both stores and cannot wait for a native companion. **Plan:** one-week spike with real devices, then 3–6 weeks for a shell (indicative). Bundle assets; never point `server.url` at the remote site in production. Add server-URL + Bearer or a narrow CORS/native-HTTP path; secure storage, deep links and push if approvals are in v1; ship the PWA from the same build. Add at least two genuinely native capabilities (for example approval push and share-sheet capture, plus biometric unlock) and write reviewer notes explaining them. No OTA feature updates; no remote code. If Tiptap/graph performance is unacceptable, or review risk looks high, switch to React Native rather than adding native islands to a WebView. The hybrid research recommends this branch when full UI reuse is the priority; the Apple 4.2 risk is the reason it is not the default.

### Phase 2 — when mobile becomes the primary product

Revisit **native SwiftUI + Compose + shared Rust via UniFFI**, or keep evolving the React Native app with native modules. Triggers: mobile is where most decisions happen; native performance/accessibility gaps are the constraint; offline read/capture is required; a dedicated iOS/Android owner exists. Offline caching is a separate project: the server is the source of truth, edge copies are one-way, and a device cache needs the owner’s decision about pages remaining after access ends. Do not start it inside the store-shell project.

**Explicitly not now:** rewriting the 43k-line UI in Flutter; a SwiftUI-only app with Android left behind; loading the remote website in a WebView; running the server on the phone; a custom native Tiptap editor; OTA for features. Each costs more than it returns at this stage.

## 7. Indicative effort and cost

| Path | Time to first useful release | New stack to maintain | Cash and review | Main risk |
| --- | --- | --- | --- | --- |
| **PWA** | 1–3 weeks | None (manifest/service worker) | No store fee or review | iOS limits; no native value |
| **Capacitor 9 + PWA** | 1-week spike + 3–6 weeks | Capacitor + two native projects + plugins | Apple 99 USD/year, Google 25 USD; review risk | Thin-wrapper rejection; WebView performance; auth/CORS |
| **React Native + Expo companion** | 8–16 weeks | Expo/RN + native modules + shared TS package | Same store fees; optional EAS 19–199 USD/month | Two mobile surfaces; Tiptap and native review work |
| **Flutter full parity** | Several months | Flutter/Dart + native build chains | Same store fees | Rewriting UI; new language; long-term duplicate |
| **SwiftUI + Compose full parity** | Several months, two platforms | Swift, Kotlin, two release pipelines | Same fees + native staffing | Highest cost; two owners or contractors |

These are rough planning ranges for one owner with no mobile build in the repository; they are not measured and exclude a long beta. They are not comparable to Shopify’s 12-week Shop rebuild, which had six core engineers, feature teams, a migration system and an existing native organisation.

## 8. Risks and how to hold them

| Risk | Mitigation |
| --- | --- |
| Remote access and TLS are untested; phones cannot reach a home Mac server | Make HTTPS reachability a Phase 0 gate; prefer a real certificate or Tailscale/zero-trust; test Android 17 local-network permission and iOS local-network prompts; document the support burden. |
| PWA hits Safari/iOS quirks (standalone insets, keyboard, push, storage) | Real-device matrix; iOS 27 specific tests; keep the app functional in Safari; treat installed mode as an enhancement; use push only with a fallback. |
| A Capacitor shell is rejected under Guideline 4.2 or Play Spam | Do not default to a wrapper; bundle assets; add real native capabilities; reviewer notes and a demo account; have React Native ready as the fallback. |
| Bundled shell auth/CORS changes weaken security | Use Bearer in native transport; narrow CORS only if unavoidable; never disable Origin checks globally; keep cookies for web; security review before beta. |
| API key theft from a phone | Per-device key with expiry and a recognisable name; Keychain/Keystore/SecureStore; no key in logs, JS storage or crash reports; revoke from the server; TLS only. |
| Push notifications leak sensitive facts | Start with content-free “something waits” notifications; let the app fetch after unlock; make opt-out and per-device revocation first-class; decide content with the owner. |
| Offline caching conflicts with the rule that no page remains after access ends | No offline in v1; if needed, write a separate decision and policy; edge copies are one-way and not a mobile cache. |
| React Native/Expo churn and WebView editor limits | Pin Expo SDK/RN; use development builds; avoid deep imports; keep the shared layer thin; test Tiptap in a DOM component early; no feature OTA. |
| A second mobile surface drifts from the web app | Share TS contracts and tests; keep native scope narrow; one roadmap owner; contract tests against the real server; delete/retire screens that do not earn their keep. |
| One owner’s attention is the bottleneck | Do not build two native codebases; do not start native before Phase 0 proves demand; hire native review for submissions; timebox spikes. |
| Play testing rules and store lead time surprise the owner | Open accounts early; start the 12-tester/14-day requirement as soon as a build exists; use TestFlight/Play internal tracks; automate signing. |
| The 2026 native shift erodes the value of the current stack | Keep API and domain portable; re-evaluate at the Phase 1 gate; treat React Native as a bridge, and native + Rust as the long-term option if mobile becomes core. |

## 9. What to validate first

1. **Days 1–5 — PWA on real phones.** Complete the Phase 0 walk on iPhone and Android. Record cold start, page-open time, typing latency, Tiptap/IME and graph behaviour, plus any Safari/iOS 27 issue. This is the cheapest evidence and can kill or confirm the whole mobile case.
2. **Days 6–10 — the shell question (only if a store app is gated in).** Build a deliberately small React Native screen against the real server: Bearer sign-in, Today list, open a page, approve, push to a terminated app. In parallel, if full parity is mandatory, timebox a Capacitor spike with bundled assets and a Bearer transport. Compare build time, app size, memory, editor behaviour and review risk. Stop both if Phase 0 is enough.
3. **Before Phase 1A:** confirm the server can add device keys and push, and write the notification-content and offline policies. Decide who owns iOS and Android releases. Do not start a 12-week build without those answers.

**Kill criteria:** if the PWA already covers the phone use case and nobody needs a store icon or push, stop at Phase 0. If Tiptap/graph is unusable in the WebView and the owner will not fund a native companion, keep the PWA for phones and defer stores. If a native companion cannot get a named reviewer and server-side push, don’t start it.

## 10. Decisions requested

1. **Is the PWA acceptable for the first mobile release?** Recommended: yes. Decide this before spending on store accounts or native build capacity.
2. **If a store app is required, must it have full parity?** Recommended: no — a focused companion is faster to make good. If the answer is yes, choose the Capacitor branch, not React Native.
3. **Which native capabilities are in scope for v1?** Recommended: approval notifications and share-sheet capture; biometric unlock if cheap. Define them before choosing a framework, because they determine the store case and the server work.
4. **Is offline reading required?** Recommended: no for v1. If yes, accept a separate security decision about pages remaining on the device, and plan a sync/caching project.
5. **How will phones reach the server?** Recommended: existing HTTPS proxy with a real certificate, or Tailscale/zero-trust; one documented support path, tested in Phase 0.
6. **Who owns the mobile release, and what is the budget?** Recommended: owner as product/engineering lead plus a native reviewer for iOS/Android; Apple 99 USD/year, Google 25 USD; EAS only if it saves time.

**Recommended decision:** approve **Phase 0 now**; choose **React Native + Expo** if and when a native companion is justified; keep **Capacitor 9** only as the full-parity fallback; revisit native SwiftUI + Compose + Rust if mobile becomes the main product. Do not start Flutter or a native rewrite now. Writing this proposal starts nothing; the owner says when.

## 11. Confidence and limits

- No Factkeep mobile build exists; there are no measured app sizes, cold starts, memory or development times for this product. Effort ranges are planning judgements, not measurements.
- The repository’s phone evidence is Chromium at 375px on macOS; no real phone, Safari, VoiceOver/TalkBack or remote TLS proxy has been verified. This is the biggest evidence gap and the reason Phase 0 is first.
- Flutter/React Native/native performance figures come from small community or vendor benchmarks, not independent Factkeep-like workloads. Treat them as directional.
- Leader moves are reported by the companies or by press. Discord’s “native mobile UI + shared Rust core” wording is press-reported; Notion’s migration is from a secondary report and Apple’s WWDC framing. Shopify’s numbers are self-reported but detailed.
- Versions, store rules, EAS pricing and platform policies are as of 31 December 2026 and change often; verify before committing. Apple’s Guideline 4.2 outcomes are judgement calls; no Factkeep-like precedent was found. The Flutter and native briefs include further caveats.
- Research inputs: lead inspection of the repository; four independent teammate briefs on Flutter, React Native + Expo, native SwiftUI + Compose, and webview options (Capacitor/Tauri/PWA). No implementation was done.

## Key sources

**Factkeep repository** (read 31 Dec 2026): [web/package.json](../../web/package.json), [app.css](../../web/design/app.css), [wire.ts](../../web/client/wire.ts), [caller.rs](../../crates/server/src/caller.rs), [server.md](../server.md), [limits.md](../limits.md), [team-app spec](../../knowledge/specs/team-app/spec.md), the open-in-a-window design (`knowledge/changes/open-in-a-window/design.md`, not tracked on this branch), [built.rs](../../crates/review/src/built.rs), `desktop/src/main.rs` (not tracked on this branch).

**Releases and docs**: [Flutter 3.50](https://flutter.dev/blog/whats-new-in-flutter-3-50) · [Flutter 2026 roadmap](https://flutter.dev/blog/flutter-darts-2026-roadmap) · [Flutter Q2 2026 survey](https://flutter.dev/blog/flutter-q2-2026-survey) · [Flutter interop](https://docs.flutter.dev/interop) · [React Native 0.89](https://reactnative.dev/blog/2026/12/09/react-native-0.89) · [React Native 0.82](https://reactnative.dev/blog/2025/10/08/react-native-0.82) · [Expo SDK 58](https://expo.dev/changelog/sdk-58) · [Expo New Architecture](https://docs.expo.dev/guides/new-architecture/) · [Expo pricing](https://expo.dev/pricing) · [Expo Update](https://docs.expo.dev/eas-update/introduction/) · [React Foundation](https://react.dev/blog/2026/02/24/the-react-foundation) · [Capacitor 9](https://ionic.io/blog/capacitor-9-now-generally-available) · [Capacitor push](https://capacitorjs.com/docs/apis/push-notifications) · [Capacitor security](https://capacitorjs.com/docs/guides/security) · [Tauri 2.13](https://tauri.app/blog/tauri-2.13/) · [Tauri notifications](https://v2.tauri.app/plugin/notification/) · [Tauri dialog](https://v2.tauri.app/plugin/dialog/) · [iOS 27](https://www.apple.com/newsroom/2026/09/major-updates-for-apples-software-platforms-are-now-available/) · [Swift 6.4](https://www.swift.org/blog/swift-6.4-released/) · [Compose Nov 2026](https://developer.android.com/blog/posts/jetpack-compose-november-2026-release) · [KMP stability](https://kotlinlang.org/docs/multiplatform/supported-platforms.html) · [CMP 1.13](https://kotlinlang.org/docs/multiplatform/whats-new-compose-113.html) · [UniFFI](https://mozilla.github.io/uniffi-rs/latest/).

**Industry**: [Shopify: back to native](https://shopify.engineering/back-to-native) · [Shop app migration](https://shopify.engineering/shop-app-migration) · [Discord patch notes](https://ptb.discord.com/blog/discord-patch-notes-december-14-2026) · [Discord press report](https://www.digitaltoday.co.kr/en/view/138416/discord-drops-electron-switches-to-rust-based-new-client) · [Notion / SwiftUI](https://www.macrumors.com/2026/06/12/notion-is-migrating-to-swiftui/).

**Stores, platform rules and web limits**: [Apple App Review Guidelines](https://developer.apple.com/app-store/review/guidelines/) · [Apple 4.2 discussion](https://developer.apple.com/forums/thread/806726) · [Google Play testing requirements](https://support.google.com/googleplay/android-developer/answer/14151465) · [Google Play Spam policy](https://support.google.com/googleplay/android-developer/answer/9899034) · [Apple Developer Program](https://developer.apple.com/programs/) · [Google Play fee](https://support.google.com/googleplay/android-developer/answer/6112435) · [WebKit Web Push on iOS](https://webkit.org/blog/13878/web-push-for-web-apps-on-ios-and-ipados/) · [WebKit 16.4](https://webkit.org/blog/13966/webkit-features-in-safari-16-4/) · [MDN Background Sync](https://developer.mozilla.org/en-US/docs/Web/API/Background_Synchronization_API) · [Tiptap mobile](https://tiptap.dev/docs/guides/mobile-apps) · [Expo DOM components](https://docs.expo.dev/guides/dom-components/) · [Base UI RN discussion](https://github.com/mui/base-ui/issues/2612).
