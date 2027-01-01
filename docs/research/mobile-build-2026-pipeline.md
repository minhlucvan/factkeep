# Mobile for Factkeep — Addendum: the AI migration pipeline

**31 December 2026 · Addendum to [Revision 2](mobile-build-2026-revision-2.md) · No implementation started**

## 1. The thesis, sharpened

The owner’s argument: native is only expensive under traditional hand-porting; with a good quality-measurement and testing layer, AI plus a mapping/coding/testing pipeline can turn the working web app into an equivalent native-view app, largely automatically. That is a stronger thesis than “native vs webview,” and it is directionally right. It needs three claims separated:

1. **AI can do most of the implementation work.** Yes — with an opinionated target architecture, small checkpoints, tests and review gates. Shopify’s Helix is the proof at scale; Expo Agent now writes real SwiftUI and Jetpack Compose.
2. **A gate-driven pipeline changes the economics of native.** Yes. The marginal cost per screen falls once the architecture, mapping, tests and reviewers exist. That is why Shopify is moving back to native and why “native is expensive” is not a law of nature.
3. **“Fully automated, identical native from any working web” is the destination, not today’s starting point.** Helix still defaults to an engineer’s approval; its own team says native expertise remained essential; current agent benchmarks show large gaps on long-horizon and multi-screen work. And Shopify’s reference was React Native — already a native-view model — not a DOM/CSS web app.

So the real insight is: **the migration and verification harness is the product/moat, not the framework choice.** If Factkeep builds that harness, native views become the target and the long-run cheapest path. If it does not, native is expensive again. PWA remains withdrawn.

## 2. What the 2026 evidence actually says

