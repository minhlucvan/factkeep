# Android round-18 design pass — "composed calm" evidence (task-61, 2026-12-31)

**Status: PASS on the Android 16 / API 36 arm64-v8a emulator against a fresh real lab server.**
Emulator evidence, not a device, release or store claim. TalkBack is not installed: spoken labels and
focus order are **NOT RUN** (labels/roles/live regions checked in UI XML only). Before/after pairs are
in `before/` (copied from `mobile/out/design-r18/before/android/`) and the after PNG+UI XML in this
directory.

## Artifacts / environment

| Item | Value |
| --- | --- |
| Debug APK (installed, walked) | `mobile/out/android/target/app-debug-live.apk` — **28,445,573 bytes**, sha256 `3899bf0ee1616731a3083f4dfcbf0caa099eb3c725625c1d6713997d96889cc8` (final build; installed hash matched) |
| Release R8 APK | `mobile/out/android/target/app-release-r8.apk` — **17,100,692 bytes**, sha256 `d55e70e12e76a301a25f7b441eac142b59bdfef9b01c4841fec125a97a7deff6` (built; design not walked on R8) |
| History | r18 first build debug 28,313,451 B `efa10063…`, release 17,084,308 B `118cfca6…`; follow-up intermediate debug 28,444,364 B `9b888141…`, release 17,084,308 B `4018f17a…`; r17 debug 28,067,678 B `2b523226…`, release 17,035,156 B `b95438fd…`; r14 debug 28,037,378 B `e61e12a4…`, release 16,871,316 B `9a05d479…`; r13 debug 27,765,153 B `0b89daf0…`, release 16,822,164 B `5e1026fe…`; earlier in the README table |
| Lab | Fresh lab `4882`, own data dir `/tmp/fk-r18-android-live` (invented Larkmoor Seeds; `people/ana` manage, `agents/writer` work); `adb reverse tcp:4882 tcp:4882` only. Stopped after the walk. |
| Emulator | `emulator-5554`, Android 16 / API 36, arm64-v8a; font scale 1.0, rotation 0, night mode no at the end (reset after the dark and 200% captures). |
| Build | Gradle 8.13 with `-Pkotlin.compiler.execution.strategy=in-process` (the Kotlin compile daemon cannot write its marker under the sandbox; no project change), debug + R8 release + `testDebugUnitTest` + `connectedDebugAndroidTest`. `scripts/build-rust.sh` was **not** run; no Rust/core/live/UniFFI changes. |

## What changed (all under `mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/`)

