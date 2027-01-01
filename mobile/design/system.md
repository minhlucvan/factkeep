# Factkeep mobile design system — handbook

**Status:** release 1.0 design-system handbook (round 19). **How-to companion** to [`tokens.json`](tokens.json), which is the lead-owned source of values. This file is the source of truth for **how to use** the theme and blocks; it deliberately does not repeat hex values, sizes or weights that can drift — where a number matters, read it from `tokens.json`. Round-18 rationale is in [`polish-r18.md`](polish-r18.md); the screen contract is [`mvp.md`](mvp.md); the round-18 evidence and defects are in [`../out/design-r18/review/DESIGN-REVIEW.md`](../out/design-r18/review/DESIGN-REVIEW.md).

**Scope:** SwiftUI host (`mobile/swift/Mvp/`) and Jetpack Compose (`mobile/android/mvp/`). Not a shipped-app claim: iOS is NOT RUN, Android release/device parity is NOT RUN, human design acceptance is PENDING. Device talkback/VoiceOver, Dynamic Type and rendered-pixel contrast are NOT RUN.

---

## 1. What this is and how to change it

`tokens.json` is the single source of the theme. Both shells and the gallery read **generated** token tables — never a copy.

```text
mobile/design/tokens.json          <- edit here (lead-owned values)
  |  node mobile/harness/design-tokens.mjs          (write both generated files)
  |  node mobile/harness/design-tokens.mjs --check  (exit 1 if stale)
  +-> mobile/swift/Mvp/GeneratedTokens.swift            (FKGenerated)
  +-> .../ui/theme/GeneratedTokens.kt                   (FkGenerated)

hand-written wrappers (colour/text/space/radius/size/motion)
  +-> Swift: Theme.swift (FKP, FKMetrics, FKMotion)
  +-> Compose: FactkeepTokens.kt (FkSpace, FkRadius, FkSize, FkType, palettes) + FactkeepTheme.kt

components: Swift Components.swift (+ screen helpers) <-> Compose FactkeepWidgets/Rows/Chrome
gallery:    mobile/out/design-system/swift/ and .../android/   (dev-only evidence)
gate:       node mobile/harness/design-system-gate.mjs         (generated files in sync, contrast, inventory)
```

**Change loop.**

1. Change a value in `tokens.json` (or propose it to the lead — do not edit the value in a view).
2. Run `node mobile/harness/design-tokens.mjs`, then rebuild both shells (`mobile/swift/Mvp/run.sh` and the Android Gradle build).
3. Change a block in **both** shells (Swift and Compose), update the gallery, and run `node mobile/harness/design-system-gate.mjs`, the fixture smoke (`mobile/mvp/smoke.sh`) and the shell build/tests.
4. Re-render the affected gallery screens and the round's evidence; record any deliberate platform difference in this file or the addendum.

**Hard rules.**

- **No raw colours outside the theme wrappers.** No hex/`Color(hex:)`/`Color(0x…)` in views, components or screens. `Theme.swift`, `FactkeepTokens.kt` and the generated files are the only homes. (Verified: no raw hex outside those files at the time of writing.) No shadows on cards; no new colours beyond the 16 palette tints and the two alpha values.
- **Never hand-edit `GeneratedTokens.swift` / `GeneratedTokens.kt`.** Edit `tokens.json`, regenerate. Generated headers say so.
- **Tokens only in screens.** Sizes, radii, spacing, text roles and motion come from the wrapper, not from literals. If a required value is missing, propose a token here and in `tokens.json`; do not add a one-off literal.
- **One structure, two shells.** Same order, labels, chips, icons and state exposure on Swift and Compose. Platform differences are limited to those listed in §3.9.
- **Copy is not a token.** Strings come from state/core or the copy table in `mvp.md` §9; do not add a new user-visible string in a component.

---

## 2. Principles and look

**Composed calm.** The owner's brief after round 18: not a wireframe — a calm, readable, unhurried record. Concretely:

- White `bg` canvas; `side` cards with a 1 px `line` border and `card` radius; no shadows, no gradients, no glass. Dark uses the same structure (never inverted cards).
- **One accent: `act`.** Primary button, focus ring, selected tab, selected day number, links. If a screen has two things shouting in `act`, one is wrong.
- **Tints with ink text.** Chips/badges/tiles use a palette tint with `ink` text (AA in both themes). Never white text on a light tint; colour is never the only signal (a text label is always present).
- **Explicit decisions.** The review screen is the decision surface; Approve/Refuse/Keep are named buttons. Consequential actions confirm once (Refuse, live Sign out, Reset demo); nothing is gesture-only.
- **Calm rhythm.** 18 side padding, 28 between sections, 12 between sibling cards, 10 between a section header and its card; rows ≥ 56 high; cards inset 14 (Swift) / 16 (Android).
- **Native first.** System font (SF Pro / Roboto), platform tab bar, 44 pt / 48 dp targets, platform back/Escape, system font scale. No custom imitation of browser controls; no WebView for native surfaces.
- **Light and dark parity.** Every screen must be checked in both; no pure `#000`/`#fff` surfaces in dark beyond tokens.
- **Text is the product.** Titles and meta wrap; nothing essential truncates; the long Chioggia title wrapping in two lines is correct — chrome wrapping a title is not.
- **Truthfulness.** Demo vs live states are explicit ("Demo fixture" / live note / Connected chip); no fake loading, offline or synced UI. Live signed-out shows no workspace data.

---

## 3. Theme (values in `tokens.json`)

### 3.1 Palette — 16 tokens × light/dark (`tokens.json` → `color`)

