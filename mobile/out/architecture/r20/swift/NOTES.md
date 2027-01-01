# Round 20 — Swift UiTree walking skeleton (task-69)

Architecture phase 2, slice P2a: **Today + Devices rendered from the Rust `UiTree` behind
`--ui-tree`**; Settings and every other screen stay legacy. Dialogs, toasts and blocking
screens stay shell-native (the tree's `overlay` is ignored; the existing native alerts,
Refuse/thread sheets and toast still fire). Flag **default off** → legacy views and the
97-entry baseline are unchanged.

Final binary **39,386,992 bytes** (20:48), **32 Swift files** under `mobile/swift/Mvp/`.
Parity on the same state and same binary: **all rendered pairs are PIXEL-IDENTICAL**
(0 changed pixels of 1,316,640).

## Files (all new files; no existing component renamed or removed)

| File | Role |
| --- | --- |
| `UiTree.swift` (new) | Tolerant Codable decoder for the golden `UiTree` shape: `UiTree` {schema, screen, title, renderer, topbar{title, back?, actions[]}, banner?, tools?, body [UiNode], overlay?, tabbar?, a11y?}, flexible `UiNode` (kind + optional id/role/text/title/message/tone/icon/label/summary/meta/chips/trailing/rowKind/enabled/action/actionButton/button/iconButton/keyPill/children `body`/days/rows/items/…), `UiAction` {id, params}, chip/trailing/button/keyPill/emptyState/banner/dayStrip/a11y/overlay structs. Unknown fields are ignored; only schema/screen are effectively required. The node's `action` is disambiguated by shape: `{id, params}` → action; `{title, variant, …}` → empty-state button. `fkDecodeUiTree(_:)`. |
| `UiRenderer.swift` (new) | `FKUiTreeScreen(store:p:tree:onAction:)` — renders the tree with the real kit: `FKTopBar` + back `FKIconButton`/actions, tree banner, `FKToolPill` horizontal row, body nodes, `FKTabBar`, native shell overlays untouched. |
| `UiTreeSmoke.swift` (new) | `--ui-tree-smoke`: headless live proof of the listener + worker refreshAsync + tree actions + error state on a fresh lab (19 checks). |
| `Components.swift` | Added `FKKeyPill` (monospaced Key pill, shared by Devices and the renderer; pixel-neutral) and `FKTabBar` optional `selectedOverride`/`badgeOverride` (legacy default unchanged: `tab == .inbox ? state.waitingCount : 0` is still the literal default the nav gate checks). |
| `DevicesScreen.swift` | `keyPill(_:)` now returns `FKKeyPill` (identical pixels). |
| `AppStore.swift` | Round-20 UiTree mode: `uiTreeEnabled`, `uiTree`, `uiRevision`; `FKUiListener: UiListener`; `enableUiTree()`, `syncUiTree()`, `uiTreeWake(revision:)`, `refreshFromUiTree()`, `handleUiAction(_:)`; applyState re-fetches the tree when enabled; deinit drops the listener. |
| `LiveBackend.swift` | `uiJSON()` → `app.uiJson(contextJson: "{}")`, `setListener`, `refreshAsync`, `revision` on the live backend protocol/UniFFI wrapper. |
| `RootView.swift` | `uiTreeForCurrentScreen`: only Today or Devices, only when `--ui-tree`, only when the core's tree is migrated and for the current screen; renders `FKUiTreeScreen` (which owns its own tab bar from `tree.tabbar`); otherwise the legacy screen + legacy `FKTabBar`. Blocking screens, alerts, sheets and toasts unchanged. |
| `main.swift`, `run.sh`, `README.md` | `--ui-tree` (off by default), `--ui-tree-golden FILE` (QA: render a golden tree through the renderer), `--ui-tree-smoke`; `run.sh ui-tree-smoke URL KEYFILE [--kill-server-pid PID]`; --ui-tree is honoured by `--snapshot`, `--live-snapshot`, `--gui-smoke` and the GUI. |

Not edited: `mobile/uniffi` (generated bindings / staticlib used as delivered),
`mobile/core`, `mobile/live`, `mobile/android`, `mobile/harness`, `mobile/spec`,
`mobile/design`, `mobile/design/tokens.json`, `mobile/reference/native-baselines.json`,
root docs, app screenshot dirs.

## Decoder / golden coverage

