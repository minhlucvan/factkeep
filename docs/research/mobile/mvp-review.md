# Mobile MVP — independent architecture, gates, UX and long-term review

**Reviewer:** mvp-reviewer (independent; wrote no MVP code). **Date:** 31 Dec 2026, ~05:50 +07. **Read:** CONTRACT, fixture, core, 13 Swift files, Compose sources, gates/report (22:50:06Z: 20 PASS / 4 NOT RUN / 1 PENDING), 26 PNGs, `mvp.md`, `mvp-review.md`, plan. **I ran no builds/gates and wrote only this file. H-01 was fixed 05:49; `mvp-review.md` still lists it open.**

**Verdict.** The MVP **proves** Rust can own a fixture 6-screen flow rendered by a thin native shell over a synchronous 12-event JSON contract, with an honest macOS harness. It does **not** prove a long-term mobile direction: shared core on both platforms, real builds, server data/partial failure/concurrency/auth, interaction/visual gates for the MVP screens and device a11y are unproven — and Android's "shared core" is Kotlin. **Conditional go for a time-boxed Phase 1 spike; not double-down; Tauri/webview fallback if it fails.**

## 1. Architecture — clean boundary, server-naive state

- **Sound.** Headless: deps only `factkeep-core`, serde, serde_json (`Cargo.toml:15-18`); 12 tests; `--smoke` 12 checks; 26 renders; 55 files with no URL/key/network. Rust derives, views draw is right.
- **Two cores.** `app.rs` (585) is the MVP; `lib.rs` (291) is a Today facade. Only `lib.rs:201` sanitises via `visible`; `app.rs` never does, though `mvp.md` §4.1 claims it does (CONTRACT says trusted fixture). Fix one.
- **Android is Kotlin.** `FactkeepCoreFactory.create() = DemoCore()` (`FactkeepCore.kt:34-35`); `RustCore` unwired; `DemoCore.kt` (235 lines) mirrors `app.rs`; its 12 JVM tests never ran. Shared core is macOS-only; parity is manual, no drift check — biggest long-term risk.
- **Sync whole-snapshot state.** `AppState` (`app.rs:151-171`) is the whole store sent per event; `dispatch` returns nothing; no loading/pending/error/offline/session/version/paging. `approve`/`refuse`/`savePage` mutate before any ack (`app.rs:296-359`); client ids (`app.rs:304,330`) aren't idempotent — duplicate news ids break Swift `ForEach(id:)`. Real data needs an async command/result model, not a transport swap.
- **One global.** `OnceLock<Mutex<AppCore>>` (`app.rs:405-409`): one app; poisoned → `None`; `fk_app_init` can replace state under a window. No multi-window; sync FFI on the UI thread won't survive I/O.
- **Errors/absent.** NULL conflates failure; invalid events are silent (`app.rs:452-454`) despite "or warn toast"; unknown `openItem`/`openPage` silent (`app.rs:243-257`). No UniFFI/auth/TLS/offline/push/islands/deep links/perf.

## 2. Native approach — what the macOS host proves

macOS **AppKit host** (`NSWindow`, `NSHostingView`, `swiftc -target arm64-apple-macosx14.0`), 390×844, no safe area, touch or IME. `--gui-smoke` only checks the window is visible and prints initial state (`main.swift:552-567`); it sends no input. It proves a fast fixture render loop and a usable design-review vehicle; nothing about iOS compile, safe areas, gestures, keyboard, Dynamic Type, VoiceOver, iOS alerts, performance or shipping. **Compose** is 22 files / 3,806 lines, never compiled, unreviewed, with a second domain implementation; two hand-written UIs (Swift 3,110 lines) share only JSON. Compose gates are greps. Treat it as **not started**.

## 3. Gates and DX — honest count, thin behaviour

**"20 PASS" = 13 source/static + 2 artifact + 5 executed.** Static: required-files, dx-scripts, fixture-shape, contract-events, host-source, host-events, host-a11y-static, host-nav-static, compose-source, compose-events, compose-a11y-static, fixture-only-clean, docs. Artifacts: `nm`, binary freshness. Executed: cargo test; one `--smoke` (3 gates); one `--snapshot`. The report says host-only and lists the 4 NOT RUN, so the count is literally honest but not 20 behavioural gates; put the 13/2/5 split in the status line.

- **Static, not behavioural:** `host-events` finds quoted event names anywhere in Swift; `host-a11y-static` counts 17 labels / 6 headers / 7 hidden / 6 hints; `host-nav-static` regexes. Catch deletion, not wiring, quality or layout.
- **Smoke is narrow:** drives tab, openItem, approve, back, savePage, reset; not selectDay, openPage, refuse, later, clearToast, signOut. `--snapshot` adds openPage/refuse/clearToast via direct `store.send`; **no button, row, tab or dialog is clicked**; the confirm path never runs; no UI error path. Android has no compile guard.
- **Snapshots:** 13×2, 780×1688, ink ≥ 250 (2362–14852), no baseline; clipping, overlap, illegible text and new screens pass; no dialogs, error, keyboard or Dynamic Type.
- **Real visual gate covers only the lab's generated Today-empty:** MAE 4.46, RMSE 26.70 vs waiver 27 (default 16), SSIM 0.935, content MAE 49.7. Selftests are good, but a 1× 390×844 image silently upscales and passes (MAE 0.0). MVP Today-empty differs (no New task/Everything, footnote, no menu/back/forward); five screens have no reference. Don't add `report.json` (11 lab gates, 4 Rust tests) to `mvp-report.json` (20).
- **Slips through:** wrong wiring, dead controls, broken confirm, stale selection/badge, overflow, dark-only issues, new screens, all Android, all real data. **DX:** `run.sh`/`smoke.sh` good; no CI; macOS-only.