| Token | Use | Contrast rule |
| --- | --- | --- |
| `bg` | Screen and card canvas | Base ground for all text checks |
| `side` | Cards, panels, sheet fill, selected surfaces | `ink`/`soft` on side must pass AA |
| `ink` | Primary text, icons, toast fill | ≥ 7:1 on bg/side (guardrail) |
| `soft` | Secondary text, meta, placeholders, unselected icons, quiet borders | AA on bg/side/hover; **not** on `sel` |
| `line` | Decorative separators, card outline, hairlines | Decorative only — never the sole boundary of an input/control (below 3:1) |
| `hover` | Pressed/hover wash | ink/soft on hover pass AA |
| `act` | One accent: primary fill, focus ring, selected tab/day number, links | ≥ 4.5:1 on bg/sel; `on` on `act` ≥ 4.5:1 |
| `on` | Text/icon on `act` fill | check on `act` only |
| `sel` | Selected fill (day cell, "This device" chip, selected segment) | `ink`/`act` on sel only; no `soft` on sel |
| `yellow` | "Waits" chip, hero sun tile, refresh-failure banner | `ink` on yellow |
| `green` | Approved / success chip, Connected chip, Current chip | `ink` on green |
| `teal` | Agent chip, This-device lock tile, avatar fill | `ink` on teal |
| `red` | Refused / danger chip, Refuse button, End button, error tile | `ink` on red |
| `orange` | Kept-for-later / info tint (optional) | `ink` on orange |
| `grey` | Neutral chip, icon tile, count chip, key pill, neutral tile | `ink` on grey |
| `blue` | Info/fact tint (reserved) | `ink` on blue |

Contrast pairs enforced by the gate are listed in `tokens.json` → `contrast` (fg/bg, min 4.5). **Never** place `soft` on `sel` (it fails AA); use `ink`. **Never** rely on `line` alone to identify an input (use a `soft` border or `side` fill + `soft` border). Disabled labels stay readable (`soft` or better) with a helper line saying why.

### 3.2 Alpha (`tokens.json` → `alpha`)

| Token | Use |
| --- | --- |
| `scrim` | Dim layer behind dialogs/sheets/refusal modal (light/dark values) |
| `shadow` | Only floating surfaces (toast, sheet) — **never cards** |

### 3.3 Typography — 32 roles (`tokens.json` → `type[]`)

Each role has `size`, `lineHeight`, `weight`, `tracking`, `family` (`system` or `mono`), `tnum` and a description. Sizes/weights/line heights live in `tokens.json`; the roles:

| Group | Roles | Use |
| --- | --- | --- |
| Display | `greeting`, `detailTitle`, `reviewTitle`, `dialogTitle`, `deviceName`, `section` | Today greeting; Page title; Review item title; dialog/sheet title; device name; section header (17.5/700, −0.2) |
| Copy | `body`, `value`, `summary`, `rowTitle`, `date`, `action`, `quiet`, `caption`, `helper`, `meta` | Paragraphs & property values; settings value (15.5/500); row summary 14.5; row title 16/600; date 15; quiet action 14.5; quiet row label 15/600; captions ("N keys", "N waiting"); helper copy; `by · when` meta 12.5 |
| Micro | `label`, `chip`, `tool`, `keyMono`, `weekday`, `dayNumber` | Field/small labels 13.5/600; chip labels 13/600; Today tool pill labels 13.5/600; monospaced key pill 12.5; day strip weekday 11.5 / number 15.5 |
| Chrome & stats | `topbar`, `topbarPushed`, `button`, `buttonSmall`, `smallButton`, `statNumber`, `statLabel`, `tab`, `tabSelected`, `badge` | Top-bar titles 17/16; primary 16/600; secondary 15/600; small danger (End) 13.5/600; stat number 16.5/600 tabular; stat label 14.5; tab labels 11 (selected 600); badge 10/700 |

Rules: system font only (SF Pro / Roboto); `keyMono` uses the platform monospace; `statNumber` uses tabular figures; no ALL CAPS, no light weights for body; minimum readable body text 13 (tab labels 11 is the platform exception). **Both shells now have a type wrapper reading the 32 generated roles** — Swift `FKType` (Theme.swift) and Compose `FkType` (FactkeepTokens.kt). Adoption is incomplete on Swift: ~157 raw `.system(size:)` calls remain in screens/components, and `FKType` still renders fixed-size fonts, so Swift does **not** follow Dynamic Type/font scale (debt — §8). Android uses `FkType` everywhere (0 raw `.sp` left in the UI) and scales with the system font size. New code uses the role names.

### 3.4 Spacing (`tokens.json` → `spacing`)

`xxs` 4 · `xs` 8 · `sm` 12 · `md` 16 · `screen` 18 (side padding) · `lg` 20 · `section` 28 (between sections) · `card` 12 (between sibling cards) · `header` 10 (section header → card) · `xl` 32. Values in `tokens.json`; Android names are `FkSpace` (`screen`, `section`, `card`, `header`, …), Swift uses `FKMetrics.sidePadding`, `sectionGap`, `cardGap`, `headerGap`, `screenStart`, `cardPadding`.

### 3.5 Radius (`tokens.json` → `radius`)

`card` 16 · `button`/`input` 12 · `tile` 10 · `hero` 12 · `deviceTile` 12 · `keyPill` 6 · `smallButton` 10 · `sheet` 18 · `chip`/`pill` 999. Use `card` for every surface, `button`/`input` for controls and fields, `tile` for row icon tiles, `sheet` for bottom sheets. No square cards, no 4 pt buttons.

