# UniFFI bridge for the shared mobile core (E1 lab proof)

Status: **proven on a macOS host and wired into the Android app**, 2026-12-31. One shared
Rust facade is driven through UniFFI 0.32.2 generated bindings: compiled Swift executables for
both the fixture core (`AppHandle`) and the real server-backed live core (`LiveApp`); the
generated Kotlin works on the host JVM (kotlinc 2.3.10 + JNA, fixture and LiveApp against a real
server); and in round 2 the Android app runs the same generated Kotlin + a cross-compiled `.so`
(`RustCore`, `DemoCore` deleted) on an Android 16 emulator. No iOS build (see
[What is not proven](#what-is-not-proven)).

**Round 20 (architecture phase 2a):** the facade also carries the additive headless UI bridge for the tree renderers — `ui_json(context_json)` on both handles, `revision()`, `set_listener(...)` with `UiListener`, and `LiveApp.refresh_async()`. Every existing method and its semantics are unchanged, the key is never in the context/state/tree, and the shells still render legacy by default until a renderer switches on the tree (see [Headless UI bridge](#headless-ui-bridge-round-20-additive)).

This crate is the E1 step: the native shells call the shared Rust cores through
generated UniFFI bindings instead of the lab's hand-written C ABI in
`mobile/core` / `mobile/live` or the Android demo `DemoCore`. It is a lab proof,
**not a precedent** for shipping the root workspace from a separate toolchain.

**Round 5:** the app/live C ABI has been retired — `fk_app_*` and `fk_live_*` are gone
from `mobile/core`, `mobile/live` and the C header, and only the Today-lab
`fk_today_view`/`fk_string_free` remain (not linked by any app). UniFFI is the only
app boundary; the `abi-boundary` gate checks this.

## What it proves

- `mobile/uniffi` is its own Cargo workspace (`[workspace]` in `Cargo.toml`) and
  depends on `mobile/core` and `mobile/live` **by path**
  (`factkeep-mobile-core = { path = "../core" }`,
  `factkeep-mobile-live = { path = "../live" }`). It wraps
  `factkeep_mobile_core::app::{AppCore, Event}` and
  `factkeep_mobile_live::LiveCore` directly; it does not include `app.rs` by
  path and does not copy either state machine.
- **Fixture:** an opaque `AppHandle` (Rust `#[uniffi::Object]`) with
  `new(fixture_json)`, `dispatch(event_json)` and `state_json()`, plus a
  `today_view_json` pass-through to the core's typed Today API. The host never
  reimplements state or counts.
- **Live:** an opaque `LiveApp` alongside it, with
  `new(address, key, offset_minutes)` that creates `LiveCore` and loads the
  workspace once, plus `refresh()`, `dispatch(event_json)`, `state_json()` and
  `refuse_with_reason(id, reason)`. It owns its `LiveCore` behind a mutex; there
  is **no global state** (no `OnceLock`, no shared handle). The key is never in
  the state JSON.
- **Live state and errors:** `LiveApp` returns the shared `AppState` JSON plus a
  `connection` object, exactly as `mobile/live` defines it. After construction,
  a server failure is data, not an exception: the returned state's
  `connection.status` and `connection.error` say what happened. A bad address,
  malformed key, rejected key (`signedOut`) or unreachable server at
  construction is a typed `FkError` (see [API](#api)).
- **Headless UI bridge (round 20, additive; architecture phase 2a):** both handles expose `ui_json(context_json)`: the golden-shaped `UiTree` JSON for the current screen when it is today, settings or devices, and the legacy sentinel `{"schema":1,"screen":"<screen>","renderer":"legacy"}` (the screen, falling back to the tab, then `today`) with no `body` for any other screen. `context_json` is `{}`/empty or a serialized `PresentContext` (`dialog`, `busy`, `busyKey`, `connect`, `live`); the fixture handle ignores `live`, `LiveApp` fills it from `LiveCore::connection()` (overwriting a supplied `live`). `revision()` + `set_listener(Option<Box<dyn UiListener>>)` deliver a wake-up `on_ui_changed(revision)` after each accepted dispatch, sync refresh, refusal or async refresh completion, with no internal lock held (a listener can call `ui_json`/`state_json`/`revision`/`set_listener` from inside the callback; a panicking callback is caught). `LiveApp.refresh_async()` runs the same refresh as `refresh()` on a `factkeep-refresh` worker thread, is single-flight and wakes the listener on completion; `AppHandle.refresh_async()` is a no-op so the generated APIs match. The bridge is proven by 18 crate tests and a committed Swift bridge smoke (`consumers/swift/bridge.swift`, run by `scripts/prove.sh`).
- UniFFI 0.32.2 proc-macros (`uniffi::setup_scaffolding!`, `#[uniffi::export]`,
  `#[uniffi::Object]`, `#[uniffi::Error]`); bindings are generated in library mode
  by the crate's own `uniffi-bindgen` binary.
- Generated Swift (`factkeep_mobile_uniffi.swift`, 1,593 lines) and Kotlin
  (`factkeep_mobile_uniffi.kt`, 2,505 lines) from the released Darwin library,
  covering both `AppHandle` and `LiveApp` plus the round-20 bridge methods and
  `UiListener`.
- A Swift executable compiled with `swiftc` from the generated Swift + the Rust
  library (both the `.dylib` and the `.a` static archive link and run for the
  fixture proof), driving the real fixture core: **init -> tab inbox -> openItem
  chioggia -> approve chioggia**, giving `waitingCount == 4`,
  `savedStory.approved == 1`, `stats.approved == 1`.
- **Live Swift proof against a real server:** `scripts/prove-live.sh` starts its
  own `mobile/live/serve.sh` lab server on loopback and runs a generated-Swift
  executable that constructs `LiveApp`, sees `connection.status == ready` and
  `waitingCount == 1`, opens the first waiting item, refuses it with a reason
  (`refuseWithReason`), sees it leave the waiting list with
  `savedStory.refused == 1` and a `warn` toast, then (after the script edits the
  handbook with the agent key and `--saw 1`, creating v2) opens and approves the
  new version, seeing `waitingCount == 0`, `savedStory.approved == 1` and an `ok`
  toast. It also checks the typed errors and that the key is not in any state
  JSON or captured output. Server truth is checked with `curl` on `/v1/page`
  and `/v1/today`.
- **Kotlin bindings compile and execute (round 2).** `kotlinc 2.3.10` compiles the generated
  Kotlin (2,043 lines) against JNA 5.17.0; a host-JVM smoke loads the macOS dylib through
  `jna.library.path` and runs `AppHandle` (init → inbox → openItem → approve; malformed event →
  `FkException.InvalidInput`, state unchanged) and `LiveApp` against a real `serve.sh` server
  (`ready` → refuse with reason → `waitingCount` 1 → 0; key absent from state). The Android app's
  `RustCoreTest` runs **12/12** more Kotlin-binding scenarios against the real Rust core on the JVM.
- **Android integration (round 2):** `mobile/uniffi` cross-compiles to
  `libfactkeep_mobile_uniffi.so` for `arm64-v8a`, `armeabi-v7a`, `x86_64` (stripped, 16 KB aligned,
  22 UniFFI exports each, only `libc`/`libdl` needed; aws-lc via NDK clang, no cmake), and the
  Android MVP packages them with JNA: `RustCore` holds `AppHandle`; on a booted Android 16 arm64
  emulator the app rendered Rust state and approved an item (waiting 5 → 4), with Settings showing
  "State engine: Rust core (UniFFI)". See [the Android README](../android/mvp/README.md).
  **Kotlin error-field gotcha:** a Rust error field named `message` becomes a Kotlin property
  `message` that collides with `Throwable.message` and the generated bindings do **not compile**.
  The field is now `detail`; re-run both proofs if the error shape changes.
- A malformed fixture event is a typed `FkError.InvalidInput` (Kotlin:
  `FkException.InvalidInput`) and leaves the state unchanged.
- `cargo test` in this crate: **18 tests** (10 fixture + 8 live, the live ones over a local mock HTTP server): the 8 original tests plus 10 round-20 bridge tests (`ui_json` vs the fixture goldens, legacy sentinel, context pass-through, dialog from a golden context, revision/listener set/replace/clear, re-entrant listener, `refresh_async` unreachable error + notification, single-flight + reads while the worker runs, no key in any tree/state). `mobile/core` tests: **52** (47 unit + 5 golden/integration) and `mobile/live`: **113**, both unchanged by round 20.

## What is not proven

- **No iOS build.** No Xcode and no `aarch64-apple-ios` target here. The static
  archive links on the macOS host for the fixture consumer, which is evidence
  for the link step, not an XCFramework or an app. The live consumer is linked
  against the dynamic library only.
- **Android uses these bindings for fixture + live (rounds 2–3), on an emulator.** `RustCore` wraps
  `AppHandle` and `LiveEngine` wraps `LiveApp`; the app connects to a lab server over loopback and
  refuses/approves with server truth, on a booted Android 16 arm64 AVD (see
  [the Android README](../android/mvp/README.md)). `RustCoreTest` needs the host dylib and JNA
  desktop jar on the JVM; `FactkeepUiTest` (4/4) runs Compose clicks on the emulator. Round 5–6
  added live page comments and thread actions (`pageComment`/`threadReply`/`threadResolve`/
  `threadReopen`) on both shells — no UniFFI method or binding change, only new JSON events through
  `LiveApp.dispatch`; round 7 added the Search route (`openSearch`, `find`, `search` state); rounds 8–17 added
  Journal, Graph, Members, Trust, Page history, Tasks, the Page editor and Devices & keys (`openJournal`/`openGraph`/`openMembers`/
  `openTrust`, `page.history` on the existing Page state, `openTasks`/`openTask` with `taskBoard`/`task`, `editPage`/`saveEdit` with `edit`, `openDevices`/`endKey` with `devices`) — **no binding change** in any
  of them (new JSON state/events through `LiveApp.dispatch`). JVM tests are **132/132** (round 19 adds `ThemeTokensTest` 4; **no UniFFI surface change in round 19** — the Rust phase-1 headless UI foundation (`UiTree`, presenters, 24 goldens, 52 core tests) is additive in `mobile/core`; the `MobileApp` facade (`dispatch`/`ui_json`/`set_listener`/`drain_effects`) and renderer migration are architecture phase 2, see [rust-core-architecture.md](../../docs/research/mobile/rust-core-architecture.md). **Round 20 adds the phase-2a UniFFI bridge** (`ui_json`/`revision`/`set_listener` + `UiListener`/`refresh_async`); the shells still render legacy by default, and the generated Kotlin was not re-run on the JVM/emulator in this round (the `.so` is rebuilt with 40 UniFFI exports))
  (`RustCoreTest` 12, `LiveJsonTest` 6, `LiveCallGateTest` 4, `ThreadsJsonTest` 4,
  `SearchJsonTest` 4, `SearchSummaryTest` 5, `JournalJsonTest` 5, `JournalGroupsTest` 3,
  `GraphJsonTest` 5, `GraphLabelsTest` 6, `MembersJsonTest` 5, `MembersLabelsTest` 5,
  `TrustJsonTest` 5, `TrustLabelsTest` 6, `PageHistoryJsonTest` 5, `PageHistoryLabelsTest` 3,
  `TasksJsonTest` 6, `TaskDetailJsonTest` 4, `TasksLabelsTest` 6, `EditJsonTest` 4, `EditLabelsTest` 8,
  `DevicesJsonTest` 5, `DevicesLabelsTest` 6, `SignInCryptoTest` 6, `ThemeTokensTest` 4).
  Still open: physical device,
  HTTPS to a real host, TalkBack, store signing and the remaining parity waves.
- **Swift host is on these bindings (round 4).** `mobile/swift/Mvp` now uses `AppHandle` +
  `LiveApp` through the generated Swift (compiled from `mobile/uniffi/generated/swift` in place)
  and links `libfactkeep_mobile_uniffi.a`; it makes **zero `fk_*` calls** and the gate rejects any
  C ABI call. `LiveApp(...)` throwing on first load is mapped to the host's synthesized
  connection-error state, so signed-out/first-load-error/banner surfaces still work. Fixture 12/12,
  live 11/11, 26+18 snapshots and GUI actions are green.
- **Live proof is host-only and loopback-only.** It runs a throw-away lab server
  on `127.0.0.1` with invented data; TLS to a real host, devices, SwiftUI
  concurrency, object lifecycle across the FFI and error presentation in a real
  app are unexercised. The live consumer is a command-line binary.
- **Constructor loads once.** If the server is unreachable or rejects the key at
  construction time, `LiveApp::new` throws `FkError.Live` (kind `offline`,
  `signedOut`, ...) instead of returning an object showing the failed
  `connection`. A shell shows that error and retries construction; a failed
  `refresh()` on an existing `LiveApp` keeps the old data and reports the error
  in `connection`. This is a documented choice, not a server API limit.
- **`LiveApp.dispatch` is lenient about malformed JSON** (it delegates to
  `LiveCore::dispatch_json`, which leaves the state unchanged), unlike
  `AppHandle.dispatch`, which throws `InvalidInput`. Live failures are state
  data; only a poisoned mutex throws.
- No offline cache/outbox, sign-in flow, keychain storage, push, editing,
  comments, history/as-of or high-level value decisions; see the
  `mobile/live` README for that slice's own gaps.
- Adding `FkError.Live` is a change to the generated error enum: hosts that
  exhaustively switch on `FkError` must regenerate their bindings and handle it.
  The fixture `AppHandle` methods are unchanged.

## Files

| Path | What |
| --- | --- |
| `Cargo.toml` | Own workspace; `factkeep-mobile-uniffi`; `cdylib` + `staticlib` + `rlib`; path deps `../core` and `../live`; optional `cli` feature for bindgen |
| `src/lib.rs` | `AppHandle`, `LiveApp`, `FkError` (`InvalidInput` + `Live`), `today_view_json`, the round-20 bridge (`ui_json`, `revision`, `set_listener` + `UiListener`, `refresh_async`), scaffolding, 18 tests |
| `src/bin/uniffi-bindgen.rs` | Calls `uniffi::uniffi_bindgen_main()` |
| `generated/swift/factkeep_mobile_uniffi.swift` | Generated Swift bindings (1,593 lines); compiled in place by the Swift build (no copy) |
| `generated/swift/factkeep_mobile_uniffiFFI.h`, `...FFI.modulemap` | Generated C header + Clang module map Swift needs |
| `generated/kotlin/uniffi/factkeep_mobile_uniffi/factkeep_mobile_uniffi.kt` | Generated Kotlin bindings (2,505 lines); included by Gradle `java.srcDir("../../../uniffi/generated/kotlin")` (one home, no copy); not compiled in this proof |
| `consumers/swift/main.swift` | Fixture Swift smoke: init -> tab inbox -> openItem -> approve + error path + Today pass-through |
| `consumers/swift/live.swift` | Live Swift smoke (`@main`): `refuse` and `approve` phases over `LiveApp`, plus typed-error checks |
| `consumers/swift/bridge.swift` | Round-20 bridge Swift smoke (`@main`): `uiJson` (Today/Settings/connect/busy/legacy), `revision` + `UiListener` with re-entrant reads, `setListener(nil)`, `refreshAsync()` no-op, bad-context error; linked against the static archive |
| `scripts/prove.sh` | Fixture proof: tests, release build, bindgen (Swift + Kotlin), Swift compile (dylib and static), smoke, bridge smoke; needs no server |
| `scripts/prove-live.sh` | Live proof: release build, Swift bindgen, live consumer compile, own `mobile/live/serve.sh` server, refuse -> agent edit -> approve, server truth |
| `Cargo.lock` | Pins UniFFI 0.32.2 and the live transport tree |
| `.gitignore` | Ignores `target/` and the old crate-local `.cargo-home/` |

## API

### Fixture (`AppHandle` — existing methods unchanged; bridge added below)

| Rust (`factkeep_mobile_core::app`) | Swift (generated) | Kotlin (generated) |
| --- | --- | --- |
| `AppHandle::new(fixture_json) -> Result<Arc<AppHandle>, FkError>` | `try AppHandle(fixtureJson:)` | `AppHandle(fixtureJson)` |
| `dispatch(event_json) -> Result<String, FkError>` | `try handle.dispatch(eventJson:)` | `handle.dispatch(eventJson)` |
| `state_json() -> Result<String, FkError>` | `try handle.stateJson()` | `handle.stateJson()` |
| `today_view_json(input_json) -> Result<String, FkError>` | `try todayViewJson(inputJson:)` | `todayViewJson(inputJson)` |

### Live (`LiveApp`, over `factkeep_mobile_live::LiveCore`)

| Rust (`factkeep_mobile_live`) | Swift (generated) | Kotlin (generated) |
| --- | --- | --- |
| `LiveApp::new(address, key, offset_minutes) -> Result<Arc<LiveApp>, FkError>` | `try LiveApp(address:key:offsetMinutes:)` | `LiveApp(address, key, offsetMinutes)` |
| `refresh() -> Result<String, FkError>` | `try live.refresh()` | `live.refresh()` |
| `dispatch(event_json) -> Result<String, FkError>` | `try live.dispatch(eventJson:)` | `live.dispatch(eventJson)` |
| `state_json() -> Result<String, FkError>` | `try live.stateJson()` | `live.stateJson()` |
| `refuse_with_reason(id, reason) -> Result<String, FkError>` | `try live.refuseWithReason(id:reason:)` | `live.refuseWithReason(id, reason)` |

Every `LiveApp` method returns the state JSON (the same `AppState` shape as the
fixture plus `connection`). `offset_minutes` is the person's UTC offset for the
greeting and day. `address` is `https://...`, or `http://` on loopback for the
lab. `refresh()` asks the server again; `dispatch` accepts the 12 shared `Event`
values plus `{"type":"refresh"}` and
`{"type":"refuse","id":"...","reason":"..."}`; `refuse_with_reason` is the
live no-with-words path. Network calls happen inside the Rust core, never in the
host.

### Headless UI bridge (round 20, additive)

Both handles gain the same four methods; every existing row above is unchanged.

| Rust | Swift (generated) | Kotlin (generated) |
| --- | --- | --- |
| `ui_json(context_json: String) -> Result<String, FkError>` | `try handle.uiJson(contextJson:)` / `try live.uiJson(contextJson:)` | `handle.uiJson(contextJson)` / `live.uiJson(contextJson)` (throws `FkException`) |
| `revision() -> u64` | `handle.revision()` / `live.revision()` -> `UInt64` | `handle.revision()` / `live.revision()` -> `ULong` |
| `set_listener(Option<Box<dyn UiListener>>)` | `handle.setListener(listener:)` / `live.setListener(listener:)` (`UiListener?`) | `handle.setListener(listener)` / `live.setListener(listener)` (`UiListener?`) |
| `refresh_async()` | `handle.refreshAsync()` / `live.refreshAsync()` | `handle.refreshAsync()` / `live.refreshAsync()` |

Generated listener interface:

```swift
public protocol UiListener: AnyObject, Sendable {
    func onUiChanged(revision: UInt64)
}
// Swift use: final class Wake: UiListener { func onUiChanged(revision: UInt64) { /* marshal to main; read uiJson/stateJson */ } }
//            handle.setListener(listener: wake); handle.setListener(listener: nil)
```

```kotlin
public interface UiListener {
    fun `onUiChanged`(`revision`: kotlin.ULong)
}
// Kotlin use: class Wake : UiListener { override fun onUiChanged(revision: ULong) { /* marshal to main; read uiJson/stateJson */ } }
//             handle.setListener(wake); handle.setListener(null)
```

- **`ui_json`** renders the current screen from the current state via the phase-1 presenters: **today**, **settings** and **devices** return the golden-shaped `UiTree` (`schema: 1`, compact JSON); any other screen returns the legacy sentinel `{"schema":1,"screen":"<screen>","renderer":"legacy"}` with no `body` (screen falls back to `tab` when empty, then `today`). The fixture handle keeps `PresentContext.live` absent (a supplied `live` is ignored); `LiveApp` fills it from `LiveCore::connection()` (status, address, user, workspace, role, lastSync, error, pending, retryable) and overwrites any supplied `live`. Context JSON is `{}`/empty or a serialized `PresentContext` (`dialog`, `busy`, `busyKey`, `connect`, `live`); unknown fields are ignored. Invalid context JSON is `FkError.InvalidInput` and changes no state or revision. The key is never in the context, state or tree (a `key` field in the context is not part of `PresentContext` and is never echoed).
- **Revision rules:** `revision()` starts at 0. `AppHandle`: +1 per accepted `dispatch` (even when the state JSON happens to stay the same); a refused event throws `InvalidInput` and does not bump. `LiveApp`: +1 per accepted `dispatch` (its `dispatch_json` is lenient, so even malformed JSON counts as accepted), per `refresh()` (including one that records a connection error — the state did change), per `refuse_with_reason` and per completed `refresh_async` worker. The constructor's first load starts at 0. `ui_json`/`state_json` never bump the revision.
- **Listener:** `on_ui_changed(revision)` is a wake-up only — read `ui_json`/`state_json` for the new state. It is called with the new revision and **no internal lock held**: on the calling thread for dispatch/refresh/refusal, on the `factkeep-refresh` worker thread for `refresh_async`. `set_listener(Some(...))` sets/replaces the listener; `set_listener(None)` clears it; both are safe from inside a callback. The callback may call `ui_json`, `state_json`, `revision` and `set_listener`; it must not call `dispatch` or `refuse_with_reason` re-entrantly (post to the main queue instead). A panicking callback is caught and ignored (the state change already happened). One listener at a time.
- **`refresh_async` (`LiveApp`):** spawns a `factkeep-refresh` worker that runs `LiveCore::refresh()` exactly like the sync `refresh()` and records a failure in `connection` as data, never as a thrown error. The worker holds the core mutex for the network call (the existing sync locking model), so `ui_json`/`state_json` from another thread wait for the lock and then return the updated state — they never deadlock, and the listener never runs under the lock. **Single-flight:** a call while a worker is in flight is a no-op; completion bumps the revision once and wakes the listener; after the lock is released the flag is cleared before the listener runs (so a listener may call `refresh_async` again). A poisoned lock leaves the state untouched; if the OS refuses the thread the call is a no-op and a later call retries. `AppHandle.refresh_async()` is a no-op (no request, no revision bump, no listener call).
- **Screens still render legacy by default (phase 2a).** The existing Swift/Android views keep drawing from `state_json`; only a renderer that asks for `ui_json` uses the tree, and only today/settings/devices have one (the rest keep their legacy view via the sentinel). No Swift or Android renderer was switched in this task.
- **Generated bindings and artifacts:** Swift at `generated/swift/factkeep_mobile_uniffi.swift` (plus `...FFI.h` / `...FFI.modulemap`) is compiled in place by `mobile/swift/Mvp/run.sh` and `mobile/mvp/run.sh` — there is no copy. Kotlin at `generated/kotlin/uniffi/factkeep_mobile_uniffi/factkeep_mobile_uniffi.kt` is included by the Android app's Gradle source set (`java.srcDir("../../../uniffi/generated/kotlin")`) — no copy. The host static archive is `mobile/uniffi/target/release/libfactkeep_mobile_uniffi.a` and the Android libraries are staged under `mobile/android/mvp/app/target/jniLibs/{arm64-v8a,armeabi-v7a,x86_64}/libfactkeep_mobile_uniffi.so` (40 UniFFI exports each, including the eight new `ui_json`/`revision`/`set_listener`/`refresh_async` method symbols).

### Typed errors

| Rust | Swift (generated) | Kotlin (generated) |
| --- | --- | --- |
| `FkError::InvalidInput { detail }` | `FkError.InvalidInput(detail:)` | `FkException.InvalidInput(detail)` |
| `FkError::Live { kind, code, detail, retryable }` | `FkError.Live(kind:code:detail:retryable:)` | `FkException.Live(kind, code, detail, retryable)` |

- The Rust field is `detail`, not `message`: UniFFI 0.32.2's Kotlin generator turns the field into
  a constructor property named after it, and `message` collides with `Throwable.message` (Kotlin
  2.3: "hides member of supertype 'Throwable' and needs an 'override' modifier"). The generated
  Kotlin exception still exposes the readable `Throwable.message` (`kind=…, code=…, detail=…`).
- `InvalidInput`: a bad fixture or event on `AppHandle`, or a poisoned mutex on
  `LiveApp` (detail says to build a new handle/app).
- `Live`: `kind` is the stable live word (`invalid`, `signedOut`, `offline`,
  `forbidden`, `busy`, `network`, `notFound`, `server`, ...), `code` is the
  server's code when there is one, `detail` is written for a person, and
  `retryable` says whether trying again can help. The key is never in any of
  these fields.
- On `LiveApp::new`: a bad address or malformed key is `Live { kind: "invalid",
  code: "bad_address", ... }`; a key the server rejects after the first load is
  `Live { kind: "signedOut", code: "no_key", retryable: false, ... }`; a closed
  port is `Live { kind: "offline", retryable: true, ... }`.
- After construction, a failed refresh/decision is **not** thrown: the method
  returns the state JSON and `connection.status` / `connection.error` hold the
  same `kind`/`code`/`message`/`retryable`. This is how the live screen shows an
  offline banner while keeping the last good data.

Event JSON is the existing contract from `mobile/mvp/CONTRACT.md`, for example
`{"type":"tab","tab":"inbox"}`, `{"type":"openItem","id":"chioggia"}`,
`{"type":"approve","id":"chioggia"}`. State JSON is the full `AppState` from
`mobile/core`, plus `connection` for live, for example `waitingCount`,
`savedStory.approved`, `savedStory.refused`, `stats.approved`, `toast.kind`,
`toast.text`, `connection.status`. No new event or state shape was invented for
UniFFI.

## Reproduce

```bash
cd mobile/uniffi
./scripts/prove.sh          # fixture proof, no server needed
./scripts/prove-live.sh     # live proof; starts its own serve.sh server
```

`scripts/prove.sh` runs, in order:

```bash
cargo test
cargo build --release
cargo run --features cli --bin uniffi-bindgen -- generate \
  --library target/release/libfactkeep_mobile_uniffi.dylib \
  --language swift --out-dir generated/swift
cargo run --features cli --bin uniffi-bindgen -- generate \
  --library target/release/libfactkeep_mobile_uniffi.dylib \
  --language kotlin --out-dir generated/kotlin
# dynamic link
swiftc -O -module-cache-path target/swift-module-cache \
  -Xcc -fmodule-map-file="$PWD/generated/swift/factkeep_mobile_uniffiFFI.modulemap" \
  -Xcc -I"$PWD/generated/swift" \
  -L target/release -lfactkeep_mobile_uniffi \
  -Xlinker -rpath -Xlinker "$PWD/target/release" \
  generated/swift/factkeep_mobile_uniffi.swift consumers/swift/main.swift \
  -o target/swift-smoke
./target/swift-smoke ../mvp/fixture.json ../spec/today.json
# static link (same Swift, Rust archive)
swiftc -O -module-cache-path target/swift-module-cache \
  -Xcc -fmodule-map-file="$PWD/generated/swift/factkeep_mobile_uniffiFFI.modulemap" \
  -Xcc -I"$PWD/generated/swift" \
  generated/swift/factkeep_mobile_uniffi.swift consumers/swift/main.swift \
  target/release/libfactkeep_mobile_uniffi.a -o target/swift-smoke-static
./target/swift-smoke-static ../mvp/fixture.json ../spec/today.json
# bridge smoke (UiListener + uiJson + revision + refreshAsync), static link
swiftc -O -module-cache-path target/swift-module-cache \
  -Xcc -fmodule-map-file="$PWD/generated/swift/factkeep_mobile_uniffiFFI.modulemap" \
  -Xcc -I"$PWD/generated/swift" \
  generated/swift/factkeep_mobile_uniffi.swift consumers/swift/bridge.swift \
  target/release/libfactkeep_mobile_uniffi.a -o target/swift-bridge-smoke
./target/swift-bridge-smoke ../mvp/fixture.json
```

The bridge smoke checks the generated Swift bridge without a server: `uiJson` for Today (golden-shaped, default contexts), Settings, the connect form (empty secure value, `submitConnect`) and `busy`; a `UiListener` that calls `uiJson`/`stateJson` from inside `onUiChanged`; revision bumps and `setListener(nil)`; the legacy sentinel for `inbox`; `refreshAsync()` as a no-op on `AppHandle`; and a bad context throwing `FkError.InvalidInput`.

`scripts/prove-live.sh` needs the root server binary at
`target/debug/factkeep` (build it with
`cargo build -p factkeep --bin factkeep`). It uses its own throw-away folder and
a free loopback port, so it does not disturb another server; set `FK_LIVE_PORT`
to force a port or `FK_LIVE_KEEP=1` to keep the folder. It:

1. builds the release library and regenerates the Swift bindings;
2. compiles `consumers/swift/live.swift` against the generated Swift + dylib;
3. starts `mobile/live/serve.sh --dir <tmp> --port <free>` and waits for it to
   seed (`waitingCount == 1`);
4. runs `./target/swift-live refuse <address> <person.key>`: init, refresh,
   open the first waiting item, refuse it with a reason, typed-error checks;
5. checks server truth: the decision is `refuse` with the reason as an open
   comment on `sys/reviews/handbook/how-we-work`, and `0` items wait;
6. edits the handbook as the agent:
   `FACTKEEP_STORE=... FACTKEEP_KEY=$(cat agent.key) FACTKEEP_AGENT=writer
   target/debug/factkeep artifact edit handbook/how-we-work --saw 1
   --old 'Say where it comes from' --new 'Name the source of every number'`,
   and checks 1 version waits;
7. runs `./target/swift-live approve <address> <person.key>`: init (v2), open,
   approve, `waitingCount == 0`, `savedStory.approved == 1`, `ok` toast;
8. checks server truth (`approve`, `0` waiting) and that neither key appears in
   the captured outputs; stops the server and removes the folder.

The manual equivalent after `prove-live.sh` has built `target/swift-live` is:

```bash
# terminal 1: a fresh lab server (invented data); note the address and key files
mobile/live/serve.sh --dir /tmp/fk-uniffi-live --port 4632
# terminal 2, from mobile/uniffi:
./target/swift-live refuse  http://127.0.0.1:4632 /tmp/fk-uniffi-live/person.key
FACTKEEP_STORE=http://127.0.0.1:4632 FACTKEEP_KEY="$(cat /tmp/fk-uniffi-live/agent.key)" \
  FACTKEEP_AGENT=writer ../../target/debug/factkeep artifact edit handbook/how-we-work \
  --saw 1 --old 'Say where it comes from' --new 'Name the source of every number'
./target/swift-live approve http://127.0.0.1:4632 /tmp/fk-uniffi-live/person.key
```

`--saw 1` is right after the refusal: a refusal records a decision on v1 and
does not create a new artifact version, so the agent's edit reads v1 and writes
v2. The refusal reason travels to the server as the decision's `text` and is
stored as an open review comment; `decision.words` is the server's own refusal
boilerplate.

`-Xcc -fmodule-map-file=...` is required for Swift to import the generated FFI
Clang module; `-I generated/swift` alone is not enough. In an Xcode target the
generated `.h` and `.modulemap` would be the bridging/module inputs instead.

## Evidence (run of 2026-12-31)

### Fixture proof

```text
== rust tests (facade over mobile/core) ==
running 8 tests
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out

== release library (cdylib + staticlib) ==
target/release/libfactkeep_mobile_uniffi.dylib   3,969,920 bytes
target/release/libfactkeep_mobile_uniffi.a     130,586,264 bytes

== run Swift smoke (dynamic) ==
PASS init -> screen=today waitingCount=5
PASS tab inbox -> screen=inbox waitingCount=5
PASS openItem chioggia -> screen=item item.id=chioggia
PASS approve chioggia -> screen=inbox waitingCount=4 approved=1
PASS stateJson -> waitingCount=4 approved=1
PASS malformed event -> FkError.InvalidInput(event is not valid: expected ident at line 1 col...)
PASS malformed event -> state unchanged
PASS todayViewJson -> selectedDayIndex=1 days=8 sections=3
SWIFT UNIFFI SMOKE: ALL CHECKS PASSED

== compile + run Swift smoke against the static archive (iOS-style link) ==
SWIFT UNIFFI SMOKE: ALL CHECKS PASSED
```

`otool -L target/swift-smoke` lists `libfactkeep_mobile_uniffi.dylib`; the static
binary has no dynamic Factkeep dependency. `mobile/core` tests: 12 passed (run
with `CARGO_HOME=/tmp/fk-cargo-home CARGO_TARGET_DIR=/tmp/fk-core-target cargo
test` so the proof does not write into `mobile/core`).

### Round 20 bridge proof

```text
== rust tests (facade over mobile/core) ==
running 18 tests
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out

== compile + run Swift bridge smoke (UiListener + uiJson + revision + refreshAsync) ==
PASS fixture uiJson({}) -> schema=1 today tree (10068 bytes)
PASS dispatch -> revision=1 listener=[1] re-entrant ui/state reads=1/1
PASS contexts -> settings tree, connect form (empty secure value), busy rows disabled
PASS legacy sentinel -> {"schema":1,"screen":"inbox","renderer":"legacy"} revision=2
PASS setListener(nil) -> listener stopped; revision=3
PASS refreshAsync() on AppHandle -> no-op
PASS bad context -> FkError.InvalidInput(context is not valid: expected ident at ...)
SWIFT BRIDGE SMOKE: ALL CHECKS PASSED
```

The 18 tests are the 8 original ones plus 10 bridge tests: `ui_json` fixture Today/Settings vs the goldens; the fixture Devices state vs the Devices golden (the fixture 12 events cannot navigate to Devices — devices is a live screen); a dialog context taken from the golden producing the golden tree; connect/busy/unknown-field/sentinel/bad-context handling; revision and listener set/replace/clear; a re-entrant listener calling `uiJson`/`stateJson` from inside the callback (on a separate dispatch thread with a timeout, so a deadlock fails instead of hanging); `LiveApp` `ui_json` filling the live half from the connection (ready Today with 5 tools, busy Today matching the golden busy tools and block order, legacy `item`, live Settings, `openDevices` with 3 keys / This device / Other keys (2) / End / Ended, `busyKey` "Ending…", a dialog from the golden, no key in any tree); sync refresh/dispatch/refusal revision + listener and `setListener(None)`; `refresh_async` against a stopped server (error connection recorded, old data kept, banner warn + Retry, listener reads `uiJson`/`stateJson` from the worker thread, revision +1, a second call +1); and single-flight (two `refresh_async` calls while one request is delayed run one `/v1/today`, bump once and notify once; a `ui_json` from another thread during the worker returns the refreshed tree).

Round-20 artifacts (2026-12-31, macOS arm64): `target/release/libfactkeep_mobile_uniffi.a` 143,598,656 bytes; `libfactkeep_mobile_uniffi.dylib` 5,016,944 bytes; generated Swift 1,593 lines / 57,257 bytes; generated Kotlin 2,505 lines / 100,843 bytes. Android JNI libraries rebuilt with `scripts/build-rust.sh`: arm64-v8a 5,622,896 bytes, armeabi-v7a 3,345,840 bytes, x86_64 6,343,376 bytes; 40 UniFFI exports each, including the 8 new method symbols (`apphandle`/`liveapp` × `ui_json`, `revision`, `set_listener`, `refresh_async`). The generated Kotlin was regenerated and the Android `.so` rebuilt; the Android app/Kotlin tests were not run in this round (the Android owner builds the app). The fixture proof was re-run with the new bridge smoke: `PROVE_EXIT=0`, 18 tests, dynamic + static Swift consumers, bridge smoke all pass.

### Live proof

```text
== release library (fixture AppHandle + live LiveApp) ==
== generate Swift bindings (uniffi-bindgen, library mode) ==
== compile live Swift consumer (generated Swift + Rust dylib) ==
== start real lab server (mobile/live/serve.sh) on http://127.0.0.1:50825 ==
== Swift live smoke: refuse the seeded waiting version with a reason ==
PASS live init -> connection.status=ready waitingCount=1 first=handbook/how-we-work
PASS live refresh -> connection.status=ready waitingCount=1
PASS live openItem handbook/how-we-work -> screen=item title=How we work here
PASS live refuseWithReason handbook/how-we-work -> waitingCount=0 toast="Refused “How we work here”" savedStory.refused=1
PASS bad address -> FkError.Live(kind=invalid code=bad_address detail="`http://facts.example.test` would send your key ...")
PASS wrong key -> FkError.Live(kind=signedOut code=no_key retryable=false)
PASS closed port -> FkError.Live(kind=offline retryable=true)
SWIFT UNIFFI LIVE SMOKE (refuse): ALL CHECKS PASSED
PASS server truth: refusal with reason recorded (refuse)
PASS server truth: 0 items wait after the refusal
== agent edits the handbook (new waiting version) ==
PASS seed: the agent edit created 1 waiting version (v2)
== Swift live smoke: approve the new waiting version ==
PASS live init (second version) -> connection.status=ready waitingCount=1 item=handbook/how-we-work title=How we work here
PASS live openItem (new version) -> title=How we work here body="Name the source of every number. A person says yes."
PASS live approve handbook/how-we-work -> waitingCount=0 toast="Approved “How we work here”" savedStory.approved=1
PASS live stateJson -> waitingCount=0
SWIFT UNIFFI LIVE SMOKE (approve): ALL CHECKS PASSED
PASS server truth: approve recorded; 0 items wait
PASS no key in the proof's captured outputs (state JSON, editor output, server log)

LIVE UNIFFI SMOKE: ALL CHECKS PASSED (refuse with reason -> agent edit -> approve)
```

The live proof's state JSON was also checked by the Swift consumer itself: it
parses each returned state and asserts `connection.status == "ready"`,
`connection.pending == false`, `connection.error` empty, `waitingCount` and the
`waiting` id list, `savedStory.refused/approved`, `stats.refused/approved`, and
`toast.kind`/`toast.text`. The key check is `!stateJson.contains(key)` on the
initial, opened, refused, approved and re-read states while the key is passed to
`LiveApp::new`.

### Repository checks

From the repo root, `CARGO_HOME=/tmp/fk-cargo-home cargo xtask check`: all 14
checks `ok` (`boundaries`, `purity`, `routes`, `page links`, `web`, `web words`,
`packages`, `scenarios`, `notes`, `evidence`, `links`, `index`, `constitution`,
`private`). The private-path check scans the new sources, scripts and generated
bindings without a finding; the crate-local cargo cache stays under the
git-ignored `target/`.

The Kotlin bindgen run prints a harmless warning: `Unable to auto-format ...
ktlint: NotFound`; ktlint is not installed. Pass `--no-format` to silence it.

Tools: rustc/cargo 1.99.0, uniffi 0.32.2 (crate, macros and bindgen), Apple Swift
6.4 (swift-driver 1.168.6), macOS arm64. Target arch for the proof is the macOS
host.

## Environment notes

- In this sandbox the default `~/.cargo` cache was not readable, and a `CARGO_HOME`
  under `/tmp` made `uniffi_bindgen`'s askama templates fail (the `/tmp ->
  private/tmp` symlink breaks askama's relative `askama.toml` lookup: `couldn't read
  .../private/tmp/.../askama.toml`). The proofs therefore use a crate-local,
  git-ignored `target/cargo-home/`; `scripts/prove.sh` and
  `scripts/prove-live.sh` pick it up when present and otherwise use the normal
  `CARGO_HOME`. This is a sandbox workaround, not a product dependency.
- Adding the live facade pulls the `factkeep-store-remote` transport tree (ureq,
  rustls, aws-lc-rs) into the release library; `target/cargo-home` now caches
  those crates too. Both binaries grew (dylib ~3.8 MiB, static archive ~125 MiB).
- `nm -g target/release/libfactkeep_mobile_uniffi.a` shows zero UniFFI symbols
  because thin LTO objects are LLVM bitcode that `nm` cannot read. Linking the
  archive with `swiftc` and running it is the check that matters, and it passes.
- `mobile/core/src/lib.rs` needed one change earlier for this crate to wrap
  `AppCore` instead of the C ABI: the lead added `pub mod app;` (line 11).
  `AppCore` and `Event` are otherwise unchanged. This crate made no edit to
  `mobile/core` or `mobile/live`.

## Production path / remaining work

1. **Both hosts migrated and the lab C ABI retired (rounds 4–5):** `mobile/swift/Mvp`
   uses `AppHandle`/`LiveApp` from generated Swift and links
   `libfactkeep_mobile_uniffi.a`; no `fk_*` calls remain in the host. In round 5 the
   hand-written app/live C ABI was removed from `mobile/core/src/app.rs`,
   `mobile/live/src/lib.rs` and `mobile/core/include/factkeep_mobile.h`; only the
   Today-lab `fk_today_view`/`fk_string_free` remain, and the `abi-boundary` gate
   enforces the absence of `fk_app_*`/`fk_live_*` from sources, header and staticlib.
2. **Android is done (rounds 2–3):** `DemoCore` is deleted, `RustCore`/`LiveEngine` use
   `AppHandle`/`LiveApp`, `scripts/build-rust.sh` cross-compiles the `.so` for three ABIs
   and the APK packages it with JNA; generated Kotlin is compiled and exercised by
   `RustCoreTest` (12/12), `LiveJsonTest` (6/6) and `FactkeepUiTest` (4/4) on an emulator.
   Next Android work: HTTPS to a real host, physical device, release/R8, TalkBack.
3. iOS: add `aarch64-apple-ios` (and simulator) targets, build the static archive
   per slice, produce an XCFramework, and add the generated Swift to the app target.
4. **Round 20 bridge (architecture phase 2a):** both handles expose `ui_json`, `revision`,
   `set_listener` + `UiListener` and `refresh_async`; `consumers/swift/bridge.swift` proves the
   generated Swift bridge, and 10 bridge tests cover the fixture/live paths. Next (phase 2b):
   switch one renderer flag for Today + Devices + the Settings connect form behind the
   legacy default; the store's live orchestration/effects are not wired behind the bridge yet
   and the renderer agents are coding against the generated signatures in this README.
4. Decide the state boundary: today the facade passes JSON strings. If the hosts
   want typed `AppState`/`Connection` in Swift/Kotlin, export the state types
   through UniFFI too instead of parsing JSON in the host.
5. Add a CI job (on a machine with Xcode/Android toolchains) that runs
   `scripts/prove.sh` and `scripts/prove-live.sh` plus the iOS/Android builds, so
   bindings cannot drift from the core contract. The live proof needs the root
   `factkeep` server binary; the fixture proof does not.
6. Retire the lab C ABI in `mobile/live` (`fk_live_*`) once the SwiftUI host and
   Android host call `LiveApp`/`AppHandle` from generated bindings.
