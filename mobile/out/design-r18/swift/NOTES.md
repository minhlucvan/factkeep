# Round 18 SwiftUI design pass — task-60 notes

Date: 31 Dec 2026. Task: `task-60` (release-1.0 UI quality pass, “composed calm”).
Owner: `mvp-swift`. Scope: `mobile/swift/Mvp/` only, plus this evidence directory.
Addendum: `mobile/design/polish-r18.md` (wins where more specific than `mobile/design/mvp.md`).

**Final binary (after the lead’s follow-up):** `mobile/core/target/mvp/factkeep-mvp`,
**33,831,088 bytes**, built 19:31 from the same fresh UniFFI staticlib (generated Swift
unchanged; earlier builds: 33,816,896 at 19:10 and 33,820,928 at 19:19). 27 Swift files under
`mobile/swift/Mvp/` (no new file this round). No iOS/Android build; device builds NOT
RUN / NOT BUILT; VoiceOver / 200% Dynamic Type NOT RUN.

## What changed

### Shared primitives
- `Theme.swift`: `sectionGap` 24→28, `cardRadius` 12→16, `controlRadius` 10→12; added
  `cardGap` 12, `headerGap` 10, `cardPadding` 14, `screenStart` 8.
- `Components.swift`: `FKCard` = `side` fill + 1px `line` border + radius 16, no shadow;
  `FKIconTile` radius 10 at 36 / 12 at 40+; `FKTag` optional `fill` tint; `FKButton`
  optional `radius` / `fontSize` (secondary = `side` + line, 46/r12; primary 48/r12; small
  danger 38/r10; outer 44 pt hit target); `FKSectionHeader` 17.5/700 tracking −0.2,
  trailing count chip; `FKWaitingRow` / `FKTaskRow` / `FKNewsRow` / `FKListButton` = tile
  36/r10, title 16/600, summary 14.5, meta 12.5, chip + 14 pt chevron trailing, 14/14
  padding, min height 56; `FKPropertyList` label 13.5 / value 15.5, padding 11;
  `FKHairline` gained `trailing` inset (card-row hairlines use 14/14, never full-bleed).
- `RootView.swift`, `LiveUI.swift`, `Icons.swift` (and `Models.swift`, `AppStore.swift`,
  `FKKeychain.swift`, `LiveModes.swift`, `main.swift`, `run.sh`) were **not edited**.

### Screens
- **Today** (`TodayScreen.swift`, rewritten): title-only topbar (no top-bar icons/Live
  chip); on live-ready Today a **horizontally scrolling row of labelled tool pills** under
  the top bar — Search, Journal, Graph, Members, Trust — 36 high, `side` + line, radius
  999, icon 15 + label 13.5/600 ink, 8 gap, 18 side padding, hidden indicator, the next
  pill peeks; each pill is 44 pt tall for hit target, label = its text, actions
  `store.openSearch()/openJournal()/openGraph()/openMembers()/openTrust()`. Fixture Today
  and not-ready live states have no tool row. Compact header lockup (sun 44/r12, greeting
  28/700 −0.56, date 15 soft, 24 gap to day strip); day cells 44×50 r12; sections Waiting
  for you (count chip + card), Your day (card: tasks or empty copy, then live-ready
  `All tasks` row with hairline), Went without you (card: news rows), then the live
  footnote.
- **Inbox** (`InboxScreen.swift`, rewritten): `Inbox` heading; `N waiting` caption; rows
  in one card with inset hairlines; empty state in a quiet card.
- **Review** (`ReviewScreen.swift`): compact header tile 42→36, meta 12.5, title 22/700
  −0.22, summary 15.5; property card label 13.5 / value 15.5; pinned bar Approve 48/r12,
  Refuse 46/r12 red tint, Keep 44 quiet.
- **Page** (`PageScreen.swift`): `Edit page` is a compact left-aligned secondary button
  (44 high, 1px line, r12) instead of full width; Comments header + ONE card (threads
  separated by inset hairlines; flat fixture comments; `No comments yet.` in a quiet
  card; live `Add a comment` quiet row with pencil + chevron and hairline above); History
  header + card of version rows; meta 12.5; body 16/24.8.