### 3.6 Sizes and targets (`tokens.json` → `size`)

`iconTile` 36 · `iconTileSmall` 28 · `iconTileIcon` 18 · `heroTile` 44 · `heroIcon` 22 · `dayCellWidth` 44 · `dayCellHeight` 50 · `primaryButton` 48 · `secondaryButton` 46 · `quietButton` 44 · `smallDanger` 38 (visual; 44 hit area) · `deviceTile` 40 · `deviceTileIcon` 20 · `toolPill` 36 (visual; 44 hit area). Row min-height is **56** (currently hard-coded in both shells — not yet a token; see §8). Top-bar icon buttons and tab items must not go below the platform target.

### 3.7 Motion (`tokens.json` → `motion`)

`press` 0.12 s (scale 0.97 + opacity 0.9 or hover wash) · `change` 0.20 s (screen change) · `push` 0.25 s (push/pop) · `toast` 0.16 s. Ease-out; no looping animation; Reduce Motion (`accessibilityReduceMotion`) degrades push/toast to fade/cut and disables scale. Curves are not tokenised (ease-out in code) — see §8.

### 3.8 Platform metrics (`tokens.json` → `platform`)

| | Swift (390 × 844 canvas) | Android |
| --- | --- | --- |
| Side padding | 18 pt | 18 dp |
| Card / row inset | 14 pt (cardPadding / rowInset) | 16 dp (cardInset / rowInset) |
| Screen start below top bar | 8 pt | (layout) |
| Top bar height | 46 pt | 48 dp |
| Tab bar height | 62 pt token (rendered bar: 56 + 1 hairline = 57 — see §8) | 58 dp |
| Min target | 44 pt | 48 dp |
| Scrollers | overlay, auto-hide; `.scrollIndicators(.never)` removes the legacy gutter (round 19) | platform scroll |

### 3.9 Shell parity notes

- **Title-only top bars on both shells; no "Live" chip anywhere.** Live status lives in Settings' Connected chip, Today's live note, and the connection banner when not ready.
- Top-bar titles align with the screen side padding; back is a 44 pt (Swift) / 48 dp (Android) icon button labelled "Back". Android may keep a Reload icon on Devices.
- Use the same section order on both shells: live Settings = Live workspace → Activity → Live session → About (Swift: Appearance/demo where present). Section count chip is **trailing**; chips never sit after a chevron.
- Android is 16 dp inner card/row inset, Swift 14 pt; everything else in the card/row anatomy is shared.
- Icons: one 24-unit stroke family (Swift `FKIcon`/`FKIconName`, Compose `FkIcon`/`FkIconDraw`/`FactkeepIcons.kt`), 1.7–1.9 stroke, round caps, `currentColor`. Unknown fixture icon strings fall back to `page` (Swift) / the equivalent glyph (Compose).

---

## 4. Building blocks catalogue

Names are as in the sources at 31 Dec 2026 (Swift / Compose). The gallery is the visual reference for each; this table is the usage contract. "Where used" is not exhaustive.

### 4.1 Surfaces, headers, chips, tiles

| Block (Swift / Compose) | Anatomy & variants | Rules & accessibility | Where used |
| --- | --- | --- | --- |
| **Card** `FKCard` / `FkCard` | `side` fill, 1 px `line` border, `card` radius 16, no shadow; 14/16 inner padding (`contentPadding = 0` for full-row cards on Android); optional inset hairlines `FKHairline` / `FkRowDivider` | One card per list/group; **never nest a card in a card**; full-row buttons inside a card use `contentPadding = 0`; card is not itself tappable unless it is a single row | Every screen: Today sections, Inbox rows, Settings groups, Devices, Page comments/history, Review properties, Capture form, empty cards |
| **Section header** `FKSectionHeader` / `FkSectionHeading` | `section` 17.5/700 tracking −0.2 ink; optional trailing **count chip** (`FKTag`/`FkCountChip`, grey tint 13/600) or one quiet link; 10 gap to its card | Heading trait (`isHeader`/`heading()`); count chip right edge aligns with the card edge; no icon buttons in the header | Waiting for you, Your day, Went without you, Comments, History (N), Other keys (N), Activity, Live session, Demo |
| **Chip / Tag** `FKTag` / `FkChip`, `FkCountChip` | Tint pill with `ink` text (13/600), optional 12–14 icon; tones: grey (neutral/kinds/counts/Not connected/Draft/Ended), yellow (Waits, attention), green (Approved, Connected, Current, ok), teal (Agent, This device), red (Refused, danger), orange/blue reserved | Text label always (never colour-only); not tappable (no filter event); `lineLimit(1)` with grow-at-large-text care; cap + chevron = chip *before* chevron | Rows (kind + status), Review header, Page kind/approval, Devices ("This device", "Ended"), Settings ("Connected"), count chips |
| **Icon tile** `FKIconTile` / `FkIconTile` | 36 rounded 10 (28 small; 40 device tile rounded 12); 18/20 icon, `ink` stroke | Decorative inside a labelled row → hidden from a11y; tones: yellow hero/sun, teal agent/This device, green approved, red refused/error, grey neutral/document/page/folder | Row leading, Review header, Devices, empty states, error/signed-out lock tile |
| **Avatar** `FKAvatar` / (initial circle inline on Compose) | 28–30 teal circle with first initial, `ink` | Decorative; the author name is separate text; never the only identity cue | Page author, comments, Devices identity (teal tile + lock instead) |

### 4.2 Chrome

