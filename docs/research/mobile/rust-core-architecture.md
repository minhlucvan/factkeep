# Rust core, headless UI and native adapters — target architecture

**Status:** direction recorded 31 Dec 2026 (owner: *“build a good core in rust, doing the app, state management, store, headless ui, and adapter to native views and native api… share most of layers and keep native thing be native and optimize by platform”*). This is the architecture the mobile app now builds toward; it is **not yet fully implemented**. Phase 0 (renderer vocabulary) is round 19; Phase 1 (Rust foundation) starts now; the remaining phases are listed in §7. The release-1.0 goal stays active and the M0 owner items (Xcode/iOS, devices, accounts, HTTPS host, sign-off) are unchanged.

## 1. The rule

- **Rust is the app.** One shared implementation owns *what Factkeep does*: domain rules, state, navigation, screen composition, copy and formatting, validation, asynchronous work (transport), session/key rules, error/empty/busy states, and the **headless UI tree** that says what a screen must show and what each control does.
- **Native is the renderer and the platform adapter.** SwiftUI and Compose own *how it looks and feels* and everything only the platform can do: design-system rendering, layout, scrolling, gestures, animation, accessibility, keyboard/focus/text scaling, secure storage (Keychain/Keystore), notifications, share sheet, WebView, deep links, lifecycle/background, haptics, clipboard. Native renderers map semantic nodes → design-system components; platform optimizations live there.
- **UniFFI is the only boundary.** No shared UI code is generated pixel-wise; no domain logic is duplicated in the shells. Shared = Rust crates + one token source (`mobile/design/tokens.json`) + one headless UI schema. Native = renderers + platform APIs.

## 2. Target layers

```text
                      ┌──────────────── Rust (shared) ────────────────┐
  mobile/core         │  state · reducer · store · selectors          │
                      │  headless UI model + screen presenters        │
                      │  actions/effects planner · ports (traits)     │
  mobile/live         │  transport effect executor: HTTP(S) /v1       │
  mobile/uniffi       │  MobileApp facade (UI tree, actions, effects, │
                      │  port callbacks)                              │
                      └───────────────────────┬───────────────────────┘
                                              │ UniFFI (JSON UI tree + actions + callbacks)
              ┌───────────────────────────────┴───────────────────────────────┐
  Swift host  │ Renderer: UiNode → FK kit        PlatformAdapter: Keychain,     │
  (SwiftUI)   │ native nav/scroll/a11y/text      notifications, share, WKWebView,│
              │                                  links, lifecycle, haptics     │
              ├───────────────────────────────────────────────────────────────┤
  Android     │ Renderer: UiNode → Fk kit        PlatformAdapter: Keystore,    │
  (Compose)   │ native nav/scroll/a11y/text      notifications, share Intent,   │
              │                                  WebView, intents, lifecycle   │
              └───────────────────────────────────────────────────────────────┘
```

## 3. Ownership — what lives where

| Concern | Rust core (shared) | Native shell |
| --- | --- | --- |
| Domain rules, ordering, counts, selection | **yes** | no |
| App state (`AppState`), reducer, events, navigation/back stack, tabs | **yes** | no (views observe only) |
| Screen composition (what appears, order, which actions exist, enabled/busy) | **yes** — headless UI tree | no (renderer maps nodes to kit components) |
| Copy, labels, formatting (names, `N keys`, `made … · ended …`, status labels, errors, empty states) | **yes** — in presenters | native-only strings only (OS permission dialogs, system share sheet) |
| Accessibility labels/hints/roles/order semantics | **yes** — carried on nodes | applies traits/focus/VoiceOver/TalkBack; tests real speech |
| Data + transport (`/v1`, Bearer, retries/timeouts, error mapping, single-flight gate) | **yes** — `mobile/live` | optional platform network port only where TLS/proxy/pinning needs it (not phase 1) |
| Async orchestration (connect, first load, refresh, auto sign-in, sign-out, end key, approve/refuse, threads, search, edit save, capture) | **yes** — actions → effects → results | no |
| Dialogs, toasts, banners, composer/reason/edit drafts, validation | **yes** — state + UI tree overlays | renders native alert/sheet/toast; sends actions |
| Form input | committed model, validation, errors | text buffer/caret/focus/keyboard (native), sends change events (debounced) |
| Session + saved sign-in | **yes** — what is saved/cleared and when | **SecureStore port**: Keychain / Android Keystore; never Rust sees raw OS APIs |
| Push / notifications (policy, content-free payload) | **yes** — registration/opt-out state | **adapter**: permission prompt, token registration, display; server work separate |
| Share capture | **yes** — capture form/state | **adapter**: present share sheet, deliver shared text/URL as an event |
| Tiptap editor island | **yes** — draft/version/conflict/save decisions | **adapter**: WKWebView / Android WebView + toolbar chrome; bridge events |
| Deep links / lifecycle / background | **yes** — navigation/refresh decision | **adapter**: deliver URL, foreground/background events |
| Rendering, layout, scrolling, gestures, animation, transitions, theming | no | **yes** — design-system kit (`system.md`, generated `tokens.json`) |
| Haptics, clipboard, system share, file pickers, biometric prompts | policy only | **yes** — adapters |
| Tests | reducer, selectors, presenters, golden UI trees, action coverage, fake ports | renderer snapshots/gallery, a11y static, emulator walk, platform adapter tests |

