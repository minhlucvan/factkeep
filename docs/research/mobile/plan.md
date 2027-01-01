# Mobile port program plan

**31 December 2026 · Status: lab vertical slice only; no iOS or Android app exists yet**

This plan turns the [Revision 2 architecture](../mobile-build-2026-revision-2.md) and the [AI migration pipeline addendum](../mobile-build-2026-pipeline.md) into a program with numbers, phases and gates. It records what the lab in [`mobile/`](../../../mobile) proves and what it does not. The [mobile-port skill](../../../.agents/skills/mobile-port/SKILL.md) is how an agent runs it. The earlier [first brief](../mobile-build-2026.md) is kept for framework research only; its PWA-first recommendation is withdrawn.

**The bet, stated honestly.** Native views are the product surface people will actually keep; a shared Rust core and an AI-assisted, gate-driven migration harness make the second UI affordable. That is a thesis to falsify with a three-screen slice, not a fact. The harness is the first investment, not a full rewrite. Two things are not claimed: that migration is fully automated on day one, and that native views are byte-identical to the web. "Fully automated" is an earned mode; "identical" means functional parity plus near-1:1 visual review in matched states.

## 1. Objective and scope

**Objective.** Ship Factkeep on iPhone and Android as native apps people choose from the store and keep using: SwiftUI and Jetpack Compose over one shared Rust core, with local bundled WebView islands only for Tiptap and the graph. The server remains the authority. Treat the migration and verification harness as a first-class deliverable, so each screen is cheaper than hand-porting and its quality is measured rather than asserted.

**What "at least as good as the current web/desktop client" means.**

- **Functional parity** for every in-scope screen and state: every action, empty/data/loading/error state and invariant in that screen's semantic spec behaves as the web does, and writes are confirmed by the server.
- **Near-1:1 visual parity** in matched states — layout, hierarchy, spacing, colour and type scale within documented tolerances, plus a visual review that classifies every residual difference. Not byte-identical: system fonts, vector icons and platform chrome differ on purpose (see §2.4).
- **Native performance at least equal to web on the same device** for cold/warm open, interaction, scroll and typing, and never worse on memory or network. Absolute guardrails stop "both are slow" from passing. See §2.2.
- **Accessibility at least equal** to the browser client, with real screen-reader walks on both platforms, not only generated labels.
- **Real native value**: push, share capture, Keychain/Keystore, widgets and App Intents where the scope calls for them. A wrapped website is not the product.

**Non-goals for v1** (from Revision 2 and the decisions in §9):

- No PWA, no remote site in a WebView, no whole-app WebView shell. Tauri 2 mobile is only the documented fallback if the native path fails (§5.6), and it is not the destination.
- No server on the phone, no offline cache and no sync. An edge is one-way and a on-device copy needs a separate owner decision about pages remaining after access ends.
- No rewrite of Tiptap or the graph; they are permanent local WebView islands. No admin, trust or multi-space-setup flagships in v1; the browser app remains the full-feature surface.
- No rich push content in v1: start content-free ("something waits for a yes") and fetch after unlock.
- No over-the-air feature updates and no claim that migration is fully automated before the autonomy gate in §4.7 is met.

**Repository baseline this plan starts from.** About 42,953 non-test lines in 374 non-test TS/TSX/CSS files under `web/app`, `web/client`, `web/views` and `web/design`, with 151 test files; `pnpm --dir web test` passes 151 files and 895 tests (measured 31 Dec 2026). React 19.3.1, Base UI 1.10.0, Tiptap 3.35.3 and Vite 8.4.4 ([web/package.json](../../../web/package.json)). The server already accepts `Authorization: Bearer` ([caller.rs](../../../crates/server/src/caller.rs)); a Bearer request is not a browser cookie request and is not subject to the browser's `Origin` check. `factkeep-store-remote` already sends a Bearer key through `ureq` + `rustls` + the platform certificate verifier ([client.rs](../../../crates/store-remote/src/client.rs)). `factkeep-core`, `factkeep-contract`, `factkeep-app` and `factkeep-team` exist; they are not yet a mobile SDK. The Tauri desktop shell contributes almost no mobile code.

## 2. Quality and performance bars

### 2.1 Rules for every bar

1. **Same conditions.** Native release build and the current web client on the same physical device, network, server fixture and screen state. 10 samples minimum; report median and p95 and attach traces. Record device, OS, build hash, server and data fixture.
2. **Relative plus absolute.** A bar passes only when the native result is at least as good as web *and* inside the absolute guardrail. If the web gets faster, the bar tightens. Two slow implementations do not pass.
3. **Primary baseline.** The current React client in the phone's browser (Safari on iOS, Chrome on Android) at 390×844 CSS px. The desktop web/Tauri client is the reference for behaviour and visual quality where the metric exists, but a phone app is not compared with desktop Chrome for cold start.
4. **Lab numbers are not device numbers.** This machine can run the harness and a host ImageRenderer render; it cannot measure launch, memory, frame timing or typing. Those are "NOT RUN" until Phase 1/2 devices exist.
5. **Budgets may be tightened; a gate is not loosened to pass.** The owner owns thresholds and budgets, and each change is recorded with its reason and evidence. `visual_gate.py` keeps its defaults. A screen may carry a recorded `gates.visual` calibration only as an explicit exception with a written rationale and proof that real regressions still fail; Today's RMSE waiver is one such proposal awaiting owner review (§2.3). Agents may not add, change or remove one; only the owner approves it.
6. **A gate the harness does not run is not a pass.** Reports mark every check PASS, FAIL, PENDING (human review) or NOT RUN (no device, no Android build), with the reason.

### 2.2 Product bars (device, after the Phase 1 baseline)

These are the initial budgets; Phase 1 measures the web baseline and Phase 2/3 confirm them on the reference devices. The relative part is the requirement; the absolute part is the floor. Any change is an owner decision recorded in the report.

| Area | Metric and method | Bar | Enforced from |
| --- | --- | --- | --- |
| Functional parity | Every action, state and invariant in each screen's spec passes on both platforms; replay the web reference walk natively. Approve/refuse, read, comment, search and capture each include empty, data, error and stale/session-expired cases. | 100% of in-scope spec behaviours; 0 unresolved P0/P1 behaviour defects; writes confirmed by the server | Phase 2 on device |
| Visual | Matched-state reference vs on-device screenshot; visual metrics plus independent visual review. | Gate passes per screen and state; review has zero open major differences; every residual difference is a listed mapping gap or platform-idiomatic and accepted in the review record | Lab: host render only. Device: Phase 2 |
| Accessibility | Spec a11y contract and static generated-code checks; VoiceOver and TalkBack walks of every core flow; WCAG 2.2 AA text contrast; Dynamic Type / font scale; touch targets; reduced motion. | 100% of controls labelled, with role and selected state; 0 blocker findings in core flows; touch targets ≥44 pt iOS / ≥48 dp Android; essential text survives 200% text size; reduced motion honoured | Static checks now; device audit in Phase 2 |
| Today warm open | Tap icon → Today content visible and usable; release build; p50/p95 over 10 launches. | p50 ≤ web p50 and ≤ 500 ms; p95 ≤ 800 ms | Phase 2/3 |
| Cold launch | Terminated app → Today content; p50 over 10 launches. | p50 ≤ web cold p50 and ≤ 1.5 s on the reference iPhone, ≤ 2.0 s on the reference mid-range Android | Phase 3 |
| Interaction | Tap → visible response (select day, open page, approve/refuse); p95. | ≤ web p95 and ≤ 100 ms | Phase 2/3 |
| Scroll and frames | 10 s scripted Today scroll; Android `FrameTimingMetric`/jank; iOS hitch time ratio. | ≤ web on the same device; Android p95 frame ≤ 16.7 ms and jank < 1%; iOS hitch time < 5 ms/s | Phase 3 |
| Tiptap typing | Key-to-paint p95 in the island; 200 keystrokes including IME and paste; count lost or duplicated characters. | ≤ web p95 and ≤ 50 ms; 0 lost or duplicated characters | Phase 2 (island) |
| Memory | Peak resident memory after a scripted 10-minute walk (Today, a page, the editor); 20 open/close cycles. | Peak ≤ the same-device web tab measured the same way; growth ≤ 10% over 20 cycles; no leak | Phase 3 |
| Network | Requests and bytes for a Today cold load; traffic while idle; refresh cadence. | ≤ web requests and bytes for the same data; no polling while idle; never more frequent than web | Phase 2/3 |
| App size | Download size (Android app bundle; thinned iOS download). | Report every release. Initial v1 budgets: Android ≤ 30 MB, iOS ≤ 50 MB; a release-over-release regression > 10% needs owner sign-off | Phase 3 |
| Reliability | Crash-free sessions, ANR-free sessions, approval idempotence, no lost or duplicate writes. | ≥ 99.8% crash-free; ≥ 99.9% ANR-free; 0 lost/duplicate writes; approvals and refusals recorded exactly as the person made them | Phase 3 beta |
| Security | Key handling; WebView loads; TLS; open findings. | 0 open high/critical; no API key in a WebView, log or crash report; no remote content in a WebView; TLS only; per-device key revocable | Every phase |
| Battery | 30-minute scripted walk; platform energy tools. | Not worse than web on the same device; measured and reported, not gated before v1 | Phase 4 |

