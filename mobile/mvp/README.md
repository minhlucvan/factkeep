# Factkeep mobile MVP

**Fixture-backed host demo over the Rust core.** One shared `AppState` + event contract drives a native SwiftUI/AppKit host (Today, Inbox, review, page, capture, settings) and a generated/authored Compose source tree. The demo data is invented; there is no server, key, auth or network in this run.

**Status: host MVP done, both shells on generated UniFFI and live-capable. macOS SwiftUI/AppKit host smoke passes (20 PASS / 4 NOT RUN / 1 PENDING); the host runs on generated UniFFI `AppHandle`/`LiveApp` (no lab C ABI calls; fixture 12/12, live 11/11, live devices smoke 10/11+keychain-blocked, live edit smoke 14/14, live tasks smoke 11/11, live history smoke 7/7, live trust smoke 10/10, live members smoke 10/10, live graph smoke 15/15, live journal smoke 13/13, live search smoke 13/13, live thread smoke 17/17, 26+18 live snapshots + devices/edit/tasks/history/trust/members/graph/journal/search/thread renders; 32,979,296 B binary). The separate Android MVP runs the shared Rust core over UniFFI on a booted Android 16 emulator in fixture + live modes (live APK 28.1 MB; **128/128 JVM** tests incl. `ThreadsJsonTest`, `SearchJsonTest`, `SearchSummaryTest`, `JournalJsonTest`, `JournalGroupsTest`, `GraphJsonTest`, `GraphLabelsTest`, `MembersJsonTest`, `MembersLabelsTest`, `TrustJsonTest`, `TrustLabelsTest`, `PageHistoryJsonTest`, `PageHistoryLabelsTest`, `TasksJsonTest`, `TaskDetailJsonTest`, `TasksLabelsTest`, `EditJsonTest`, `EditLabelsTest`, `DevicesJsonTest`, `DevicesLabelsTest`, `SignInCryptoTest`; 4/4 instrumented Compose UI tests; off-main live calls, connect errors, live approve/refuse/capture, live page comments + **thread actions**, **live Search**, **live Journal**, **live Graph**, **live Members**, **live Trust** (approvers, policies/waiting, 36 grouped rules, Reload), **live Page history** (History (N) with Current chip; newer version shown when reopened from Search; read-only), **live Tasks** (read-only board grouped by doer + task story; Today `All tasks` entry), **live Page editor** (Edit page → title + Markdown body → version-checked save; History grows; conflict keeps the draft), **live Devices & keys** (This device + Other keys; sign out on this device; End other keys; Android Keystore saved sign-in + auto sign-in), dark/200%/rotation QA; `DemoCore` deleted; see [android/mvp README](../android/mvp/README.md)). Per-screen specs + a hash snapshot gate cover **37 states / 97 snapshot entries**. iOS build NOT BUILT (NOT RUN); the live server transport is proven in [mobile/live](../live/README.md); human review PENDING.**

The program bars live in the [mobile port program plan](../../docs/research/mobile/plan.md) and the procedure in the [mobile-port skill](../../.agents/skills/mobile-port/SKILL.md). The first lab slice is [Experiment 01 — Today](../../docs/research/mobile/experiment-01-today.md). The MVP UX contract is the [MVP UX/design spec](../design/mvp.md) and its findings are in the [design review](../design/mvp-review.md). The state/event contract is [CONTRACT.md](CONTRACT.md) with data in [fixture.json](fixture.json).

## What is included