| Block (Swift / Compose) | Anatomy & variants | Rules & accessibility | Where used |
| --- | --- | --- | --- |
| **Top bar** `FKTopBar` / `FkTopBar` | 46 pt / 48 dp; title-only root or pushed title + Back; optional trailing icon (Devices reload on Android); no Live chip, no hamburger, no forward | Back is an icon button 44/48 with label "Back", dispatches `back`; Escape also backs; title aligns to side padding; pushed title 16/600 | Every screen; pushed Review/Page/Devices/Edit/etc. |
| **Tab bar** `FKTabBar` / `FkTabBar` | 4 equal items Today/Inbox/Capture/Settings; icon 24 + label 11; selected `act`; Inbox badge = `waitingCount`, hidden at 0 | Each item ≥ 44/48; selected trait; Inbox label includes "N waiting"; badge hidden from a11y (in label); persistent on roots and details | Roots and details |
| **Today tool pills** (private `liveToolsRow`/`toolPill` in `TodayScreen.swift` / `TodayTools` + `ToolPill` in `FactkeepChrome.kt`) | Horizontally scrolling row under the top bar, live-ready only; order **Search, Journal, Graph, Members, Trust**; 36 high + 44 hit, `side` fill, 1px line, radius 999, icon 15 + `tool` label; 8 gap, 18 side padding, hidden indicator, next pill peeks | Each pill is one button labelled with its word; fixture Today and not-ready states have none; events unchanged; do not add a sixth action without a token/event and both shells | Live Today (ready) |
| **Toast** `FKToastView` / `FkToast` | `ink` fill, `bg` text, radius 10, shadow, 10/14 padding, status icon (ok check / warn x / info), max 354, bottom above tab/action bar | Announced via `fkAnnounce`; auto-dismiss 4 s (warn 5 s) + tap dismiss (`clearToast`); never the only record of a decision; copy verbatim from core; not shown behind a modal | Any decision/save/error |
| **Connection banner** `FKConnectionBanner` / `FkLiveBanner` (in `FactkeepApp.kt`) | Yellow banner under the top bar on every screen when refresh fails but data exists: message + "Live · {status} · showing the last loaded workspace" + 44 secondary Retry (disabled "Retrying…") | Keeps data on screen; no dismiss; announced when shown; address de-duplicated when the message names it; plain-language copy rule | All six live screens when not ready after a successful load |
| **Blocking live states** `FKLiveSignedOutScreen`, `FKLiveErrorScreen` / `FkLiveBlockScreen`, `FkLoadingScreen`, `FkErrorScreen` (in `FactkeepApp.kt`) | Full-screen, **no tab bar and no workspace data**: lock tile + "You're signed out" + explanation + server + Quit app + footer; or error tile + kind title + message + status chip + Retry + note | Announced; Retry only for retryable kinds or explained; no fake data; signed-out copy neutral for invalid and revoked keys; no in-app re-auth yet | Live signed out/401, first-load error, load/error states |

### 4.3 Rows and lists

| Block (Swift / Compose) | Anatomy & variants | Rules & accessibility | Where used |
| --- | --- | --- | --- |
| **Waiting row** `FKWaitingRow` / `WaitingRow` | Icon tile 36 + title 16/600 full-width, summary 14.5, meta 12.5 + kind chip; trailing `Waits` chip + 14 chevron in the summary band; min 56; pressed `hover` wash | Full-row button → Review; one a11y element, label = title, by, when, Waits (summary as description/hint), hint "Opens review"; tile hidden | Today "Waiting for you", Inbox |
| **Task row** `FKTaskRow` / `TaskRow` | Icon tile + title, detail, when chip; chevron only when `pageId` resolves | Row without a target is static (no chevron, no button trait); label includes "Opens {page}"; hint "Opens page" | Today "Your day" |
| **News row** `FKNewsRow` / `NewsRow` | Icon tile + title, summary, when; tone by icon (check green, x red, agents teal, else grey); chevron when `pageId` | Static when no page; label includes "Opens {page}" when tappable; visited/ended not colour-only | Today "Went without you" |
| **Info / settings row** `FKListButton` / `FkListButton`-equivalent (`SettingsActionRow`, `SettingRow`) | Icon tile 36 + title 16/600 + optional subline 13.5 + chevron; min 56; pressed wash; destructive variant = red-tinted icon tile (Reset demo), quiet for Sign out | One button; label = title + subline; hint where the action asks/confirms; no full-width outline buttons | Settings (Reload from server, Devices & keys, Sign out, Disconnect and use demo, Reset demo), Today "All tasks" |
| **Device cards** `FKDevicesScreen` private helpers (`thisDeviceSection`, `otherKeyCard`, `signOutRow`) / `ThisDeviceCard`, `OtherKeyCard`, `SignOutOnDeviceRow` | *This device*: teal lock tile 40, name 17/600, `This device` chip (sel), role, key pill + made meta, helper sentence with lock icon, hairline, quiet **Sign out on this device** row + chevron. *Other keys*: grey lock tile 36, name 16/600, role, key pill + made/ended meta; active → small danger **End** 38/r10 with 44 hit; ended → grey **Ended** chip, soft name/meta, no button; **No other keys.** quiet card | End is a single button node with label "End {name}'s key", hint "Ends that key; it will stop working"; rows merged; helper text stays; Sign out on this device asks once | Devices & keys (live) |
| **History / version row** (inline in `PageScreen.swift` / `PageHistoryRow` in `PageScreen.kt`) | `Version N` or `Versions A–B`, `Current` green chip, `by · when · from folder` meta; static 44 pt rows, inset hairlines | Static row (no chevron, no button trait); history section only when non-empty; read-only | Live Page "History (N)" |
| **Comment row / thread** (inline in `PageScreen.swift` / `CommentLine`, `ThreadCard`, `ThreadAction` in `PageScreen.kt`) | Avatar 30 + by 14.5/600 + when + text 16; live threads in one card with hairline; **Add a comment** quiet row with pencil + chevron and hairline above; empty "No comments yet." in the card | Comment text is data; Add a comment opens the composer (`FKThreadComposerSheet` / `FkTextActionDialog`); strings unchanged | Page |