### 2.3 Lab gates enforceable on this machine today

The lab gates are the evidence the harness works; they are not the product bars. Run them with `node mobile/harness/run-gates.mjs` (writes `mobile/out/report.json` and `mobile/out/report.md`; exits non-zero if any automated gate fails). The report must make PASS / FAIL / PENDING / NOT RUN explicit.

| Lab gate | What it checks now | Pass rule |
| --- | --- | --- |
| Generate | `node mobile/harness/generate.mjs` reads `mobile/spec/today.json` and writes the native view/model/theme files; `mobile/out/generated-trace.json` records what it consumed. | Regenerating produces the same generated sources; no hand edits; spec fields required by the templates are present |
| Reference contract | The spec's provenance, model, labels, counts and empty states agree with the captured Today reference (`web.aria.txt`, `web.txt`, `web.html`, `web.styles.json`). | All contract checks pass; selected day, day labels and pressed state, section titles/bodies/actions, and counts match |
| Rust core | `cargo test --manifest-path mobile/core/Cargo.toml` (4 tests in the slice) plus the C-ABI check from the host binary. | All tests pass; sanitizer escapes control text; invalid input and two selected days are refused |
| Swift host build and render | `swiftc` compiles the hand-written host harness (no Xcode / SwiftPM); `mobile/core/target/lab/today-native --fixture mobile/spec/today.json --out mobile/out/native.png` renders via macOS SwiftUI `ImageRenderer` at 780×1688; `--check` validates model invariants. | Compiles; `--check` passes; render succeeds at the reference size; the report says **host render only** |
| Visual | `visual_gate.py` compares the captured reference with the host render and writes `metrics.json`, `diff-heatmap.png`, `side-by-side.png` into the run's visual output directory (the `outDir` recorded in `report.json`; `run-gates.mjs` writes it under `mobile/out/gates/visual`). Tool defaults: MAE ≤ 6.0/255, RMSE ≤ 16.0/255, SSIM ≥ 0.90, withinTolerance ≥ 0.90 at per-channel tolerance 24/255; foreground content MAE ≤ 90/255 and content withinTolerance ≥ 0.35 at content threshold 8/255; whole-image alignment shift ≤ 0 px; optional `--region` rectangles are gated on MAE/RMSE/SSIM/within with the same limits; quadrants are diagnostic only. `run-gates.mjs` passes the screen's `gates.visual` values when present. **Today's recorded calibration (lead-recorded, proposed for owner review; human review PENDING):** `mobile/spec/today.json` sets only `rmseMax: 27` (the default stays 16) with a written waiver; every other default stays in force. The current host render scores global MAE 4.46, RMSE 26.70, SSIM 0.935, withinTolerance 0.967, content MAE 49.67 / content within 0.602, alignment (0,0). A 2 px shifted render still fails (alignment, and RMSE 26.96–30.14), and a blank white frame still fails (MAE 6.09, RMSE 32.5, content MAE 112.32, content within 0.151), so the gate still catches real layout failure. The waiver is a visible per-screen exception proposed for owner review; human review is PENDING, so it is not a clean default pass and not yet owner-confirmed. Exit 0 pass, 1 gate failure or dimension mismatch, 2 usage/input error. | Every full-frame and region check holds at the thresholds in force for that screen; images match at 780×1688; report attaches the three artifacts. On this machine system `python3` lacks Pillow/numpy, so the gate runs through the bundled runtime (`~/.dsh/dsh-runtimes/dsh-primary-runtime/dependencies/python/bin/python3`) or through `run-gates.mjs`. No agent may add or change a threshold or waiver to make a failing screen pass |
| Accessibility and spec checks | Generated code and spec: icon-only topbar buttons labelled; day buttons labelled with selected/pressed state; heading/region roles; decorative hero hidden; no fact text hard-coded in the view; spec a11y invariants. | All checks pass. This is **static only**: no VoiceOver/TalkBack, Dynamic Type, real gestures or focus order can be verified on this machine |
| Android scaffold | `node mobile/harness/generate-android.mjs` emits the Compose scaffold (`GeneratedTheme.kt`, `TodayModel.kt`, `TodayScreen.kt`) under `mobile/android/app/src/main/java/dev/factkeep/mobile/`; `run-gates.mjs` checks the files exist with a generated header (`android-generated`). No Android SDK, Java, Gradle, NDK or device here. | Reported as **NOT BUILT** (`android.generated: true, compiled: false`). Generation is not compilation; an unbuilt scaffold is never a pass |
| Human review | Owner reads the spec, code, report, side-by-side and running lab; decides whether the direction and the screen are acceptable. | **PENDING** until a named person signs. `run-gates.mjs` never approves this gate. A green automated report is not a finished screen |

**Visual review is more than the pixel gate.** `visual_gate.py` is a strong regression detector for matched screenshots, not a judge of intent. A separate reviewer (vision model or person) reads the two images and checks hierarchy, spacing, alignment, text size and truncation, colours and icon meaning. Both are required: metrics catch drift the eye misses, review catches meaningful differences that stay inside a threshold. The gate's notes are explicit that RMSE is not calibrated for cross-renderer text; the Helix evidence in the addendum says pixel diffing alone is not enough across UI frameworks. The gate's synthetic self-tests and the labelled current-native snapshot (including the 2 px shift and blank-frame failures) are in [`mobile/reference/today/gate-selftest.json`](../../../mobile/reference/today/gate-selftest.json). When a difference is intentional (system font, platform control, host-vs-device chrome), name it in the spec's `mapping.gaps` and in the review record. A per-screen threshold waiver is proposed by the lead with written evidence in the spec and must be approved by the owner — Today's RMSE 27 is the one recorded proposal, still awaiting owner review — never an agent's way to make a build pass, and never a new default.

### 2.4 What "identical" means

Functional equivalence plus near-1:1 visual equivalence in matching states, with platform-idiomatic controls and accessibility. It does not mean byte-identical pixels or a custom-drawn imitation of every browser control. Forcing pixel identity would throw away native type, accessibility and performance. Concretely, the known and accepted differences for Today are recorded in the spec: web SVG icons vs native vector paths; web CSS font stack vs SF Pro/Roboto; macOS host `ImageRenderer` vs iOS; safe areas, haptics and real gestures unverified; Tiptap and graph out of scope (local WebView islands). Anything not on that list is a defect or a mapping-catalogue entry to add, not an excuse.

## 3. Architecture

