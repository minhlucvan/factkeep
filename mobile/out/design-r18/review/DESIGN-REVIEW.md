# Round 18 independent design review — Swift + Android after renders

**Reviewer:** mvp-ux (design owner, independent of the round-18 implementers). **Date:** 31 Dec 2026, evening. **Task:** task-62. **Scope:** review only — no code edits. **Addendum:** `mobile/design/polish-r18.md` (wins where more specific than `mobile/design/mvp.md`).

**Verdict up front:** a large, real improvement over round 17 — this is no longer a wireframe. Settings, Devices, Review, (live) Page, Capture and Android Today/Inbox now read as a composed, calm product. **Swift Today and Inbox do not yet read finished**: their cards are 18 pt too narrow on the right (asymmetric), the waiting rows are visibly more cramped than Android’s, and the section count chip is not trailing. Fix the P1s below (three Swift layout/row fixes, one Android Settings order fix, one Android note-row check) and this crosses the line.

## Evidence inspected

- **Before:** `mobile/out/design-r18/before/swift/` (today/inbox/review/page/page-threads/capture/settings/devices, light+dark), `mobile/out/design-r18/before/android/` (fixture-today, fixture-settings, live-today, live-devices, live-settings, signed-out).
- **After Swift:** `mobile/out/design-r18/swift/` (28 PNGs, 780×1688, fixture-* and live-*). Inspected light: fixture-today, live-today, fixture-inbox, fixture-page, live-page, live-review, live-settings, fixture-settings, live-devices; earlier round-18 set: live-today, live-devices, live-review, live-page, live-settings, fixture-today, fixture-settings, fixture-inbox, fixture-page. Dark after and Capture/Page-threads were not individually eyeballed (render files exist).
- **After Android:** `mobile/out/android/r18-design/` (1080×2400, 360 dp). Inspected: fixture-today, live-today-tools, fixture-inbox, live-devices, live-settings, font200-today, dark-today; before live-devices. Not individually eyeballed: dark-devices/dark-settings, font200-devices, signed-out, fixture-settings, live-page/review/today-bottom, live-settings-session (files exist).
- **Docs:** `polish-r18.md`, `mobile/out/design-r18/swift/NOTES.md`, `mobile/out/android/r18-design/R18-DESIGN.md`, round-18 README sections.
- **Measurements:** card extents from the actual PNGs (PIL, contiguous non-white run inside a card row); full table in §2.

**Not re-litigated per lead** (in-flight): top-bar title inset, Swift section count-chip trailing, Devices lock/key tiles, Android Page duplicate summary, Android “Add a comment” row, Android fixture Settings connect-form order. Of these, **Swift section count-chip trailing is still visibly present** in the inspected after renders (see M3); the Android Devices tiles now show lock/key icons correctly (fixed). Top-bar titles still sit at ~12 pt while cards/section headings sit at 18 pt in the inspected Swift Today/Settings/Devices renders — verify the in-flight inset fix before sign-off.

---

## 1. Must-fix (P1) — concrete, expected change

### M1. Swift Today / Settings / fixture-Page cards are 18 pt short on the right; cards are asymmetric across screens

**Where:** Swift after `fixture-today-light`, `live-today-light`, `fixture-settings-light`, `live-settings-light`, `fixture-page-light`. **Compare:** `fixture-inbox-light`, `fixture-review-light`, `fixture-capture-light`, `live-devices-light`, `live-page-light` are correct.

**Measured (card right edge, 780 px @2× → pt):**

| Screen | Card right edge | Right margin |
| --- | --- | --- |
| Swift Today (fixture + live) | **354.5 pt** | **35.5 pt** (should be 18) |
| Swift Settings (fixture + live) | **354.5 pt** | **35.5 pt** |
| Swift fixture Page (property card) | **354.5 pt** | **35.5 pt** |
| Swift Inbox / Review / Capture / Devices / live Page | 371.5 pt | 18.5 pt (correct) |
| Android all after screens | 344 dp of 360 dp | 16 dp (symmetric) |

**Effect:** the left margin is 18 pt and the right is 35.5 pt on five Swift screens; cards jump 17 pt horizontally when moving between Inbox and Today, and every row on Today loses 17 pt of text width for no reason. This is the main cause of the cramped Swift waiting rows below, and it makes Today look unfinished next to Inbox.

**Expected change:** all Swift cards end at 18 pt from the trailing edge (372 pt on the 390 canvas), same as Inbox/Devices/Review. Remove the extra trailing inset on the ScrollView content or card container for Today, Settings and fixture Page (live Page is already correct — compare the two Page paths). Add a static layout check for symmetric 18 pt/18 pt card insets.

### M2. Swift waiting rows are cramped vs Android: the title is constrained by the trailing “Waits” chip + chevron