| Part | Path | State |
| --- | --- | --- |
| State/event contract | [CONTRACT.md](CONTRACT.md) | `AppState` + 12 events (`tab`, `selectDay`, `openItem`, `openPage`, `back`, `approve`, `refuse`, `later`, `savePage`, `clearToast`, `reset`, `signOut`) |
| Demo fixture | [fixture.json](fixture.json) | Invented Larkmoor Seeds data: 8 days, 5 waiting, 3 tasks, 4 news, 3 pages; `savedStory` starts at zero |
| Rust core | [mobile/core](../core/src/app.rs) | Session state, navigation, approve/refuse/later, page reading, capture; 12 tests. The app/live C ABI was retired in round 5 — only the Today-lab `fk_today_view`/`fk_string_free` remain (not linked by any app); both shells use generated UniFFI `AppHandle`/`LiveApp` |
| SwiftUI host | [mobile/swift/Mvp](../swift/Mvp/) | macOS AppKit + SwiftUI host, 390×844 phone canvas, six screens, interactive; calls the shared Rust core through generated UniFFI bindings (`AppHandle` fixture + `LiveApp` live) linked with the UniFFI staticlib |
| Compose MVP | [mobile/android/mvp](../android/mvp/) | Gradle/Kotlin app + Today/Inbox/Review/Page/Capture/Settings composables over the shared Rust core (UniFFI `AppHandle` + `LiveApp`, JNA, `.so` for 3 ABIs); **runs on an Android 16 emulator in fixture and live-server modes** (live APK 25.7 MB; 22/22 JVM tests; 4/4 instrumented Compose UI tests; off-main/guarded live calls, connect errors, live approve/refuse/capture, dark/200%/rotation QA; `DemoCore` deleted) |
| Design + review | [mobile/design/mvp.md](../design/mvp.md), [mvp-review.md](../design/mvp-review.md) | Final UX contract and host review: flows, tokens, components, motion, accessibility, empty/error states, checklist; host review complete and re-checked with the live-mode extension (no P0; H-01 resolved; 3 host P1 + 9 host P2 open for owner triage; live P1s fixed); device/build items NOT RUN; human sign-off PENDING |
| DX layer | [run.sh](run.sh), [smoke.sh](smoke.sh), [mvp-gates.mjs](../harness/mvp-gates.mjs), this README | One-command build/run, headless smoke, contract/DX gates |
| Gate report (generated, git-ignored) | `mobile/out/mvp-report.json`, `mobile/out/mvp-report.md` | Source of truth for what ran in the latest smoke run |

## Commands (from the repo root)

```sh
# 1. Build the Rust core if stale, compile the Swift host, link, and launch it.
mobile/mvp/run.sh

# Build only (no window); useful before running the gates on their own.
mobile/mvp/run.sh --build-only

# Build and run the host's headless --smoke JSON mode (no window).
mobile/mvp/run.sh --smoke

# Render the QA snapshots (off-screen AppKit; 13 scenarios x light/dark) for review.
mobile/core/target/mvp/factkeep-mvp --snapshot mobile/out/mvp-shots --appearance light

# One-command headless check: cargo test -> host --smoke -> MVP gates.
mobile/mvp/smoke.sh

# Contract/DX gates only (the host binary must already be built).
node mobile/harness/mvp-gates.mjs
```

Environment: macOS arm64, `swiftc` (Swift 6.4), Rust 1.99 and Node 24. No Xcode, iOS SDK/simulator, Android SDK, Java or device is needed or used. The scripts default `CARGO_HOME` to `/tmp/fk-cargo-home` (this sandbox has no writable user Cargo registry). The host binary is written to `mobile/core/target/mvp/factkeep-mvp` (git-ignored).

### What the scripts do