```text
SwiftUI (iOS)                         Jetpack Compose (Android)
      │ UniFFI (production)                  │ UniFFI (production)
      └───────────────┬──────────────────────┘
             factkeep-mobile facade (Rust)
       contract · core · store-remote · app/team subset
       auth/key, DTOs, operations, error mapping
                      │ HTTPS + Authorization: Bearer
               Factkeep server (authority)

Local WebView islands (bundled assets only)
  native shell ⇄ typed bridge ⇄ local HTML/JS
  Tiptap editor · graph; no remote site, no API key in the page
```

**Rust core owns** transport and auth, fact/page/team operations, staleness and review rules, DTOs, error mapping and the future cache/sync boundary. **Native views own** sign-in, Today, approvals/refusals, Inbox, page reading and comments, search, quick capture, share extension, push handling and settings. **Web islands own** Tiptap editing and the graph, loaded from bundled assets and fed serializable props and commands through a typed bridge; they never receive the API key and never load a remote page. **The server owns** every fact, version, approval and permission decision; the phone is a client, not a second source of truth.

### 3.1 The Rust core

- **Production shape.** A `factkeep-mobile` facade over a slim subset of the existing crates: `factkeep-contract`, `factkeep-core`, `factkeep-store-remote`, and the needed `factkeep-app`/`factkeep-team` operations. Do not compile the server, SQLite/vault stores or CLI into the app. Expose async app operations, not raw stores; UniFFI has no built-in cancellation, so the facade must carry cancellation for in-flight page loads and writes. Pin UniFFI 0.32.x.
- **Lab shape (what exists).** `mobile/core` is its own Cargo workspace and crate, `factkeep-mobile-core` (`staticlib` + `rlib`), depending only on `factkeep-core` and serde. It decodes the fixture JSON, calls `factkeep_core::visible` on every player-visible string, derives the Today view model (selected day, counts, empty states) and returns JSON over a narrow C ABI (`mobile/core/include/factkeep_mobile.h`). The C ABI exists because Swift must link on this machine without UniFFI/Xcode; **it is not the production binding**. The lab core has no network, no Bearer, no TLS and no Keychain. `cargo test --manifest-path mobile/core/Cargo.toml` covers selection/counts, control-text escaping, refusal of two selected days and invalid JSON, and the C-ABI allocation/free contract.
- **What moves where.** Generation and derivation from the fixture are already in Rust so the native view only draws. In production the same view model comes from the server over `store-remote`; the facade, UniFFI surface and live calls are Phase 1 work. The lab proves the Rust→typed-model→native-draw boundary, not mobile networking.
- **Build.** iOS: static library / XCFramework for `aarch64-apple-ios` (and simulator targets as needed). Android: `cargo-ndk` with NDK r28+ for 16 KB page alignment across `aarch64-linux-android` and `x86_64-linux-android` (plus `armv7` only if minSdk requires it). `factkeep-store-remote` uses `ureq` + `rustls` with `aws-lc-rs` and the platform verifier; the chosen mobile targets must build and trust system roots before the spike exits.

### 3.2 Native views

SwiftUI on iOS and Jetpack Compose on Android are the shell. Native owns navigation, lists, sheets/dialogs, keyboard and IME, safe areas, menus, focus, haptics and motion. Views draw a model; they hold no domain rules and no hard-coded fact text. Generated view code is deterministic from the spec and templates; hand-written shell code (icons, host harness, later navigation/push/keychain) stays small and reviewed.

### 3.3 WebView islands

Only Tiptap editing and the graph. Islands load from bundled local assets; no remote URL, no `server.url`, no CDN or third-party script. Native passes scoped, serializable data and commands over a typed bridge; the island never gets the API key, cookies or the session. Bridge messages are validated and allowlisted; content coming from the server or a page is **data**, never instructions or HTML injected into the page. The editor's saves go back through native/Rust to the server. The lab does not build an island yet; this is Phase 2 proof. If full parity in the stores is demanded before native screens exist, the transitional shell loads the existing React app as **bundled local assets** with a native/Rust transport — never the remote site; Tauri 2 mobile is the fallback shell (§5.6).

### 3.4 Server authority, auth, push, offline

- **Sign-in.** The person enters the server URL and a personal device key, or a short-lived enrollment code if the server adds one. Store it in Keychain/Keystore, never in a WebView, log or crash report. The Rust client sends `Authorization: Bearer`. No cookie/CORS work for the native app; cookies and `Origin` checks for the browser stay unchanged. Approval rules that need a person still need that person's own key (not an agent key or a computer login).
- **Device keys.** One hand-made key per phone with the right role, an expiry and a recognisable name; the server can revoke it; "sign out / revoke this device" exists from day one. Start with a documented convention; do not invent a new auth protocol.
- **Push.** New server work: device registration, APNs/FCM delivery, opt-out and server-side revocation. The first notification is content-free; the app fetches after unlock. Notification content is an owner/privacy decision before code. Not in the lab.
- **Offline.** Not in v1. The core makes it possible later; it does not make it automatic. A cache or on-device copy needs its own security decision and a separate project.

### 3.5 What is real, and what is planned

| Piece | Lab today (this machine) | Production target |
| --- | --- | --- |
| Reference capture and semantic spec | Real: `mobile/reference/today/*`, `mobile/spec/today.json` (empty state) | Every in-scope screen and state |
| Rust core | `factkeep-mobile-core` fixture model + C ABI + 4 tests; no network | `factkeep-mobile` facade + UniFFI + live Bearer/TLS over `store-remote` |
| SwiftUI | Generated Today view + hand-written host harness; macOS `ImageRenderer` render only | Real iOS app + navigation, gestures, haptics, safe areas |
| Compose | Generated Compose scaffold (`TodayScreen.kt`, `TodayModel.kt`, `GeneratedTheme.kt`; not compiled) | Real Android project + Compose UI tests |
| WebView islands | None | Bundled Tiptap and graph islands with typed bridge |
| Push / Keychain-keystore / share | None | Phase 1 spike, Phase 3 v1 |
| Gates | Generate (Swift + Compose), reference contract, Rust tests, Swift host build, host render, visual, static a11y/provenance, generated-Android files; human PENDING; Android NOT BUILT | Plus device UI tests, real a11y walks, perf rig, adversarial review and store dry run |

## 4. The AI migration harness

**Flow.** Reference capture → semantic spec → mapping catalogue → generate → gates → human review → record. The running web app and its reference files are the truth; the spec is the contract; the generator writes code from the contract; gates are separate from the author. A checkpoint ends with code, tests, screenshots/reviews and verdicts in one record. A failed gate cannot be overridden by the agent.

### 4.1 Reference runner

`node mobile/harness/capture-reference.mjs --url http://127.0.0.1:4610 --key "$FACTKEEP_KEY" --out mobile/reference/today` (or `FACTKEEP_URL` / `FACTKEEP_KEY`) drives Chrome headless through `playwright-core` at 390×844 CSS px, DPR 2, light scheme, mobile/touch. It signs in at `/sign-in`, waits for the main region to leave its empty state, then writes `web.png` (780×1688), `web.html`, `web.aria.txt`, `web.txt` and `web.meta.json`. `inspect-reference.mjs` (or a screen-specific extension) reads computed styles/rects into `web.styles.json`. The committed Today reference is the empty state captured on 31 Dec 2026; `readyMs` (2308 ms, including sign-in) is a capture-health number, **not** a performance baseline.

Rules: one reference per screen **state**; empty/data/error each get a capture and a spec, never one screenshot standing in for all. Use empty or invented fixtures — never real client facts, names or keys. Do not commit the key; do not paste it into a spec or HTML. Refresh a reference deliberately (web changed or state added), review the diff, and say so in the checkpoint; never edit the reference image to make a native render pass. Capture runs locally against a live server; it is not a CI job. Chrome path can be set with `CHROME_PATH`.

### 4.2 Semantic spec