**Where:** Swift `fixture-today-light`, `fixture-inbox-light`; Android `fixture-inbox.png`, `fixture-today.png`.

- Swift Inbox: “Say what is sown in March” wraps to **2 lines**; Android keeps it on **1 line**. Swift Inbox: “by reporter · 41 min ago” wraps to **2 lines** (“by reporter · 41” / “min ago”); Android keeps it on **1 line**. Swift Today also wraps “by reporter · just now” to 2 lines for the Chioggia row, while Swift Inbox fits the same meta on one line (because the Inbox card is wider — M1).
- Android lets the row title use the full row width and aligns the status chip + chevron with the summary/meta band; Swift puts chip + chevron in an HStack that narrows the whole text column (title included), so long titles wrap earlier and the chip floats beside the summary rather than the title.
- The trailing “Waits” chip is also redundant on the waiting lists: the section heading is already “Waiting for you” / Inbox, and every row is a wait. It costs the title ~60 pt in an already narrow column.

**Expected change:** one row anatomy on both shells. Either (a) let the title span the full row width and keep the trailing status chip + 14 pt chevron right-aligned to the summary/meta band (Android), or (b) on waiting lists drop the per-row “Waits” chip and keep only the chevron, leaving the chip for contexts without a “Waiting” heading. With M1 fixed, verify at 390 pt that the fixture titles and `by X · when` metas fit on one line in both Swift Today and Inbox (matching Android). The tall Choggia row is allowed to be tall because of its summary; the title/meta should not wrap because of chrome.

### M3. Swift section count chip is not trailing (still present in the inspected renders)

**Where:** `mobile/out/design-r18/swift/fixture-today-light.png`, `live-today-light.png` (“Waiting for you **5**” / “Waiting for you **1**”). Android `live-today-tools.png` / `fixture-today.png` places the count chip at the trailing edge of the header (right edge of the card).

Addendum §1: “Section header … optional trailing slot: count chip”. Swift NOTES claims “trailing count chip” but the render shows it immediately after the title. Lead listed this as in flight; it had not landed in the inspected after renders (or the render is stale). **Expected change:** verify the in-flight fix; the count chip’s right edge must align with the card’s right edge on Swift Today (and any other count headers), matching Android. If the fix is already in source, re-render and re-check — do not accept until the after PNG shows it.

### M4. Android Settings live section order disagrees with the addendum and Swift

**Where:** Android `live-settings.png` shows **Live workspace → Live session → Activity**; Swift `live-settings-light.png` shows **Live workspace → Activity → Live session**; addendum §4 specifies Live workspace → Activity → Live session → Appearance → Reset demo. The Activity card is pushed almost entirely below the fold on Android because Live session (4 rows) comes before it.

**Expected change:** reorder Android live Settings to match Swift and the addendum (Live workspace, Activity, Live session, then Appearance/Reset), or, if the Android order is a deliberate platform choice, record it in the addendum and in both READMEs. Parity of section order was an explicit round-18 goal.

### M5. Android Live workspace card is missing the note row Swift shows

**Where:** Swift `live-settings-light.png` ends the Live workspace card with the info row “Live server · real workspace data”; Android `live-settings.png` ends the card at “Last sync”. Addendum §4 lists the note row inside the Live workspace card. The string “Live server · real workspace data” is also the live truth footnote on Today; one shell showing it in Settings and the other not is a visible parity/content gap.

**Expected change:** add the note row to Android’s Live workspace card (icon + `demo.note`/live note, 13.5 soft, hairline above), or confirm it appears elsewhere in Android live Settings and move/annotate it so both shells read the same. Check the string is not lost.

---

## 2. Should-fix / nice-to-have (P2)