### 4.4 Content blocks

| Block (Swift / Compose) | Anatomy & variants | Rules & accessibility | Where used |
| --- | --- | --- | --- |
| **Property list** `FKPropertyList` / property rows in Page/Review | Inside a `side` card: label 13.5 `soft` over value 15.5/500 ink; hairline inset 14/16 between rows; padding 11 | Values never truncate (stack at large text); labels are data from state, do not rename; card is not tappable | Review details, Page properties |
| **Stat grid** (inline in `SettingsScreen.swift` / `ActivityCard` in `SettingsScreen.kt`) | 2-column rows: label 14.5 `soft` + number 16.5/600 tabular ink; 1 px vertical divider + insets; note row below ("Numbers only…" / live "Approved, Refused and Added count this session on this Mac only.") | Each cell is one a11y element labelled "Label: value"; numbers come from state; no colour for good/bad | Settings Activity |
| **Day strip / day cell** (`TodayScreen.swift` private / `DayStrip` in `TodayScreen.kt`) | Horizontally scrolling 44 × 50 cells, radius 12, weekday 11.5 + number 15.5/600; selected `sel` fill + `act` number; 8 gap; one rule both shells; next day peeks | Each cell is a button labelled with the full date + selected trait; strip group "Days"; selection dispatches `selectDay(index)`; do not slice data per day in the view | Today |
| **Key pill** (private `keyPill` in `DevicesScreen.swift` / `KeyPill` in `DevicesScreen.kt`) | Monospaced `Key {id}` on `grey` tint, radius 6, 2×6 padding, ink; `keyMono` role | Non-interactive text; a11y reads "Key {id}" as text; never the whole row label | Devices (This device, Other keys) |

### 4.5 Controls, forms, empty and modal

| Block (Swift / Compose) | Anatomy & variants | Rules & accessibility | Where used |
| --- | --- | --- | --- |
| **Primary button** `FKButton(kind: .primary)` / `FkPrimaryButton` | `act` fill, `on` text, 16/600, radius 12, 48 high | One primary per surface (Approve / Save page / Retry / Quit app / Connect); disabled keeps readable label + helper; a11y label = title; hint where useful | Review Approve, Capture/Edit/Search Save, Retry, Quit app, Connect |
| **Secondary button** `FKButton(.secondary)` / `FkSecondaryButton` | `side` fill + `line` border, ink, 15/600, radius 12, 46 high; optional icon; hugs content where it is a compact action (Edit page) | Never two filled primaries side by side; Cancel in dialogs is secondary and default Return; label = title | Edit page, Cancel, dialog Cancel, banner Retry |
| **Danger button** `FKButton(.danger)` / `FkDangerButton` | `red` tint fill, ink, x icon, 46 high, radius 12 | Opens a confirm (Refuse) or is the destructive confirm action (Sign out); label = title; hint states the consequence | Review/Refuse sheet, sign-out confirm |
| **Small danger button** `FKButton(kind: .danger, height: 38, radius: 10, fontSize: 13.5)` / `FkSmallDangerButton` | `red` tint, ink, 38 visual inside a 44 pt / 48 dp touch target, radius 10, 13.5/600 | Per-key a11y label "End {name}'s key", Button role, hint "Ends that key; it will stop working"; never for primary actions | Devices Other keys (End) |
| **Quiet button / row action** `FKButton(.quiet)` / `FkQuietButton`, `FKListButton` rows | Transparent, ink 15/600, 44 high, radius 8–12; pressed `hover`; no border | Only one quiet action per cluster; Keep for later, Cancel-in-sheet, Add a comment, Sign out on this device; still 44/48 target | Review Keep for later, dialogs, Page Add a comment, Devices |
| **Icon button** `FKIconButton` / `FkIconButton` | 44 pt / 48 dp square, 19 icon, pressed `hover` wash; always carries a label | Icon-only is allowed only for universally understood actions with a label: Back, Cancel refusal (X), sheet close; no unlabelled icon buttons | Top bar Back, refusal sheet X/close, Devices reload (Android), dialogs |
| **Text field** `FKTextField`-style in `CaptureScreen` / `SearchScreen` / `EditScreen` (`FkTextField` on Compose) | Persistent label 13/600 above, `side` or `bg` fill, 1 px `soft` border, radius 12, 48 high, 12–14 padding, 16 pt text; focus ring 2 pt `act`; helper/validation below | Placeholder is never the only label; `accessibilityLabel` = field name; error/helper associated; Save disabled + helper "Add a title to save." until required content; no client-only rules the core does not enforce | Capture title, Edit title, Search field, server address/key (Settings), composer |
| **Text area** (Note editor in `CaptureScreen` / `EditScreen`; `FKReasonEditor` / `FkReasonDialog`) | Multiline wrapping editor, ~96–180 high, `side` fill, `soft` border, 2 pt `act` editing ring, placeholder hidden from a11y; persistent label | Focus ring; Escape cancels; Cmd+Return sends where documented; Tab stays in the editor for the modal; reason is required (helper transition) | Capture Note, Edit body, refusal reason, comment composer |
| **Empty state** `FKEmptyState` / `FkEmptyState` | Quiet card or centred group: icon tile 58–64 (decorative, hidden), heading 19/700 (heading trait), one-sentence body 16 `soft`; primary only if a real action exists | Empty ≠ error (no red); never a dead end — tab bar stays; no "Get started" CTA without an event; strings from state/core where they exist | Inbox empty ("Nothing waits for you"), Page no comments ("No comments yet."), no other keys, Review/Page no-longer-open cards |
| **Dialog / confirm** `FKDialog` + root `.alert` (Swift) / `FkConfirmDialog` (Compose) | Native alert: title (dialogTitle), message, Cancel default (quiet/cancel role), destructive confirm; Refuse sheet: `FKLiveRefuseSheet` / `FkReasonDialog`; text action: `FkTextActionDialog` | Modal: focus trapped/hidden shell (Swift refusal sheet), Escape/Cancel closes with no change, only confirm dispatches; title is the a11y label; labels: Refuse, Reset demo, Sign out, Cancel; same strings both shells | Refuse (fixture alert, live reason sheet), Reset demo, live Sign out confirm, end-key/thread actions |
| **Composer sheet** `FKThreadComposerSheet` / `FkTextActionDialog` | Sheet/dialog with title, text field/area, Send/Save, Cancel; error helper; scrim | Modal; field focused; Send disabled when empty where the core rejects blank; labels/hints unchanged | Live Page comment/reply/edit-text actions |
| **Scroll / peek affordances** | `ScrollView` + `.scrollIndicators(.never)` (Swift) / `LazyRow` hidden indicator (Android); horizontal day strip and tool pills let the next item peek; overlay auto-hide scrollers on the host | Never a visible legacy scrollbar gutter; peek must read as scrollable (consider a subtle fade; no cut word without cue); selection stays in view | Today day strip and tools, horizontal lists |