- [run.sh](run.sh) rebuilds `mobile/core` when the staticlib is missing or stale, compiles every `mobile/swift/Mvp/**/*.swift` together with the generated `mobile/uniffi/generated/swift/factkeep_mobile_uniffi.swift` in place (`-Xcc -fmodule-map-file=mobile/uniffi/generated/swift/factkeep_mobile_uniffiFFI.modulemap -Xcc -I mobile/uniffi/generated/swift`) and links `mobile/uniffi/target/release/libfactkeep_mobile_uniffi.a` (UniFFI `AppHandle` + `LiveApp`; no `-import-objc-header`, no `fk_app_*`/`fk_live_*` calls), then launches the binary from the repo root. `--build-only` stops after the build; `--smoke` runs the headless mode with `--fixture mobile/mvp/fixture.json`.
- [smoke.sh](smoke.sh) runs `CARGO_HOME=... cargo test --manifest-path mobile/core/Cargo.toml`, then `run.sh --build-only`, then `factkeep-mvp --fixture mobile/mvp/fixture.json --smoke` (60 s timeout, no window), then `node mobile/harness/mvp-gates.mjs`. It exits nonzero if any step fails and prints the honest caveats.
- [mvp-gates.mjs](../harness/mvp-gates.mjs) checks required files, DX scripts, fixture shape, contract events against the Rust `Event` enum (12 fixture events; documented live-mode additions such as `refresh` are accepted only when `mobile/live` handles them), the 12 core tests, the ABI boundary (`abi-boundary`: retired `fk_app_*`/`fk_live_*` must be absent from core/live sources, header and staticlib; only Today-lab `fk_today_view`/`fk_string_free` remain; Android, SwiftUI and the UniFFI crate must use `AppHandle`/`LiveApp`), Swift host source invariants (generated UniFFI `AppHandle` + `LiveApp` entry points required; any `fk_app_*`/`fk_live_*` call fails the gate), host binary freshness (host Swift + generated UniFFI Swift + UniFFI staticlib), the `--smoke` counts/transitions/checks, the required QA snapshot scenarios (13 scenarios × light/dark rendered by the gate into its own unique temporary `mobile/out/mvp-gate-shots-*/` directory and required to exist with positive ink — not a visual-fidelity judgement), the Compose project and shared fixture, Android debug-APK + JVM-test artifact evidence (recorded, not built by this gate), the absence of remote URLs/keys/network APIs in demo/generated/host sources (ABI symbol names such as `fk_app_*` and `fk_live_*` are not keys), and the README links/commands/honesty. It writes `mobile/out/mvp-report.json` and `.md` and exits 1 on any FAIL. It reports iOS build as `NOT RUN`, Android build as `NOT RUN` by the gate (the round-2 Rust-core debug APK + 12 JVM tests + emulator evidence are recorded under `mobile/out/android/`; the gate does not build or install), live transport and device accessibility as `NOT RUN` in this fixture run, and human review as `PENDING`. A green exit is host-only; it is not a mobile build.

### Headless `--smoke` contract

`factkeep-mvp --fixture mobile/mvp/fixture.json --smoke` never opens a window, prints exactly one JSON line and exits 0 iff every check passes. Steps: `init` (today; 5 waiting, 3 tasks, 4 news, 3 pages) → `inbox` → `openItem` chioggia → `approve` (4 waiting, 1 approved, 5 news, ok toast) → `capture` → `savePage` (4 pages, 1 added, page screen on today tab) → `reset` (5 waiting, zero counts, 3 pages, 4 news, no toast). `checks` covers: back at a tab root is a no-op, whitespace-only capture title is rejected, and `AppHandle.stateJson()` matches the state returned by the last dispatch. Invalid events never panic the core.

## Current results

See `mobile/out/mvp-report.json` for the machine-readable record and the latest `mobile/mvp/smoke.sh` output in this session. At the time of writing:

Last run: 31 December 2026 on the macOS arm64 host (Swift 6.4, Rust 1.99, Node 24). `mobile/mvp/smoke.sh` → **exit 0**; MVP gates **PASS (20 pass, 0 fail, 4 NOT RUN, 1 PENDING)**. Machine-readable record: `mobile/out/mvp-report.json` and `mobile/out/mvp-report.md` (both generated, git-ignored).