Goldens read: `today_fixture`, `today_live_ready`, `today_live_error`,
`today_live_signed_out`, `today_live_toast`, `today_live_busy`, `devices_fixture`,
`devices_live_ready`, `devices_live_three`, `devices_live_busy`, `devices_live_toast`,
`devices_end_dialog` (all under `mobile/core/tests/golden/`; read against
`mobile/core/src/headless.rs`).

Decoded node kinds: `section`, `card`, `heading`, `text`, `row` (waiting / task / news /
settings / device / key / info), `divider`, `keyPill`, `chip`, `button`, `iconButton`,
`emptyState`, `dayStrip`, `field`, `propertyList`, `statGrid`. Today/Devices goldens
exercise every kind except `field`, `propertyList`, `statGrid`, `iconButton` and the
standalone `button`/`chip` nodes (decoded and mapped to `FKButton`/`FKTag`/`FKIconButton`/
`FKPropertyList`/stat-grid pattern; not rendered by this slice; Settings stays legacy).
Tolerant decoding: unknown fields ignored, additive optional fields accepted, `renderer:
"legacy"` trees fall back to the legacy view.

## Renderer mapping (real kit, design tokens only)

- **Top bar**: `FKTopBar` (root 17/600; Devices pushed with back `FKIconButton` 44 pt,
  label/hint from tree a11y; trailing actions when present).
- **Banner**: tree `banner` → yellow (`warn`)/red (`error`)/grey (`info`) r12 banner in the
  FKConnectionBanner look: info icon 15 + helper text; for `warn` with a connection, the
  `Live · <status> · showing the last loaded workspace` line + Retry `FKButton` (reset icon,
  44 high, disabled while pending) → `refresh` action. `error` has no retry (signed-out/
  first-load are still the shell blocking screens; see gaps).
- **Tools**: `FKToolPill` in a horizontal `ScrollView` (order Search, Journal, Graph,
  Members, Trust; next pill peeks; 44 pt hit; actions `openSearch` etc.).
- **heading**: `role: greeting` → sun tile 44/r12 + `FKType.greeting` (28/700, tracking
  role value, lineSpacing 2) + header trait; others: `title` → `detailTitle`, else `section`.
- **text**: `date` → `FKType.date` soft (top 4); `caption` → `caption` soft (top 8, Devices
  `N keys`); inside a card: `helper` → lock icon 13 + helper 13.5/400 soft, lineSpacing 2.5
  (Devices helper) / plain; `meta` → meta 12.5 soft; `summary` → summary 14.5 soft, 14/14
  padding (empty copy; matches legacy Today); `caption`; `body` 16/400.
- **dayStrip**: 44×50 cells, r12, selected `sel` fill + `act` number, weekday 11.5/500
  (legacy explicit; see role mismatch note), dayNumber 15.5/600; horizontal scroll,
  `.scrollIndicators(.never)`, 24 top; a11y label/value/traits/hint from the tree's day a11y.
- **section**: `FKSectionHeader(title:count:)`; top gap 28 (Today, and Devices after the
  first), 16 for the first Devices section (legacy Devices caption rhythm); single card →
  `FKCard` + 18/10 padding; multiple cards (Other keys) → `VStack(spacing: 12)` + 18/10.
- **card**: `FKCard` with leading `VStack(spacing: 0)` (matches the legacy Devices cards;
  a centered stack shifted the helper row by 0.5 pt). Card items walk the children and
  compose a **device/key row followed by `keyPill` + `text(meta)`** into one header block
  (tile 40/36, name + chips + role; Key pill + meta on the second line), exactly like legacy
  Devices; trailing `button` on a key row → small-danger `FKButton` (38/r10, 13.5/600,
  44 pt target, tree a11y label/hint); `enabled: false` → soft name/meta, no button, `Ended`
  chip stays.