**Do / don't quick list:** do put rows in a card, use hairlines at 14/16 inset, trailing count chip, title full width; don't nest cards, put a chip after a chevron, use a full-width outline button, add a top-bar icon cluster, dim text with opacity, hard-code a hex, hand-edit a generated file, or ship a Swift-only / Android-only block.

---

## 5. Screen patterns / composition recipes

- **List screen (Today / Inbox):** top bar → section header with trailing count chip → card of rows with inset hairlines → optional quiet row (All tasks / Add a comment) → footnote (live note) → 26 bottom padding. Empty sections are copy in a quiet card, not blank space.
- **Detail (Review / Page):** top bar with Back → header block (kind + status chips, by/when meta, title 24/22, summary, body) → property card → comments card → history card → bottom padding. Review pins the decision bar (Approve 48, Refuse 46 red, Keep 44 quiet). No approve/refuse on Page; no Edit button on Review.
- **Settings group:** sections at 28, cards at 12, header 10 → card: icon + label + value rows with inset hairlines; Server row carries the Connected/Not connected chip; note row in the workspace card; Activity 2-column stat grid; session rows as quiet list buttons with chevrons; live order Live workspace → Activity → Live session → About; fixture: Demo workspace → Live server connect form → Activity → Demo → Appearance → caveat.
- **Devices & keys:** Back + "Devices" → quiet "N keys" caption → "This device" card (teal tile, name, This device chip, role, key pill, helper, hairline, Sign out on this device row) → "Other keys (N)" cards (active End / ended Ended) or "No other keys." quiet card. No raw ids outside the key pill.
- **Capture / Edit form:** top bar (Cancel/Save or Back/Save) → card with labelled fields + helpers → primary Save in a pinned bar; validation disables Save and explains; success opens the saved page; failure keeps the text.
- **Empty / loading / error / signed-out:** empty = quiet card with icon tile + heading + body; loading = `FkLoadingScreen` with layout preserved; first-load error = full-screen with Retry, no data; refresh failure = yellow banner keeping data; signed out = full-screen with no tab bar/data, Quit app + footer note. No fake states.
- **Dialogs:** native confirm for destructive/reversible-by-confirm; reason editor for Refuse; composer for comments; scrim + sheet radius 18; focus/hidden shell when modal; Escape/Cancel closes with no dispatch.

---

## 6. To complete 1.0 — building blocks map

Existing = reuse it; **NEW** = does not exist yet (do not claim it). Priority is for release 1.0.