1. **Devices row typography parity (Swift vs Android).** Swift: “Ana [This device] manage” on one line and “writer work” on one line (2-line Other keys card). Android: role “manage” / “work” sits on its own line under the name (3-line Other keys card). Both are readable; pick one order for both shells — Android’s “name on one line, role under it” reads more calmly with long names; align. (Android keeps a Reload icon in the Devices top bar, allowed by addendum §5; Swift has none — accepted, not a defect.)
2. **“Ended” key and “No other keys.” states are not in any after render.** Both addenda specify them (ended → grey “Ended” chip, no button, soft name/meta; no other keys → quiet card). Add one Swift and one Android capture each, plus an empty Inbox after capture (only non-empty Inbox is in the after set). Evidence gap, not a proven defect.
3. **Swift has no 200% font evidence; Android covers Today (and Devices).** Android `font200-today.png` wraps cleanly with no clipping (title/summary/meta wrap, chips grow, tab labels fit) — good. Swift cannot be checked for the addendum §6 200% bar from this set, and fixed-size fonts remain known debt; do not claim 200% on Swift. Capture Swift 200% (or a Dynamic Type approximation) or state it as NOT RUN.
4. **Dark evidence is partial.** Android `dark-today.png` reads well (cards, chips, selected pill, tab bar, no inverted surfaces). Swift dark after renders exist but were not individually inspected in this pass; dark Devices/Settings on Android were not inspected. Spot-check Swift Today/Settings/Devices dark before sign-off.
5. **Swift live Today footnote is below the fold.** `live-today-light.png` at 390×844 does not show “Live server · real workspace data” (the Android set has a separate `live-today-bottom.png` to show it). It is probably present under the last card; confirm with a scrolled capture or accept that it needs a scroll. Minor.
6. **Tools pill clipping.** Both shells show the next pill cut mid-word at the right edge (Swift “Membe…”, Android tools strip scrolled). The addendum intends a peek; consider a subtle trailing fade/inset so the cut label reads as “scroll for more” rather than truncation. Do not change the pill anatomy otherwise — order Search, Journal, Graph, Members, Trust and the 44 pt targets match.
7. **Android side inset is 16 dp, Swift 18 pt** (measured: Android card left/right ≈ 16 dp on 360 dp; addendum and Swift say 18). Two dp; harmless but it is part of why Android text columns look slightly wider. Align to 18 or record the platform choice.
8. **Leading icon tile is vertically centred in tall rows on both shells**; with a long summary it floats beside the summary/meta rather than the title. It looks fine on short rows; top-aligning the tile would anchor it to the title on the Chioggia row. Nice-to-have, both shells together.
9. **Swift live Settings / Disconnect row parity could not be checked from the 844 viewport** (Live session rows below the fold; Android shows Reload, Devices & keys, Sign out, Disconnect and use demo). Capture a scrolled Swift live Settings render to confirm the same rows/order (addendum §4 calls for it).
10. **Top-bar title inset** (in-flight, still visible): inspected Swift titles start ~12 pt from the edge while cards/section headings start at 18 pt; Android title also sits slightly left of the card edge. Verify the in-flight alignment; if titles are intentionally 12 pt, record it in the addendum so both shells match.

---

## 3. What now works (so the fixes do not undo it)

- **Before → after is a real transformation.** Swift Settings/Devices/Today went from bare canvas + full-width rows to side-fill cards with 1 px line borders, radius 16, inset hairlines and a calm rhythm; Android Devices went from raw `Key …` text and full-width outline buttons to teal/grey tiles, monospaced key pills, a small red-tint End button and a quiet Sign out row. Before/after pairs are unambiguous.
- **Devices** (both shells) is now the best screen in the set: clear “This device” vs “Other keys (N)” grouping, role and key metadata legible, helper sentence readable, “Sign out on this device” as a quiet row rather than a border box, End small and quiet. Meets the addendum.
- **Review** (Swift live) is calm and complete: compact header, property card with soft labels over 15.5 ink values, pinned Approve/Refuse/Keep bar with clear primaries. **Live Page** reads well: compact left-aligned Edit page, body before Comments, “No comments yet.” + “Add a comment” in one card, Current chip in History.
- **Android Today live** (and `font200-today`): labelled tool pills, compact header, day pill, Waiting card + trailing count, Your day card with All tasks, Went without you card, dark theme coherent. **Android Inbox** matches Swift structurally and its rows breathe better (see M2).
- **No dead/giant outline buttons, no Live chip in top bars, no raw ids on Devices, no top-bar icon clutter** in the after set; the listed in-flight fixes for Devices icons and Android “Add a comment” are visibly landed/consistent. Palette and tokens unchanged; no raw colours crept in; card radius and border are consistent where the margins are right.

---

## 4. Verdict

**Does this now read as a finished calm product rather than a wireframe? — Mostly yes, not yet everywhere.**

- **Reads finished:** Swift Settings, Devices, Review, live Page, Capture; Android Today (light/dark/200%), Inbox, Devices, Review/Page structure; the card/surface language and the Devices rewrite are exactly the “composed calm” direction the addendum asked for.
- **Does not yet read finished:** Swift Today and Inbox — the 18 pt-short cards (M1), the cramped row title/meta wrapping (M2) and the non-trailing count chip (M3) are visible at a glance, and they are the first screen a person sees. The Android Settings live section order (M4) and the missing live note row (M5) break the “one reference, two shells” goal.
- **Bar to clear before owner sign-off:** M1–M4 fixed and re-rendered; M5 verified/added; M3 confirmed in a fresh render; then add the missing ended/no-other-keys/empty-Inbox, Swift-dark and Swift-200% evidence. No new features or copy changes are needed for this pass.
- **Not claimed here:** TalkBack/VoiceOver speech/focus, rendered-pixel contrast, device builds, iOS. Those remain NOT RUN; this review is of the after renders and the round-18 evidence only.

