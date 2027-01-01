# Round 18 design pass — “composed calm”

Addendum to [mvp.md](mvp.md) for the release-1.0 UI quality round (31 Dec 2026). It keeps the calm Factkeep palette, the screen contract, the copy and every behaviour; it adds surfaces, rhythm and finish, and holds SwiftUI and Compose to one reference. No new features, no navigation/event changes, no removed user-visible strings.

**Why.** The round-17 renders are functionally right but read as a wireframe: text on a bare canvas, top-heavy screens with a blank lower half, a cryptic icon-only tool row, a crude Devices screen with raw ids and oversized outline buttons, and shell drift in chrome.

## 1. Surfaces and rhythm (both shells)

- Screen canvas stays `bg`; side padding 18; content starts 8 below the top bar. Screen bottom padding 26.
- **Card / surface**: fill `side`, 1px `line` border, radius 16, no shadow; inner padding 14–16; 12 gap between sibling cards; 28 gap between sections; 10 gap between a section header and its card.
- **Lists are grouped into cards.** Rows inside a card are separated by a 1px `line` hairline inset 14–16 (never full-bleed); the first/last row respects the card radius. No card nested inside a card.
- **Section header**: title 17.5/700 tracking −0.2 ink; optional trailing slot: count chip (13/600, `grey` tint) or one quiet link; 10 gap to the card below.
- **Row**: min height 56, 14–16 vertical padding; leading icon tile 36 radius 10; text column: title 16/600 ink, summary 14.5/400 `soft`, meta 12.5/400 `soft`; trailing: optional status chip, then a 14 pt chevron (`soft`) when tappable, 8 gap, vertically centred; chips never sit after the chevron. Tappable rows are full-row buttons with a `hover` pressed wash; static rows have no chevron.
- Nothing is dimmed below token contrast: ended/disabled content uses `soft` text, not low opacity. Dark theme gets the same structure (no inverted cards, no shadows).
- Keep every token value; no raw hex; no new colours beyond the existing tints.

## 2. Today

- Header lockup compresses: sun tile 44 radius 12; 16 gap; greeting 28/700 tracking −0.56; date 15/400 `soft` 4 below. 24 gap to the day strip.
- Day strip cells compact: 44×50, radius 12, weekday 11.5, number 15.5/600; selected cell `sel` fill + `act` number; 8 gap; scrolls horizontally. One rule on both shells.
- **Live tools**: on live-ready Today the five icon-only top-bar buttons become one horizontally scrolling row of labelled pills under the top bar, in the order **Search, Journal, Graph, Members, Trust**: 36 high, `side` fill, 1px `line`, radius 999, icon 15 + label 13.5/600 ink, 8 gap, 18 side padding, hidden scroll indicator, the next pill peeks. Accessibility labels stay “Search”, “Journal”, “Graph”, “Members”, “Trust”; events unchanged (openSearch/openJournal/openGraph/openMembers/openTrust). Fixture Today keeps no tool row. Not-ready live states hide it as before.
- Sections: **Waiting for you** (count chip in the header trailing; card with waiting rows), **Your day** (card containing the tasks or the empty copy, then the live-ready “All tasks” row with chevron and a hairline between), **Went without you** (card with news rows), then the quiet live footnote under the last card.
- Top bar: title only. **Remove the top-bar “Live” chip** everywhere (Android Today/Settings/Devices and any other screen that shows one). Live status stays in Settings' Connected chip, Today's “Live server · real workspace data” footnote, and the existing connection banner when not ready.

## 3. Inbox, Review, Page, Capture

- **Inbox**: title “Inbox”, “N waiting” caption, waiting rows in one card; empty state in a quiet card. Tap targets and labels unchanged.
- **Review**: header block (kind chip + status chip + by/when meta; title 22/700; summary; paragraphs), then the property card (`side`, radius 16; label 13.5 `soft` over value 15.5/500, hairlines inset); pinned action bar: Approve primary 48 high radius 12, Refuse `red` tint 46 high radius 12, Keep for later quiet 44 high. Labels unchanged.
- **Page**: title 24/700, by/when meta; “Edit page” is a compact secondary button (44 high, 1px `line`, radius 12, icon + label, hugging content, left-aligned) instead of a full-width outline; body 16/400 24.8; **Comments** header + card (threads or “No comments yet.”) with “Add a comment” as a quiet row/button in or under the card; **History (N)** header + card of version rows (Current chip, by/when meta). All strings unchanged.
- **Capture**: form in a card; fields per §6.7; primary Save 48 high radius 12.

