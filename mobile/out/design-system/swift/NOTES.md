# Round 19 SwiftUI design system — gallery & theme notes

Task `task-63` (Swift). Date 31 Dec 2026. Final binary **36,655,008 bytes** (20:00), 29 Swift
files under `mobile/swift/Mvp/`. No visual change to app screens; the 97-entry baseline
still passes without re-recording (`check-snapshots`: PASS 97/97, 0 drift).

## How to render the gallery

```bash
# from the repository root; CLI only (never in app navigation, never by --snapshot/--live-snapshot)
mobile/swift/Mvp/run.sh gallery mobile/out/design-system/swift
# or directly:
mobile/core/target/mvp/factkeep-mvp --fixture mobile/mvp/fixture.json --gallery DIR
```

Writes `gallery-<page>-<light|dark>[-N].png` (390×844 at 2× = 780×1688, AppKit
NSHostingView + cacheDisplay off-screen, same path as the QA snapshots). It builds its
sample rows from the fixture (`AppStore` state) and the real kit components; it has no
navigation and is not referenced by `FKRootView`, so it cannot appear in the app screens,
the QA snapshots or the baseline.

## Generated tokens + typed theme

- `mobile/design/tokens.json` is the single source of truth. `node mobile/harness/design-tokens.mjs`
  generated `mobile/swift/Mvp/GeneratedTokens.swift` (palette light/dark, scrim/shadow
  alpha, metrics incl. spacing.*, radius.*, size.*, platform.swift.*, motion, the 32 type
  roles). `design-tokens.mjs --check` is in sync (2 files). Neither file was hand-edited.
- `Theme.swift` now builds everything from `FKGenerated`:
  - `FKP` (16 colours + scrim + shadow alpha) from `paletteLight` / `paletteDark` /
    `scrimAlpha` / `shadowAlpha`;
  - `FKMetrics` (existing names kept: screenWidth 390, screenHeight 844, sidePadding 18,
    topBarHeight 46, tabBarHeight 62, sectionGap 28, cardRadius 16, controlRadius 12,
    minTarget 44, cardGap 12, headerGap 10, cardPadding 14, screenStart 8; plus `rowInset`
    14) from `FKGenerated.metrics`;
  - `FKMotion` (press 0.12, change 0.20, push 0.25, toast 0.16) from `FKGenerated.motion`;
  - `FKFont` (size, Font.Weight, tracking, lineHeight, family, tnum) + `FKType` with one
    property per generated role (greeting, detailTitle, reviewTitle, section, caption,
    dialogTitle, body, rowTitle, deviceName, date, summary, value, action, quiet, meta,
    helper, label, chip, tool, keyMono, weekday, dayNumber, tab, tabSelected, topbar,
    topbarPushed, button, buttonSmall, smallButton, statNumber, statLabel, badge), built
    from `FKGenerated.type` (400 regular / 500 medium / 600 semibold / 700 bold; family
    mono → `.system(size:weight:design: .monospaced)`; tnum → `.monospacedDigit()`).
- `Color.fkHex` (Theme.swift) is used only by the gallery swatch labels.
- `FKToolPill` was extracted from TodayScreen into Components.swift (same code, pixel
  neutral) so the gallery shows the actual tool pill; `FKButton` now picks its label font
  through a role-aware `labelFont` (button 16/600, buttonSmall 15/600, smallButton 13.5/600).

## FKType coverage (pixel-neutral adoption)

- **124 of 157 `.font(...)` sites converted (79%)** to `.font(FKType.<role>.font)` — 134
  FKType references across Components.swift + the 15 screen files + LiveUI.swift; **27
  roles used in the app**: badge, body, button, buttonSmall, caption, chip, date,
  dayNumber, detailTitle, deviceName, dialogTitle, greeting, helper, keyMono, label, meta,
  quiet, reviewTitle, rowTitle, section, smallButton, summary, tab, tabSelected, tool,
  topbar, value. `FKButton` also uses button/buttonSmall/smallButton via `labelFont`.
- Tracks equal to the role value now read `FKType.<role>.tracking`: greeting −0.56
  (Today), section −0.2 (FKSectionHeader), detailTitle −0.3 (Page).