| Area | Change |
| --- | --- |
| Tokens (metrics only; colours untouched) | `FkSpace.section` 28, `card` 12, `header` 10; `FkRadius.card` 16, `button`/`input` 12, `chip` pill, `hero` 12, `tile` 10, `deviceTile` 12, `keyPill` 6, `smallButton` 10; `FkSize` icon tile 36/18, hero tile 44/22, day cell 44×50, primary 48, secondary 46, quiet 44, small danger 38, device tile 40, tool pill 36; `FkType` section 17.5/700 −0.2, date 15, summary 14.5, meta 12.5, label 13.5, helper 13.5/20, value 15.5/500, quiet 15/600, tool 13.5/600, keyMono 12.5 monospace, smallButton 13.5/600, statNumber 16.5, statLabel 14.5, caption 13.5, deviceName 17/600. No raw hex; no new colours. |
| Icons | Added `Lock`, `Key` and `Globe` to `FkIcon`/`FkIconDraw` (24-unit canvas, same stroke) for the Devices tiles/pills and the workspace rows. |
| `FactkeepChrome.kt` | `FkTopBar` now takes title + optional Back + optional Reload only: the **Live chip is gone everywhere** and the five Today icon buttons were removed. New `TodayTools(onSearch, onJournal, onGraph, onMembers, onTrust)`: horizontally scrolling `LazyRow` of labelled pills in the order Search, Journal, Graph, Members, Trust (36 high side/line/radius 999, icon 15 + label 13.5/600, 44 dp touch target, 18 side padding, 8 gap, hidden indicator, next pill peeks), each a single button node with its word as contentDescription. |
| `FactkeepRows.kt` | Row anatomy per addendum §1: min 56 high, 14 vertical / 16 horizontal padding, tile 36, title 16/600, summary 14.5 soft, meta 12.5 soft, trailing status chip **then** 14 pt chevron, static rows no chevron; inset hairlines (16) between card rows. Labels/hints unchanged. |
| `FactkeepWidgets.kt` | `FkCard` = `side` fill + 1 px `line` + radius 16 + 16 inner padding (optional `contentPadding = 0` for full-row cards), no shadow; `FkSectionHeading` 17.5/700 −0.2 + new `FkCountChip`; `FkRowDivider` gains `endIndent` (inset hairlines); `FkPrimaryButton` 48/r12; `FkSecondaryButton` 46/r12 side fill + line border; `FkDangerButton` 46/r12; `FkQuietButton` 44; **new `FkSmallDangerButton`** (38 high radius 10 red-tint inside a 44 touch target, one clickable node whose contentDescription is the per-key label). |
| `TodayScreen.kt` | Title-only top bar; live-ready tools strip; compact hero (sun tile 44 radius 12, greeting 28/700, date 15 soft, 24 gap); day cells 44×50 radius 12, 8 gap; **Waiting for you** header + count chip + card; **Your day** card (tasks or the empty copy, then the live All tasks row with a hairline between); **Went without you** card; quiet live footnote `Live server · real workspace data`. Fixture Today has no tools/footnote; the five `AppEvent.Open*` events are unchanged. |
| `InboxScreen.kt` | Caption `{n} waiting` (13.5), waiting rows in one card, empty state in a quiet card; labels/targets unchanged. |
| `ReviewScreen.kt` | Header block: kind + Waits chips, by/when meta, title 22/700, summary, paragraphs; property card (`side` radius 16, label 13.5 soft over value 15.5/500, inset hairlines); pinned bar Approve 48/r12, Refuse red 46/r12, Keep for later quiet 44; strings/events unchanged. |
| `PageScreen.kt` | Title 24/700, by/when; **Edit page** is now a compact secondary button hugging its content (44 high, line border, radius 12, pencil icon + label; one labelled node, bounds `[47,511][339,637]`) instead of a full-width outline; body 16/24.8; **Comments** header + card (threads / `No comments yet.`) with **Add a comment** as a quiet button under the card; **History (N)** header + card of version rows (Current chip, by/when meta); history rows inset 16. All strings unchanged. |
| `CaptureScreen.kt` | Form fields in a card; Save page 48/r12; title-only top bar. |
| `SettingsScreen.kt` | Title-only top bar. Demo: **Demo workspace** card with icon + label + value rows (Workspace, Person, Server + Not connected chip under the value, note row with info icon); **Activity** card as a 2-column stat grid (Waiting/Approved, Tasks/Refused, News/Added, Pages) with hairlines; **Live server** connect form card; **Demo** card (Reset demo / Sign out rows); About. Live: **Live workspace** card (status chip on the Server row), **Live session** card with **Reload from server** (Reloading… state), **Devices & keys**, **Sign out**, **Disconnect and use demo** as icon + title + subline + chevron rows (the two full-width buttons are gone; `onReload`/`onDisconnect`/hints/dialog kept); Activity; About. `LiveSections`, `Reload from server`, `Devices & keys`, `Activity`, `Disconnect and use demo` all still in source. |
| `DevicesScreen.kt` | Addendum §5: quiet `N keys` caption; **This device card** (teal lock tile 40, name 17/600, `This device` chip in `sel`, role, monospaced `Key …` pill in grey radius 6 + made meta, helper sentence at 13.5/20 with small lock icon, hairline, quiet full-width `Sign out on this device` row with icon + 15/600 label + chevron, 46 high); **Other keys (N)** as individual cards (grey tile 36 key/lock, name 16/600, role, Key pill + made/ended meta; active → small red-tint **End** button with **contentDescription `End {name}'s key` and Button role on the clickable node itself**; ended → `Ended` chip, no button, soft name/meta); `No other keys.` quiet card. Merged `deviceRowLabel` and all existing strings/helpers kept; `endKeyButtonLabel(name)` added; confirm dialogs unchanged. |
| Live extras | `SearchScreen`: result cards use the side fill. `JournalScreen`: day groups in cards with inset hairlines. `GraphScreen`: Things and Connections in cards. `MembersScreen`: rows in one card. `TrustScreen`: approvers/policies/waiting/rules groups in cards (empty copy in quiet cards). `TasksScreen`: groups in cards. `TaskScreen`: steps, refs and Note in cards. `EditScreen`: fields in a card. All use the shared row/heading metrics; labels/anchors unchanged. |
| Tests | `DevicesLabelsTest.confirmCopyAndNotes` now also asserts `endKeyButtonLabel("writer") == "End writer's key"` and `End Ana's key` (no test removed or weakened; counts unchanged: 128 JVM, 4 UI). |