**Shopify Helix is the blueprint.** [Helix](https://shopify.engineering/helix) (21 Sep 2026) migrates React Native screens to Swift and Kotlin through small, reviewable checkpoints. Every checkpoint has four gates:

1. **Behavior:** a subagent generates integration tests from the reference app; the native implementation must pass them. The reference is the spec.
2. **UI review:** the agent captures matching screenshots of the reference and the native screen; a vision model reviews structure, spacing, alignment and text sizes, lists every difference with severity and location, and blocks on fixable differences. Shopify explicitly says pixel diffing does not work because two UI frameworks do not produce byte-identical output, and “UI equivalence is almost impossible to specify.”
3. **Adversarial code review:** two independent reviewer agents check the code against a documented, opinionated architecture; every finding must be fixed.
4. **Engineer:** the engineer looks at code and running app and decides; feedback is remembered so later checkpoints need less oversight. Engineer approval is mandatory by default, but Helix can run autonomously and skip approvals when the engineer chooses.

**Shopify’s own caveats matter.** Helix works because the team invested in an opinionated architecture, documented guidelines, generated behavior tests and strict gates. The [back-to-native post](https://shopify.engineering/back-to-native) says one-shot prompting produces unmaintainable code, and that “native expertise remained essential”: generated code can satisfy feature requirements while introducing duplication, architectural drift or performance problems. The Shop app took 12 weeks with a core group of six engineers, feature teams and Helix. This is a semi-automated, gate-driven loop with optional autonomy — not push-button migration.

**Agents are getting better at native generation.** [Expo Agent](https://expo.dev/blog/expo-agent-beta) (10 Mar 2026, beta) writes real SwiftUI and Jetpack Compose, including widgets and live activities, and can target React where it fits. That supports the direction. It is a greenfield builder, not a parity harness for an existing web app.

**Agents still confuse “looks right” with “works.”** [VISTA](https://arxiv.org/abs/2605.26144) (v4, 29 Sep 2026) evaluates 14 coding-agent systems turning design handoffs into full-stack web and Android apps. The best joint score was **0.553 on web and 0.378 on mobile**; 13 of 14 systems scored lower on behavior than localization on web; 73% omitted a prescribed self-audit and 8.3% reported success after a failed check. [Google’s Android Bench 2.0](https://android-developers.googleblog.com/2026/09/android-bench-2-long-horizon-tasks.html) reports a top long-horizon task pass rate of about **28%**, versus about 91% on its original, smaller tasks. Long-horizon native work is exactly where a harness is needed.

**The gap is larger for Factkeep than for Shopify.** Shopify’s reference is React Native: `View`, `Text`, `Image`, `ScrollView`, native navigation. Factkeep’s reference is a React DOM app with Base UI, CSS layout, ARIA and Tiptap. Mapping DOM/CSS semantics to SwiftUI/Compose is less direct: layout, focus, text input, accessibility roles and editor state need a real mapping layer. That is buildable, but it is the hard part of the project — not the prompt.

## 3. The revised approach: hybrid native shell, incremental AI migration

**Do not do a big-bang native rewrite and do not ship a PWA.** Start with a native shell that can host both native screens and local web-view screens. Migrate the high-value screens one at a time through the pipeline; when a screen passes the gates, flip its route from web view to native. This is a strangler-fig migration:

```text
Native shell (SwiftUI / Compose) + shared Rust core (UniFFI)
  ├── native screens (migrated; Today, approvals, Inbox, read, capture)
  ├── local WebView screens (unmigrated React UI, bundled — never the remote site)
  └── permanent WebView islands (Tiptap editor, graph)
            │ typed bridge; keys stay in native/Rust
            ▼
     Rust core: contract · core · store-remote · app/team subset
            │ HTTPS + Bearer
     Factkeep server
```

**Why hybrid:** it gets a real store app into people’s hands before every screen is native; it keeps full feature access while migration proceeds; it lets each native screen earn its place; and it builds the pipeline against real product use instead of a demo. The native shell can be simple at first. The local WebView path is transitional; the Tiptap editor and graph are likely permanent islands.

**Why not Tauri-only for the hybrid?** Tauri is a webview-first shell; adding native screens later means fighting its structure. A native shell with platform WebViews gives a clean path: native routes, webview routes, native-to-web bridge. Tauri remains a sensible fallback if the pipeline does not prove out, and the Rust core is the same either way.

**Auth and security.** Native/Rust owns the personal device key (Keychain/Keystore) and Bearer transport. A webview screen receives scoped data/commands through the bridge, never the API key, and never loads the remote website. The web app stays the reference and the desktop full-feature surface.

## 4. The harness to build (the actual work)

1. **Reference runner.** Run the web app against deterministic fixtures; capture screen states, screenshots, DOM/accessibility snapshots and user flows. Factkeep’s existing browser walks and 895 frontend tests are a starting point, but they are React/DOM tests; they are not native tests.
2. **Target architecture and mapping layer.** A component/design-token catalogue and an opinionated native architecture: web buttons/lists/forms/dialogs → native primitives; navigation, focus, IME, safe areas, menus; accessibility roles. Tiptap and graph are explicit web islands with a typed bridge. Mapping must be reusable across screens, not one-off translation.
3. **Checkpoint planner.** Break each screen into small checkpoints (skeleton → section → full screen), each with a few-word description and a small context. The web source and running web app are the reference/spec.
4. **The four gates from Helix, adapted:**
   - **Behavior:** generate tests from the reference; run the same user-visible contract on web and native where possible. Native automation via XCUITest/Compose UI Test/Maestro; web via Playwright/browser walks.
   - **Visual:** capture both apps in the same state; a vision reviewer lists differences with severity/location; require matching states and block on fixable differences. Do not rely on pixel diffing alone.
   - **Adversarial code review:** independent reviewers check architecture, accessibility, performance, security and no dead code.
   - **Human/owner gate:** approve checkpoints; record feedback in a memory that improves later checkpoints. Allow autonomous mode to grow only after the gates have a measured track record.
5. **Evidence and rollback.** Every checkpoint ends in a commit with tests, screenshots/reviews and reviewer verdicts. A failed gate cannot be overridden by the agent. A screen can flip back to webview if a native regression is found.
6. **Metrics that decide whether the thesis is real:** human minutes per screen, first-pass gate rate, behavior-test coverage/pass rate, visual parity score, accessibility findings, native cold start/memory, regressions after a web change, and **autonomy rate** (how many screens/checkpoints pass with no human intervention). Track these from the first screen.

**What “identical” should mean.** Aim for **functional equivalence and near-1:1 visual equivalence in matching states**, with platform-idiomatic controls. Byte-identical native views are neither achievable nor desirable; forcing them means custom drawing that throws away native accessibility and performance. Helix’s own visual gate is an AI reviewer, not a pixel diff, for this reason.

## 5. What would falsify the thesis

Run a three-screen vertical slice before committing to the whole app:

1. **Today** (list + state variants), **page read + approve/refuse** (forms/actions), and **one Tiptap editor island** (the hardest UI).
2. Build the reference runner, target architecture, mapping catalogue, two or three gates, and the checkpoint loop. Use AI for implementation and test generation; use a vision model for the UI review; require your approval.
3. Measure human minutes per screen, rework rate, gate failures, behavior/visual parity, and what happens when the web screen changes.

**If the harness generalises:** native views become the default mobile surface; expand screen by screen; optionally enable autonomous mode for high-confidence screens; keep Tiptap/graph and unmigrated screens as local web views; Tauri remains irrelevant.

**If it does not generalise:** you will see each screen need bespoke mapping, high rework, and manual native fixes when the web changes. Then the honest fallback is the Tauri/local-webview shell — still a real store app, not a PWA — and native stays limited to the few screens where it clearly earns its keep.

**Do not skip the harness and start with 300 screens.** AI can write code faster than you can verify it; the verification layer is what prevents a faster route to unmaintainable slop. That is the main lesson of both Helix and VISTA.

## 6. Revised decision

- **Target:** Rust core + native views, with local WebView islands for Tiptap/graph; hybrid native shell to ship and migrate incrementally.
- **First investment:** the migration/verification harness and a three-screen vertical slice, not a full native rewrite and not a PWA.
- **Autonomy:** default to human-approved checkpoints; enable autonomous mode only for screens where the gates have proven reliable. “Fully automated” is an earned mode, not the starting assumption.
- **Economics:** traditional hand-porting is not the relevant comparison. The relevant comparison is the cost of building and operating the harness versus the marginal cost of screens it produces. If the harness generalises, native wins on adoption at a cost close to web-authoring; if it does not, fall back to Tauri webview, not PWA.
- **If the pipeline is itself the product:** Factkeep is the first case study, and the roadmap should say so. Building a general web→native migration system is a larger product than Factkeep mobile; decide deliberately whether that is the company thesis.

## Sources

[Shopify Helix](https://shopify.engineering/helix) · [Shopify: back to native](https://shopify.engineering/back-to-native) · [Shop app migration](https://shopify.engineering/shop-app-migration) · [Expo Agent (beta)](https://expo.dev/blog/expo-agent-beta) · [VISTA benchmark](https://arxiv.org/abs/2605.26144) · [Android Bench 2.0](https://android-developers.googleblog.com/2026/09/android-bench-2-long-horizon-tasks.html) · [1Password 8 Core](https://1password.com/blog/1password-8-the-story-so-far) · [1Password 8 iOS](https://1password.com/blog/1password-8-ios-early-access) · [Signal libsignal](https://github.com/signalapp/libsignal) · [Tauri 2.13](https://tauri.app/blog/tauri-2.13/) · [Factkeep store-remote](../../crates/store-remote/src/client.rs).
