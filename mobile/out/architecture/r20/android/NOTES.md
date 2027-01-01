`# Android architecture phase 2a — round 20 evidence (task-70, 2026-12-31)

**Status: PASS on the Android 16 / API 36 arm64-v8a emulator (emulator-5554), debug APK only.**
Today and Devices render from the Rust UiTree behind a **debug-only** `ui_tree` launch extra;
Settings and every other screen stay legacy. Default off leaves the legacy screens and the
97-entry snapshot baseline untouched. This is emulator evidence, not a physical-device, release-design
or TalkBack claim. `scripts/build-rust.sh` was not run: uniffi-live's generated bindings and `.so`
(Dec 31 20:24) were consumed as-is and not hand-edited.

## Flag

- Launch (debug): `adb shell am start -n dev.factkeep.mobile.mvp/.MainActivity --ez ui_tree true`
  (MainActivity gates on `BuildConfig.DEBUG`; the round-19 `--ez gallery true` extra still works and
  wins if both are passed). Release ignores both extras: installing the R8 APK and launching with
  `--ez ui_tree true --ez gallery true` shows the normal legacy fixture Today and logs 0
  `FactkeepUiTree` lines (`release-flag-ignored.png/-ui.xml`).
- Default off: legacy Today/Settings differ from the round-19 spot renders by **0 pixels**;
  `check-snapshots.mjs` **97/97** (baseline untouched).
- With the flag on only Today + Devices consume the tree; even though `uiJson("{}")` also returns a
  Settings tree, Settings keeps the legacy view (and the shell banner).

## Files changed (all under `mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/` unless noted)

- **New `ui/tree/UiTree.kt`** — org.json decoder for the golden shape: `UiTree{schema, screen, title,
  topbar{title, back, actions}, tools, banner, body, overlay, tabbar, a11y}`, flexible `UiNode`,
  `UiAction{id, params}` (typed params), chip/button/trailing/day/a11y/overlay models,
  `UiTreeSnapshot(tree, revision)`. Tolerant: unknown fields ignored, optional fields defaulted,
  legacy marker/malformed/other schema -> null (host falls back to legacy).
- **New `ui/tree/UiTreeScreen.kt`** — Compose renderer built from the real kit: `FkTopBar` + tree back,
  `FkToolPill` (new `internal` extraction in `ui/components/FactkeepChrome.kt`, legacy output
  identical) in a `LazyRow`, `FkSectionHeading` + `FkCountChip`, `FkCard`, waiting/task/news/info/
  settings rows, device + other-key card composition, day strip, monospaced Key pill, chips, buttons
  (incl. trailing `smallDanger` End with its per-key a11y label), icon buttons, empty state, property
  list/stat grid, tree banner. A11y labels/hints/roles/selected/disabled come from the tree. Overlay
  dialogs/toasts are ignored (shell-owned).
- **New `ui/tree/UiTreeJsonTest.kt`** (app/src/test) — 10 JVM tests: all 8 required goldens, every
  golden in the repo decodes, unknown fields/missing optionals tolerated, legacy marker/malformed/
  other-schema fallback, action params, overlay decode, device/ended/busy button data, icon mapping.
- **`MainActivity.kt`** — `by viewModels()`; reads `--ez ui_tree true` (debug only, gallery wins),
  calls `viewModel.prepareUiTree(showUiTree)` before the first frame, passes `uiTree` to `FactkeepApp`.
- **`FactkeepApp.kt`** — routes Today/Devices through `UiTreeScreen` when the tree's screen matches
  state; tree tabbar (selected/badge); tree banner (shell `FkLiveBanner` suppressed only on tree
  screens); native `FkConfirmDialog`s for tree dialog intents (End key / Sign out / Reset demo copy,
  then `EndKey`/`SignOut`/`Reset`); toast and legacy fallback unchanged; blocking signed-out/first-load
  screens remain shell-native.
- **`state/AppViewModel.kt`** — `Content.tree: UiTreeSnapshot?`; `prepareUiTree`; listeners on fixture
  `AppHandle` + `LiveApp`; `onUiChanged(ULong)` -> main-looper `Handler` post -> coalesced wake; reads
  `stateJson()` + `uiJson("{}")` off-main (no re-entrant dispatch); tracks `lastTreeRevision`;
  `withTree()` re-reads the tree after every state change; `onTreeAction` mapping; tree-path
  `refresh -> refreshAsync()` (+2 s fallback re-read, logged only if no wake).
- **`core/FactkeepCore.kt` / `core/RustCore.kt` / `core/LiveEngine.kt`** — additive FFI wrappers:
  `uiJson`, `setUiListener`, `revision` (ULong -> Long), `refreshAsync`, `stateJson()` on LiveEngine;
  strong callback refs attached at init/connect.
- **`FactkeepChrome.kt`** — `FkToolPill(label, icon, onClick, enabled)` extracted from the private
  `ToolPill` for tree tools (legacy `TodayTools` unchanged; 0-pixel parity checked).
- Docs: `mobile/android/mvp/README.md` (round-20 section, top status, rows, debt, tests, summary),
  `mobile/out/android/perf-a11y/PERF-A11Y.md` (round-20 APK row).
- **Not edited:** uniffi generated bindings, `.so`, core/live Rust sources, tokens/design, harness,
  specs, baseline, root docs, tokens.json/generator/generated Kotlin/Swift. No baseline re-record.

## Action map (`AppViewModel.onTreeAction`; dialog intents handled by FactkeepApp)

| Tree action | Host handling |
| --- | --- |
| `tab` | `AppEvent.Tab(tab)` (also the tree tabbar's taps) |
| `selectDay` | `AppEvent.SelectDay(index)` |
| `openItem` / `openPage` | `AppEvent.OpenItem(id)` / `OpenPage(id)` |
| `back` | `AppEvent.Back` (tree topbar back + system Back on Devices) |
| `openDevices` | `AppEvent.OpenDevices` |
| `openSearch`/`openJournal`/`openGraph`/`openMembers`/`openTrust` | matching `AppEvent.Open*` |
| `openTasks` / `openTask` | `AppEvent.OpenTasks` / `OpenTask(task)` |
| `endKey` / `signOut` / `reset` | `AppEvent.EndKey(id)` / `SignOut` / `Reset` |
| `clearToast` | `AppEvent.ClearToast` |
| `refresh` | live: `LiveApp.refreshAsync()` then listener wake; fixture: `AppHandle.refreshAsync()` (no-op) |
| `requestEndKey{id,name}` | FactkeepApp opens the existing End-confirm dialog; confirm -> `EndKey(id)` |
| `requestSignOut` / `requestReset` | FactkeepApp opens the existing sign-out / reset confirm; confirm -> `SignOut` / `Reset` |
| `confirmDialog` / `cancelDialog` | ignored (tree overlay is shell-owned) |
| unknown / missing params | ignored + logged (never dispatched) |

## Parity: legacy vs tree (same lab 4882, final debug APK `b8ade45e…`)

| Screen | Result |
| --- | --- |
| Today fixture | **0 differing pixels** below the status bar; 22 nodes / 22 bounds identical above the fold. |
| Today fixture, scrolled to bottom | Tree adds the golden footnote row `Invented data. No server connection in this MVP run.` (+12 dp gap; content ~70 px taller). Legacy fixture Today has no footnote. Only fixture difference. |
| Today live ready | Bounds identical for every node; pixel diffs only relative-time digits (3 vs 4 min ago: 2 × 252 px). |
| Devices live ready | Bounds identical except title: golden Devices top bar has no Reload action -> tree omits the legacy Reload icon (497 px) and the title node spans [169,167][1048,216] vs [169,167][922,216]. Only minute digits otherwise. |
| Devices live ended | Same: bounds identical except the title; labels differ only by golden a11y text; 1085 px = Reload 497 + minute digits. Ended chip, no End button, `made … · ended just now` all present. |
| End dialog | All 4 labels/bounds identical between the tree-opened dialog and the legacy dialog. |
| A11y labels | Tree uses the golden labels: `Ana, manage, this device, key X, made X ago.`, `writer, work, key X, made X ago, ended just now.`, waiting `… Waits.` (one period), news `Chioggia. writer wrote this page. 3 min ago. Opens Chioggia.`, All tasks hint `Opens all tasks`. Legacy merged labels use periods/capitalisation and no `Opens …` suffix. Roles/clickability/bounds equal. |
| Parity patches | waiting tile = legacy Agent-kind teal rule (tree tone is icon-based; golden Agent chip teal); This device chip = legacy `sel` (golden tone teal); other-key tile icon = `soft` ink. Without these three the only diffs were those tiles/chip/icons. |

## Listener / revision / refreshAsync proof (final APK, saved logcat)

`mobile/out/architecture/r20/android/listener-proof-logcat.txt`:

```
12-31 20:40:22.359  5091  5091 I FactkeepUiTree: tree refresh -> refreshAsync()
12-31 20:40:22.397  5091  5091 I FactkeepUiTree: listener onUiChanged revision=4
12-31 20:40:22.399  5091  5091 I FactkeepUiTree: wake re-read: listenerRevision=4 revision=4 screen=today tree=today refresh=true
```

Walk: tree Today live-ready -> killed the 4882 server -> legacy Settings "Reload from server" failed
(`legacy-settings-live-reload-failed`) -> Today tree rendered the tree banner
(`tree-today-live-error-banner`: warn card, message + Retry, no tools, no All tasks) -> restarted the
server on the same folder -> tapped the tree banner's Retry (`UiAction refresh` -> `LiveApp.refreshAsync()`)
-> the core's worker bumped the revision and called the listener -> the main-looper wake re-read
`stateJson()` + `uiJson("{}")` -> the refreshed tree (`tree-today-live-refreshed`) shows tools
Search/Journal/Graph/Members, the All tasks row and the live footnote, with the banner gone. Fixture
dispatches also wake the listener (e.g. opening Devices: `listener onUiChanged revision=2` /
`wake re-read: … screen=devices tree=devices refresh=false`). The 2 s fallback re-read did not fire.

End flow on the tree: Devices ready -> End -> tree-opened native dialog -> End key -> `EndKey`
(legacy AppEvent flow) -> Devices ended tree (Ended chip, no End button, `made 6 min ago · ended just
now`) + toast; server keys truth saved in `keys-after-end.json` (agents/writer ended=True, people/ana
ended=False, yours d7282d96).

## Evidence files (44)

PNG + UI XML pairs: `legacy-today-fixture`, `tree-today-fixture`, `tree-today-fixture-final`,
`legacy-today-fixture-scrolled`, `tree-today-fixture-scrolled`, `final-fixture-today`,
`legacy-today-live-ready`, `tree-today-live-ready`, `tree-today-live-error-banner`,
`tree-today-live-refreshed`, `legacy-devices-live-ready`, `tree-devices-live-ready`,
`tree-devices-live-ended`, `tree-devices-live-ended-final`, `legacy-devices-live-ended`,
`legacy-devices-end-dialog`, `tree-devices-end-dialog`, `legacy-settings-fixture`,
`legacy-settings-live-reload-failed`, `release-flag-ignored`. Plus `keys-after-end.json`,
`listener-proof-logcat.txt`, `logcat-r20-full.txt` (0 FATAL EXCEPTION; its AndroidRuntime lines are
uiautomator's own launcher process), `NOTES.md`.

## Tests / gates / APKs

- **142/142 JVM** (26 classes, 0 failures/errors/skipped): 132 previous + `UiTreeJsonTest` 10.
- **4/4 instrumented** `FactkeepUiTest` on emulator-5554.
- `design-tokens.mjs --check` in sync; `design-system-gate.mjs` 7/7; `spec-gates.mjs` 238/238;
  `check-snapshots.mjs` **PASS 97/97** (0 drift, baseline untouched); `cargo xtask check` 14/14.
  `mvp-gates.mjs`/`smoke.sh` were **FAIL at hand-off** on one concurrent Swift host check
  (`host-nav-static` "Inbox badge is not derived from state.waitingCount"; final 19 pass / 1 fail;
  `host-binary` briefly failed then passed after mvp-swift rebuilt), not on Android; Android gate
  texts pass.
- **Debug APK** `app-debug-live.apk` **29,136,289 B**, sha256
  `b8ade45e6c634f34645362db8dd5f3dc8846022d034b8de5a460bad8414b8216` — walked; installed hash matched.
- **R8 release** `app-release-r8.apk` **17,805,204 B**, sha256
  `eff0fc12cffd5acdf8e7f8e2df05880a502f3374eece3cdb28c3e48ea21b0f63` — built; ignores the extras.
- Copies in `mobile/out/android/target/`; 27 XMLs in `mobile/out/android/test-results/` (26 JVM +
  1 instrumented).

## Deviations / not covered

- Tree `devices_live_busy` "Ending…" state was not observed: the local server finishes before a dump,
  the host re-reads the tree after the result, and `uiJson("{}")` carries no busy context. The golden
  decodes (tested); the legacy busy states are unchanged.
- Overlay dialog/toast are intentionally ignored by the renderer (native dialogs + shell toast used).
- Blocking signed-out/first-load screens stay shell-native; the signed-out tree goldens
  (banner + empty sections) are decoded/tested but not rendered.
- Tree screens captured light only; no dark / 200% / rotation tree walk; error-banner and refreshed
  tree light only. Topbar/section actions are not rendered (none in the Today/Devices goldens).
- The golden Devices top bar has no Reload action, so the tree path loses the legacy Reload icon.
- Settings tree is returned by `uiJson("{}")` but intentionally not rendered; other screens return the
  legacy marker.
- Not covered: physical device, TalkBack/focus order, contrast of rendered pixels, HTTPS/TLS, iOS,
  performance, Swift side (mvp-swift), human review (PENDING).
- Clean-up: fresh lab 4882 stopped; app data cleared; emulator left on legacy fixture Today; font 1.0,
  night no; Gradle `app/build`/`.gradle`/`.kotlin` intermediates removed; APKs/test XMLs copied out.