## Accessibility labels — removed / renamed / new

- **Removed or renamed: none.** Every existing user-visible string, contentDescription, hint and
  heading survives; the anchor strings (`TodayScreen`, `AppEvent.Open*`, `FkLiveBanner`,
  `"devices" -> DevicesScreen`, `onSearch`…`onTrust` in FactkeepChrome.kt, `LiveSections`,
  `Reload from server`, `Devices & keys`, `fun DevicesScreen`, `deviceRowLabel`,
  `devicesCountText`) are intact and `spec-gates` reports **238/238 anchors**.
- **New:** the Devices **End** button exposes `End {name}'s key` (e.g. `End writer's key`) with
  Button role on the clickable node, next to the row's merged `deviceRowLabel`; the compact
  `Edit page` keeps `Edit page`; the five Today tool pills keep the labels `Search`, `Journal`,
  `Graph`, `Members`, `Trust` (event wiring unchanged). Settings rows keep the `title. subtitle`
  labels for Sign out / Reset demo and the exact overrides `Devices & keys`, `Reload from server`,
  `Disconnect and use demo`. The top-bar Live chip was a text chip (not an a11y control): live status
  stays in the Settings Connected chip, the Today footnote and the connection banner. Buttons now use
  the Android minimum 44–48 dp targets (quiet 44, secondary 46, primary 48, small danger 38 visual inside 44).

## Follow-up fixes (lead + design review, same task-61)

1. **Root top-bar alignment.** Root titles now start at the 18 dp content margin (Today, Inbox,
   Settings, Capture title bounds [47,165][1048,217]; was 32 px = 12 dp). Back is a 44 dp target and
   the pushed title geometry is unchanged (Devices title starts at 169 px = 64 dp; 12 + 44 + 8).
2. **Fixture Settings order — connect form above Activity and above the fold.** Demo workspace →
   Live server (address, key, Connect) → Activity → Demo → About. To fit the 1080×2400 phone the
   fixture Server row shows the Not connected chip inline beside Demo fixture, card dividers are
   8+line+8 and the pre-Connect gap is 10 dp; **Connect is visible at [462,1980][618,2029] without
   scrolling** (fields [89,1328][991,1475] and [89,1669][991,1816]). The UI test / connect helper
   still pass (the helper still scrolls defensively).
3. **Page duplicate paragraph.** When summary.trim() == body.first().trim() the summary is omitted
   and all body paragraphs render after the property card (Swift parity, summaryDuplicatesBody).
   Fixture Black Krim: property card → Dark, a bit salty… (once) → The trial rows…; live Chioggia:
   The price of a kilo of Chioggia is 50. once → It is sweet, and a little salty.
4. **Page Add a comment.** The Comments section is now one card (threads as blocks, flat list, or
   No comments yet.) with a quiet **Add a comment** row inside it: pencil 16 + 15/600 ink + soft
   chevron, 48 dp, full width, one clickable node with contentDescription Add a comment and Button
   role ([47,1095][1033,1221]); behaviour (addComment = true) unchanged.
5. **Devices icons.** Root cause of the malformed glyphs: the drawFkIcon path {} helper drew Path
   coordinates in raw pixels instead of the 0..24 unit grid (so the outline part of Lock/Key/Document/
   Pencil/Leaf/Warning/Logout/Trust/etc. shrank into the top-left corner). path {} now scales by the
   icon unit, so **This device = Lock (teal)**, **Other keys = Key (grey, also when ended)** and the
   **helper note = Lock** all render as real padlock/key glyphs (as do Pencil/Info/Folder/Globe).