---

## 5. Verdict after fixes (verification pass, 19:33–19:35 renders)

**Method.** Re-opened the refreshed renders; measured every Swift light after card extent with PIL; inspected the listed files at their current mtimes. No code edits.

**Inspected files (mtime):**

- Swift 19:33 (`mobile/out/design-r18/swift/`): `fixture-today-light.png`, `fixture-inbox-light.png`, `live-devices-ended-light.png`, `fixture-inbox-empty-light.png`; full-set measurement over all 16 `*-light.png` (32 PNGs in the directory).
- Android (`mobile/out/android/r18-design/`): `live-settings.png` (19:28), `live-page.png` (19:28), `live-inbox-empty.png` (19:29), `fixture-settings.png` (19:27). Refreshed `live-today*`, `live-devices-ended`, `fixture-page` were not individually re-opened in this pass (25 PNGs / 60 files in the directory; the earlier live-today-tools render was sound and its changes were not the subject of M1–M5).

**M1–M5: all RESOLVED.**

| # | Status | Evidence after fixes |
| --- | --- | --- |
| M1 Swift card width | **Resolved** | Measured all 16 Swift light after renders: every card right edge = **371.5 pt**, right margin **18.5 pt** (was 354.5 / 35.5 on Today, Settings, fixture Page). Symmetric with left 18 pt; matches Inbox/Devices/live Page. `.scrollIndicators(.never)` removed the legacy gutter. No card-width outliers remain. |
| M2 Swift row cramping | **Resolved** | `fixture-today-light` and `fixture-inbox-light`: titles now span the full row width and the “Waits” chip + chevron sit in the summary band. “Say what is sown in March” = **1 line** (was 2); “by reporter · just now” and “by reporter · 41 min ago” = **1 line** (were wrapping). Matches Android `fixture-inbox.png` / `fixture-today.png`. Only the genuinely long Chioggia title/summary wrap. |
| M3 Swift count chip trailing | **Resolved** | `fixture-today-light`: “Waiting for you” count chip “5” now sits at the card’s trailing edge (right edge 371.5 pt), matching Android. Top-bar title also now aligns with the card edge (~18 pt) — the in-flight inset fix landed. |
| M4 Android live Settings order | **Resolved** | `live-settings.png`: **Live workspace → Activity → Live session** (Reload from server, Devices & keys, then Sign out / Disconnect / About below the fold). Matches Swift and the addendum. |
| M5 Android live note row | **Resolved** | `live-settings.png`: the Live workspace card ends with the info row **“Live server · real workspace data”**, matching Swift; “Connected” green chip remains on the Server row. |

**Also confirmed in the refreshed set:** Swift `live-devices-ended-light.png` shows the ended state as specified — grey “Ended” chip (no End button), soft name/meta, key pill, hairline, toast “Ended “writer”” above the tab bar; Swift `fixture-inbox-empty-light.png` is a quiet card with icon tile, “Nothing waits for you” and body; Android `live-page.png` has the compact Edit page, body once, Comments card with “No comments yet.” + “Add a comment”, History (1) with Current chip — matches Swift live Page; Android `fixture-settings.png` shows the connect form (Server address, Key, Connect) above the fold, with the demo note. The icon-unit-grid fix shows correct lock/key glyphs on Android Devices (earlier `live-devices.png`).

**Does Swift Today/Inbox now read finished? — Yes.** The two screens that failed the first verdict now have symmetric 372 pt cards, a trailing count chip, full-width titles and single-line metas, and the same row anatomy as Android. They sit cleanly beside Settings/Devices/Review/Page and no longer look narrower or denser than the rest of the app.

**Remaining blockers: none from this design review.** M1–M5 are closed and no new P1 appeared in the refreshed renders. Non-blocking parity nits (optional, not blockers, not re-listing resolved P2s): Android’s empty Inbox card is vertically centred with an inbox/tray icon while Swift’s sits at the top with a check icon — pick one placement/icon if exact parity matters; Android Activity has no “this session on this Mac” note (Swift does; the addendum does not require it on Android) — confirm whether to align; Android top-bar titles still sit ~12 dp from the edge vs ~16 dp cards (cosmetic).

**Verification gaps unchanged (do not claim):** Swift has no 200%/Dynamic Type after capture (fixed fonts remain debt); TalkBack/VoiceOver and rendered-pixel contrast are NOT RUN; refreshed Swift dark and Android dark/200% for every screen were not individually re-inspected in this pass; no device or iOS build. Human design sign-off remains the owner’s call.

**Final status: design review PASS after fixes, with the verification gaps above. Ready for owner sign-off.**