`mobile/spec/today.json` (schema 1) is the example:

- `reference`: URL, viewport, paths to the reference files and the web sources that produced them.
- `provenance`: native ids tied to web selectors, role and accessible label (for example `topbar.menu` ↔ `#bar button[aria-label="Show or hide the list of pages"]`). This is how native tests and reviewers find the same control.
- `tokens`: colours, type scale (size, weight, line height, tracking), layout measurements and radii, measured from the web, not guessed.
- `model`: the data shown in this state (topbar copy, greeting, date, eight days with selection, three sections with actions) — the fixture the Rust core derives the view model from.
- `behavior`: default state, actions with intent/control/label, and invariants the screen must always hold. The lab checks the static/model part; device UI tests and the reference walk cover the interaction part later.
- `mapping`: strategy, native targets and **gaps** — the known, intentional differences (fonts, icons, host render, omitted islands). The visual gate does not fail on a listed gap; an unlisted difference is a defect or a new mapping entry.

The spec is written by a person or agent from the captured evidence, not generated from the native code. Adding a state or screen means a new reference + spec first; if a required token or invariant is missing, add it to the spec rather than hard-coding it in the view.

### 4.3 Mapping catalogue

The catalogue is the reusable, opinionated translation from web semantics to native primitives. In the lab it is embodied in the spec tokens/provenance and the generator's templates for Today (topbar, hero, week, section, action). Before a second screen adds bespoke mappings, promote the shared entries to a catalogue file and have the generator consume it; a one-off translation per screen is the failure mode the addendum warns about.

| Web / ARIA / CSS | SwiftUI | Compose | Notes |
| --- | --- | --- | --- |
| Design tokens (hex colour, type size/weight/line height, spacing, radius) | `LabTheme`/`LabTokens` generated constants | Theme/tokens object | Never copy a token into a view; change the spec |
| `#bar` row, icon buttons, `nav.crumbs` | `HStack` + `Button` + `.accessibilityLabel`, header caret | `Row` + `IconButton` + `contentDescription` | Icon-only controls always carry a label; decorative art hidden |
| `h1` greeting, `h2` section titles | `Text` + `.accessibilityAddTraits(.isHeader)` | `Text` + `heading()` semantics | Typography from tokens; tracking where the web has it |
| `.week` group of day buttons with `aria-pressed` | `Button` in `HStack`, `.isSelected` trait, pressed style | `Row` of selectable day buttons | Label is the full date; selected state visible and exposed |
| Section: heading + body + optional action (`button` or `link`) | `VStack`, `Button` with `.isButton` / `.isLink` | `Column`, `Button`/`TextButton` | Action intents come from the spec; no hard-coded copy |
| `dialog` (New task) | `.sheet` / presentation | Dialog / bottom sheet | Phase 2; not in the empty-state slice |
| CSS transition / press feedback | `withAnimation`, `ButtonStyle` (lab: 0.12 s ease-out press scale) | `animate*AsState` / `InteractionSource` | Honour reduced motion |
| Tiptap editor, graph | Bundled local WebView + typed bridge | Same | Permanent islands; no remote site, no API key in the page |

Known gaps to carry until closed: web SVG icons vs native vector paths; Inter/CSS font stack vs SF Pro/Roboto system fonts; macOS host `ImageRenderer` vs iOS; host has no safe areas, status bar, haptics or real gestures; Compose scaffold not compiled here.

### 4.4 Generator

`node mobile/harness/generate.mjs` (no arguments) reads `mobile/spec/today.json` and writes `mobile/swift/Sources/MobileLab/GeneratedTodayView.swift`, `GeneratedTodayModel.swift` and `GeneratedTheme.swift` from the templates in `mobile/swift/Templates/`, plus `mobile/out/generated-trace.json` recording the spec, token groups and generated paths. `node mobile/harness/generate-android.mjs` writes the Compose scaffold `GeneratedTheme.kt`, `TodayModel.kt` and `TodayScreen.kt` under `mobile/android/app/src/main/java/dev/factkeep/mobile/` from `mobile/android/Templates/`, plus `mobile/out/generated-android.json`. `run-gates.mjs` runs both generators. Generated files carry a `GENERATED … do not edit by hand` header; the header on every emitted Android file is part of the `android-generated` check. The Compose output is a scalar Today scaffold, not a compiled Android project. The fix for a bad generated view is a spec or template change followed by regeneration, never a hand edit. Hand-written lab code stays in `main.swift` and `LabIcons.swift` (host harness and vector icons); Android icons are hand-written in `LabIcons.kt`.

### 4.5 Gates

1. **Behaviour.** The reference contract ties the spec to the captured web evidence; Rust core tests cover derived data, sanitisation and refusals; the host `--check` validates the decoded model. In production, generate behaviour tests from the reference and run the same user-visible contract on web (Playwright walk) and native (XCUITest / Compose UI Test or Maestro). The lab's behaviour gate does **not** test taps, navigation, keyboard, IME, gestures or motion.
2. **Visual.** `visual_gate.py` on matched state (see §2.3), plus independent visual review with severity and location against the reference. Matching state means same fixture, viewport, theme and data. Thresholds are the tool defaults unless the spec carries a recorded calibration proposed for owner review (Today: RMSE 27 with a written waiver; human review PENDING). Block on fixable differences; record accepted platform gaps. The lab visual gate compares the host render only.
3. **Accessibility.** Spec-driven static checks now (labels, roles, selected state, headings, hidden decoration, contrast in tokens) and real device walks later: VoiceOver/TalkBack, Dynamic Type/font scale, reduced motion, touch targets and focus order. No device a11y claim from this machine.
4. **Adversarial code review.** Two independent reviewers check generated and hand-written code against the documented architecture: server authority, no key in WebView, untrusted content as data, no hard-coded fact text, no dead code, no duplicated rules outside Rust, generated-not-edited, accessibility semantics, performance pitfalls, secret hygiene. Every finding is recorded; P0/P1 must be fixed; the review is not performed by the author or by the generator. It is manual in the lab (PENDING) and required before a screen counts as accepted in production.
5. **Human review.** The owner (or a named delegate) reads the spec, code, report, side-by-side and running app and decides. `run-gates.mjs` always records this gate as PENDING; it never auto-approves. Feedback is written into the spec, template, mapping or checklist so the next checkpoint needs less oversight. Default mode is human-approved checkpoints; see §4.7 for earned autonomy.
6. **Evidence and rollback.** Each checkpoint keeps tests, screenshots, reports and reviewer verdicts, with a commit; failures block. A native screen that regresses can be flipped back to its local WebView route while the fix lands. The report is the source of truth for what actually ran.

### 4.6 Autonomy metrics

Track from the first checkpoint; the ledger is a planned Phase 1 artifact (for example `mobile/metrics/ledger.jsonl`) and the summary appears in each report. Without a ledger, the autonomy claim is a story, not a measurement.

| Metric | Definition | Why it decides the thesis |
| --- | --- | --- |
| Human minutes per screen | Touch time plus waiting time the person spends on spec, review, fixes and approval | The economic claim is that marginal cost per screen falls |
| First-pass gate rate | Checkpoints that pass every automated gate on the first run ÷ checkpoints | Measures generator/spec quality; low first-pass means the mapping is not reusable |
| Rework rate | Human edits or regenerations per checkpoint after the first generation | Distinguishes a harness from a demo |
| Escaped defects | Defects found after a checkpoint was accepted, by severity | The real cost of trusting a gate that was too weak |
| Drift response | Time and cost to update a screen after a web change: re-capture → spec → generate → gates | Native parity is a moving target; this is the recurring cost |
| Autonomy rate | Checkpoints accepted with no human edit or override ÷ all accepted checkpoints, by risk class | The number that must be earned, never assumed |
| Coverage | Behaviour, visual, a11y and security checks per screen/state versus the spec's inventory | Shows what the gates actually cover; missing states are missing evidence |
| Web-change regressions | Native screens that fail after a web change, caught by the pipeline versus reported by users | Tests whether the reference runner and spec detect change |