| Upcoming work | Reuse (exists) | New blocks to add (NEW) | Pri |
| --- | --- | --- | --- |
| Push settings + content-free notification opt-out | Card, SectionHeader, Info/Settings row, Chip, Toast, Dialog | **FKSwitch / FkSwitch** (44/48 target, on/off tint `act`, label + helper, a11y toggle role, disabled state); **FkSegmentedControl** (2–3 options, `sel` fill + ink, 44 target) if a choice is needed; **FKExplainerBlock** (icon + heading + short copy + link — no notifications content in the payload); permission-denied state copy | **P0** (release 1.0 requires opt-out; Settings depth) |
| Share-sheet capture (share extension / share target) | Card, form fields, primary/secondary buttons, Toast, EmptyState | **FKShareTargetScreen** (preview of shared title/URL/text, destination note, Save/Cancel); **FKSharedPayloadCard** (read-only source snippet); sharing-extension entry (iOS Share Extension / Android intent) — no WebView | **P0** for capture parity if share ships in 1.0; else P1 |
| Tiptap WebView island (page edit / rich note) | EditScreen shell, Edit page button, card, Toast, Connection banner | **FKWebViewIsland** container (bundled local HTML/JS only; no remote URLs, no API key in the page; typed bridge; loading/error state); **FKEditorToolbar** (bold/italic/link/list/undo, 44 targets, labelled, overflow-safe); **FKUnsavedConflictBanner** (your changes vs server version — Keep mine / Load server / Merge) — new; bridge data treated as data, CSP, sanitise in core | **P0** for editing parity (Phase 2 proof); do not ship native imitation of Tiptap |
| Session expiry / re-auth | Connection banner pattern, text field, primary button, blocking state pattern | **FKSessionExpiredBanner** (non-dismissable, "Your session has ended. Sign in again to keep reviewing.", one Sign in action); **FKReauthSheet** (server address read-only, key field, Connect, error helper, Cancel); retain unsent draft; no in-app re-auth exists today | **P0** if 1.0 ships session expiry; the current app only has signed-out + restart |
| Offline queue / retry | Connection banner, Retry button, Toast, connection state | **FKOfflineBanner** (read-only or queued wording; "You're offline. Changes aren't saved." vs queued); **FKOutboxRow / FKPendingBadge** (queued write, pending/failed, Retry/Discard); no optimistic delete; no offline cache claimed in v1 | **P1** (offline not in v1 unless owner expands scope) |
| HTTPS server address entry / trust | Settings connect form (server address field, key field, Connect, helper), ConnectErrorBlock | **FKSecurityNote** (plain-HTTP-loopback-only vs HTTPS rule; cert/tls error state); **FKTrustWarning** (self-signed/unknown cert, explicit copy, no silent exception); the fields exist; add cert/error variants and a re-check action | **P0** for live sign-in completeness |
| Onboarding / sign-in | EmptyState pattern, text fields, primary button, blocking state | **FKOnboardingStep** (icon/title/body/primary, one decision per screen); **FKAccountPicker** only if passkey/account choice is chosen (NEW, not decided); **FKServerDiscoveryCard** if needed; "Skip for now / demo" path only if the owner allows | **P0** for first-run sign-in; do not invent passkey UI before the auth decision |
| Settings depth (device keys, appearance, data) | Settings cards, Devices, Appearance picker, dialogs | **FKSettingSwitchRow** (reuse switch + row), **FKDangerZone** (grouped destructive rows with helper), **FKAboutBlock** (version/server/lab truth); no new nav type needed | **P1** |
| Search / Tasks / Journal / Graph / Members / Trust / Edit screens | Existing screens + rows/cards, Search field, chips, cards | Only the specific missing block in each (e.g. graph canvas container, task grouping) — keep to the shared kit; no new primitive unless it appears on two screens | **P1** |
| Android release / AAB, signing, store listing | No UI blocks | **None** (release/signing/store work is not design) | **P0 for release**, no design block |

**Next blocks to add to the kit + gallery, in order:** (1) `FKSwitch`/`FkSwitch` + `FKSettingSwitchRow` — needed by push opt-out and settings depth; (2) `FKExplainerBlock` + `FKSessionExpiredBanner`/`FKReauthSheet` — live session truth; (3) `FKShareTargetScreen` + preview card if share ships; (4) `FKWebViewIsland` + `FKEditorToolbar` + `FKUnsavedConflictBanner` — the only WebView surface; (5) `FKOutboxRow`/offline wording; (6) `FKOnboardingStep` (+ account picker only after the auth decision). Each needs both shells, a gallery entry, a11y labels/hints, light/dark and 200% checks.

---

## 7. Definition of done for a new screen (or a new block)

- [ ] **Tokens only:** no raw hex/colours outside the wrappers; no new value literals — add a token here + `tokens.json` first; regenerate with `design-tokens.mjs`.
- [ ] **Kit first:** reuse the blocks in §4; promote anything used twice into the kit; no bespoke one-off rows/buttons/cards.
- [ ] **Both shells:** same structure, labels, order, chips (trailing), icons, target sizes and states on Swift and Compose. Render the screen in the gallery for both shells; a Swift-only or Android-only block fails the inventory. Platform differences limited to §3.8–3.9.
- [ ] **A11y:** icon-only controls labelled; rows merged into one button with title/meta/status; headings have heading traits; decorative tiles/icons hidden; selected/disabled traits; 44 pt / 48 dp targets; focus ring; announcements for toasts/banners/blocking states; real VoiceOver/TalkBack walk still NOT RUN on this machine.
- [ ] **Light + dark:** both checked; no inverted cards, no faint `line`-only controls, no `soft` on `sel`.
- [ ] **Text scaling:** no fixed heights/clipping at 200% font (Android Today/Devices covered; Swift Dynamic Type still debt — check manually where possible and mark NOT RUN).
- [ ] **Gallery + inventory:** a new or changed block appears in `mobile/out/design-system/swift` and `.../android`; add it to the component inventory and run `node mobile/harness/design-system-gate.mjs`.
- [ ] **Strings/anchors:** no user-visible string removed or renamed; copy from state/core or `mvp.md` §9; anchors kept.
- [ ] **Gates:** `mobile/mvp/smoke.sh` (20 PASS / 0 FAIL / 4 NOT RUN / 1 PENDING), shell build/tests, fixture/live smokes, fresh renders; record evidence and what did not run (device, TalkBack, iOS, Dynamic Type, HTTPS/Keychain).
- [ ] **Human review:** update the review/evidence; human design sign-off is still PENDING until the owner signs.

---

## 8. Known gaps and debt (honest)