| Check | Result | Evidence from the last run |
| --- | --- | --- |
| Rust core tests | **PASS** | `CARGO_HOME=/tmp/fk-cargo-home cargo test --manifest-path mobile/core/Cargo.toml` → 12 passed, 0 failed |
| ABI boundary | **PASS** | App/live C ABI retired (round 5): `fk_app_*`/`fk_live_*` are gone from `mobile/core`, `mobile/live`, `factkeep_mobile.h` and the core staticlib; only Today-lab `fk_today_view`/`fk_string_free` remain and no app links them. Android, SwiftUI and the UniFFI crate all use UniFFI `AppHandle`/`LiveApp` |
| Host build (macOS) | **PASS** | `mobile/mvp/run.sh --build-only` → 29 Swift files + generated UniFFI Swift + UniFFI staticlib → `mobile/core/target/mvp/factkeep-mvp` (32,979,296 bytes after the round-17 rebuild, 12:41; Mach-O 64-bit arm64); the same binary supports fixture + live, including live thread actions, Page history, the Page editor, Search, Journal, Graph, Members, Trust, Tasks, Task and Devices & keys |
| Host headless smoke | **PASS** | `factkeep-mvp --fixture mobile/mvp/fixture.json --smoke` → exit 0, one JSON line, `"ok":true`, 7 steps, 12 checks; no window opened |
| QA snapshots | **PASS** | Gate runs `factkeep-mvp --snapshot <unique mobile/out/mvp-gate-shots-*/ dir> --appearance light` → 26 PNGs (13 scenarios × light/dark), all non-blank (ink 2,362–14,852; app minimum 250); the gate's temporary copy is removed after a pass (kept on failure), and the QA renders for review live in `mobile/out/mvp-shots/` (same 26 scenarios). Off-screen AppKit renders; **not** a visual-fidelity, device or build gate |
| Contract + fixture | **PASS** | 12 events in CONTRACT.md match the Rust `Event` enum; fixture: 8 days / 5 waiting / 3 tasks / 4 news / 3 pages, selected day 1, unique ids, page refs resolve, `savedStory` zeroed |
| Host source invariants | **PASS** | 17 Swift files call generated UniFFI `AppHandle` (fixture) + `LiveApp` (live) with zero `fk_app_*`/`fk_live_*` C ABI calls; six screens; no `@State`/`@StateObject` macros; 20 `accessibilityLabel` sites; header traits, hidden decorative icons, 44/48 pt hit-target constants, no raw hex outside `Theme.swift`, empty-state copy present; 4 tabs + `waitingCount` badge; all 12 fixture events referenced |
| Compose MVP source | **PASS (source checks; Rust-core debug APK ran on an emulator in round 2)** | 21 Kotlin files; six screen composables over the real Rust core (`RustCore` → UniFFI `AppHandle`; `DemoCore` deleted); Gradle project, manifest, README and shared `assets/fixture.json` identical to the fixture; all 12 events; 18 `contentDescription` sites, semantics/heading/Role, 48 dp target token, no raw colour outside tokens, empty-state copy. Separately (round 2) `app-debug-rust.apk` (25,769,789 bytes; sha256 `588bbc02…`; `.so` for 3 ABIs + JNA) and 12/12 `RustCoreTest` tests exist under `mobile/out/android/`; installed and launched on an Android 16 emulator (Today/Inbox/Review, Approve 5 → 4, Settings "State engine: Rust core (UniFFI)"); TalkBack/dark/font scale NOT RUN |
| Demo-only cleanliness | **PASS** | 64 demo/generated/host source files scanned: 0 remote URLs (loopback lab URLs allowed), 0 key patterns, 0 network/WebView APIs in UI sources; `INTERNET` permission is present for the Android Rust live mode (not used by the Swift host); `fk_app_*`/`fk_live_*` ABI symbol names are not treated as keys |
| DX docs | **PASS** | README links plan, skill, Experiment 01, design spec + review, CONTRACT and fixture; commands and roles present; NOT RUN / NOT BUILT / PENDING stated |
| iOS build | **NOT RUN** | No Xcode/iOS SDK/simulator/device; the SwiftUI/AppKit host is a macOS app, not an iOS build |
| Android build | **APK BUILT; NOT RUN** | After the MVP turn, a temporary `/tmp` JDK 21 + Android SDK 36 + Gradle 8.13 toolchain built `app-debug.apk` (11,967,392 bytes; sha256 `e7ef24dd…`) and ran 12/12 JVM unit tests. This gate still reports NOT RUN because it does not run a build; no emulator/device install and no Rust bridge. Evidence: [android/mvp README](../android/mvp/README.md) |
| Live server transport | **NOT RUN in the fixture MVP; proven separately** | The fixture host still uses no network. The live transport slice in [mobile/live](../live/README.md) talks to a real loopback server with a real key (12/12 lab checks); host `--live` wiring is built and reviewed separately ([mobile/swift/Mvp/README.md](../swift/Mvp/README.md)); devices/TLS-to-remote-host remain NOT RUN |
| Device accessibility | **NOT RUN** | Only static label/source checks ran; VoiceOver/TalkBack, real touch targets, Dynamic Type, motion and haptics need a device |
| Design review | **host review complete; human sign-off PENDING** | [mvp-review.md](../design/mvp-review.md) is final for the host source + QA renders: no P0; 3 P1 remain open (H-02 Dynamic Type / fixed fonts; H-03 focus ring / focus movement; H-04 Page hierarchy + repeated meta), H-01 selected-day fill resolved after review, and 9 P2 remain open for owner triage; device/build items NOT RUN |
| Human review | **PENDING** | Owner/reviewer must inspect the running host, design review and report; the host review is complete but its findings remain open and owner sign-off is PENDING; the automated smoke never approves it |