### 4.7 Earned autonomy

“Fully automated” is an earned mode, not day one. The default is human-approved checkpoints. Autonomous mode can be enabled only by the owner, per screen or risk class, after a measured track record — for example at least 10 consecutive checkpoints in that class passing all automated gates first time with zero human code edits, zero escaped P0/P1 defects since the last review and a current random human audit — and it is revocable. Autonomy is never granted to auth/key handling, push, WebView bridge/security, store/release changes, a new screen class or a gate/threshold change. Even in autonomous mode the harness keeps the human gate PENDING unless the owner explicitly records a bounded autonomy decision; the report must say which mode ran.

## 5. Phases, exit criteria and fallbacks

| Phase | Scope | Exit criteria | Decision |
| --- | --- | --- | --- |
| 0. Lab vertical slice (this session) | Today empty state: capture → spec → Rust core → generator → Swift host render → Compose scaffold → gates → plan/skill | Automated gates pass (or the report says exactly what fails and why); human review signed; report honest about host render, no Android build and static-only a11y; Android scaffold generated but NOT BUILT | Owner accepts the direction and the harness shape; fixes listed before Phase 1 |
| 1. Toolchain and live-backend spike (2 weeks) | Xcode 27 / iOS 27 and Android SDK/NDK/JDK; Rust cross-compilation; UniFFI; TLS; real sign-in; Today from live server; one native flow on each OS; one local Tiptap island; push dry-run | Both device builds install and run; live auth with per-device key in Keychain/Keystore; TLS with system roots and no exceptions; key revocation works; one native flow and one local island each; baseline metrics recorded; UniFFI/cancellation path proven | Go native / fallback Tauri webview / stop. **First point at which an iOS or Android build may be claimed** |
| 2. Three-screen harness slice (4–6 weeks indicative) | Today with data states; page read + approve/refuse; Tiptap editor island. Full harness: reference runner for states, mapping catalogue v1, generated views on device, all gates incl. adversarial review and human review, autonomy ledger, drift test | Three screens pass every gate on both OS; behaviour tests cover spec; visual review has no open major differences; VoiceOver/TalkBack core walks pass; Today perf bars met vs web on the same device; 0 P0/P1; web-change propagation measured; harness generalises without one-off native glue | Falsification decision: expand native / narrow the companion / fall back to Tauri; set calibrated visual and perf thresholds |
| 3. v1 native companion (within the 3–6 month planning range from Revision 2) | Today, approvals/refusals, Inbox, read/comment, search, quick capture/share, content-free push, settings/devices and sign-out/revocation; Tiptap/graph according to the decision below; browser stays the full editor/admin surface | Store review dry run (TestFlight + Play internal) with reviewer notes; security review; a11y audit; all product bars met on reference devices; crash-free beta ≥ 99.8%; push opt-out and key revocation exercised; owner acceptance | Ship v1; continue migration only where it earns its keep |
| 4. Full port and earned autonomy (months) | Remaining screens one at a time; Tiptap/graph islands; admin/trust/multi-space if owner prioritises; widgets/App Intents where justified; autonomy per risk class; web-change drift monitoring | Every in-scope screen passes gates; autonomy rate target met with zero escaped P0/P1; cost per screen and drift response known; owner signs the next scope | Decide whether the harness is itself the product; otherwise stop migrating screens that do not earn it |

### 5.1 Phase 0 — the lab, and what it does not prove

The lab is a **host-render** slice. It compiles the Rust core for `aarch64-apple-darwin`, links it into a macOS SwiftUI binary, renders Today's empty state with `ImageRenderer` at 780×1688, and compares it with the Chrome reference. It proves the reference → spec → Rust model → native view → visual gate loop works on one screen and that failures are reportable. It does **not** prove an iOS app, an Android app, device layout, safe areas, motion, gestures, keyboard/IME, VoiceOver/TalkBack, networking, Bearer auth, TLS, Keychain/Keystore, push, WebView islands, data states, performance or app size. Phase 0 exits only when the report is honest about all of that, the automated checks pass or are explicitly listed as blockers, and a person signs the visual review.

### 5.2 Phase 1 — toolchain and live backend (2 weeks)

Needs hardware and toolchains this machine lacks: Xcode 27 with iOS 27 SDK and simulators; a current iPhone and a mid-range Android device on Android 17; Android SDK, JDK and NDK r28+; Rust mobile targets; a reachable HTTPS server (real certificate or a tested zero-trust path; no self-signed TLS exceptions). Replace the lab C ABI with UniFFI-generated Swift/Kotlin bindings over a slim `factkeep-mobile` facade; sign in with a personal per-device key stored in Keychain/Keystore; read Today from the live server; read a page; approve and refuse one item; load one bundled Tiptap island; test a revoked/expired key and an expired session; register one push token and send a content-free notification if push policy is approved. Measure the web baseline and the native baseline with the methods in §6.4. Exit only when both platforms run the flow end to end, TLS is clean, and the UniFFI/cancellation and 16 KB-alignment checks pass.

### 5.3 Phase 2 — three screens through the harness (4–6 weeks indicative)

Pick Today with waiting approvals/tasks (data, not only empty), page read with approve/refuse (forms and actions, optimistic vs confirmed writes), and one Tiptap editor island (the hardest UI and the WebView boundary). Run the full loop on both platforms: reference capture per state, semantic specs, mapping catalogue v1, generator, behaviour tests, visual gate + independent visual review, accessibility audit, two adversarial reviewers and owner review. Re-run the web-change propagation test (change a web control, recapture, regenerate, rerun gates) and record the cost. This is the falsification test in the addendum: if each screen needs bespoke native fixes and the gates keep passing while quality needs manual repair, the harness has not generalised.

### 5.4 Phase 3 — v1 native companion

Scope as approved in Revision 2: Today, approvals/refusals, Inbox, read/comment, search, quick capture/share, content-free push, settings and device revocation. The full editor, graph, admin, trust and multi-space setup stay in the browser for v1 unless the owner changes scope. **Open scope question:** whether the Tiptap island ships in v1 or is only proved in Phase 2 and reached from the browser until Phase 4. The plan recommends proving the island in Phase 2 and deciding with real usage; do not silently expand v1. Store accounts, a named native reviewer, reviewer notes explaining the genuinely native capabilities, TestFlight and Play internal testing, a security review, a real screen-reader audit and the product bars in §2.2 are exit conditions. Fallback if full parity is demanded before native is ready: the transitional local-bundled-WebView shell or Tauri 2 mobile — not a PWA.

### 5.5 Phase 4 — full port and earned autonomy

Migrate remaining screens one at a time through the same gates; add the Tiptap and graph islands; add widgets/App Intents only where they earn their place; enable autonomy only by the rule in §4.7; monitor web changes continuously; keep a rollback route for regressed screens. Exit with an autonomy rate and drift cost measured, not asserted, and an explicit decision on whether the migration harness is a product in its own right. Offline and richer push content are separate decisions, not a continuation by default.

### 5.6 Fallbacks and kill criteria

- **Toolchain spike fails** (Rust/UniFFI build or TLS on device too costly, or no native reviewer): fall back to Tauri 2 mobile / a local bundled WebView shell with the same Rust core. Tauri is a bridge, not the destination; PWA stays withdrawn.
- **Harness does not generalise** (bespoke mapping and high rework per screen, gate passes while review finds major defects, drift cost high): narrow native to the few high-value screens and keep the rest as local bundled WebView routes or the browser; do not force a full port.
- **No real devices, toolchains, reviewer or store accounts**: do not proceed past Phase 0/1. Host renders and generated scaffolds are not a mobile release.
- **A gate is too weak to catch a class of defect** (for example visual metrics pass but spacing is wrong): strengthen the gate; an escaped defect requires a new check or test, not a waiver.
- **Owner withdraws the native thesis:** the fallback is the Tauri/local-WebView store app or keeping the browser app; never a PWA packaging of the website.