- **33 sites remain explicit** `.font(.system(size:weight:))` because the size/weight is
  custom or the token role differs (changing them would move pixels):
  - 16/500 field text (Capture/Edit title fields) — no token role (body is 16/400): 2
  - 14.5/500 Inbox `N waiting` caption — token caption is 13.5/400: 1
  - 14.5/600 emphasis (toast text, LiveUI/Page secondary actions): 3
  - 15.5/400 summaries/paragraphs (Review/Page/Trust/LiveUI) — no 15.5/400 role: 5
  - 15.5/600 non-day titles (Page history version, Task ref title, Today:212) and 15.5/700
    Trust rule-group heading — dayNumber is 15.5/600 but is the day-strip role: 4
  - 11.5/500 Today weekday — token weekday is 11.5/400: 1
  - Settings activity numbers 14/600, caveat 14/600, body 13/400, footer 12/400; Task
    goal meta 14/400; LiveUI 14/400: 6
  - 20/700 sheet titles (Refuse reason, thread composer): 2
  - 23/700 first-load error title, 26/700 Task title: 2
  - 13/500 (Page author role, LiveUI): 3
  - conditional 13.5 (.regular/.semibold) LiveUI: 2
  - 12/400 LiveUI: 1
  - FKAvatar initial `size * 0.44` bold: 1
- **Roles not used in the app (5)**: `action` (identical 14.5/400 to summary), `weekday`,
  `topbarPushed`, `statNumber`, `statLabel`.

## Role / token mismatches found (reported, NOT changed — zero visual drift rule)

1. `topbarPushed` is 16/600 in tokens, but every pushed top bar in the app renders
   `FKTopBar` at 17/600 (`topbar`). Not adopted; kept 17 to preserve pixels.
2. `weekday` is 11.5/400 in tokens, the day strip renders 11.5/500 (`.medium`). Left explicit.
3. `reviewTitle` tracking is −0.2; Review uses −0.22 and the Tasks heading uses −0.44
   (font adopted by metric; tracking left as-is).
4. `dialogTitle` is 19/700; the live sheets (Refuse reason, thread composer) use 20/700.
   The only 19/700 site is FKEmptyState’s title, which adopts `FKType.dialogTitle.font`
   (pixel-neutral, name mismatch). Sheet titles left explicit.
5. `statNumber` (16.5/600 tnum) and `statLabel` (14.5/400) do not match the current
   Settings Activity grid (numbers 14/600, labels 13/400). The gallery shows the token
   pattern (stat grid); Settings was left untouched.
6. `date` is 15/400; besides the Today date, 15/400 copy/status lines (Search status,
   Graph/Caption-style copy, Task goal lines, Trust copy) adopt `FKType.date` by metric
   match because tokens have no 15/400 body/copy role.
7. `FKEmptyState` title uses `dialogTitle` (19/700) by metric; there is no empty-state
   title role. Task title 26/700 + tracking −0.52 has no role.
8. No shared `FKTextField` / `FKTextArea` / `FKAppearanceControl` components exist yet:
   fields and the appearance control are composed inline in Capture/Search/Edit/Settings;
   the gallery composes them with the same FKType/FKP recipe. Device row builders and the
   history row are screen-private compositions (the gallery mirrors them with the real
   kit atoms: FKCard, FKIconTile, FKTag, FKButton, FKIcon, FKType.keyMono).

## Gallery pages (26 PNGs: 13 pages × light + dark)

`gallery-tokens-light.png`, `gallery-tokens-dark.png` — palette: all 16 tokens with name +
computed #RRGGBB hex, scrim/shadow alpha, and the generated-source note.
`gallery-tokens-light-2.png` / `-dark-2.png` — type roles 1–11 (greeting … summary) with
role name, size/weight, line height, tracking and a sample at the real FKFont + tracking.
`gallery-tokens-light-3.png` / `-dark-3.png` — type roles 12–22 (value … dayNumber).
`gallery-tokens-light-4.png` / `-dark-4.png` — type roles 23–32 (tab … badge, incl.
mono keyMono, tnum statNumber, badge).
`gallery-tokens-light-5.png` / `-dark-5.png` — spacing (xxs…xl bars), radius (11 values),
size heights (button/tile/day), targets (minTarget 44, fields 48, top bar 46, tab bar 62,
390×844), motion durations.
`gallery-controls-light.png` / `-dark.png` — FKButton specimens: primary 48/r12 (Approve),
danger 46/r12 (Refuse), secondary 46/r12 (Edit page), small danger 38/r10 (End), quiet 44
(Keep for later), disabled primary/secondary; FKIconButton row (44×44).
`gallery-controls-light-2.png` / `-dark-2.png` — FKTag chips in every tone (yellow Waits,
green Approved/Current, teal Agent, red Refused, blue In work, orange, grey Rule/count,
sel-filled This device); FKIconTile 36/40; FKAvatar 30/40; all 32 FKIconName glyphs.
`gallery-controls-light-3.png` / `-dark-3.png` — text field (Search pages), textarea (Note),
appearance control (System/Light/Dark) composed with the screen recipe; real FKToastView
ok + warn; note about native alerts and the store-driven live banner (not shown).
`gallery-patterns-light.png` / `-dark.png` — FKTopBar root (Today) and pushed (Review, Back
+ 1 of 5); FKToolPill row (Search, Journal, Graph, Members, Trust; next pill peeks); FKTabBar.
`gallery-patterns-light-2.png` / `-dark-2.png` — FKSectionHeader + FKCard + two FKWaitingRow
rows from the fixture (incl. the long Chioggia title/summary) with 14/14 hairline;
FKTaskRow + FKNewsRow in a card.
`gallery-patterns-light-3.png` / `-dark-3.png` — FKListButton info rows (Reload from server,
Devices & keys); FKPropertyList (3 properties); stat-grid pattern using FKType.statNumber /
statLabel (with the Settings mismatch note).
`gallery-patterns-light-4.png` / `-dark-4.png` — This-device card (lock tile 40, sel This
device chip, key pill, helper note with lock, hairline, quiet Sign out on this device row);
active Other key card (key tile 36, red-tint End 38/r10) and ended key card (Ended chip,
soft text, no button).
`gallery-patterns-light-5.png` / `-dark-5.png` — Page history row with Current chip;
FKEmptyState in a card; static confirm dialog (dialogTitle + body + Cancel/Sign out) with
note that app confirms are native NSAlert/alerts; real FKToastView.