Host `--smoke` counts matched: `init` (today; waiting 5, tasks 3, news 4, pages 3) → `inbox` → `openItem` chioggia → `approve` (waiting 4, approved 1, news 5, toast ok) → `capture` → `savePage` (page, tab today, pages 4, added 1) → `reset` (waiting 5, approved/refused/added 0, pages 3, news 4, no toast). Checks passed: `initState`, `selectedDay`, `coreStateMatches`, `inboxTab`, `openItem`, `approve`, `backAtRootIsNoOp`, `captureTab`, `emptyTitleRejected`, `savePage`, `reset`, `coreStateMatchesAfterReset`.

**Honest caveats.** The host smoke is a macOS AppKit/SwiftUI process with no window; it is **not an iOS build**, and the ~44 MB figure is a debug host binary, not a phone app. Compose source is checked statically here and was separately built into a debug APK (11,967,392 bytes; 12/12 JVM tests) that has **not** been installed or run on a device/emulator; it still runs `DemoCore` and has no Rust `.so`. The snapshot check only proves the required QA scenarios rendered as plausible, non-blank PNGs through an off-screen AppKit window (gate copy in a unique temporary `mobile/out/mvp-gate-shots-*/` dir, removed after a pass; QA copy in `mobile/out/mvp-shots/`; both git-ignored); it is not a visual-fidelity gate, a device screenshot, or a substitute for the design review and human sign-off. The design review in [mobile/design/mvp-review.md](../design/mvp-review.md) is **final** and re-checks the live-mode extension (17 Swift files; live P1s L-01/L-02 fixed and verified): **host review complete; device/build items NOT RUN; human sign-off PENDING**. It records no P0, **3 open host P1** (H-02 Dynamic Type / fixed fonts; H-03 focus ring / focus movement; H-04 Page properties-before-body hierarchy and repeated meta), **9 host P2**, and live P2 L-03 partial — passing the automated gates is not acceptance. Human review stays **PENDING**.


## Team and roles

| Role | Who | Scope |
| --- | --- | --- |
| Lead / integration | `lead` | Contract, architecture, integration and final verification; owns the decision |
| SwiftUI host | `mvp-swift` | `mobile/swift/Mvp/**` — interactive AppKit + SwiftUI host and its `--smoke` / screenshot modes |
| Compose MVP | `mvp-android` | `mobile/android/mvp/**` — Kotlin/Compose source over the shared Rust core (UniFFI + JNA), Gradle project, README; Rust-core debug APK ran on an Android 16 emulator in round 2; evidence in `mobile/out/android/` |
| UX / design | `mvp-ux` | `mobile/design/mvp.md` and `mvp-review.md` — flows, visual language, a11y checklist, host review |
| DX / verification | `mvp-dx` | `mobile/mvp/run.sh`, `smoke.sh`, `mobile/harness/mvp-gates.mjs`, this README |

The research and lab harness (Experiment 01) were built by the earlier team; this MVP reuses the Rust core and lab evidence without changing the root app/server or the lab gates.

## Demo-only and not built