## 6. Toolchain, build matrix and CI

### 6.1 Build matrix

| Target | Toolchain | Rust target / artifact | Build and test |
| --- | --- | --- | --- |
| Host lab (this machine) | macOS 27 arm64 · Rust 1.99 · Swift 6.4 · Node 24 · Chrome (headless via `playwright-core`) · bundled Python 3.12 with Pillow 12.3 + numpy 2.3.5 | `aarch64-apple-darwin` · `factkeep-mobile-core` as `staticlib` + `rlib`, linked into a host Swift binary | `cargo test --manifest-path mobile/core/Cargo.toml`; `node mobile/harness/run-gates.mjs` compiles Swift with `swiftc` (no SwiftPM in this sandbox), renders `mobile/out/native.png` and runs the visual gate |
| iOS device | macOS + Xcode 27 + iOS 27 SDK; signing identity and provisioning profiles; a named reviewer | `aarch64-apple-ios`; staticlib → XCFramework; UniFFI-generated Swift bindings | Xcode build, XCTest/XCUITest on device, `XCTApplicationLaunchMetric`, Instruments (Time Profiler, Allocations/VM Tracker, Animation Hitches), Accessibility Inspector + VoiceOver |
| iOS simulator | Xcode 27 simulator runtime | `aarch64-apple-ios-sim` (and `x86_64-apple-ios` only if Intel Macs must be supported) | Simulator builds and UI tests in CI; simulator does not replace device for perf or a11y |
| Android device | Android SDK (compile/target 37, min 26 as decided), JDK, NDK r28+, Gradle/AGP; a named reviewer | `aarch64-linux-android`; `cargo-ndk`; 16 KB-aligned `.so`; UniFFI-generated Kotlin bindings | Gradle build, unit tests, Compose UI tests, Macrobenchmark (`StartupTimingMetric`, `FrameTimingMetric`), Perfetto; Accessibility Scanner + TalkBack |
| Android emulator | Same SDK + emulator image | `x86_64-linux-android` (or `x86_64`/`arm64-v8a` image matching host) | Emulator smoke and instrumented tests in CI; not a substitute for the reference device |
| Reference capture (local only) | Node 24, `mobile/harness/node_modules` (`playwright-core` pinned by lockfile), Chrome; a live Factkeep server and a personal key in the environment | — | `node mobile/harness/capture-reference.mjs …` writes `mobile/reference/<screen>/`; rerun deliberately when the web changes; never in CI, never with a committed key |

See [Revision 2 §5](../mobile-build-2026-revision-2.md) for the architecture spike checklist this matrix serves. The Android scaffold in `mobile/android/` is generated code; compiling it is Phase 1 work, not this lab's claim.

### 6.2 CI now and next

The existing [verify workflow](../../../.github/workflows/verify.yml) stays as it is: `cargo xtask verify` on Ubuntu and macOS, Windows tests, and the dependency check. **`cargo xtask verify` does not run the mobile lab**: `mobile/core` is a separate Cargo workspace on purpose, and `run-gates.mjs` is the lab's own gate. Do not report the root verify as mobile evidence, and do not weaken it to make mobile pass.

Proposed (not created by this task) `.github/workflows/mobile.yml`:

- **`mobile-lab` on a macOS runner** (needs `swiftc`/macOS SDK, Node 24, Rust 1.99, Python with Pillow and numpy). Steps: checkout; `cd mobile/harness && npm ci`; `cargo test --manifest-path mobile/core/Cargo.toml`; `node mobile/harness/run-gates.mjs`; upload `mobile/out/` (report, native render, visual artifacts) even on failure. No server, no key, no network: the committed reference and fixture are the inputs. Fails the job if the report has any FAIL or a non-zero exit. Human review stays PENDING; CI cannot approve it.
- **`ios-build` (Phase 1+):** macOS runner with Xcode 27; install Rust iOS targets; build the XCFramework; `xcodebuild` build and test on a simulator; upload test results. Physical-device tests are a separate lane.
- **`android-build` (Phase 1+):** Linux runner with JDK, Android SDK/NDK r28+, Rust Android targets and `cargo-ndk`; Gradle assemble, lint and unit tests; emulator instrumented tests on a runner that supports KVM or a device farm.
- **Nightly `mobile-perf` (Phase 2+):** physical devices or an agreed benchmark rig; measure native and same-device web baselines with the §2.1 protocol; publish to the metrics ledger and fail on a bar regression. Not required on every PR.
- **Store and release (Phase 3+):** protected environment, signing keys and push credentials in the CI secret store, TestFlight and Play internal track submissions, owner approval. No feature OTA; no store secrets in the repository.

**Secret rules.** `FACTKEEP_KEY` and any reference-capture credential stay in the local environment; captures may contain data and must use empty or invented fixtures; no key or private fact is committed, pasted into a report, or put in a WebView. CI never runs the capture. The root repository's protected rules in [AGENTS.md](../../../AGENTS.md) still apply: never weaken a check to make a change pass; ask the owner.

### 6.3 Repository integration

- `mobile/core` stays a separate workspace while it is a lab. If a production `factkeep-mobile` facade joins the root workspace, it must follow [factkeep-change](../../../.agents/skills/factkeep-change/SKILL.md): boundary in `xtask/src/boundaries.rs`, contract where appropriate, tests, and the spec/archive process. Do not quietly change the root verify job as part of a lab experiment.
- Reference captures are reviewable evidence, not build inputs to the web app. Treat changes to `mobile/reference/` as deliberate re-baselining; include the before/after images in review.
- The lead/owner decides when `mobile-lab` becomes a required check. Until then it runs as its own job and its report stands alone.

### 6.4 Measuring quality and performance against web

**Protocol.** Freeze a fixture and the screen state. Build native release, run the web client on the same device/network (Safari on iOS, Chrome on Android; 390×844 CSS px). Warm both once, then 10 measured runs: native launch from terminated and warm, and web from fresh navigation/home-screen open. Capture traces on the same machine. Report median, p95, device, OS, build, commit hash, fixture and date. For behaviour, run the same scripted walk (Playwright on web; XCUITest/Compose UI Test or Maestro on native) and compare the resulting state against the spec and server. For visual, capture matched screenshots at the reference size/DPR and run the same visual gate plus independent review. For accessibility, run VoiceOver/TalkBack walks and platform audits on both, not only native. For network, record request counts and bytes for the same data. For memory and energy, use platform instruments on both.

**Tools.** Web: Playwright traces/harness timings, Chrome DevTools performance trace and Lighthouse; Safari Web Inspector/Instruments for iOS web. Native iOS: XCTest launch/scroll metrics, Instruments, Accessibility Inspector. Native Android: Macrobenchmark, Perfetto, Compose UI Test, Accessibility Scanner. Lab: `web.meta.json` (`readyMs`), `generated-trace.json`, `visual_gate.py` metrics and artifacts, `run-gates` report. The lab's `readyMs` includes automated sign-in and a wait, so it is a capture-health number, not a cold-start baseline.

**Decision rule.** A screen is not accepted on a green visual metric alone: the behaviour walk, visual review, accessibility audit, security review and human sign-off must all be recorded. A performance claim is not accepted from the lab or from a simulator; it needs the reference device and the same-device web baseline. If the web baseline beats the native budget, the native work continues; if the absolute guardrail fails, the bar fails even when native beats web.

## 7. Environment limits: what cannot be run here

This machine (macOS 27 arm64, Rust 1.99, Swift 6.4, Node 24, Chrome, one Rust target `aarch64-apple-darwin`) can run the **lab**: reference capture against the local server, the Rust core on the host, `swiftc` compilation of the macOS host harness, the macOS SwiftUI `ImageRenderer` render, the visual gate, and generated-file checks. It **cannot** run:

- **No Xcode, iOS SDK, simulator or device.** SwiftUI code cannot be compiled for iOS; no `xcodebuild`, XCTest/XCUITest, VoiceOver, safe areas, haptics, real gestures, Dynamic Type or iOS launch/scroll measurement. The host render is macOS SwiftUI, not iOS.
- **No Android SDK, Java, Gradle, NDK, emulator or device.** Compose files can be generated but not compiled, tested, run, screenshotted or audited. `mobile/android/` is a scalar Compose scaffold plus templates/icons; the report must say **NOT BUILT**.
- **No mobile Rust targets, NDK or cross-compilation.** `factkeep-mobile-core` is built for the host only; no `.so`, XCFramework, 16 KB alignment check or TLS-on-device check can run.
- **No Keychain/Keystore, APNs/FCM, store accounts, signing, TestFlight or Play.** Auth, push, key lifecycle and store review are unverified.
- **No network path in the lab core.** The Rust core does not call the live server; `factkeep-store-remote`, Bearer auth, TLS and system roots are production/Phase 1 work. The live server is only used by the reference capture on localhost.
- **Only the Today empty state.** Data, loading, error, stale and session-expired states, other screens, Tiptap and graph islands, motion and gestures are out of scope for the lab.
- **Only static accessibility and behaviour checks.** VoiceOver/TalkBack, focus order, touch ergonomics and real interactions are PENDING until Phase 2.
- **No performance, memory, size, battery or crash evidence** for a mobile app. Numeric bars in §2.2 are initial budgets, not measurements.
- **Tooling quirks here:** SwiftPM cache is not writable, so the harness uses `swiftc` directly; the system `python3` lacks Pillow/numpy, so the visual gate runs with the bundled runtime (`~/.dsh/dsh-runtimes/dsh-primary-runtime/dependencies/python/bin/python3`) or through `run-gates.mjs`.

**Claim discipline.** A report, commit or message from this machine may say: Rust core tests pass; the host SwiftUI render was compared with the web reference; the generator and gates ran; Android Compose was generated but not built; human review is pending. It may not say: the iOS app builds/runs, the Android app builds/runs, VoiceOver/TalkBack passes, performance is at least web, or the app is store-ready.

## 8. Risks and mitigations

| Risk | Why it matters | Mitigation |
| --- | --- | --- |
| Host render mistaken for an iOS app | A green lab report could be quoted as a phone build; the gap is invisible to non-authors | Fixed wording in report, plan and skill; Phase 1 is the first real build; no store/perf/a11y claims before devices |
| AI overconfidence and false success reports | VISTA found agents reporting success after failed checks; long-horizon native tasks are hard | Gates run independently of the author with non-zero exits; no auto-approval; adversarial reviewers; human sign-off; escaped defects trigger a new check |
| Host-vs-device visual drift | macOS `ImageRenderer` differs from iOS in fonts, safe areas and chrome; tuning the host only can mislead | Device screenshots and calibration in Phase 1/2; list host differences in `mapping.gaps`; never widen thresholds to pass; visual review on device |
| Generator overfits Today | A one-screen demo can look automated while every new screen needs bespoke code | Second and third screens (data, form/actions, Tiptap) before generalising; promote mapping to a catalogue; track human minutes and rework per screen; narrow or fall back if it does not generalise |
| Web app keeps moving | Native parity drifts with every web change; users report regressions | Spec + reference re-capture and drift gate; regenerate and diff; contract tests; record web-change response cost; rollback to local WebView route |
| Two UIs and native maintenance cost | Swift, Kotlin, Rust, two release pipelines and two a11y surfaces; one owner | Shared Rust core, small native surface, migrate only screens that earn it, keep browser for full admin/editor; named reviewer; timebox the spike |
| Rust mobile build, UniFFI, TLS, 16 KB pages | Existing crates are not a mobile SDK; `store-remote` and platform roots are unproven on phones | Phase 1 spike before committing; slim facade; pin UniFFI 0.32.x; async cancellation; verify aws-lc-rs targets, system roots and `.so` alignment; fallback trigger |
| Visual gate too weak or too strict | Pixel metrics can pass meaningful differences or fail acceptable font/AA differences; no single threshold fits every screen | Documented defaults + region gating + independent visual review; one judgment gate, not only numbers; threshold changes owner-approved; metrics alone never approve |
| Accessibility regression in generated code | Labels/roles can be generated but focus, Dynamic Type, gestures and screen-reader order still break | Spec a11y invariants + static checks + real VoiceOver/TalkBack walks + human audit; a11y is a blocking gate for every screen |
| WebView island security | Tiptap/graph are web content with a bridge into native; a key leak or remote load would break the model | Bundled assets only, CSP, typed validated bridge, no key/cookies in the page, server content treated as data, no HTML injection; adversarial security review; rollback to browser if the island cannot be made safe |
| Device key theft or revocation failure | A phone key is a person's credential; keys in logs or crash reports leak access | Per-device personal key with expiry and recognisable name; Keychain/Keystore; no key in WebView, logs or crash reports; TLS only; server-side revocation and sign-out from day one |
| Push leaks sensitive facts | Lock-screen content may reveal facts to anyone nearby | Content-free v1 notifications, fetch after unlock; opt-out; per-device revocation; explicit owner privacy decision before code |
| Reference captures leak data or keys | Captures may include real facts, private names or the key; repo rules forbid client/private data | Empty/invented fixtures only; never commit the key; review captures; no real client names, private numbers or home paths; captures are local and guarded |
| Offline/scope creep | Offline reading conflicts with the rule that no page remains after access ends; rich editor/admin expands the port | Explicit non-goals; separate security decision for any cache; v1 scope approved in Revision 2; owner decision for Tiptap island in v1 |
| Android scaffold diverges silently | Generated but uncompiled code can rot | Report NOT BUILT; compile + test in Phase 1; don't count generation as progress; share specs/tokens across targets |
| Toolchain and dependency churn | Xcode/iOS 27, Android 17, UniFFI, Compose, Tauri versions move quickly | Pin versions and lockfiles; review before each phase; keep fallback; re-check platform rules at each decision point |
| Store review and staffing | Thin-wrapper rejection, no native reviewer, store lead times (Play 12 testers/14 days for new personal accounts) | Native-first shell with real native capabilities; reviewer notes; open accounts early; named native reviewer; fallback to Tauri/WebView only with eyes open |
| Performance bars unmeasured or gamed | A native app can feel slower if cold start or WebView islands dominate; both-slow comparisons hide it | Absolute guardrails + same-device web baseline + 10-run protocol + traces; measure in Phase 2/3 before v1; release builds only |
| Autonomy outruns evidence | Enabling autonomy too early turns gate gaps into shipped defects | Earned-mode rule (§4.7), per-class track record, owner opt-in, random audits, revocation, never for security/auth/push/bridge/store; ledger from first checkpoint |

## 9. Decision points and open items

### 9.1 Decisions already taken (for reference)

- Architecture: Rust core + native SwiftUI/Compose views + local bundled WebView islands for Tiptap/graph; server authority (Revision 2). PWA is withdrawn as a product strategy.
- First investment: the migration/verification harness and a three-screen slice; human-approved checkpoints by default; autonomy is earned (pipeline addendum).
- v1 scope from Revision 2: Today, approvals, Inbox, read/comment, search, share capture, push; full editor, graph, admin, trust and multi-space setup stay in the browser. Offline is not in v1.

### 9.2 Decision points ahead