- **Capture** (`CaptureScreen.swift`): form in one card; labels 13/600; title field 48;
  note editor 180; Save 48/r12; copy unchanged.
- **Settings** (`SettingsScreen.swift`): content top 8; sections as cards at the 28/10
  rhythm; Live session rows reordered to **Reload from server → Devices & keys → Sign out**
  (hairlines 14/14); appearance picker in a card; all strings/subtitles kept.
- **Devices & keys** (`DevicesScreen.swift`, rewritten to addendum §5): quiet `N keys`
  caption; **This device** card — teal lock tile 40/r12, name 17/600, `sel`-tint `This
  device` chip, role 13.5, monospaced `Key {id}` pill (mono 12.5, grey, r6), `made …`
  meta 12.5, helper sentence 13.5 with lock icon, hairline, quiet `Sign out on this
  device` row 46 pt (sign-out icon + chevron, hint `Asks once, then signs out and forgets
  this key on this device`); **Other keys (N)** each its own card — grey lock tile 36,
  name 16/600, role 13.5, `Key {id}` pill, `made … · ended …` meta; active → red-tint
  small danger `End` button 38/r10 13.5/600 with 44 pt hit, a11y label `End {name}'s key`
  and hint `Ends that key; it will stop working`; ended → grey `Ended` chip, soft text, no
  button; `No other keys.` in a quiet card; nil → `FKEmptyState` in a card. Behaviour,
  `requestSignOut`/`requestEndKey`/`endKey`, dialogs, announcements and helper functions
  (`fkDeviceRowLabel`, `fkDeviceKeyMeta`, `fkDevicesStatusText`) unchanged. Topbar
  `Devices` keeps `isHeading: true` (restored after the rewrite).
- **Live extras**:
  - `SearchScreen`: form in one card (label 13/600, field 48, Search 48/r12); results in
    one card with inset hairlines; 14/14 rows; meta 12.5 wraps. Copy/actions unchanged.
  - `JournalScreen`: subtitle 14.5; day heading 28/10; entries in one card with inset
    hairlines; sentence 15.5 medium; when 12.5; empty copy in a card.
  - `MembersScreen`: subtitle 14.5; list in one card; meta 12.5; rows 14/14/56.
  - `GraphScreen`: subtitle 14.5; Things/Connections headers 28/10; each list in a card;
    titles 16/600, meta 12.5; rows 14/14/56.
  - `TasksScreen`: group headers 28/10; group rows in cards; meta 12.5; rows 14/14/56;
    empty copy in a quiet card (count line `No tasks` stays as the caption).
  - `TrustScreen`: `sectionHeading` now uses `FKSectionHeader` (28/10); approvers, policy
    rows, waiting rows and rule groups in cards with inset hairlines; empty copies in
    quiet cards; rows 14/14/56.
  - `TaskScreen`: section headings 28/10; steps/refs/Note in cards; step meta 12.5; rows
    14/14/56.
  - `EditScreen`: form in one card (Title, Body, helper); labels 13/600; Save 48/r12.

## Strings, labels, events, a11y
- **No user-visible string, label or event was removed or renamed.** All existing copy,
  navigation, confirm dialogs, busy/error/empty behaviour, and behaviour paths are kept
  (the live smoke suite exercises them; see below).
- **New a11y labels: none in wording.** The five Today tool pills are buttons labelled
  `Search`, `Journal`, `Graph`, `Members`, `Trust` — the labels the old icon-only topbar
  buttons had (44 pt hit targets). Devices keeps `End {name}'s key` (+ hint), `Sign out on
  this device` (+ hint), static per-key labels via `fkDeviceRowLabel`; `Edit page` keeps its
  label + `Opens the editor` hint; `All tasks` keeps `All tasks` + hint.
- Static gate counts moved: `accessibilityLabel` sites 41 → 45 (new controls: tool-pill
  label site, Devices row/sign-out/End sites, Search field already had one); hints 14 → 16
  (Sign out on this device, End); header traits 15 → 14 **static sites** because Trust's
  custom heading now uses the shared `FKSectionHeader` (which owns the `.isHeader` trait,
  so runtime heading traits are preserved/added); hidden icons stay 14.

## Verification (first pass, 19:10–19:12; 33,816,896-byte binary)