## 4. UX — P0/P1/P2

No **P0** found independently: six screens wired in source, no dead controls, empty states/toasts/truth/draft OK. "Interactive" is source plus one manual pass; clicking is unautomated.

**P1**
1. **Bottom chrome.** Review = 48 pt Approve + 44 pt row + 20 pt padding + hairline (121) **plus** 57 pt tab bar = **178 pt (~21% of 844)**; Capture = 126. The primary action touches the tab strip; persistent tab on pushed detail is spec §3.2 but costs the decision screen. Hide tabs on detail or move actions; toast hard-codes 120/69/57 (`RootView.swift:27-30`).
2. **Page order (H-04).** `PageScreen.swift:94-107` puts 6 property rows before body; the Black Krim lead starts ~600 pt down, comments below the fold; meta repeats "Ana · just now" / "Approved by Ana, just now"; violates `mvp.md` §4.4. Reorder/dedupe.
3. **Dynamic Type (H-02).** All fonts fixed `.system(size:)`; `.lineLimit(1)` + `minimumScaleFactor(0.85)`; 82 pt label column; 180 pt editor; TYPE-1 unclaimable.
4. **Focus/keyboard (H-03).** No focus ring, no focus move/return, only toasts announced; Escape only item/page (`AppStore.swift:246-257`), so no Capture cancel; Return doesn't move Title→Note.
5. **No blocking error screen (new).** §6.10 wants "The demo couldn't start / Try again"; GUI prints stderr and exits 1 (`main.swift:568-579`); `lastError` is set (`AppStore.swift:119,142`) but never rendered.

**P2**
- **H-01 fixed:** `TodayScreen.swift:90` uses `p.grey`; snapshot (234,232,229) ≈ `#edebe8` (was blue (215,230,249)). Update `mvp-review.md`; recheck dark.
- **Header hierarchy:** Today's 28 pt greeting is h1 vs 17 pt "Today"; Settings/Inbox/Capture 17 pt topbar vs 19–24 pt sections; Inbox-empty 19 pt > title.
- **Long:** first row ~135 pt (3.5 rows); unbounded title/summary; a11y label ~150 chars (`Components.swift:420`); `by`/`when` `lineLimit(1)`; no core cap. Warn toast `x` not triangle-x; auto-dismiss no pause; Approve one-tap, no undo; Refuse no reason. Dark: only Today eyeballed; my spot check passed.

## 5. Long-term — proven / plausible / unproven, and what to do

**Proven:** Rust owns session/navigation/derivation for a fixture 6-screen flow; SwiftUI renders it over a 4-function bridge; spec→Rust→native runs; demo is honest; the lab visual gate + selftests are real for one screen.
**Plausible:** UniFFI replacing the C ABI; contract extending to async data; templates beyond Today; Compose parity once compiled; native quality/perf reaching the web bar.
**Unproven / contradicted:** one shared core on iOS+Android (Android is Kotlin); any device/store build; live reads/writes with pending/ack/error/session/auth/TLS/offline; interaction tests; visual fidelity of the six MVP screens; device a11y, Dynamic Type, motion, performance; WebView islands; native cost vs one web UI. Cost so far: 3,110 Swift + 3,806 Kotlin + 876 Rust + ~1,600 gate lines for six demo screens; the expensive second platform has never been built.

**Conditional GO — time-boxed Phase 1 spike; don't port more screens yet.** Preconditions: (1) one Rust core drives both, DemoCore deleted, shared tests run on both; (2) live read+write slice with server authority and visible pending/error/offline/session; (3) interaction + baseline visual gates per screen/state on both; (4) device a11y/Dynamic Type pass.

- **E1 — One core, two devices (2–3 weeks).** UniFFI/JNI; build and run iOS + Android from the same core; delete DemoCore; compile Compose; run smoke and the shared core tests on simulators/devices. Kill: bridge/build not routine, or tests can't be shared.
- **E2 — Live slice (2–3 weeks).** Inbox+Review against the real server: auth/TLS/Keychain, async pending/ack/error/retry, 401/session expiry, offline, idempotency, server-authoritative writes. Kill: the state/event contract forces a screen rewrite — the real architecture verdict.
- **E3 — Harness that catches (parallel, ~1 week).** Interaction automation for six screens/dialogs/tabs/back/typing; baseline visual gates per screen×state×light/dark on both; one device a11y check. Exit: injected dead button, clipped text, wrong colour and broken dialog are caught; new screens can't pass without a baseline. Kill: every screen needs bespoke automation.

**Build vs buy.** **Tauri 2/webview** (wrap the existing React 19 app) is materially cheaper for v1 — one UI, existing patterns — while the native path already costs two UIs + a bridge per platform and its quality/perf advantage is unmeasured on device; it gives up the native bar and still needs auth/offline. **Native-only** has the highest ceiling but makes Tiptap/graph expensive and commits to two codebases; the hybrid is sensible in principle, its islands unproven. **Recommendation:** run E1–E3; continue native only if E1 and E2 pass and E3 catches the regressions; otherwise ship v1 on Tauri 2 webview (the documented fallback) and stop native spend.

**Bottom line:** credible, honest MVP lab proving the *shape* for a fixture slice, not yet the *product direction*. Conditional go for three experiments; no unconditional double-down; Tauri/webview fallback if they fail.