- **Swift typography is fixed-size and not fully adopted (round 19: 124/157 font sites use `FKType`).** `FKType`/`FKFont` read the 32 generated roles, **124 of 157 `.font(...)` sites (79%) now use `FKType`**; 27 roles are used in the app, 5 unused; **33 custom one-offs remain explicit** (list in `mobile/out/design-system/swift/NOTES.md`). The wrapper still renders fixed point sizes, so Swift does not follow Dynamic Type/font scale — tracked debt; do not claim 200% on Swift. Android uses `FkType` everywhere (0 raw `.sp` in the UI) and scales with the system font size.
- **Wrappers now read the generated tables** (adopted during round 19): Swift `FKP`/`FKMotion`/`FKMetrics`/`FKType` read `FKGenerated` (palette, scrim/shadow alpha, motion durations, metrics, 32 type roles), and Compose `FkPalette`/`FkSpace`/`FkRadius`/`FkSize`/`FkType` read `FkGenerated`. `design-tokens.mjs --check` is in sync and the gate's `theme-wiring` check passes. So a token value change now reaches both shells **after** regenerating and rebuilding — remember step 2 (`design-tokens.mjs` + rebuild) or the generated files are stale.
- **Token↔code alignment (31 Dec, after the design-system review):** (a) `platform.swift.tabBarHeight` is now **57** (matches the rendered Swift tab bar: 56 content + 1 hairline; `RootView`'s toast inset and `FKMetrics.tabBarHeight` agree). (b) New tokens `size.rowMinHeight = 56`, `platform.swift.topBarInset = 18` / `backInset = 12`, `platform.android.topBarInset = 18` / `backInset = 12`; the shells still keep a few of those literals (adopt when touching the files — no visual change). (c) `platform.android.cardInset/rowInset` 16 dp vs Swift `cardPadding/rowInset` 14 pt is the intended platform difference (documented in §3.8); side padding is 18 on both (Android 18 dp). (d) `FkSize.noteMinLines = 7` is a layout hint kept literal in code (documented there), not a token. (e) Motion curves are ease-out in code; only durations are tokenised. (f) `FkSize.topbar`/`tabbar`/`target` map from `platform.android` and `FkRadius.pill`/`chip` both map from `radius` — not drift, just two names for the same token.
- **Android 16 dp vs Swift 14 pt card/row inset** (intended platform difference, but it means a literal “same pixel” comparison will differ; compare structure, not pixels).
- **Missing blocks for 1.0:** `FKSwitch`/`FkSwitch` (and SettingSwitchRow), `FKExplainerBlock`, `FKShareTargetScreen`, `FKWebViewIsland` + `FKEditorToolbar` + `FKUnsavedConflictBanner`, `FKSessionExpiredBanner`/`FKReauthSheet`, `FKOutboxRow`/offline wording (offline is out of 1.0), `FKOnboardingStep` (+ AccountPicker only if chosen), `FKTrustWarning`/cert states. **Rust headless UI (round 19):** the design system is the renderer vocabulary for the target architecture (`docs/research/mobile/rust-core-architecture.md`): Rust presenters emit a `UiTree` whose 15 node kinds map to the current 24 blocks (`components.json`); no screen renders from the tree yet; a block↔node-kind coverage matrix and the new 1.0 kinds are the next design-system step (architecture §10.5).
- **No tablet, landscape, iPad, foldable or multi-window layout**; 390×844 (Swift host) and 360–411 dp Android emulator are the only canvases exercised. No iPhone build (NOT RUN); Android release design not walked on the R8 APK.
- **Gallery evidence is in place (round 19); the gate is PASS 7/7.** `mobile/out/design-system/swift/` — 26 PNGs (13 pages × light/dark, static 390×844 blocks: tokens/palette/type/spacing/radii/targets/motion, controls, patterns); `mobile/out/design-system/android/` — 68 PNG + 68 XML (Tokens/Controls/Patterns pages light/dark, 200% Patterns 15, dialog; debug-only entry, release exposes nothing). `design-system-gate.mjs` **PASS 7/7**: tokens schema, contrast 15 pairs × 2 themes (min 4.95:1), generated sync, theme wiring/no raw colours, 24-block inventory in both shells, 94 gallery PNGs non-blank, handbook. Gaps: Swift pages are static blocks (not scrollable), Android 200% only on Patterns light, dark dialog not captured, gallery is not a shipped screen; the Android gallery was captured on the r19 build before the pixel-neutral spacing sweep (structure re-spot-checked after).
- **Not verified here:** TalkBack/VoiceOver speech/focus order, rendered-pixel contrast, real device touch, haptics, 200% Swift, dark for every screen, production HTTPS/TLS/Keychain, push, store readiness. Human design acceptance is PENDING.


- **Round 21 direction change (31 Dec 2026):** the owner chose the **web-mobile shell** — the mobile apps now host the current web app in a native WebView with native sign-in/Keychain/Keystore and shell controls ([decision](../../docs/research/mobile/web-mobile-shell-decision.md), [R21 record](../../mobile/out/architecture/r21-web/R21-WEB-MOBILE.md)). The **web app uses its own design**; this native design system, the kit and the gallery remain the **fallback/experiment** (native screens reachable via Android **Native screens** / Swift `--live`; R20 tree renderers default off). No further native-screen migration is planned on the web-shell path; keep the fallback building and green.
**Maintenance:** when a token is added/renamed, update `tokens.json`, this file (§3/§8), the wrappers and both galleries in the same change; when a block is added, add it to §4, §6 and the inventory, and render it in both shells. This handbook describes the system **as built**; where it says NEW, nothing exists yet — say so in the round report.