6. **Live Settings order (M4).** Live workspace → **Activity** → Live session → About.
7. **Live workspace note row (M5).** Inside the live Live workspace card, after Last sync and a
   hairline: info icon + Live server · real workspace data at 13.5/20 soft, wrapping; the string
   stays in source (also used by the Today footnote).
8. **Devices name/role parity (P2).** FlowRow puts name + chip + role on one line where it fits and
   wraps naturally at 200%: Ana [This device] manage and writer [Ended] work; merged row labels
   (deviceRowLabel) unchanged.
9. **Extra evidence (P2).** live-devices-ended (writer ended: Ended chip, no button, soft text;
   toast in XML; keys-after.json), live-inbox-empty + after-approve (the one waiting item approved →
   Nothing waits for you in the quiet card), refreshed dark-today / dark-settings / dark-devices,
   signed-out, final-fixture-today, logcat-r18.txt 0 FATAL.
10. **Platform inset note (README).** Android uses 18 dp screen side padding with 16 dp card inner
    padding / row inset; Swift uses 18 pt for both — a deliberate 2 dp Android platform choice.

Refreshed on the final follow-up APK (3899bf0e…): fixture-today, fixture-inbox, fixture-settings,
fixture-page, live-today, live-page, live-devices, live-devices-ended, live-settings,
live-settings-session, live-inbox-empty, after-approve, dark-today, dark-settings, dark-devices,
signed-out, final-fixture-today, logcat-r18.txt. Still from the first round-18 build (efa10063…;
layout/strings unchanged for them): fixture-review, fixture-capture, live-inbox, live-review,
font200-today, font200-devices (noted in the walk table).

## Walk (fresh 4882, final debug APK `3899bf0e…`; PNG + UI XML in this directory)

| Step | Evidence | Observed |
| --- | --- | --- |
| Fixture Today | `fixture-today` | Title only; sun tile 44 radius 12; greeting 28/700; date 15; day cells 44×50; **Waiting for you** header + count chip 5; waiting card with tile-36 rows (title 16/600, summary 14.5, chip then 14 pt chevron, inset hairlines); **Your day** and **Went without you** cards below. **No tools row, no footnote, no Live chip.** |
| Fixture Inbox / Review | `fixture-inbox`, `fixture-review` | Inbox: `5 waiting` caption + rows in one card. Review: Price/Waits chips, by/when meta, 22/700 title, summary, paragraphs, property card (label over value, inset hairlines), pinned bar Keep for later quiet + Refuse red + Approve primary. |
| Fixture Page / Capture / Settings | `fixture-page`, `fixture-capture`, `fixture-settings` | Page: Black Krim, no Edit page (fixture), property card, then the body paragraphs `Dark, a bit salty…` (once) and `The trial rows did well…` (order: property card → paragraphs); a summary that duplicates the first paragraph is omitted. Capture: form in a card + Save bar. Settings: Demo workspace card (icon rows, inline Not connected chip, note row) → Live server connect form (address [89,1328][991,1475], key [89,1669][991,1816], **Connect [462,1980][618,2029] visible without scrolling**) → Activity 2-column grid → Demo rows → About; title x = 47 px (18 dp). |
| Live Today | `live-today`, `live-today-tools`, `live-today-bottom` | Typed connect to 4882 → live Today. Tool pills in order **Search, Journal, Graph, Members, Trust** (Search/Journal/Graph/Members visible, Members peeking; horizontal scroll shows Journal…Trust); 44 dp touch nodes `[47,265][286,391]` etc.; no Live chip; sections as cards; footer `Live server · real workspace data` after scrolling. |
| Live Inbox / Review / Page | `live-inbox`, `live-review`, `live-page` | Inbox `1 waiting` row `How we work here` in a card; Review header/property card/bar. Page Chioggia: compact **Edit page** [47,511][339,637], the leading paragraph `The price of a kilo of Chioggia is 50.` printed **once** (summary omitted because it equals the first body paragraph), then `It is sweet, and a little salty.`; **Comments** is one card with `No comments yet.` + hairline + a quiet **Add a comment** row inside it (pencil 16 + 15/600 + chevron; one clickable node contentDescription `Add a comment`, Button role, [47,1095][1033,1221]); History (1) card. |
| Live Settings | `live-settings`, `live-settings-session` | Order **Live workspace → Activity → Live session → About**: Live workspace card with icon rows, Connected chip on the Server row and a note row (info icon + `Live server · real workspace data`, 13.5 soft, hairline above); Activity 2-column grid; Live session card rows: Reload from server (subtitle, chevron), Devices & keys (exact description), Sign out. Forget this key on this device, Disconnect and use demo; no full-width buttons; About. (Title x = 47 px.) |
| Live Devices | `live-devices`, `live-devices-ended`, `keys-after.json` | `2 keys`; This device card: teal **Lock** tile, `Ana [This device] manage` on one line, Key pill + made meta, helper with **Lock** icon, hairline, quiet Sign out row; Other keys (1) card: grey **Key** tile, `writer work` on one line, Key pill + made meta, small red **End** ([866,1177][992,1303], contentDescription `End writer's key`). Ended state (`live-devices-ended`): writer + `Ended` chip + work, `Key 5333dc0b`, `made 22 min ago · ended just now`, **no End button**, name/meta soft; toast `Ended “writer”` in XML; server `keys-after.json` writer ended (yours a675445d). |
| Dark theme | `dark-today`, `dark-devices`, `dark-settings` | `cmd uimode night yes`: same structure on `side` cards with `line` borders, ink/soft text, tint chips — no inverted cards/shadows, no clipping; reset night no. |
| 200% font scale | `font200-today`, `font200-devices` | Captured on the first round-18 build (before the follow-up): Today hero/tools/waiting row wrap; Devices This device card wraps (Key pill over made meta), Other keys card and End button grow; no clipping; reset to 1.0. The follow-up (FlowRow name/role on one line, icon fixes) was verified at 100%; a Devices 200% re-capture after the follow-up was not repeated. |
| Sign out | `signed-out` | Settings → Sign out row → signed-out block (`You’re signed out`, address, `No workspace data is shown while signed out.`, `Back to demo`); saved sign-in cleared (prefs empty). |
| Final | `final-fixture-today`, `logcat-r18.txt` | Back to demo → fixture Today on the final APK; logcat 0 `FATAL EXCEPTION`/`AndroidRuntime` (197 lines on the final pid; whole buffer also 0). |