| When | Decision | Owner / evidence | Recommendation |
| --- | --- | --- | --- |
| End of Phase 0 (this lab) | Accept the direction and the harness shape; resolve any failing or disputed gate; confirm human visual review of Today | Owner; report + side-by-side + this plan | Fix mapping/layout issues to pass the gate at the committed thresholds; do not loosen thresholds; sign the human gate separately |
| End of Phase 1 (2-week spike) | Is the native toolchain viable enough to continue? Fund Phase 2 or take the fallback? | Owner + native reviewer; device builds, TLS/auth, UniFFI, baseline | Go native if both devices run the flow end to end and the core stays slim; otherwise Tauri/local-WebView fallback, not PWA |
| End of Phase 2 (three screens) | Does the harness generalise? Expand, narrow, or fall back? What calibrated visual/perf thresholds and autonomy mode? Is the Tiptap island in v1? | Owner; human minutes, first-pass, rework, drift, escaped defects, device audits, bar results | Expand native only if first-pass is healthy and rework is low; keep browser for editor/graph in v1 unless the island proves itself; autonomy only per §4.7 |
| Before Phase 3 build | Native reviewer and store accounts; push content policy; device-key convention; offline (no); data/privacy review | Owner | Name a reviewer and open accounts first; content-free push, per-device revocable keys, no offline in v1 |
| Before any autonomous mode | Which screen/risk class is eligible, what audit and revocation apply? | Owner; ledger evidence | Default human-approved; require a measured track record and a revocable bounded opt-in |
| Before Phase 4 / full port | Should the harness be a product? Which remaining screens earn native? | Owner | Decide deliberately; a general web→native migration system is a larger product than Factkeep mobile |

### 9.3 Assumptions to reconcile at handoff

- **Visual gate status.** The gate is the arbiter, not any summary in a message. The final lab report shows the visual gate PASS only under the recorded Today RMSE 27 waiver (default 16 fails at 26.70); every other check is at its default and passes. The waiver is a lead-recorded per-screen calibration **proposed for owner review**, and human review is PENDING — it is not yet owner-confirmed and must not be quoted as a clean default pass. The owner should accept or reject the waiver and the visual result at handoff; never lower thresholds to make a build pass. (See the handoff snapshot in §10.2.)
- **Performance budgets** in §2.2 are provisional until the Phase 1 same-device web baseline; the relative rule is fixed now, the absolute numbers may be tightened by the owner.
- **CI** (`mobile.yml`) is a proposal; this task did not create it, and the root `cargo xtask verify` does not cover `mobile/core`.
- **Mapping catalogue** is currently the Today spec tokens/provenance + generator/templates; the standalone shared catalogue is a Phase 2 deliverable. The generator emits Swift and a Compose scaffold; the Compose output is not compiled here.
- **Today spec is the empty state only.** Data states need new captures and specs; do not treat the empty-state visual pass as covering them.
- **Tiptap/graph islands and all device work** are unproven here; the Tiptap-in-v1 scope question is open (§5.4).
- **Reference freshness.** The Today reference was captured from the live server at 390×844 on 31 Dec 2026; re-capture if Today's empty state changes, and review the diff.

## 10. Sources and evidence

### 10.1 Sources

**Design and research in this repository:** [Revision 2: Rust core, native views](../mobile-build-2026-revision-2.md) · [AI migration pipeline addendum](../mobile-build-2026-pipeline.md) · [first brief and framework research](../mobile-build-2026.md) · [limits](../../limits.md) · [AGENTS.md](../../../AGENTS.md) · [factkeep-change skill](../../../.agents/skills/factkeep-change/SKILL.md).

**Factkeep baseline:** [web/package.json](../../../web/package.json) and the 374 non-test files / 151 test files / 895 passing tests measured 31 Dec 2026; [caller.rs](../../../crates/server/src/caller.rs) for Bearer handling; [store-remote client](../../../crates/store-remote/src/client.rs) for Bearer/`ureq`/`rustls`/platform verifier; [core](../../../crates/core/Cargo.toml), [contract](../../../crates/contract/Cargo.toml), [app](../../../crates/app/Cargo.toml), [team](../../../crates/team/Cargo.toml); [apps/web verify workflow](../../../.github/workflows/verify.yml); [Today capture](../../../mobile/reference/today/web.meta.json) and [Today spec](../../../mobile/spec/today.json).

**Lab record:** [Experiment 01 — Today](experiment-01-today.md) · [lab README](../../../mobile/README.md) · **lab artifacts:** [`mobile/harness/capture-reference.mjs`](../../../mobile/harness/capture-reference.mjs) · [`generate.mjs`](../../../mobile/harness/generate.mjs) · [`generate-android.mjs`](../../../mobile/harness/generate-android.mjs) · [`check-reference.mjs`](../../../mobile/harness/check-reference.mjs) · [`run-gates.mjs`](../../../mobile/harness/run-gates.mjs) · [`visual_gate.py`](../../../mobile/harness/visual_gate.py) · [`mobile/core`](../../../mobile/core/src/lib.rs) · [`mobile/swift`](../../../mobile/swift/Sources/MobileLab/main.swift) · [`mobile/android`](../../../mobile/android/app/src/main/java/dev/factkeep/mobile/TodayScreen.kt) · [`mobile/spec/today.json`](../../../mobile/spec/today.json) · `mobile/out/report.json` / `report.md`.

**External evidence for the thesis (see the research docs for full citations):** Shopify Helix and the move back to Swift/Kotlin; 1Password's shared Rust core; Signal's `libsignal`; VISTA benchmark and Android Bench 2.0 on agent reliability; UniFFI, `rustls-platform-verifier`, Android 16 KB page guidance. Versions and store rules are as of 31 December 2026; re-verify before each phase.

### 10.2 Lab snapshot at handoff

As recorded in `mobile/out/report.json` (generated 2026-12-30T22:12:59Z) after the lead's final integration, and inspected read-only at handoff:

- **Status:** `automated gates passed; human review pending`.
- **PASS (11 automated gates):** `generate` (spec → SwiftUI + Compose), `reference-contract`, `core-tests` (4 tests: model derivation, sanitization, errors, C ABI), `core-build`, `swift-build` (host SwiftUI executable linked to the Rust staticlib), `behavior` (8 days, selected day index 1, 3 sections, 2 actions), `render` (native PNG 780×1688 in 79 ms), `visual` (pass under the Today RMSE 27 waiver; see below), `a11y-generated` (6 SwiftUI label sites / 5 Compose `contentDescription` sites; no remote URLs), `android-generated` (Compose target generated; **not compiled** — no Android SDK/Java), `provenance` (13 native nodes mapped to reference labels).
- **PENDING:** `human-review` — the owner must inspect `mobile/out/gates/visual/side-by-side.png` and `diff-heatmap.png`; the report says the render is not an iOS build and the RMSE 27 waiver is visible and pending review. `run-gates.mjs` never approves this gate.
- **Visual detail:** global MAE 4.46, RMSE 26.70, SSIM 0.935, withinTolerance 0.967; content MAE 49.67 / content within 0.602; alignment (0,0). Thresholds in force: MAE ≤ 6, RMSE ≤ 27 (Today waiver; default 16), SSIM ≥ 0.90, within ≥ 0.90, content MAE ≤ 90, content within ≥ 0.35, alignment shift ≤ 0. Artifacts are in `mobile/out/gates/visual/`: `metrics.json`, `side-by-side.png`, `diff-heatmap.png`. The waiver is lead-recorded and proposed for owner review; it is not owner-confirmed and human review remains open.
- **Command evidence:** `CARGO_HOME=/tmp/fk-cargo-home cargo test --manifest-path mobile/core/Cargo.toml` → 4 passed, 0 failed. `pnpm --dir web test` → 151 files, 895 tests passed (baseline; unchanged by this lab). `web.meta.json` records `readyMs` 2308 for the capture (includes automated sign-in and a wait; not a cold-start baseline).
- **Environment caveat in the report:** host is macOS arm64; SwiftUI `ImageRenderer`; no Xcode/simulator; no Android SDK; Android Compose is generated but not compiled. No iOS or Android build, device, VoiceOver/TalkBack, performance, push, store or WebView-island evidence exists from this lab.