- **Fixture**: `--smoke` **12/12** (exit 0); `--gui-smoke 1.5` exit 0 (`contentWidth 390`,
  `contentHeight 844`, `ok: true`, waiting 5); `--snapshot mobile/out/mvp-shots` **26 PNGs**
  (13 scenarios × light/dark), `ok: true`, **min ink 2,531** (range 2,531–15,215).
- **`mobile/mvp/smoke.sh`**: **20 PASS / 0 FAIL / 4 NOT RUN / 1 PENDING** (exit 0).
  `host-source` 27 Swift files; `host-a11y-static` 45 labels / 14 header traits / 14 hidden
  icons / 16 hints; `host-binary` 33,816,896 bytes, current; `snapshot-scenarios` 26 PNGs;
  `fixture-only-clean` PASS (the round-17 Android-test hit was fixed by the Android owner,
  no Android file touched here); `docs` PASS.
- **Spec gates**: `node mobile/harness/spec-gates.mjs` → **PASS** (7 specs, 37 states,
  **238/238 anchors**, 244/244 evidence files, 227 unique); no spec edited. Live-extra
  anchors (`struct FKSearchScreen`, `Search pages`, `func submitSearch`, `struct
  FKJournalScreen`, `Everything that happened, the newest first`, `struct FKGraphScreen`,
  `Everything here, and how it ties together.`, `struct FKMembersScreen`, `Everyone in the
  space, what they may do here, and what they do now.`, `struct FKTrustScreen`, `struct
  FKTasksScreen`, `struct FKTaskScreen`, `struct FKEditScreen`) and Today/Settings/Devices/
  Keychain anchors all match.
- **Live snapshot** (fresh verified lab `http://127.0.0.1:4880`, `--live-snapshot
  mobile/out/mvp-live-shots`): **24 scenarios = 48 PNGs**, `ok: true`, **min ink 1,094**
  (tasks-light; range 1,094–37,821). The directory now holds 54 PNGs (the 48 fresh renders
  plus the 6 pre-existing `error-banner-*`, `first-load-error-*`, `bad-key-signedout-*`
  files, untouched).