| Area | State | Why |
| --- | --- | --- |
| Data | Demo fixture only | `fixture.json` is invented; no live server, no bearer key, no auth, no TLS, no writes to a server, no offline cache/sync |
| iOS app | **NOT BUILT — NOT RUN** | No Xcode/iOS SDK/simulator/device here; `mobile/swift/Mvp` is a macOS SwiftUI/AppKit host, not an iOS build |
| Android app | **BUILT (debug APK); NOT RUN on device** | Debug-signed APK 11,967,392 bytes built with a temporary JDK 21 + Android SDK 36 + Gradle 8.13 toolchain and 12/12 JVM tests passed; **not installed or launched on an emulator/device**; no Rust `.so` yet (still `DemoCore`); Compose UI/device/a11y/perf NOT RUN |
| Device UX | **NOT RUN** | Real touch targets, VoiceOver/TalkBack, Dynamic Type, gestures/motion, haptics, keyboard/IME and performance are device work; only static labels/source checks ran |
| Live transport | **NOT RUN in the fixture smoke/gates** | The Swift host now calls the shared core through UniFFI (`AppHandle` + `LiveApp`); live mode is verified separately against a loopback lab server (`mobile/swift/Mvp/README.md`, `mobile/live/README.md`). Production HTTPS/TLS, Keychain/Keystore, push and devices remain NOT RUN |
| Live mode (separate slice) | Out of this MVP result | `mobile/live/` and the separate `--live` host binary (`factkeep-mvp-live`, task-15) add a real loopback-server transport; reported separately in [mobile/live/README.md](../live/README.md) and [mobile/swift/Mvp/README.md](../swift/Mvp/README.md). The smoke, snapshots, gates and results above cover the **fixture** binary only. |
| Human review | **PENDING** | A named reviewer must inspect the running host, design review and reports; the automated smoke never approves it |
| WebView islands | Not in this MVP | Tiptap/graph islands remain Phase 2 work; no WebView, remote URL or key is used here |

## Extending the MVP

1. Add or change the state/event in [CONTRACT.md](CONTRACT.md), then implement it in [mobile/core/src/app.rs](../core/src/app.rs) with a Rust test. The shells reach it through the UniFFI facade in [mobile/uniffi](../uniffi/) (`AppHandle` fixture / `LiveApp` live); the old lab C ABI is retired.
2. Dispatch it from the Swift host and from the Compose source; both draw the same `AppState` and hold no domain rules or demo fact text.
3. Re-run `mobile/mvp/smoke.sh`; extend `--smoke` steps/checks and `mobile/harness/mvp-gates.mjs` when behaviour grows. Do not weaken existing checks.
4. Keep `mobile/swift/Mvp/**` free of `@State`/`@StateObject` property-wrapper macros (the SwiftPM macro plugin is unavailable with direct `swiftc`); use `ObservableObject` + `@Published` + `@ObservedObject`.

## Next steps: real mobile builds and live server

1. **iOS build (Phase 1):** Xcode 27 + iOS 27 SDK/simulator/device, an Xcode app target over this state/event model (the Swift host already uses the generated UniFFI bindings), and real device runs for gestures, VoiceOver, Dynamic Type and performance.
2. **Android on a device (Phase 1):** the debug APK + 12 JVM tests are done (task-13); next install and launch it on an emulator/device, add Compose UI tests, TalkBack, Dynamic Type and a perf baseline, then NDK r28+ with a Rust `.so` (still `DemoCore`), target `aarch64-linux-android`, 16 KB page alignment.
3. **Live transport (Phase 1+):** a slim `factkeep-mobile` facade over `factkeep-store-remote` with `Authorization: Bearer`, a per-device key in Keychain/Keystore, TLS with system roots, and the server as the authority for every approval/refusal/capture; add loading/error/stale/session-expired states and keep offline out of v1.
4. **Then:** bundled Tiptap/graph WebView islands via a typed local bridge, push dry-run with content-free notifications, adversarial security/behaviour reviews, store dry run, and a named owner sign-off. The [plan](../../docs/research/mobile/plan.md) §5 is the roadmap; host renders and the debug APK/JVM tests are not a mobile release.

## Related records

- [Program plan](../../docs/research/mobile/plan.md) · [mobile-port skill](../../.agents/skills/mobile-port/SKILL.md) · [Experiment 01 — Today](../../docs/research/mobile/experiment-01-today.md) · [mobile lab README](../README.md)
- [MVP UX/design spec](../design/mvp.md) · [design review](../design/mvp-review.md)
- [CONTRACT.md](CONTRACT.md) · [fixture.json](fixture.json) · [app.rs](../core/src/app.rs) · [factkeep_mobile.h](../core/include/factkeep_mobile.h)
- [run.sh](run.sh) · [smoke.sh](smoke.sh) · [mvp-gates.mjs](../harness/mvp-gates.mjs) · generated report at `mobile/out/mvp-report.json` and `mobile/out/mvp-report.md`