## 4. Settings (both shells)

- Same section order and card structure on both: **Live workspace** (rows: icon + label + value, status chip on the Server row, note row) or **Demo workspace**, **Activity** card (2-column stat grid), then live-only **Live session** card with **Reload from server**, **Devices & keys**, **Sign out** rows (and the demo-only paths), then **Appearance** and the demo **Reset demo** as cards/rows.
- Android only: remove the two full-width buttons and make “Reload from server” and “Disconnect and use demo” rows in the Live session / Live workspace card, exactly like Swift's row pattern (icon + title + subline + chevron, pressed wash). Keep the strings “Reload from server”, “Disconnect and use demo”, “Devices & keys”, “Sign out”, “Activity”. Unify the live heading to “Live workspace” and the session heading to “Live session” (keep `LiveSections` and the anchor strings in source).
- Top bar: title only (remove Android's “Live” chip). “Connected” chip stays in the Server row. Keep the current actions (`onReload`, `onDisconnect`, sign-out confirm, appearance, reset) and hints.

## 5. Devices & keys (both shells)

- Top bar: Back + “Devices” (Android may keep its Reload icon button); no top-bar Live chip.
- Quiet caption “N keys” (13.5 `soft`) above the first section.
- **This device card**: leading tile 40 radius 12 in `teal` with a lock icon; name 17/600; “This device” chip (`sel` tint, ink); role 13.5 `soft`; a monospaced “Key be0ec804” pill (monospace 12.5, `grey` tint, radius 6, 2×6 padding, ink) + “made just now” meta 12.5 `soft`; the existing helper sentence at 13.5/400 `soft`, 20 line height, with a small lock/info icon; hairline; a full-width quiet row button: sign-out icon + **Sign out on this device** (15/600 ink) + chevron, 46 high, pressed `hover` — not a border box. Confirm dialog unchanged.
- **Other keys (N)** section; each key is its own card: tile 36 (`grey`, key/lock icon), name 16/600, role 13.5, monospaced “Key …” pill + “made … · ended …” meta 12.5, trailing: active → **End** small danger button (`red` tint fill, ink, 36–38 high, radius 10, 13.5/600, 44 min touch target) with the existing a11y label/hint; ended → “Ended” chip (`grey` tint), no button, name/meta `soft`. “No other keys.” in a quiet card. Toast unchanged.
- Keep every existing string: “N keys”, “This device”, “Other keys (N)”, “No other keys.”, “Sign out on this device”, “End”, “Ended”, “Key …”, “made …”, “ended …”, the helper sentence, headings. Keep the row accessibility labels and hints.

## 6. Parity and accessibility

- One order and one visual for Today tools, section headers, rows, chips, buttons and card radii on Swift and Android; compare the after renders side by side.
- Keep every existing accessibility label, trait and hint; new controls get text labels. On Android the **End** action exposes a per-key label (“End {name}'s key”) and Button role — not just the text “End”; row accessibility labels stay merged.
- Dynamic type / font scale 200% must not clip: rows wrap, chips grow. Dark mode uses the same structure.

## 7. Verification

- **Swift**: rebuild; `--smoke` 12/12, `--gui-smoke`, `--snapshot` (fixture 26), fresh-lab live snapshot (24 scenarios = 48 PNGs) into `mobile/out/mvp-live-shots`, live smokes on fresh labs; copy after renders to `mobile/out/design-r18/swift/`; do NOT re-record the baseline (lead does).
- **Android**: rebuild debug + R8 APKs; JVM + instrumented UI tests; fresh-lab emulator walk (fixture Today/Inbox/Review/Page/Capture/Settings; live Today/Inbox/Review/Page/Settings/Devices; dark theme; 200% font; signed-out) with PNG+UI XML into `mobile/out/android/r18-design/`; 0 FATAL.
- Do NOT edit: `mobile/core`, `mobile/live`, `mobile/uniffi`, the other shell, `mobile/harness`, specs, baseline, root docs. Lead owns spec anchors, baseline and docs.
- Report: files changed, any string/accessibility label removed or renamed (should be none), new labels, build sizes, test/smoke counts, evidence paths, not covered.

**Acceptance**: fresh renders of Today/Inbox/Review/Page/Settings/Devices in light and dark on both shells show cards and clear hierarchy, no giant outline buttons, no top-bar icon clutter or Live chip, a readable Devices screen, and Swift/Android parity.