- **row**:
  - `waiting` → the real `FKWaitingRow` built from the golden row: chips[0] yellow = status
    (`Waits`) → trailing chip + chevron; the non-status chip = kind chip (`Price`/`Agent`/`Note`/
    `Page`) on the meta line with `by … · when`; title full width, summary band with the
    trailing chip (round-18 M2 layout); kit a11y label/hint (identical to the tree's).
  - `task` / `news` → the real `FKTaskRow` / `FKNewsRow`; chip → `when` (task); meta → `when`
    (news); page target parsed from the tree a11y "Opens <title>." suffix so the kit label
    matches the tree label exactly.
  - `settings` (Sign out on this device) → 46 pt quiet row (icon 16 + quiet 15/600 + chevron,
    padding 14, hover wash); `enabled: false` disables it (busy).
  - `info` inside a card (All tasks) → 46 pt quiet row with 15.5/600 title (legacy allTasksRow)
    + chevron; top-level `info` (Today footnote) → info icon 13 + meta 12.5 soft, top 26.
  - `device` / `key` → composed card blocks as above; a11y label from the tree (combined on
    the text column for key rows, on the header for the device row; End button keeps its own
    label/hint).
- **divider** → `FKHairline(p:leading:14, trailing:14)`; **keyPill** → `FKKeyPill` (keyMono
  12.5/500 monospaced, grey r6, 6×2); **chip** → `FKTag`; **button** variants → `FKButton`
  (primary 48, secondary 46, danger 46, quiet 44, smallDanger 38/r10; busy disables);
  **iconButton** → `FKIconButton`; **emptyState** → `FKEmptyState` (icon/title/message +
  optional primary button; Devices fixture shows `No devices here.` + `Go back`).
- **tabbar** → existing `FKTabBar` with `selectedOverride`/`badgeOverride` from
  `tree.tabbar` (fallback: shell state; legacy screens pass no overrides, so the default
  `tab == .inbox ? state.waitingCount : 0` stays literal for the nav gate).
- **a11y**: tree labels/hints applied to back/actions, day cells, rows and buttons; waiting/
  task/news use the kit rows whose labels match the tree labels character-for-character;
  device/key/settings/info rows and footnote apply the tree label (+ hint); button traits
  from the real Button views. Tree-level `a11y.announce` is NOT used (toast/dialog
  announcements stay shell-owned, unchanged).

## Action map (`AppStore.handleUiAction`; unknown ids are ignored + logged to stderr)

| Tree action id | Store call |
| --- | --- |
| `tab` {tab} | `selectTab(FKTab(rawValue:))` |
| `selectDay` {index} | `selectDay(index)` |
| `openItem` {id} | `openItem(id)` |
| `openPage` {id} | `openPage(id)` |
| `back` | `goBack()` |
| `openDevices` | `openDevices()` |
| `openSearch` / `openJournal` / `openGraph` / `openMembers` / `openTrust` | the matching store method |
| `openTasks` | `openTasks()` |
| `openTask` {task/key/id} | `openTask(key)` |
| `requestEndKey` {id,name} | `requestEndKey(id, name:)` → existing native end-key confirm alert |
| `requestSignOut` | `requestSignOut()` → existing sign-out confirm (live) / info (fixture) |
| `requestReset` | `requestReset()` → existing reset confirm |
| `reset` | `send(.reset)` (reload / reset dispatch) |
| `endKey` {id} | `endKey(id)` (direct; the tree only emits `requestEndKey`) |
| `signOut` | `signOut()` |
| `refresh` | `refreshFromUiTree()`: live with a handle → `LiveApp.refreshAsync()` (worker; listener wakes); fixture / first-load retry → legacy sync `refresh` |
| `clearToast` | `clearToast()` |
| `confirmDialog` / `cancelDialog` | `confirmDialog()` / `dismissDialog()` (existing dialog flow; overlay actions are not emitted to the tree renderer in P2a) |
| `approve` / `refuse` / `later` / `savePage` | mapped for completeness to `perform(...)`; not emitted by Today/Devices trees |

## Listener + worker refreshAsync (proven by `--ui-tree-smoke`, 19/19 PASS)

- `enableUiTree()` wires one `FKUiListener` (`UiListener`, `@unchecked Sendable`) on
  `AppHandle` or `LiveApp` and reads `revision()`. The callback `onUiChanged(revision:)`
  only does `DispatchQueue.main.async` — **no core call or SwiftUI work on the callback
  thread / no re-entrant dispatch**. On main, `uiTreeWake(revision:)` re-reads `stateJson`
  then `uiJson` and publishes state + tree + revision.
- `applyState` re-fetches the tree via `syncUiTree()` on every state change when the flag is
  on; when the flag is off nothing in the legacy path changes (no listener, no uiJson calls).
- `--ui-tree-smoke` on a fresh verified lab 4880 (final binary): initial revision 0, Today
  tree (5 tools, waiting count 1); `tab` → Settings; `openDevices` → Devices tree (1 other
  key, active `writer`); `requestEndKey` → native dialog opened; `cancelDialog` → closed
  without change; `back` → Settings; `tab` Today. **refresh**: tree `refresh` action →
  `refreshAsync()`; the listener wakes; revision **4 → 5**; state `ready`; tree still Today.
  **error**: the disposable lab is stopped (`--kill-server-pid`), `refresh` again; the
  listener wakes; revision **5 → 6**; connection status `offline`; the tree carries a
  `warn` banner (`http://127.0.0.1:4880 gave no answer: io: Connection refused (os error
  61). Check the address, and whether the server runs`) and the Today body stays — the same
  surface the legacy path shows for a refresh failure. (stderr: none; exit 0.)
- The legacy path is unchanged when the flag is off: `--smoke` 12/12, `--gui-smoke`,
  `--snapshot` 26 PNGs, fresh `--live-snapshot` 48 PNGs and `check-snapshots` **PASS 97/97,
  0 drift** all run without `--ui-tree`.

## Parity table (same state, same binary; 780×1688 per PNG, 1,316,640 px)

| Capture | Legacy vs tree | Note |
| --- | --- | --- |
| Today fixture — light / dark | **PIXEL-IDENTICAL** (0 px each) | tree from FFI `uiJson` == golden `today_fixture`; both directions of the tree render match legacy Today exactly |
| Today live ready (fresh lab, 1 waiting, tools + All tasks) — light / dark | **PIXEL-IDENTICAL** (0 px each) | same lab, same state |
| Devices live ready (2 keys: Ana + active writer) — light / dark | **PIXEL-IDENTICAL** (0 px each) | same lab, same state |
| Today live after writer key ended — light / dark | **PIXEL-IDENTICAL** (0 px each) | legacy-after vs tree-after on the same lab |
| Devices live ended (2 keys incl. ended writer) — light / dark | **PIXEL-IDENTICAL** (0 px each) | legacy-after vs tree-after; `Ended` chip, soft text, no End |
| `devices-ended` tree (with `Ended “writer”` toast) — light / dark | content rows identical (0 px below row 1400) | full image differs only in band rows 1432–1575: the **shell FKToastView** toast. The legacy-after render happens after the key ended (no toast); the tree's toast is the unchanged shell component. |
| Devices busy / End in flight | **not reachable** through `--live-snapshot` (no in-flight state in the snapshot loop) | rendered from golden `devices_live_busy` through the renderer (`tree-golden-devices_live_busy-*`): End shows the core's `Ending…` label, disabled, sign-out row disabled, ended row soft. Legacy busy (actionLocked) keeps the title `End` disabled — a core-owned text difference, not a renderer difference. |

Golden-only renderer states (via `--ui-tree-golden`, not live state):
`today_live_error` (warn banner + Retry), `today_live_signed_out` (error banner),
`devices_end_dialog`/`devices_live_toast`/`today_live_toast` (overlay ignored → same body as
the non-overlay golden; shell overlays stay native), `devices_fixture` (empty state
`No devices here.` + `Go back`), `today_live_ready`, `today_fixture`, `devices_live_ready`,
`devices_live_three`, `devices_live_busy`. All decode and render with ink > 5,000.

Fixes found by parity (all renderer-side, no legacy change):
1. empty-copy card text (`summary` role) used 12 pt vertical padding → 14 pt (legacy Today).
2. card children `VStack` was centered → leading (a 0.5 pt helper shift in Devices).

## Gaps / not covered

- **Only Today + Devices** are rendered from the tree. Inbox, Review, Page, Capture,
  Settings, Search, Journal, Graph, Members, Trust, Tasks, Task and Edit stay legacy
  (Settings has golden trees but is outside this slice and not rendered).
- **Overlays**: `overlay.dialog` and `overlay.toast` are decoded but ignored; native alerts
  (sign-out, end-key, reset), the Refuse reason sheet and the thread composer stay
  shell-native. The tree's `confirmDialog`/`cancelDialog` actions are mapped to the existing
  dialog flow but not emitted in P2a (the shell opens the dialog from `requestEndKey` /
  `requestSignOut`).
- **Blocking states**: signed-out and first-load error still use the shell blocking screens
  (`FKLiveSignedOutScreen` / `FKLiveErrorScreen`); the tree's `banner` is rendered only for
  non-blocking screens (warn refresh banner, error/info banners if emitted). So
  `today_live_signed_out`'s tree banner is not what the user sees in the app — a P2a
  shell-owned difference.
- Tree-level `a11y.announce` is ignored (toast/dialog announcements remain shell-owned and
  unchanged).
- `field`, `propertyList`, `statGrid` renderers are basic and unexercised by the
  Today/Devices goldens (kept for the next slices; Settings legacy).
- Busy/End in flight is not reachable live in `--live-snapshot`; proven from the golden
  busy tree only. The legacy “End” (disabled) vs tree “Ending…” title difference is owned by
  the core presenter.
- Fixture `AppHandle.refreshAsync()` is a no-op; the tree's `refresh` falls back to the
  synchronous legacy refresh on fixture / first-load retry (live with a handle uses the
  worker). Fixture Today has no refresh action anyway.
- The generated Swift bindings + staticlib are used as delivered at 20:27/20:28; the Swift
  host does not edit them. The live `factkeep-live` CLI was removed by the lead's disk
  cleanup, so lab readiness was verified with `/healthz` + `server.log` + `.seeded` instead
  of the CLI.
- No baseline re-record (still PASS 97/97, 0 drift); `mobile/out/mvp-shots`,
  `mobile/out/mvp-live-shots` and `mobile/out/design-r18/swift` were left untouched.
- VoiceOver / 200% Dynamic Type / real-window walk: NOT RUN (unchanged).

## Verification (final binary, 20:48, 39,386,992 bytes, 32 Swift files)

- `--smoke` 12/12; `--gui-smoke` exit 0 (390×844); `--ui-tree --gui-smoke` exit 0;
  fixture `--snapshot` (no flag, in /tmp) 26 PNGs, min ink 2,531; fresh verified 4880
  `--live-snapshot` (no flag, in /tmp) 24 scenarios = 48 PNGs, ok true, min ink 1,094.
- **`check-snapshots`: PASS 97/97, 0 drift** (Swift 26 distance 0, live-host 54, Android 17);
  baseline NOT edited.
- **`mobile/mvp/smoke.sh`: 20 PASS / 0 FAIL / 4 NOT RUN / 1 PENDING** (32 Swift files;
  `host-source`; `host-nav-static` incl. the literal Inbox badge rule; `host-a11y-static`
  54 labels / 16 header traits / 15 hidden / 21 hints; `host-binary` 39,386,992 bytes).
- `node mobile/harness/spec-gates.mjs`: **PASS** 7 specs, 37 states, 238/238 anchors,
  244/244 evidence; `cargo xtask check`: exit 0 (all checks ok).
- `--ui-tree-smoke` (fresh 4880, `--kill-server-pid`): exit 0, **19/19** checks.
- `--ui-tree-golden` renders 11 goldens × light/dark; all ok, decoder covers every
  Today/Devices golden field.

## Evidence in this directory

- **40 PNGs**:
  - `today-fixture-{legacy,tree}-{light,dark}.png` (4)
  - `today-live-{legacy,tree}-{light,dark}.png` (4)
  - `devices-live-{legacy,tree}-{light,dark}.png` (4)
  - `devices-ended-{legacy,tree}-{light,dark}.png` (legacy-after / tree-after, no toast) +
    `devices-ended-tree-toast-{light,dark}.png` (tree `devices-ended` with the shell toast) (6)
  - `tree-golden-<golden>-{light,dark}.png` for `today_fixture`, `today_live_ready`,
    `today_live_error`, `today_live_signed_out`, `today_live_toast`, `devices_live_ready`,
    `devices_live_three`, `devices_live_busy`, `devices_end_dialog`, `devices_fixture`,
    `devices_live_toast` (22)
- `checks/`: `parity-diff.txt`, `ui-tree-smoke.json`, `ui-tree-smoke.log`, `gui-tree.json`,
  `gui.json`, `fixture-smoke.json`, `fixture-snapshot.json`, `live-snapshot-48.json`,
  the legacy/tree snapshot JSONs (`live-legacy`, `live-tree`, `tree-ended`,
  `legacy-after`, `tree-after`, `fixture-legacy`, `fixture-tree`), the 11
  `tree-golden-*.json` summaries, `smoke-sh.log`, `check-snapshots.log`,
  `spec-gates.log`, `xtask-check.log`.
- Labs: fresh 4880 (mine) used and stopped/removed for each capture; ports 4880–4883 free.