- **Live regressions** (all on fresh verified labs, each verified by server.log + CLI
  `ready 1` + port free; all mine stopped & removed; **4882 was already the Android
  session's lab** (`/tmp/fk-r18-android-live`) — never started/touched):
  - `--live-smoke` exit 0, **11/11** (4884)
  - `--live-search-smoke` exit 0, **13/13** (4885)
  - `--live-thread-smoke` exit 0, **17/17** (4886)
  - `--live-members-smoke` exit 0, **10/10**; `--live-trust-smoke` exit 0, **10/10** (4887)
  - `--live-devices-smoke` exit 0, **10/11 green + `keychainRoundTrip` blocked** (4888;
    macOS still refuses Keychain writes — `SecItemAdd` OSStatus 100001; reported as
    environment-blocked, not a failure; `FKKeychain`/`--remember` logic untouched)
  - `--live-graph-smoke` exit 0, **15/15**; `--live-tasks-smoke` exit 0, **11/11**;
    `--live-edit-smoke` exit 0, **14/14** (4889)
  - `--live-journal-smoke` exit 0, **13/13** (4880, restarted fresh after the snapshot)
- **Snapshot gate** `node mobile/harness/check-snapshots.mjs` (no `--record`): **FAIL, 28
  problems — expected**, baseline not re-recorded (lead does): 13 fixture entries
  (`today-{light,dark}`, `today-empty-dark`, `inbox-{dark}`, `inbox-approved-{light,dark}`,
  `review-light`, `page-{light,dark}`, `capture-{light,dark}`, `capture-title-{light,dark}`)
  and 15 live-host entries (`capture-{light,dark}`, `devices-{light,dark}`,
  `edit-light`, `graph-{light,dark}`, `page-dark`, `page-threads-dark`,
  `reply-dialog-dark`, `search-page-dark`, `today-{light,dark}`, `trust-{light,dark}`).
  The fixture/live-host baseline files are untouched (`mobile/reference/native-baselines.json`
  mtime 12:51). Android summaries unchanged (0 drifted).

## Follow-up (lead parity fixes + design-review M1/M2, final binary 19:31)

After the first pass the lead asked for parity fixes, then the independent design review
(task-62) raised two visual issues (M1/M2). All are visual-only (no copy, label, event,
behaviour or a11y change):
1. **Top-bar title alignment** (`Components.swift` `FKTopBar`): bar horizontal padding
   12 → **18**, matching the content margin; root titles (Today, Inbox, Settings; Capture
   has a trailing Cancel) now start at 18. A pushed 44 pt Back slot is compensated by
   `.padding(.leading, -6)` (only when a leading slot exists), so Back still draws at
   12–56 with its 44 pt target and the pushed title keeps its old x (60); trailing items
   end at the 18 margin. Checked Today, Inbox, Settings, Devices and Review.
2. **Section count chip** (`Components.swift` `FKSectionHeader`): the count chip sits in
   the trailing slot (`Spacer(minLength: 8)` before it); the title may wrap
   (`.fixedSize(horizontal: false, vertical: true)`) and the chip is fixed-size and
   vertically centred. Today’s `Waiting for you` count `1` is now flush with the card’s
   trailing edge; Tasks passes no count (same as Android’s `FkSectionHeading(text =
   group.name)`), so no Tasks call-site change was needed.
3. **Devices icons** (`Icons.swift`, `DevicesScreen.swift`): new `FKIconName.key` glyph
   (round bow at left, shaft, two teeth) in the same 24×24 stroke family; Other keys cards
   use the grey `key` tile; This device keeps the teal `lock` tile; the helper note keeps
   its small `lock`; the `No devices to show` empty state keeps `lock`.
4. **M1 — card width / 17 pt right inset** (`main.swift`, all screens): the cause was the
   macOS legacy-scroller gutter that SwiftUI reserves for `.scrollIndicators(.hidden)` on
   scrollable screens (Today, Settings, Page): the content is laid out 17 pt narrower
   (373 pt), so cards ended at 355 pt (709 px) instead of 372 pt. `fkHideLegacyScrollers`
   was already called in the snapshot path and GUI setup (it is not true that it was
   uncalled); a per-NSScrollView `scrollerStyle = .overlay` alone did not make SwiftUI
   re-measure the content, nor did widening the document view, `ignoresSafeArea(.trailing)`
   or pinning content to a fixed width (SwiftUI then widened the scroll view to 407 pt and
   centred the content). The fix is `.scrollIndicators(.never)` on all 17 ScrollViews (15
   vertical + Today’s two horizontal rows), which removes the reserved gutter;
   `fkHideLegacyScrollers` keeps `tile()` and early/late passes in the snapshot path and
   GUI setup as the belt-and-braces phone look. Measured after the fix (2× PNGs, 780
   wide): cards on live-Today, fixture-Today, live-Settings, fixture-Settings,
   fixture-Page, live-Page, Inbox, Devices, inbox-empty and devices-ended all span
   **x=36..743 px = 18..371.5 pt** (18 pt trailing margin; previously Today/Settings/Page
   were 36..709 px). No `canvasWidth` pin remains.
5. **M2 — waiting rows cramped** (`Components.swift` `FKWaitingRow`): the title now spans
   the full row (tile → trailing edge); the Waits chip + 14 pt chevron sit in the summary
   band beside the summary; the kind chip + `by … · when` meta span the full column.
   Renders now keep `Say what is sown in March` and `by reporter · 41 min ago` on one line
   in Today and Inbox (matching Android), while the row’s `Waits` chip stays (a11y label
   unchanged: `title. by, when. summary. Waits.`).

Follow-up verification (final **33,831,088-byte** binary, 19:31; fresh labs 4880, 4881,
4884, 4885 — all mine, stopped and removed; 4882 was free at 19:31):
- `--smoke` **12/12**; `--gui-smoke 1.5` exit 0 (`390×844`, waiting 5).
- `--snapshot mobile/out/mvp-shots`: **26 PNGs**, `ok: true`, **min ink 2,531**.
- Fresh 4880: `--live-snapshot mobile/out/mvp-live-shots`: 24 scenarios = **48 PNGs**,
  `ok: true`, **min ink 1,094**.
- Fresh 4881: `--live-smoke` exit 0, **11/11**; fresh 4884: `--live-devices-smoke` exit 0,
  **10/11 + `keychainRoundTrip` blocked** (OSStatus 100001, unchanged; `FKKeychain`
  untouched); fresh 4885: `--only devices-ended` → **2 PNGs** (ink 8,920 / 8,788; Ended
  chip, key tile, no End button, `Ended “writer”` toast).
- `mobile/mvp/smoke.sh`: **20 PASS / 0 FAIL / 4 NOT RUN / 1 PENDING** (docs + host-binary
  gates pass; 27 Swift files; 45 labels / 14 header traits / 14 hidden / 16 hints).
- `node mobile/harness/spec-gates.mjs`: **PASS** 238/238 anchors, 244/244 evidence.
- `check-snapshots`: **FAIL, 31 problems — expected** (baseline not re-recorded): 14
  fixture + 17 live-host drifted; `settings-*` now joins the live-host drift from the card
  width; no Android drift (0).
- Evidence refreshed: **32 PNGs** (28 design renders + `live-devices-ended-{light,dark}.png`
  + `fixture-inbox-empty-{light,dark}.png`) and `checks/` **18 files** (adds
  `devices-ended-snapshot.json`); the other eight live smoke JSONs remain from the
  19:10–19:12 pass (visual-only follow-ups; those paths were not re-run).

## Evidence in this directory
- **32 PNGs**: `live-{today,inbox,review,page,page-threads,settings,devices,capture,devices-ended}-{light,dark}.png`
  (from the fresh live snapshot and the filter-only devices-ended run on fresh 4885) and
  `fixture-{today,inbox,review,page,settings,capture,inbox-empty}-{light,dark}.png` (from
  the fixture snapshot).
- `checks/` (**18 files**): `live-snapshot.json`, `fixture-snapshot.json`,
  `devices-ended-snapshot.json`, `live-smoke.json`, `search-smoke.json`, `thread-smoke.json`,
  `members-smoke.json`, `trust-smoke.json`, `devices-smoke.json`, `graph-smoke.json`,
  `tasks-smoke.json`, `edit-smoke.json`, `journal-smoke.json`, `fixture-smoke.json`,
  `fixture-gui-smoke.json`, `smoke-sh.log`, `spec-gates.log`, `check-snapshots.log`.

## Deviations / notes
- Beyond the addendum's explicit list, the Search **form**, Trust **approvers / empty
  copies** and the Tasks **empty copy** were also carded so the live extras share one
  card language; copy and behaviour unchanged.
- Today tools are intentionally a horizontally scrolling row (addendum §2: “the next pill
  peeks”), so at 390 pt the 4th pill (Members, then Trust) peeks/clips at the right edge;
  all five are reachable by horizontal scroll and carry 44 pt targets.
- Some live ink values moved vs round 17 because of the new cards (e.g. Devices light/dark
  5,052/5,062 → 9,348/9,225); `today-*`, `settings-*` etc. also differ. `tasks-*` is still
  the minimum-ink screen (empty board, 1,094/1,137).
- `mobile/out/mvp-shots/` and `mobile/out/mvp-live-shots/` were re-rendered as the lead
  asked (26 and 48 fresh PNGs; directory file counts 26 and 54).
- Keychain round-trip remains environment-blocked (same as round 17); no Keychain code
  changed this round.

## Not covered
- Real VoiceOver / focus-order walk, 200% Dynamic Type, physical-device or iOS/Android
  build; contrast measured on rendered pixels; Android side-by-side parity (owned by
  `mvp-android`; the Android gates/renders are theirs).
- The filter-only live renders (`task`, `edit-saved`, `edit-conflict`, `devices-ended`)
  were not re-captured this round; their smoke paths pass (the ended-key Devices state was
  exercised by `--live-devices-smoke`, not re-rendered).
- Dark mode: all 48 live and 26 fixture renders produced non-blank images; the dark
  renders for devices, today, settings, inbox, review, page and capture were visually
  inspected; the remaining dark renders were not individually eyeballed (same tokens and
  structure as light).
- `mobile/reference/native-baselines.json` was not re-recorded (lead); therefore
  `check-snapshots` fails until then — expected.