## Verification (final binary, 20:00)

- Build: exit 0; **36,655,008 bytes** (20:00), 29 Swift files (Theme.swift, the new
  GeneratedTokens.swift + GalleryScreen.swift); generated tokens in sync (`design-tokens
  --check` exit 0).
  (The host was relinked at 20:00 against a UniFFI staticlib rebuilt by concurrent core work — mobile/core/src/app.rs changed at 19:52; the final binary links that new core. check-snapshots still PASS 97/97, and the gallery, fixture/live snapshot and gates below were re-run on this final binary. One mid-edit smoke.sh run at 20:00 saw a transient core-tests failure (devices_live_error); cargo test and smoke.sh on the settled tree pass: 52 core tests, 20 PASS / 0 FAIL / 4 NOT RUN / 1 PENDING.)
- `--smoke`: **12/12**; `--fixture --gui-smoke 1.5`: exit 0 (390×844, waiting 5).
- Fixture `--snapshot` (in /tmp): **26 PNGs**, `ok: true`, min ink 2,531 — identical to
  the baseline; `mobile/out/mvp-shots` untouched this round.
- Fresh verified lab 4880 `--live-snapshot` (in /tmp): **24 scenarios = 48 PNGs**, `ok:
  true`, min ink 1,094; lab stopped/removed; 4880–4889 otherwise not used.
- **`check-snapshots`: PASS 97/97, 0 drift** (Swift fresh-render distance min 0 / max 0 /
  mean 0.00 over 26 scenarios; live-host 54 checked, 0 drifted; Android 17 checked, 0
  drifted). `mobile/reference/native-baselines.json` was NOT touched.
- `mobile/mvp/smoke.sh`: **20 PASS / 0 FAIL / 4 NOT RUN / 1 PENDING** (29 Swift files; 45
  accessibilityLabel sites, 14 header traits, 14 hidden icons, 16 hints — unchanged;
  `host-a11y-static` now permits raw hex only in Theme.swift + GeneratedTokens.swift).
- `node mobile/harness/spec-gates.mjs`: **PASS** 7 specs, 37 states, 238/238 anchors,
  244/244 evidence; no spec edited.
- Gallery via `run.sh gallery mobile/out/design-system/swift`: exit 0, **26 PNGs**, min
  ink 4,074; `mobile/out/design-system/swift/checks/` holds the gallery JSON, fixture /
  live snapshot JSONs, `smoke-sh.log`, `spec-gates.log`, `check-snapshots.log`.

## Not covered / gaps

- No shared field / textarea / search-field / appearance-control / device-card / history-
  row / stat-grid components yet (see mismatches); the gallery composes patterns from the
  real kit atoms and marks the gaps in its notes.
- Live banners (FKConnectionBanner, first-load error) are store-driven and live-only;
  not reproduced statically in the gallery. Confirm dialogs are a static FKButton
  illustration (the app uses native alerts; the Refuse reason sheet is AppKit).
- VoiceOver / 200% Dynamic Type / device builds / real-window walk: NOT RUN (unchanged).
- No app screenshot or baseline was re-recorded; `mobile/out/mvp-shots` and
  `mobile/out/mvp-live-shots` and `mobile/out/design-r18/swift` were left untouched.
- Off-screen gallery canvas is 390×844 per capture, split by content blocks (5 / 3 / 5
  pages); longer blocks are split rather than scrolled.