## Builds / tests / gates

- **JVM 128/128** (24 classes, 0 failures/errors) and **instrumented 4/4** `FactkeepUiTest` on the final build.
- **APKs:** debug **28,445,573 B** `3899bf0ee1616731a3083f4dfcbf0caa099eb3c725625c1d6713997d96889cc8` (walked; installed hash matched); R8 release **17,100,692 B** `d55e70e12e76a301a25f7b441eac142b59bdfef9b01c4841fec125a97a7deff6` (built only).
- `spec-gates.mjs`: **PASS (238/238 anchors; 244/244 evidence)**, `smoke.sh`: **PASS (20/0/4/1)**, `mvp-gates.mjs`: **PASS (20 pass)**, `cargo xtask check`: **14/14**.

## Not run / not covered

- TalkBack speech and focus order (not installed; roles/labels/merged rows/live regions checked in UI XML only); contrast of rendered pixels.
- Dark mode for every screen: captures cover Today, Devices and Settings only (Inbox, Review, Page, Capture and the live extras use the same tokens/cards but were not individually captured in dark).
- 200% for every screen: captures cover Today and Devices (captured on the first round-18 build; the follow-up FlowRow/icon changes were verified at 100%, so a Devices 200% re-capture after the follow-up was not repeated); other screens keep their earlier round 200% evidence and share the new components.
- Live extras (Search, Journal, Graph, Members, Trust, Tasks, Task, Edit) were exercised through JVM tests and the shared components; only Search/Settings/Devices paths were opened on the emulator in this round (no per-screen light/dark captures of Journal/Graph/Members/Trust/Tasks/Task/Edit).
- Swift parity renders are mvp-swift's deliverable; this evidence compares against the addendum and the before renders, not a side-by-side after comparison (the follow-up did adopt Swift's summary dedupe, one Comments card with the Add a comment row, the Live workspace → Activity → Live session order, the live workspace note row and one-line Devices names).
- Devices/UI polish on the R8 release APK; physical device; HTTPS/TLS; iOS; performance; human design/UX acceptance (**PENDING**).