## 4. Headless UI contract

**Semantic, not pixel.** Rust describes a screen as a tree of meaning; the renderer picks the native component, layout and animation from the design system.

- **`UiTree`** (JSON, `schema: 1`, deterministic): `screen` id, `title`, `topbar` (`title`, `back?`, `actions[]`), `banner?`, `tools?` (Today pills), `body: [UiNode]`, `overlay?` (`toast?`, `dialog?`), `tabbar?` (`selected`, `badge`), `a11y` (`announce?`).
- **Node kinds map 1:1 to `mobile/design/components.json` building blocks** (the design-system inventory is the renderer's vocabulary): `section` (+ trailing count/action), `card`, `heading` (role), `text` (role/tone), `row` (kind: waiting/task/news/info/settings/history/thread/device/key; leading icon or avatar; title, summary, meta, chips, trailing chevron or button; tone; enabled; action; a11y), `chip`, `button` (primary/secondary/danger/quiet/smallDanger/link; icon; enabled; busy; action), `iconButton`, `field` (text/textarea/search/secure; label, value, placeholder, helper, error, action), `propertyList`, `statGrid`, `dayStrip`, `emptyState`, `keyPill`, `divider`.
- **Actions are data**: `{ "id": "<event>", "params": {…} }` — reuse the existing event vocabulary (`tab`, `selectDay`, `openItem`, `openPage`, `back`, `approve`, `refuse`, `later`, `saveEdit`, `cancelEdit`, `editPage`, `openDevices`, `endKey`, `signOut`, `refresh`, `openSearch`, `find`, `openJournal`, `openGraph`, `openMembers`, `openTrust`, `openTasks`, `openTask`, …) plus form `fieldChanged`/`submit` and platform intents (`openShare`, `openWebView`…). A Rust test asserts every action emitted by a presenter is dispatchable.
- **Dialogs/toasts are state** (today some live in shell state: sign-out/end-key/reset confirms, refuse reason, composer). They move into the model and appear in `overlay`; the native renderer shows the platform alert/sheet/toast and dispatches confirm/cancel.
- **Forms**: committed value, validation and error live in Rust; the renderer owns the text buffer, caret, focus and keyboard and sends `fieldChanged` on change (debounced) / `submit` on commit. Headless tree carries label/placeholder/value/helper/error/enabled.
- **Platform overrides are renderer-only**: native alert styling, share sheet, keyboard, WebView, lazy containers, pinned bars, transitions. Content, order, labels and actions are fixed by the tree. Per-platform metrics (insets, bar heights, targets) come from `tokens.json → platform`.
- **Golden tests**: every presenter gets deterministic golden JSON under `mobile/core/tests/golden/` for its main states (empty/loading/error/ready/signed-out), and the renderers get a node-kind coverage fixture (gallery) so an unknown `kind` fails loudly.
- **No secrets in the tree**: the key never appears in `UiTree`, state JSON, logs or snapshots (tested).

## 5. Store, effects, ports

- **`Store`** (Rust): single owner of `AppState` + `revision` + pending effects. `dispatch(action)` reduces state, plans effects, and produces the next `UiTree`; async effects complete on worker threads and post results back through the same reducer. One in-flight gate/epoch/cancellation (today the Android view model's `LiveCallGate` and Swift's ad-hoc busy flags) lives here.
- **`Effect`**: `Connect{address,key}`, `Refresh`, `EndKey{id}`, `Approve{id}`, `Refuse{id,reason}`, `ThreadComment/Reply/Resolve/Reopen`, `Find`, `SaveEdit`, `Capture`, `RefreshAll`, `PersistSession`, `ClearSession`, `RegisterPush`, `PresentShare`, `OpenWebView`, `DismissWebView`, … Each effect has one executor: transport (Rust) or a port (native).
- **`Ports`** (traits in Rust, implemented natively via UniFFI callback interface): `SecureStore { load, save, clear }`, `Clock`, `Notifications` (future), `Share` (future), `WebViewHost` (future), `DeepLinks`, `Lifecycle`, `Haptics`, `Clipboard` (as needed). Rust holds `Arc<dyn Port>`; tests use in-memory fakes.
- **The “store”**: session (address + key) via `SecureStore`; workspace state in memory; preferences (appearance) stay native; an offline cache/outbox, if 1.0 needs it, lives in Rust with persistence through a port.
- **Threading / FFI**: UniFFI calls stay fast and non-blocking — dispatch mutates state and returns the current `UiTree`; effects run off-thread; the shell is notified by a listener callback (`on_ui_changed(revision)`) and pulls `ui_json()` (or receives the tree). The shell renders immutable snapshots.
- **Security**: key handled only by Rust/store + the native secure-store port; never in `UiTree`/logs; native text field holds typed input until the commit action.

## 6. Native adapters and platform optimization

- **Swift host** (`mobile/swift/Mvp/`): `UiRenderer` — a SwiftUI `switch` over node kinds → FK kit components; native `NavigationStack`-style transitions/tab bar/sheets/alerts; `PlatformAdapter` implements the ports (Keychain, UNUserNotificationCenter, UIActivityViewController, WKWebView, openURL, lifecycle notifications, haptics). The macOS lab host keeps `--live/--snapshot/--gallery` entry points.
- **Android** (`mobile/android/mvp/`): `UiRenderer` — Compose `switch` over node kinds → Fk kit; `LazyColumn`/`LazyRow`, native Back handling, text scaling, TalkBack; `PlatformAdapter` implements the ports (Android Keystore, NotificationManager/FCM, share Intent, WebView, intents/deep links, lifecycle, haptics).
- **Platform optimization is expected, not a violation**: lazy containers, stable IDs/diffing, pinned action bars, native transitions/sheets, platform spacing from `tokens.json → platform`, Android font scale vs Swift Dynamic Type, desktop-host affordances on macOS. The same tree must produce the same *content, order, labels and actions* on both.
- **What stays native even if the core could describe it**: system permission dialogs, share sheet, keyboard/IME, WebView rendering, notifications, secure storage, clipboard, haptics, deep links, lifecycle, OS accessibility settings, font rendering/scaling, scrolling/gestures/animations.

## 7. Migration plan (incremental; the app stays green)

**Today** (start of round 19): `mobile/core` = `AppState` + event reducer + 12 tests (fixture and live states); `mobile/live` = transport + `LiveCore` + 113 tests; `mobile/uniffi` = `AppHandle`/`LiveApp` JSON (`state_json`/`dispatch`); shells own orchestration: Swift `AppStore` (~770 lines: live calls, dialogs, composer/edit drafts, busy), `LiveBackend`, `Models` (~620 lines), ~157 raw font calls; Android `AppViewModel` (~486 lines: connect form, auto sign-in, `LiveCallGate`, capture form), duplicated state models, shell-side labels (`deviceRowLabel`, `kindLabel`, `devicesCountText`, `otherKeysHeading`, `liveStatusLabel`, `fkDeviceRowLabel`, …).

| Phase | What | Exit criteria |
| --- | --- | --- |
| **0 — now (R19)** | Renderer vocabulary: tokens.json → generated themes, component kit, gallery, handbook, parity gate | `design-system-gate` PASS (tokens/contrast/sync/inventory/handbook/gallery); both shells read generated tokens |
| **1 — R19/R20** | Rust foundation: split `mobile/core` into `state`/`store`/`headless`/`presenters`/`effects`/`ports`; typed `UiTree` model; presenters for a vertical slice (Today, Settings, Devices); golden JSON; action coverage; fake ports; **additive** — existing `AppState`/event JSON/UniFFI unchanged | `mobile/core` tests green; 12 existing + new tests; `cargo test` for `mobile/live` still 113/113; golden trees reviewed; no shell change required |
| **2 — R20/R21** | First screen rendered from Rust on both shells: add UniFFI `MobileApp` (`ui_json`, `dispatch`, `on_ui_changed`, port callbacks); Swift + Android `UiRenderer` render **Today** (then **Devices**) from the tree using the kit, reachable in parallel/flag; visual parity vs the 97-entry baseline; renderer node-kind fixture | same content/actions/screenshots as the existing Today/Devices; baseline unchanged; gallery/coverage test; no domain copy in the renderer |
| **3 — R22** | Orchestration moves: `Store` owns session/auto sign-in/connect/refresh/pending gate/dialogs/toasts; effects + `SecureStore` port replace shell-side live logic; shells become thin (dispatch + render) | Swift `AppStore`/`LiveBackend` live logic and Android `AppViewModel`/`LiveCallGate`/`SignInStore` logic removed or reduced to renderer state; Keychain/Keystore still pass; live smokes + emulator walk green |
| **4 — R23+** | Migrate all screens (Inbox, Review, Page + threads/history, Capture, Search, Journal, Graph, Members, Trust, Tasks, Task, Edit, SignedOut/error); delete duplicated state models (`Models.swift` state parts, `AppState.kt`, `StateJson.kt`) and shell copy; gate: no domain labels/state logic in shells | each screen rendered from UiTree; old view code deleted; specs/anchors/evidence updated; parity gate + action-coverage green |
| **5 — with 1.0 features** | Build new features on the core: HTTPS/session expiry (core), push ports, share capture port, Tiptap WebView port (+ core draft/conflict), offline queue/cache; platform optimization/a11y/perf; release build; iOS when unblocked | 1.0 plan M1–M4 items on the new core; owner sign-off |

**Gates at each step**: existing `mobile/core` + `mobile/live` tests (12 + 113) and their smokes; new headless golden/action-coverage tests; `mobile/harness/design-system-gate.mjs`; `spec-gates.mjs`; `check-snapshots.mjs` (97-entry baseline); `mobile/mvp/smoke.sh`; `cargo xtask check`; no key in tree/logs; `cargo xtask verify` when disk allows.

## 8. Risks and mitigations

- **Big-bang rewrite** → vertical slices, parallel render, baseline/screenshot parity, keep `AppState`/event contract until the replacement is proven.
- **FFI per-interaction cost** (tree JSON + dispatch) → trees are a few KB; dispatch returns the next tree; debounce text; stable node ids; if profiling shows cost, move hot operations (text change) to a native buffer and commit on submit — measured in the perf pass.
- **Native fidelity vs shared UI** → semantic nodes + native renderers; platform overrides only in renderers; both-shell screenshots + design review; gallery node coverage.
- **Shell state duplication during migration** → one owner per field table (§3); freeze new UI logic in shells; scan for domain strings in shells in phase 4.
- **Testing the boundary** → Rust golden trees from deterministic fixtures/replay transport; fake ports; renderer fixtures for every node kind; adapter contract tests.
- **Goal/owner dependencies unchanged** → Xcode/iOS, physical devices, Apple/Play accounts, real HTTPS host, store signing, sign-off.

## 9. What this changes in the release-1.0 plan

Add **M1-B — Rust app core, headless UI and native adapters** as a workstream alongside the owner-blocked M0 items: phases 0–1 now; phases 2–4 across the next rounds; new 1.0 features (push settings, share capture, Tiptap island, session expiry, offline) are built as *Rust presenter + effects/ports + renderer blocks*, never as screen-local logic. Feature work after phase 2 is cheaper because each screen is a Rust presenter + a thin renderer + design-system blocks.
---

## 10. Review outcomes and lead decisions (31 Dec 2026)

Independent review: [rust-core-architecture-review.md](rust-core-architecture-review.md) (mobile-planner, task-67) — **approve the direction; do not freeze as-is**. The decisions below resolve its open questions and supersede earlier text where they differ.

### 10.1 Priority and phasing — core-first, features on the new core, no second stack

- **Core-first, but 1.0 is not deferred behind the full port.** The walking skeleton and first slice come first (see 10.2); **new 1.0 features (session expiry, share capture, push, Tiptap island, HTTPS/session handling) are built on the new core** (Rust presenter + effects/ports + renderer blocks) as it lands — not twice. Feature work that is already built and stable stays until its screen migrates. No new shell-local logic for new features.
- **Revised phases:**
  - **P1 (this round, narrowed):** headless model + presenters over the **existing `AppState`** (pure), action registry, goldens, thin `Store` over the existing dispatch, effect/port **types + fakes**; no `LiveCore` split yet. (In flight: Today/Settings/Devices presenters.)
  - **P2 (next): walking skeleton + first navigable slice behind one flag on both shells** — one presenter → tree JSON → SwiftUI + Compose renderers → one worker effect + listener + one secure-store read. Slice = **Today (ready/loading/offline/signed-out) + Devices (confirm dialog, async end-key, toast) + Settings connect form (secure key, validation, connect, error)**. This proves lists, forms, dialogs, async effects and secure input before hardening.
  - **P3:** one session owner — `Store`/session state machine, effect scheduler, ports; remove `LiveCallGate`/`SignInStore` and Swift shell live/session logic; keep `AppHandle`/`LiveApp` until all screens are on `MobileApp`, then delete them and the lab C ABI; never run two transports.
  - **P4:** migrate remaining screens one by one (old view kept until parity); deletions per screen (`Models.swift` state parts, `AppState.kt`, `StateJson.kt`, `UI`/`AppStore` live logic, shell copy).
  - **P5:** platform optimization, a11y/perf, release build, iOS when unblocked; 1.0 features land alongside P2–P4 on the new core.
- **Offline queue/cache is out of 1.0** (per release plan and design §6) — post-1.0/owner decision. Remove it from the phase 5 feature list.
- **English-only for 1.0** (decision): all user-facing copy in Rust presenters as one catalogue; native-only strings (OS permission prompts, share sheet) stay native; `Clock`/locale injected for deterministic goldens; plural/date/number formatting owned by Rust; i18n/localisation tooling post-1.0.
- **Extraction is the expensive part**, not the presenters: moving orchestration out of the 770-line Swift `AppStore` and 486-line Android `AppViewModel`, and splitting the 3.4k-line `LiveCore` while keeping 12 + 113 tests green, is expected to take 4–6 rounds (P3–P4). Do not gate M1/M2 features behind it.

### 10.2 One source of truth during migration

| Phase | Authoritative state | Presenters read | Actions dispatch to | Old views |
| --- | --- | --- | --- | --- |
| P1 | existing `AppState` / `LiveCore` (unchanged) | `&AppState` (pure) | existing `AppState::dispatch` / `LiveCore::dispatch_json` | unchanged |
| P2 | existing `AppState` / `LiveCore` | same | same (the renderer's actions go to the legacy app; no new state store) | **per screen, behind one flag**: old view *or* new renderer; never both in one session |
| P3 | Rust `Store`/session (one owner) | `&Store` | `Store` (effects → transport/ports) | old screens call the same `Store` through thin adapters |
| P4 | Rust `Store` | `&Store` | `Store` | deleted per screen after parity |

- **Flag/parity:** one debug/build flag per shell selects the new renderer for a migrated screen; document the flag. Parity gate: automatic comparison of content/order/labels/actions in the tree vs legacy state + reviewed screenshots; **a renderer rewrite changes pixels → a reviewed re-baseline per screen is expected** (explicit `--record` + human review of before/after; never silent; the 97-entry baseline remains the safety net until then).
- **Deletion deadline:** every migrated screen lists what is removed from the shells (`Models.swift` state parts, `AppState.kt`, `StateJson.kt`, `LiveCallGate`, `SignInStore`, shell copy/helpers, `AppStore`/`AppViewModel` live logic); delete in the same change as its last old view, and keep `AppHandle`/`LiveApp` only until the last screen moves to `MobileApp`.

### 10.3 UniFFI, threading, effects and concurrency

- **One `MobileApp` handle:** `dispatch(action_json)`, `ui_json()`, `set_listener(UiListener)`, `drain_effects()`, `close()`. JSON UI tree + actions with a versioned schema (`schema: 1`), checked-in conformance fixtures, one generic node decoder per shell; typed UniFFI records for small things only. `AppHandle`/`LiveApp` stay until P3 and are then deleted (not two release facades).
- **Listener is a wake-up only:** `on_ui_changed(revision)` is called **after dropping the state lock**, carries no payload; the shell marshals to main and pulls `ui_json()`. **No re-entrant dispatch** from the listener (actions queue until the current dispatch returns).
- **Three effect classes:** (a) **transport** — Rust worker threads; (b) **storage/clock/SecureStore** — thread-safe native ports called on workers; (c) **platform intents** — alert/sheet/share/WebView/haptics/permission prompts, queued by Rust, drained by the renderer and executed **on the main thread**; their results return as actions (`shareHandled`, `webViewSaved`, `permissionResult`, …).
- **Per-resource concurrency table, not one global gate:** session/connect/sign-out single-flight + epoch; refresh coalesces; search latest-wins (drop stale); page/threads per resource; approve/refuse/later/saveEdit/comment/endKey per target; serialize per resource; an **epoch/stale-result guard** drops late results (epoch ≠ real cancellation); cancel-on-sign-out.
- **Session state machine:** `boot` (SecureStore read) → `signedOut` / `connecting` / `ready` / `offline` (has session, refresh failed) / `expired|revoked` (401 → clear stored key, keep address, re-auth) / `forbidden`; explicit user sign-out. Auto sign-in only with a stored key, guarded by epoch.
- **Retry/offline:** reads may auto-retry with backoff; **writes never auto-retry** unless the server guarantees idempotency (approve/refuse/comment/save): keep the draft, show a retryable error, reconcile unknown outcomes by refreshing. Offline outbox is post-1.0.
- **Tests:** fake transport + fake ports + fixed clock → deterministic effect tests (epoch/stale-result, double-dispatch, cancel-on-sign-out, secure-store failure, expired key, refresh-while-editing, typing-while-refresh, port threading).

### 10.4 Text input, secure fields and the key

- **Renderer owns the active text buffer, selection and focus.** The tree carries a field's `value` only as the **last committed/echoed** value, keyed by `id` + field revision; the renderer must **not overwrite a dirty buffer** on unrelated revisions; echo when the field is clean or `id`+revision matches. Non-secure fields send `fieldChanged` (debounced) / `submit`; committed validation/error state comes back in the tree.
- **Secure key fields never send debounced `fieldChanged` and never appear in the tree, state JSON, goldens, logs or crash reports.** The connect form carries an empty value + placeholder; the renderer keeps the typed key locally and sends only `submitConnect {address, key}` on commit; the key goes to the transport/SecureStore and is wiped from the action afterwards. **Golden sentinel test:** a sentinel key must never appear in any golden/tree/state output (and the existing `key_not_in_state` check stays).
- SecureStore holds the saved session (address+key); Rust decides what to save/clear and when; native owns the OS API.

### 10.5 Headless UI contract — coverage and details

- **Node taxonomy ↔ design inventory is not 1:1 today.** `components.json` has 24 blocks; the 1.0 NEW blocks (switch, segmented, explainer, share target, WebView island/toolbar/conflict banner, session-expired/reauth, outbox, onboarding, trust warning) have no node kinds yet. Publish a **coverage matrix** (block → node kind, or tree-level/overlay/folded) and gate it: a presenter tree with an unknown `kind` fails; an unmapped block fails; add new 1.0 kinds only with the block + gallery render.
- Contract additions: stable `id` on every node/control (diffing, focus, buffer identity); per-node a11y (`label`, `hint`, `role`, `selected`, `disabled`, `headingLevel`, `hidden`, live/announce); tree-level `announce`; no frames/colours/fonts in the tree (anatomy slots and semantic tones only). Schema evolution: additive; unknown kind fails in dev/tests, safe fallback in release; app+core bundled together; no HashMap-ordered output; explicit clock/timezone/locale fixed in goldens.
- **Dialogs:** core owns semantics (`kind`: confirm | destructive | reason | composer | edit; title/message/fields/actions). Renderer presentation: **native alert** for confirm/destructive (sign out, end key, reset); **app modal sheet** (scrim, keyboard avoidance, focus trap, unsaved warning) for reason/composer/edit. `overlay.dialog` gets a presentation hint; one dialog at a time.
- **Events/actions:** the shared vocabulary is split today — 12 typed `Event`s in `AppState` + ~20 string events in `LiveCore::dispatch_json` (`openSearch`, `find`, `saveEdit`, `pageComment`, `threadReply`, `endKey`, `devices`, …). The phase-1 action registry maps every id to (a) typed Event, (b) live string event, or (c) future UI intent; action-coverage tests cover all three; unify in P3.
- **Navigation:** Rust owns the logical route/back stack; native owns transitions and the interactive back gesture (gesture dispatches `back`, uses the returned tree; never pops locally without syncing). `canGoBack` in the tree.

### 10.6 Platform realities and adapters

- **Share capture (inbound):** a payload handoff, not a UI port. iOS share extension is a separate process → App Group/shared container queue (or URL handoff) delivering `shareReceived` on cold start or foreground; Android `ACTION_SEND` Intent → validated `shareReceived` action. Rust owns the capture form/state.
- **Push:** the OS owns permission and tokens; Rust owns opt-out, registration state, content-free policy and retry. Token refresh/denied/permission changes arrive as actions; notification taps are deep-link actions; no tokens or fact text in logs/tree.
- **Network:** Rust TLS first. The native-network port is reserved (named now) for mTLS/pinning, corporate proxy/ATS/Network Security Config and background transfers; triggers and owner to be recorded when HTTPS lands. No shell HTTP today.
- **Tiptap:** one shared local island bundle under **`mobile/islands/tiptap`** (not per-shell HTML) + a versioned bridge schema; CSP/no remote URLs/no key; Rust owns draft/conflict/save; editor buffer/IME live in the WebView; document format/round-trip is an owner decision (release plan §2).
- **Preferences** (appearance) stay native; they do not enter the tree. **Navigation/back-gesture, push/share extensions, secure storage, WebView and VoiceOver/TalkBack device validation** remain native-owned workstreams.

### 10.7 Decisions recorded for the owner (release-plan §2 items)

- **Tiptap:** island if authoring is in 1.0 (owner decision; limited editor is the fallback). **Push:** server work required (owner). **Share capture:** planned. **Session expiry:** planned. **HTTPS/staging:** owner/lead. **Offline queue/cache:** out of 1.0. **English-only:** yes for 1.0. **iOS build:** owner-blocked (Xcode). **Native-network fallback / mTLS / proxy:** decide when HTTPS staging lands. **Real-device ownership (Keychain, push, share extension, back gesture, a11y):** owner/lead.

**First slice (next round):** Today (ready/loading/offline/signed-out) + Devices (confirm dialog + async end-key + toast) + Settings connect form (secure key, validation, connect, error) — behind one flag on both shells, with the walking skeleton (one presenter → tree → both renderers + one worker effect + listener + secure-store read) proven before hardening.

---

## 11. Owner decision (31 Dec 2026): web-mobile shell for the product path — this architecture is parked for the release vehicle

- **Owner: *“we better just make the mobile like current web mobile.”*** Decision record: [web-mobile-shell-decision.md](web-mobile-shell-decision.md). The mobile apps are now **native shells around the current web app** (full product, phone-aware): WebView + native sign-in/Keychain/Keystore/shell menu; native stays native for platform APIs. **No further native-screen migration is planned on the product path.**
- **What already landed before the change (kept, tested, flags default off):** round 20 — additive UniFFI bridge (`uiJson`/`revision`/`setListener`/`refreshAsync`; 18 tests) and pixel-identical Swift/Android `UiTree` renderers for Today + Devices behind flags (walking skeleton, listener/refresh proof; evidence `mobile/out/architecture/r20/`); round 19 — tokens/design system/kit/gallery + headless-UI foundation (52 core tests, 24 goldens); rounds 17–18 — Devices & keys/saved sign-in + UI pass. Round 21 — web shell on Android (WebView, native sign-in/cookie/Keystore, shell menu, Tiptap in WebView; 154/154 JVM) + Swift `--web` (WKWebView, native sign-in/cookie, 10 snapshots); evidence `mobile/out/architecture/r21-web/`.
- **Phases from §7:** P1 and P2a are done (P2b Settings connect form/secure store, P3 orchestration, P4 remaining screens are **not on the release path**; paused/optional). New 1.0 features (push, share, session expiry, HTTPS) are **native shell adapters around the web app** and/or server work — the web app owns the UI. The Rust core, native screens, design system and headless UI remain the **retained fallback** (Android **Native screens** / Swift `--live`; nothing deleted). If the owner reverses, resume at §10.2 P2b; everything needed (FFI, renderers, flags, evidence) is in place.
- **Still true from this document:** the boundary rules (Rust/shared vs native vs platform APIs), the secure-key/text-input rules, the effect/concurrency/listener contracts, and the headless-UI schema remain valid as a reference design and for the fallback. They are not the 1.0 vehicle.
