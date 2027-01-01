# Factkeep Mobile MVP — UX and design contract

**Status:** MVP design contract, fixture-backed host-native demo. **Not a shipped app.** Live server transport, iOS build and Android build are **NOT RUN / NOT BUILT** in this run. Human design review is **PENDING**; this file is the contract the host app and the static gates are reviewed against, not a record that they pass.

| Item | Value |
| --- | --- |
| Owner | `mobile/design/` (design contract and review only; no app code) |
| Scope | SwiftUI host MVP screens Today, Inbox, Review, Page, Capture, Settings + generated Compose source |
| Inputs | `mobile/mvp/CONTRACT.md`, `mobile/mvp/fixture.json`, `mobile/core/src/app.rs`, `mobile/spec/today.json`, `mobile/reference/today/`, `web/design/app.css`, `web/design/theme.ts`, `docs/research/mobile/plan.md` §2–§4 |
| Companion | [`mvp-review.md`](mvp-review.md) — findings against the actual `mobile/swift/Mvp/` host |
| Design system | [`system.md`](system.md) — the round-19 handbook for **how to use** the theme in [`tokens.json`](tokens.json) (the single source of values), the building-block catalogue, screen recipes and the 1.0 block map. For token values and enums, `tokens.json` and `system.md` win over the illustrative numbers in this file. |

**What this document is.** The single UX/visual contract for the MVP: who it is for, how the six screens fit together, the token values (light and dark), components and their states, motion, accessibility, copy, non-happy states, and the checklist the MVP is judged by. **Round 19:** the theme values now live in [`tokens.json`](tokens.json) and their usage (palette, 32 type roles, spacing, radius, sizes, motion, platform metrics, block catalogue, 1.0 block map) is the handbook [`system.md`](system.md); §5 of this file remains the design rationale and the earlier value tables are illustrative where they differ from `tokens.json`. Where the contract and the design disagree, the contract (`mobile/mvp/CONTRACT.md`) and the Rust core (`mobile/core/src/app.rs`) win for state and events; this file wins for presentation, interaction and copy.

**What it is not.** Not evidence that any screen passes. Passing rules are verified in [`mvp-review.md`](mvp-review.md) and the MVP gates; device-only checks (real VoiceOver/TalkBack, Dynamic Type, touch, haptics, motion, safe areas, iOS/Android builds) are **NOT RUN** here and are listed in §11.4.

---

## 1. Target user and jobs

**The person.** One member of a small team (the fixture is the invented workspace “Larkmoor Seeds”, person “Me”) who is accountable for what agents and teammates change in the team’s shared facts. They are on a phone, often between other work, for a minute or two at a time. They are not a developer, they do not read diffs or JSON, and they do not want to browse settings to find out whether something is waiting for them.

**What they are trying to get done (in priority order):**

| # | Job | Where the MVP serves it | What “done” feels like |
| --- | --- | --- | --- |
| J1 | **See what needs me now and decide it** — an agent or teammate changed something; I approve or refuse the change, or put it aside | Today → waiting rows → Review → Approve / Refuse / Keep for later; Inbox for the full queue | The queue got shorter, I know what I approved, and nothing else silently moved |
| J2 | **Read a page** — check what a fact/page currently says, who wrote it and whether it is approved | Today tasks/news → Page; Page from any page-linked row | I can read the whole page, understand its status, and get back to where I was |
| J3 | **Capture a note** — get something out of my head into a new draft note | Capture tab → Title + Note → Save page | The note is saved as a draft, I can see it, and I can go back |
| J4 | **Confirm the demo state and reset it** — know this is invented data, no server, and start over | Settings | I am not misled into thinking a server was touched |

**What they must never have to wonder:**

- “Did my tap do anything?” — every tap gives an immediate visible response (state change, pressed state, or toast).
- “What am I approving?” — the Review screen shows the whole change (body + details) before the decision; “a yes is for all of it”.
- “Can I get back?” — every pushed screen has Back; the tab bar is always one tap away.
- “Is this real data / a real server?” — the demo status is stated in Settings, and the app never implies a server was contacted.

**Non-jobs for this MVP** (do not add controls for them): search, editing an existing page, commenting, task creation, agent admin, trust/admin, notifications, offline, themes, accounts/sign-out of a real session, deep links. Each would need an event in the core; none exists.

---

## 2. Experience principles

1. **Calm, readable, unhurried.** White canvas, ink text, one accent colour, generous line height. No badges shouting, no streaks, no urgency colour except where something genuinely waits. Factkeep is a record, not a feed.
2. **Decisions are explicit and legible.** The review screen is the moment of truth: the whole change is on screen, the three actions are named, and the consequential ones are not hidden behind a gesture or a swipe.
3. **One tap to the queue, one tap to read.** Waiting count is visible in the tab bar and Inbox; rows are full-width tap targets; every screen has an obvious exit.
4. **Show, don’t claim.** Loading spinners, offline banners or “synced” ticks are forbidden in the MVP because there is no transport. Demo truth lives in Settings and in the fixture’s `demo.note`.
5. **The view draws; the core decides.** Fact-derived text, counts, selection, ordering, empty/validation outcomes come from `AppState`/events. A view must not branch on domain rules or hard-code fact copy (static UI labels in §9 are the exception).
6. **Native first.** System font, platform tab bar pattern, 44 pt targets, system haptics (future), reduced-motion support, platform back. Pixel-identity with the web is not the goal; the Factkeep look is.

---

## 3. Information architecture and navigation

### 3.1 Map

```text
Tab bar (persistent, 4 items)
+-- Today     root  screen "today"     greeting, date, day strip, waiting, tasks, news
+-- Inbox     root  screen "inbox"     full waiting queue + count
+-- Capture   root  screen "capture"   new note form
+-- Settings  root  screen "settings"  demo, stats, reset, sign-out info

Pushed over the current tab (tab stays selected; Back returns to that tab root):
+-- Review    screen "item"   opened by openItem from Today waiting or Inbox
+-- Page      screen "page"   opened by openPage from task / news / saved note
```

- **Screens:** `today`, `inbox`, `capture`, `settings`, `item` (Review), `page` (Page). These are exactly the `screen` values in `AppState`.
- **Tabs:** `today`, `inbox`, `capture`, `settings` only. Review and Page are pushed screens, **not** tabs; there is no tab bar item for them.
- **No third level.** There is no hierarchy deeper than root → Review/Page. Opening one detail from another replaces the detail; Back still goes to the tab root.
- **No forward stack, no browser history.** The web topbar’s Forward button has no event in the MVP core and must not appear. Only Back exists, on Review and Page.

### 3.2 Navigation rules (derived from `app.rs`; must match the UI)

| From | Event / user action | Result (screen, tab) | UI consequence |
| --- | --- | --- | --- |
| any | `tab` Today / Inbox / Capture / Settings | tab root; item/page cleared; toast cleared | Tab switches to that tab root. Leaving a detail by tab is allowed and loses only the read view, never an unsubmitted decision. |
| Today waiting row / Inbox row | `openItem(id)` | `item`, tab unchanged | Review pushes over the current tab. Back returns to that tab root. |
| Today task row / news row with `pageId` | `openPage(id)` | `page`, tab unchanged | Page pushes over the current tab. Back returns to that tab root. |
| Page reached from a saved note | (after `savePage`) | `page`, tab **today** | Back returns to Today. Capture form is reset. |
| Review: Approve | `approve(id)` | current tab root; item removed; news prepended; `savedStory.approved + 1`; ok toast | Returns to root (Today if opened there, Inbox if opened there), toast shows, counts/badge update. |
| Review: Refuse | `refuse(id)` | current tab root; item removed; news prepended; `savedStory.refused + 1`; warn toast | Same; UI asks once before dispatching (see §4.5). |
| Review: Keep for later | `later(id)` | current tab root; item moved to end of waiting; info toast “Kept for later” | Root list shows the item last. |
| Review / Page: Back | `back` | current tab root; item/page cleared; toast cleared | Pops the detail. |
| Capture: Save page | `savePage(title, body)` | `page`, tab today; note + news added; ok toast | Opens the new Page; Back returns to Today. |
| Capture: Save with empty/blank title | `savePage` rejected in core | stays on Capture; warn toast “A page needs a title.”; `added` unchanged | The Save control is disabled for blank titles, so this path is a safety net; if reached, the warn toast is shown. |
| Settings: Reset demo | `reset` | `today` / tab today; fixture restored; toast none | Returns to Today with the fixture state; stats back to zero counts. |
| Settings: Sign out | `signOut` | stays on Settings; info toast “Demo mode only: no server session to sign out of.” | No navigation; no fake sign-out. |
| any | `clearToast` | state unchanged; toast cleared | Toast is dismissed after its timer or on tap. |

**Back rules.** Back appears only on Review and Page, as the leading icon button labelled **“Back”**. Tapping it dispatches `back`. On the macOS host, **Escape** also dispatches `back` when a detail is open (keyboard convenience; not a substitute for the button). On Android devices, system back follows the same rule; on iOS devices, edge swipe is the future interactive back (§7.3). The tab bar remains visible on Review and Page; tapping a tab switches to that tab root, which is also a way out of the detail.

**Scroll position.** Opening a detail starts at the top. Returning to a root keeps at least the list position the user left (P1); at minimum, returning to the root must not show a stale detail (`item`/`page` null) or an old toast.

### 3.3 Deep links (future; NOT in the MVP)

No URL scheme, universal link, app link, intent filter or state restoration is implemented in this run. The future mapping is fixed now so the router can be added without changing screens. A link is **data**: it may carry a screen/tab and an id only, is matched against current state, never loads a URL or bypasses the session, and an unknown/expired id falls back to the tab root with an info toast.

| Future link | Target (tab, screen) | Event path | Fallback |
| --- | --- | --- | --- |
| `factkeep://today` | today, `today` | `{"type":"tab","tab":"today"}` | — |
| `factkeep://inbox` | inbox, `inbox` | `{"type":"tab","tab":"inbox"}` | — |
| `factkeep://inbox/<itemId>` | inbox, `item` | `tab inbox` then `openItem(id)` | If the id is not waiting: inbox root + info toast “That item is no longer waiting.” |
| `factkeep://page/<pageId>` | today, `page` | `tab today` then `openPage(id)` | If the id is not found: today root + info toast “That page isn’t here.” |
| `factkeep://capture` (optional `?title=`) | capture, `capture` | `tab capture`; prefill title only as text, never as fact copy | — |
| `factkeep://settings` | settings, `settings` | `{"type":"tab","tab":"settings"}` | — |

Deep-link arrival must land on the same state a manual walk reaches; push notifications (future, Phase 3) use the same links and carry no content. Not part of the MVP gates.

---

## 4. Screen contracts

All screens are 390 × 844 logical points at 2× on the reference host; on device, add real safe-area insets (top status area, bottom home indicator/gesture bar). The macOS host has no safe areas, status bar or home indicator — its window is the phone canvas. Content scrolls under a fixed topbar; Review’s action bar and Capture’s Save bar stay pinned above the tab bar/keyboard.

**Common frame.** Topbar (46 pt content + top inset) → scrollable content with 18 pt side padding and 24 pt section rhythm → bottom tab bar (49 pt content + bottom inset; 56 pt on host). Pushed screens: back at leading, title centred-or-leading, same 18 pt content padding.

### 4.1 Today (tab root)

**Purpose:** the one screen that answers “what needs me, what is my day, what happened without me”. Fixture has data; the empty state is the captured reference in `mobile/spec/today.json`.

**Layout, top to bottom**

1. Topbar: title “Today” (no back). No forward/menu icons unless wired to an event (none exists → omit).
2. Hero: 64 pt rounded 14 tile, yellow tint, sun icon (decorative, hidden from accessibility). Keep this Factkeep signature from the reference.
3. Greeting (h1): `greeting` from state, 28/700, tracking −0.56, line 32. Dynamic Type may wrap to 2 lines.
4. Date: `dateLabel`, 16/400, soft, line 24.8.
5. Day strip: `days[]` in a horizontal row (scrolls horizontally if it cannot fit or text scales). Each day is a 44 × 44+ target showing `weekday` (12.5) above `day` number (16/500). Selected: `grey` fill (the captured reference samples #edebe8), radius 10, number in `act`; unselected: transparent. Do not use the blue `sel` fill for the day cell (see §6.6 and the review). Accessibility label is the full `label` (“Thursday 31 December”) + “selected” when selected; tapping dispatches `selectDay(index)`. Selection only changes the selected day in the MVP (no filtered loading); do not fake data filtering.
6. **Waiting:** if `waiting` is non-empty: heading “Waiting for you” (19/700) with the count in a quiet chip (“5”), then one row per item in `waiting` (§6.3): icon tile, title, summary, “by {by} · {when}”, status chip “Waits” (yellow). Tapping dispatches `openItem(id)`. If empty: heading “Nothing waits for you”, body “Your agents ask when they need you.” (exact captured empty-state copy; no fabricated illustration or button). Today shows the full `waiting` list as delivered by state; do not slice it in the view.
7. **Your day:** heading “Your day”. If `tasks` non-empty: rows with icon, `title`, `detail`, `when`; a row with `pageId` is a button that dispatches `openPage(pageId)`; a row without `pageId` is static text (no dead tap). If empty: “Nothing planned for this week.” There is **no “New task” button** in the MVP (no event).
8. **Went without you:** heading “Went without you”. If `news` non-empty: rows with icon, `title`, `summary`, `when`; a row with `pageId` opens the page. If empty: “Nothing new.” There is **no “Everything” link** in the MVP (no event/route).
9. Bottom: tab bar; content clears above it (bottom padding ≥ 24).

**Data-state copy:** “Waiting for you” is the non-empty heading; the empty heading and body come from the reference spec. “Your day”, “Went without you”, “Nothing planned for this week.”, “Nothing new.”, “Your agents ask when they need you.” are the static section copy. All fact-derived strings (`waiting[].*`, `tasks[].*`, `news[].*`, `greeting`, `dateLabel`, `days[]`) render from `AppState` unchanged, including quotes and punctuation, sanitised by the core.

**States:** data (fixture, 5 waiting / 3 tasks / 4 news), empty (spec reference: no waiting, no tasks, no news), day selected/unselected, toast visible/absent, light/dark, large text. Loading/error/offline/session-expired are not in the MVP (see §10).

### 4.2 Inbox (tab root)

**Purpose:** the full queue of what waits for a decision.

- Topbar: title “Inbox”.
- Header: heading “Inbox” (h1, 28/700) or topbar title + count line “5 waiting” (soft). Count comes from `waitingCount`/`waiting.length`; the count label is “{n} waiting” (accepted for 1 as “1 waiting”; do not invent “item(s)”).
- List: the same waiting row component as Today (icon, kind chip, title, summary, by · when, “Waits” chip), full-width, tap → `openItem(id)`.
- Empty (0 waiting): “Nothing waits for you” (heading) + “Your agents ask when they need you.” (body), centred in the content area with generous top space; the tab bar is the way back. No dead button.
- States: data, empty, light/dark, large text. The badge on the Inbox tab shows the same count and hides at 0.

### 4.3 Review (pushed, `screen: "item"`)

**Purpose:** the decision surface. “A yes is for all of it.” Nothing is decided until the user taps an action here.

- Topbar: **Back** (leading, label “Back”), title “Review”.
- Scroll content:
  1. Kind chip from `item.kind` + icon tile from `item.icon`; status chip “Waits” (yellow) with `item.when` and `item.by` meta line: “by {by} · {when}”.
  2. Title: `item.title` (h1, 22–24/700, wraps; never truncate).
  3. Summary: `item.summary` (16/400, soft, or ink with muted emphasis — keep readable on bg).
  4. Body: `item.body[]` paragraphs, 16/24.8, separated by 12 pt. Both body paragraphs are shown in full; the review is not collapsed behind “more”.
  5. Details: each `item.properties[]` as a label/value row: name (13/600, soft) above value (16/400, ink). Labels such as “Why”, “Touches”, “Saw”, “Asks”, “Area”, “Changed”, “Added” are data from state; do not rename them.
- Pinned action bar above the tab bar (safe-area aware), separated by a 1 pt `line` top divider on `bg`:
  - **Approve** — primary filled button (`act` bg, `on` text, 16/600), widest, min height 48. Dispatches `approve(id)`. This is the only one-tap consequential action.
  - **Refuse** — secondary danger button (red tint bg, ink text, x icon), min height 44. Opens the confirm dialog (§4.5) and dispatches `refuse(id)` only after confirmation.
  - **Keep for later** — quiet text button (ink, min height 44). Dispatches `later(id)` immediately; the item moves to the end of waiting and a toast says “Kept for later”.
  - Layout: one row of three on 390 pt (later | refuse | approve) when text fits at default size; otherwise primary Approve full-width on top and Later/Refuse below. Keep the same order in accessibility/focus as visually (or put the primary first if the platform convention prefers it — be consistent between Swift and Compose).
- On dispatch, the core returns to the current tab root and sets the toast; Review must not show a second success screen. A double tap must not double-count: disable the action bar while a dispatch is in flight (a local guard is acceptable for this synchronous demo; real server confirmation is Phase 1).
- States: item present (all fixture items have body + properties); item already handled → core warn toast “That item was already handled.” (the screen cannot stay open on a missing item); confirm dialog open; light/dark; large text (action bar wraps, content scrolls).

### 4.4 Page (pushed, `screen: "page"`)

**Purpose:** read a page as it stands. A page is not a review: **no Approve/Refuse/Later buttons on Page**, even for a draft or a recently-approved page.

- Topbar: **Back** (label “Back”), title “Page”.
- Scroll content:
  1. Kind chip (`page.kind`: Variety / Note / Report) + approval chip. `approved` beginning “Approved” → green “Approved” chip with the full approval line as secondary text (“Approved by Ana, just now”); `approved` == “Draft” → grey “Draft” chip. Do not turn the approval string into free-form text styling that hides status.
  2. Title `page.title` (h1, 24/700, wraps) and meta “{author} · {updated}” in soft 14.
  3. Summary `page.summary` (16/400, soft/ink) where present.
  4. Lead and body: the summary/lead (when it is not identical to the first body paragraph) and `page.body[]` paragraphs (16/24.8, 12 pt gaps) come **before** the properties so the page says what it is above the fold. Do not repeat a summary that is exactly `body[0]`.
  5. Properties: `page.properties[]` after the body in a compact two-column grid (name 13/600 soft in a fixed-width leading column, value 16 ink; row gap 8; 1 pt `line` separators are decorative), or a compact label-over-value list as long as all 6 Black Krim rows do not push the lead paragraph below the fold. On narrow/large text, stack name above value rather than truncating values. Do not hide properties behind a disclosure.
  6. Comments: heading “Comments” (with count when non-empty, e.g. “Comments (1)”); each comment shows `by`, `when` and `text` (16/24.8) separated by 1 pt line; empty: “No comments yet.” (soft). There is no comment composer in the MVP (no event).
- States: approved page (Black Krim, Seed that sleeps), draft page (Spring catalogue), freshly saved Note (Draft, no properties, maybe empty comments), comments empty, long body scroll, light/dark, large text. Back returns to the tab root the page was opened from (Today for all MVP paths except a future link).

### 4.5 Confirm dialogs (MVP bar, UI-level; no core event needed)

Because the core has no undo and no reason field, the two consequential, hard-to-reverse actions ask once:

| Dialog | Title | Body | Cancel | Confirm |
| --- | --- | --- | --- | --- |
| Refuse (from Review) | “Refuse this change?” | ““{title}” will be recorded as refused. This can’t be undone in the demo.” | “Cancel” (returns focus to Refuse; no event) | “Refuse” (destructive red fill or red-tinted outline; dispatches `refuse(id)`) |
| Reset demo (from Settings) | “Reset the demo?” | “Approvals, refusals, saved notes and the selected day go back to how the fixture started.” | “Cancel” | “Reset demo” (dispatches `reset`) |

Rules: modal sheet/alert with focus trapped inside; Escape/back cancels; the dialog is labelled by its title, body is read; Cancel is the default focus and Confirm is never the default Enter target for the destructive pair (host keyboard). Approve has no confirm dialog — the Review screen is its confirmation. “Keep for later” has no dialog. If a build lacks one of these dialogs, record it in `mvp-review.md`; do not silently do nothing.

### 4.6 Capture (tab root)

**Purpose:** write a new draft note in a minute, without losing it to a stray tap.

- Topbar: title “Capture”. No back (tab root); the tab bar is the exit. If the form has unsaved text, switching tabs keeps the draft while the app is alive (shell state), and returning to Capture restores it; it does not silently clear. There is no discard confirmation requirement in the MVP, but a draft must not be lost by switching tabs (P1).
- Form (scrolls above a pinned bar):
  - Label “Title” (13/600; required by the core, no asterisk needed if the helper explains). Text field, 16 pt, `bg`, border 1 pt `soft` (not `line`; see contrast note §5.3), radius 10, min height 48, padding 12 × 14. Placeholder “What is this about?” in soft; the placeholder is never the only label. Focus: 2 pt `act` ring. Return moves focus to the Note field.
  - Label “Note”. Multiline text editor, 16/24.8, min height 160, same border/focus treatment, placeholder “Write the note. Each non-empty line becomes a paragraph.” Body is optional (matches core: empty body saves “A new note from you.”).
  - Helper under Note: “Each non-empty line becomes a paragraph. It saves as a draft and opens the page.” (Reflects core behaviour precisely: lines split into paragraphs; status Draft; opens Page.)
  - Validation: **Save page** is disabled while the trimmed title is empty. When disabled, the helper line reads “Add a title to save.” and the button stays readable (not 20% opacity) with the disabled trait. The core still validates: if `savePage` is dispatched with a blank title, the warn toast “A page needs a title.” appears and nothing is added. Do not add client-only rules (length limits, required body, rich text) the core does not enforce.
  - **Save page** — primary filled button (`act`/`on`, 16/600, min height 48) pinned above the tab bar (or topbar trailing; pick one and keep it visible when the keyboard is up). On success the core sets `screen: page`, tab today, toast “Saved “{title}””; the form fields clear so returning to Capture starts fresh. On failure the form keeps its text.
- Keyboard/IME: keyboard avoidance with the Save bar above the keyboard; title field uses the default capitalised sentence keyboard; no autofocus on arriving at the tab (let the user choose); no auto-save. Host: Tab moves focus, Cmd+Return may save (P2).
- States: empty form (Save disabled, helper), title only, title + body, whitespace-only title (disabled), saved → Page + ok toast, save failure → warn toast, light/dark, large text, keyboard up (device NOT RUN).

### 4.7 Settings (tab root)

**Purpose:** tell the truth about the demo, show what happened, and let the user start over.

- Topbar: title “Settings”.
- **Demo workspace** section: rows — Workspace `demo.workspace` (“Larkmoor Seeds”), Person `demo.person` (“Me”), Server `demo.server` (“Demo fixture”) with a neutral/grey “Not connected” chip, and the note `demo.note` verbatim (“Invented data. No server connection in this MVP run.”).
- **Activity** section: counts from `stats` — Waiting, Tasks, News, Pages, Approved, Refused, Added — in a compact two-column list or stat grid (label soft 13, number ink 17/600). “Approved/Refused/Added” are demo actions, so show `savedStory.note` (“Numbers only; no facts are changed on a server in demo mode.”) with them. Counts update after every decision/reset.
- **Demo** section:
  - “Reset demo” — opens the Reset confirm dialog (§4.5); on confirm dispatches `reset`, returns to Today, counters zero, toast none. Style as a normal list row with a destructive label in red-ink or a red-tinted icon; not the primary filled style.
  - “Sign out” — dispatches `signOut`; stays on Settings and shows the core info toast “Demo mode only: no server session to sign out of.” Never navigate away or pretend a session ended. Label may carry a soft subline “Demo mode only”.
- (P2) About/version row: app name, MVP build, “Host demo — no server”.
- **Host-only affordance:** the macOS host may add an Appearance picker (System / Light / Dark) for visual review of both themes; it is a QA convenience, not a device theme feature, and the device app follows the system appearance. If present, label it as host-demo-only and keep it out of the device contract.
- States: fixture counts (5 waiting, 3 tasks, 4 news, 3 pages, 0/0/0), after decisions (counts changed), after reset (zero), confirm open, light/dark, large text.

---

## 5. Visual language and tokens

**Source of truth.** Factkeep’s palette is the approved one from `web/design/theme.ts` / `web/design/app.css`, and the Today geometry from `mobile/spec/today.json`. The MVP uses the same values so the native app reads as Factkeep. **The token home must remain one place**: today `GeneratedTheme.swift` carries only the light Today tokens from the spec. For the MVP, both native shells must read from one shared token table (this section / a spec token set), never re-declare hex values in views or in a second theme file. Moving the light+dark set into the spec/generator is the Phase 2 fix (see `mvp-review.md` if the host duplicates them).

### 5.1 Colour (light / dark)

| Token | Light | Dark | Use |
| --- | --- | --- | --- |
| `bg` | `#ffffff` | `#191919` | Screen and card surface |
| `side` | `#f8f7f5` | `#202020` | Secondary surface (sheets, stat grid, subtle panels) |
| `ink` | `#23211e` | `#e8e6e2` | Primary text, icons, toast surface |
| `soft` | `#6f6b64` | `#9d9991` | Secondary text, meta, placeholders, unselected icons |
| `line` | `#e8e6e2` | `#33322f` | Decorative separators, card outlines, dividers |
| `hover` | `#f0eeeb` | `#2a2927` | Pressed/hover row background |
| `act` | `#1f5fbf` | `#7fb0f5` | Accent: links, focus ring, selected day number, selected tab, primary button fill |
| `on` | `#ffffff` | `#0f1f36` | Text/icon on `act` fill |
| `sel` | `#dce9fb` | `#21375a` | Selection fill for list rows/future selection; **not** the Today day cell, which uses `grey` per the reference |
| `yellow` | `#faefc3` | `#4a4020` | “Waits” chip, hero tile, attention |
| `green` | `#dcefdc` | `#264232` | Approved / ok chip, success tint |
| `teal` | `#d5eeee` | `#1f4346` | Agent chip / agent-related tile |
| `red` | `#fbdfdb` | `#55302b` | Refused / danger chip, destructive-tinted button |
| `orange` | `#fbe5d0` | `#523a22` | Kept-for-later/info tint (optional; text label always present) |
| `grey` | `#edebe8` | `#373632` | Neutral chip, icon tile, neutral tint |
| `blue` | `#dbe8f8` | `#263f5e` | Info/fact tint (not required in MVP) |

Status always pairs a **text label + icon/tone** — never colour alone. Tint chips use `ink` text (contrast 8.2–13.9:1 in both themes; measured below). The accent is the only saturated fill on a screen; the primary button is the only large accent block on Review/Capture.

### 5.2 Typography

System font only: **SF Pro** on Apple, **Roboto** on Android (web’s Inter stack is an accepted mapping gap). Text styles are semantic so Dynamic Type and font scale work; numeric sizes are defaults at the default content size.

| Role | Default size / weight / line height | Tracking | Used for | Dynamic Type |
| --- | --- | --- | --- | --- |
| Greeting / screen h1 | 28 / 700 / 32 | −0.56 | Today greeting, Inbox header | scales, wraps to 2 lines, never truncates |
| Detail h1 | 24 / 700 / 30 | −0.3 | Page title | scales, wraps |
| Review h1 | 22 / 700 / 28 | −0.2 | Item title | scales, wraps |
| Section title | 19 / 700 / 29.4 | — | “Waiting for you”, “Your day”, “Went without you”, “Comments” | scales |
| Body | 16 / 400 / 24.8 | — | Paragraphs, values, row summary, inputs | scales |
| Row title | 16 / 600 / 22 | — | Waiting/task/news row titles | scales, 2 lines allowed |
| Date | 16 / 400 / 24.8 | — | Today date label | scales |
| Action / label | 14.5 / 400–600 / 22.5 | — | Quiet actions, button labels (primary 16/600) | scales |
| Meta / caption | 13.5 / 400 / 18 | — | by · when, helper, property names, stat labels | scales |
| Chip | 13 / 600 / 18 | — | Kind, status, count chips | scales; chips grow, never clip |
| Day strip | weekday 12.5 / 400 / 16.9; number 16 / 500 / 21.6 | — | Day cells | scales; strip scrolls |
| Tab label | 11 / 500 / 13 | — | Tab bar; icons 24 | scales up to a cap; labels stay visible |
| Topbar title | 17 / 600 / 22 | — | Root titles; pushed title 16/600 | scales moderately; title truncates as a last resort |

Minimum readable body text 13 pt (except tab labels at 11 pt, platform convention). Do not use all-caps, letter-spacing, or light weights for body text. Numbers in stats use tabular figures.

### 5.3 Contrast (measured against the token values)

WCAG 2.2 AA: 4.5:1 for normal text, 3:1 for large text and for meaningful non-text UI. Measured pairs:

| Pair | Light | Dark | Verdict |
| --- | --- | --- | --- |
| ink on bg | 16.06 | 14.11 | AAA |
| ink on side | 15.00 | 13.07 | AAA |
| soft on bg | 5.30 | 6.19 | AA |
| soft on side | 4.95 | 5.74 | AA |
| soft on hover | 4.58 | 5.12 | AA (just) |
| soft on sel | 4.31 | 4.21 | **fails AA** — never place soft text on `sel`; use `ink` |
| act on bg | 6.09 | 7.90 | AA |
| act on sel | 4.96 | 5.36 | AA |
| on on act (primary button) | 6.09 | 7.43 | AA |
| ink on yellow / green / teal / red / grey / orange | 13.92 / 13.32 / 13.22 / 12.75 / 13.50 / 13.17 | 8.24 / 8.83 / 8.64 / 9.14 / 9.70 / 8.48 | AAA |
| bg on ink (toast) | 16.06 | 14.11 | AAA |
| line on bg (non-text) | 1.25 | 1.37 | **below 3:1** — `line` is decorative only; never the sole boundary of an input or control |

Rules that follow directly:
- **Form fields** (Capture) use a 1 pt `soft` border (5.30 / 6.19 against bg) or a `side` fill plus `soft` border, because `line` alone is not a sufficient control boundary. The focus ring is 2 pt `act` with 2 pt offset.
- **Focus ring** is always 2 pt `act`, visible in both themes, never removed on buttons, rows, day cells, fields or tabs (keyboard/full-keyboard and Switch Control).
- **Selected states**: list rows use `sel` fill + `ink`/`act` content; the Today day cell uses `grey` fill per the reference; never soft-on-sel.
- **Disabled** controls keep readable label text (`soft` on bg or better, ≥ 3:1) and are marked disabled for accessibility, with a helper line saying why (title required). Do not convey disabled by opacity alone.
- **Chips** use ink on tint; never white text on a light tint.
- Dark mode keeps the same tokens (system appearance); no pure black `#000` or pure white `#fff` surfaces in dark. Increase Contrast may map `line`→`soft` and `soft`→`ink`; support is P2.

### 5.4 Spacing, layout and shape

| Token | Value | Use |
| --- | --- | --- |
| space-1 … space-8 | 4, 8, 12, 16, 18, 20, 24, 32 | 4 pt base; 18 = screen side padding (from reference); 24 = section gap |
| screen padding | 18 horizontal | all content; full-bleed rows may extend the touch area to the edge |
| topbar | 46 content height, 12 horizontal padding, 44 × 44 min hit targets, leading/trailing 4 gap | spec: 46 / 12 / button 34 visual but hit area ≥ 44 |
| tab bar | 49 content + bottom safe area (56 on host); 4 equal items; icon 24, label 11 | min hit 44 × 44 per item |
| section rhythm | heading → content 8–10; between sections 24; heading line height 29.4 | |
| list row | min height 60; vertical padding 12; horizontal 0 (full-bleed with 18 content inset) or 12 in a card; icon tile 36–40; gap 12 | full row is one button |
| card | padding 14–16; border 1 pt `line`; radius 12; no drop shadow | grouped content (stat grid, review details, comments) |
| radius-xs | 6 | inline quiet action, small chip |
| radius-sm | 8 | banner, toast, chip |
| radius-md | 10 | day cell, inputs, buttons |
| radius-lg | 12 | cards, icon tiles (14 for hero like reference) |
| radius-sheet | 18 top corners | dialogs/sheets |
| radius-pill | 999 | count/status pills where chosen; keep chips consistent (rectangular 6 or pill — pick one per family and use everywhere) |
| hit target | **≥ 44 × 44 pt iOS, ≥ 48 × 48 dp Android** | every interactive control, including icon buttons, day cells, tab items, chips if tappable |
| hairline | 1 pt `line` | dividers and card outlines only (decorative) |

**Cards vs rows.** Use full-width rows for the queues (Inbox/Today waiting) and for news/tasks — the row itself is the tap target. Use a card (radius 12, 1 pt line) for grouped non-tappable content: Review details, Page properties, Comments, Settings stat grid. Do not nest a button inside a tappable card; make the whole card the button if it navigates.

**Icon tiles.** 36–40 pt rounded 10–12 tile with a 20 pt stroke icon. Tints: hero/sun = yellow; agent = teal; note/pencil, page, folder, document, sprout, leaf = grey; approved news = green; refused news = red. The icon is decorative inside a labelled row (hidden from a11y); if an icon stands alone, it must be a labelled button.

### 5.5 Icons

- One stroke family, 24 × 24 viewBox, 1.6 pt stroke, round caps/joins, `currentColor` (matches web `.i`). No emoji, no filled glyphs, no mixed icon sets.
- Inventory required by the MVP: **tabs** today (sun/home), inbox, capture (plus/pencil), settings (gear/sliders); **topbar** back (chevron-left); **rows** document, pencil, sprout, leaf, page, folder, agents, check, x, clock (later/info), chevron-right; **misc** sun (hero), plus. The fixture’s `icon` strings (`document`, `pencil`, `sprout`, `leaf`, `agents`, `page`, `folder`) and core-generated `check`/`x` must resolve; unknown icon strings fall back to `page` without crashing.
- Sizes: 18 topbar, 20 row tile, 22–24 tab, 14–16 inline (action icons, chips), 30 hero. Touch target is never the icon: wrap in a ≥ 44 pt control.
- Mark every decorative icon `accessibilityHidden(true)` / `contentDescription = null`; the surrounding text/button label carries the meaning.

---

> **Round 18 polish addendum:** [polish-r18.md](polish-r18.md) — surfaces/cards, section rhythm, labelled Today tools, the Devices & keys layout and button scale. Where it is more specific than this contract, it wins for the UI; copy, events and accessibility labels do not change.

## 6. Component catalogue

Each component below lists anatomy, states, interaction and accessibility. Tokens refer to §5. Every component must exist in both SwiftUI and Compose with the same labels and state exposure.

### 6.1 Topbar

- **Anatomy:** leading slot (Back icon button on Review/Page, empty on roots), title (or nav group), trailing slot (none by default). 46 pt content + device top safe area; `bg` surface with no shadow; optional 1 pt `line` divider when content scrolls under it.
- **States:** root title; pushed with Back; pressed Back (`hover` circle wash / pressed scale 0.96); optional large-text truncation.
- **Rules:** icon-only Back is a 44 × 44 hit area with `accessibilityLabel("Back")` and button trait. On Review/Page, Back dispatches `back`; Escape on host does the same. No forward arrow, no hamburger, no “More” unless it is wired to an event (it is not in MVP). Titles use `.isHeader`/`heading()` only when the topbar is the screen’s sole title (avoid double headings with h1 — choose one: topbar title is the accessible heading OR the in-content h1 is; announce the screen name once).

### 6.2 Tab bar

- **Anatomy:** 4 equal items — Today, Inbox, Capture, Settings. Icon 24 over label 11; `bg`/`side` surface, 1 pt `line` top divider, bottom safe-area inset. Selected item: `act` icon + label (label weight 600); unselected: `soft`. The Inbox item carries a count badge (number, small `act` pill with `on` text) when `waitingCount > 0`; hidden at 0.
- **States:** selected, unselected, pressed, badge 0/1/5+, large text (labels may scale a little; icon stays).
- **Interaction:** tap dispatches `tab` with today/inbox/capture/settings. Tapping the already-selected tab returns to that tab root (core does this anyway: it clears any pushed screen). Tapping any tab from Review/Page leaves the detail without confirmation (nothing unsubmitted is lost).
- **Accessibility:** each item is a tab/button with label “Today”, “Inbox” (value “5 waiting”/hint), “Capture”, “Settings”, and selected trait when current. Badge is included in the Inbox label/value, never an unlabelled red dot. 44 × 44 minimum per item (49 pt bar).

### 6.3 List rows (waiting / Inbox / tasks / news)

- **Anatomy:** full-width button, 18 pt inset; icon tile 36–40 at leading; text column (title 16/600, summary or detail 15/400 soft, meta 13.5 soft “by {by} · {when}” or `when`); trailing status chip (“Waits”) and/or chevron-right; row min height 60; 12 pt vertical padding between rows; optional 1 pt `line` divider inset to the text column.
- **Waiting row:** title, summary, by · when, yellow “Waits” chip. Tap → Review. Inbox rows identical so the list reads the same in both places.
- **Task row:** title, detail, when; optional icon; only tappable when `pageId` exists. If no `pageId`, render as static text (no button trait, no chevron).
- **News row:** icon (tone by event: green check for “Approved by you”, red x for “Refused by you”, grey/page for others), title, summary, when; tappable when `pageId` exists. News from a refused item has no `pageId` in the MVP (items are not pages) → static row.
- **States:** default, pressed (`hover`/`sel` background wash; no swipe reveal), focus (2 pt `act` ring, 2 pt offset), disabled (n/a), long text (title wraps up to 2 lines, summary wraps, meta wraps; never truncate the title), large text.
- **Accessibility:** one button element per row; the concise label is “{title}. {by}, {when}. {status}.” (order title, who/when, status; omit empties); when the summary is short it may be appended, but the first waiting row’s summary is ~110 characters, so prefer keeping the summary as the accessibility description/hint rather than in the label. Hint “Opens review” or “Opens page”; decorative icon tile hidden. Do not make the title and summary separate focus stops. Read the row’s status so colour is not the only cue.

### 6.4 Chips

- **Anatomy:** small rounded label, 13/600, 4–6 pt vertical padding, 8–10 pt horizontal, tint background from §5.1, `ink` text; optional 12–14 pt leading icon. No shadow, no gradient.
- **Tone mapping (fixed):**
  - `yellow` — “Waits” (review pending); “Draft” (optional; grey is also acceptable if consistently used); hero sun tile shares the yellow tint but is not a chip.
  - `green` — “Approved” / success; approved news icon tile.
  - `teal` — “Agent” kind / agent-related context (matches web `.ag` teal, agent handbooks).
  - `red` — “Refused” / danger; refused news icon tile; destructive confirm.
  - `grey` — neutral kinds: “Price”, “Note”, “Page”, “Variety”, “Report”, “Draft”, counts (“5 waiting”), “Not connected”.
  - `orange`/`blue` — reserved for info/fact tints; not required in MVP.
- **Rules:** every chip has a text label; colour is never the only signal. Chips are not tappable in the MVP (no filter event). Counts shown in a chip also appear in text for a11y. Kind label mapping: `price` → “Price”, `agent` → “Agent”, `note` → “Note”, `page` → “Page”, `variety` → “Variety”, `report` → “Report”; unknown → capitalise the raw kind without inventing meaning.

### 6.5 Buttons / quiet actions

| Variant | Look | Height | Use |
| --- | --- | --- | --- |
| Primary | `act` fill, `on` text, 16/600, radius 10 | 48 (min 44) | Approve, Save page |
| Secondary danger | `red` tint fill, `ink` text, x icon, 15/600, radius 10 | 44 | Refuse (opens confirm) |
| Quiet | transparent or `hover` on press, `ink` text, 15/500, radius 8, 8 × 10 padding | 44 | Keep for later, Cancel in dialogs (Cancel may be quiet or secondary) |
| Destructive confirm | `red` tint fill with ink text (or ink fill with `bg` text if contrast holds) | 44 | Dialog “Refuse” / “Reset demo” |
| Link | `act` text, underline optional; none needed in MVP except Cancel/quiet | 44 | — |

- **States:** default, pressed (scale 0.97 + opacity 0.9 or darkened tint, 120 ms), focus (2 pt `act` ring), disabled (readable label, disabled trait, helper explains), loading (not in MVP; Phase 1 spinner in place of label while action is in flight).
- **Rules:** labels are verbs that match the outcome (Approve, Refuse, Keep for later, Save page, Reset demo, Sign out, Back, Cancel). Primary action is unique per surface: Review → Approve; Capture → Save page; dialog → Confirm. Never put two filled buttons side by side. Do not use icon-only buttons unless the icon is universally understood (Back) and labelled. Minimum 44 pt height and hit area; spacing between adjacent actions ≥ 8 pt.

### 6.6 Day strip cell

- **Anatomy:** 40.8 × 58.5 (reference) with a minimum 44 × 44 hit target (cell may keep the visual reference size while the hit area is padded to 44 wide/58 tall; if 8 cells do not fit at large text, the strip scrolls horizontally and the selected cell stays in view). weekday 12.5 soft, day number 16/500 ink; selected: `grey` fill radius 10 (sampled from the reference), number `act`, weekday ink; pressed: `hover` wash. No extra selection dot: the reference has none.
- **States:** default, pressed, selected, focus ring, large text.
- **Accessibility:** button, label = full `label` (“Thursday 31 December”) + selected state via `.isSelected`/selected trait; hint “Shows this day”. The strip is a group labelled “Days”.

### 6.7 Sheets, dialogs and forms

- **Dialog/sheet:** `bg` or `side` surface, radius 18 top corners (or platform alert), title 19/700, body 16/24.8 `ink`/`soft`, actions right-aligned or stacked full-width on narrow; Cancel is quiet/secondary and default focus; destructive confirm is red-tinted. Scrim `#000` at ~40% (light and dark) — the dialog must remain readable. Modal: focus trapped; Escape/back cancels; the title is the accessibility label and the body is read.
- **Form fields:** persistent label above the field (13/600), field 16 pt, min height 48, radius 10, 1 pt `soft` border, `bg` fill, 12 × 14 padding, placeholder `soft`; focus 2 pt `act` ring; error helper below in ink/red-tinted text with an icon plus text (never colour alone); required state explained by helper. Multiline editor min height 160, grows with content, scrolls internally only if bounded (prefer the page scroll). Keyboard avoidance; Save visible above the keyboard (device NOT RUN).

### 6.8 Toast

- **Anatomy:** compact banner `ink` background, `bg` text, radius 10, 9–12 pt vertical / 14–16 horizontal padding, optional leading status icon (check for ok, info for info, triangle-x for warn) in the same tint as text. Positioned bottom-centred above the tab bar/action bar with 12 pt side margins; never under the home indicator or over the tab bar. Max width 354; text wraps to 2 lines.
- **Behaviour:** appears on state change (`toast != null`), announced politely to screen readers (live region / announcement), auto-dismiss after 4 s (warn 5 s) via `clearToast`, and dismiss on tap/activation of its own accessible dismiss action (“Dismiss”). A new toast replaces the old one. Do not animate the toast in a way that moves layout. Do not rely on the toast as the only record of a decision: the list count and news entry already changed. On screen change to a pushed screen the core clears the toast; do not re-show it.
- **States:** ok (check), info (clock/info), warn (x/triangle), light/dark, large text (grows, wraps). Copy comes verbatim from `toast.text` (core-authored; see §9.3).

### 6.9 Empty states

- **Anatomy:** centred within the section or content area, optional small decorative icon tile (grey/yellow, hidden from a11y), heading 19/700 (or inherited section title), one-sentence body 16 soft, optional action only if a real event exists. No illustration soup, no “Get started” CTA without an event.
- **Per screen:** Today waiting/tasks/news empty copy in §4.1; Inbox empty “Nothing waits for you” + “Your agents ask when they need you.”; Page comments empty “No comments yet.”; Capture has no empty state (it is a form); Settings never empty (demo info always present).
- **Rules:** empty is not an error: use ink/soft, no red. The tab bar and other sections remain usable — never a dead end. Empty-state fact/derivation should come from the core where it exists (see §10.5 for the known gap).

### 6.10 Error / banner states

In the MVP, the only error surface is the warn toast from the core, plus a host-level blocking error if the fixture cannot initialise (`fk_app_init` returns NULL / invalid state JSON). Blocking error: full-screen `bg`, heading “The demo couldn’t start.”, body “The fixture didn’t load. Try again.”, primary button “Try again” that re-initialises from the bundled fixture, and a secondary “Copy details” only if a non-sensitive diagnostic exists (never keys/paths). No silent blank screen. Invalid events that the host somehow dispatches are ignored by the core (state unchanged) or become the core’s warn toast; the UI must never be left in an impossible screen.

---

## 7. Motion and gestures

### 7.1 Motion tokens

| Motion | Duration | Curve | What moves | Reduce Motion |
| --- | --- | --- | --- | --- |
| Press feedback (buttons, rows, day cells, tabs) | 120 ms | ease-out | scale 0.97 (or 0.98 for rows) + opacity 0.9; row wash to `hover` | replace scale/translate with opacity or no animation; pressed state still visible |
| Focus ring | 100 ms | linear | ring opacity only | unchanged |
| Push (Review/Page) | 250 ms | ease-out (spring damping 0.9 optional) | content slide from trailing 24–32 pt + fade; topbar stays | cross-fade 120 ms or cut; no slide |
| Pop (Back) | 220 ms | ease-out | reverse of push | cross-fade/cut |
| Dialog/sheet | 280 ms in / 200 ms out | spring (damping 0.86) or ease-out | sheet rises from bottom 16 pt + scrim fade; alert scales 0.96→1 + fade | fade 120 ms; no scale/slide |
| Toast in / out | 160 ms in / 200 ms out | ease-out | fade + 8 pt rise; out fade | fade or cut |
| Selected day / tab change | 150 ms | ease-out | fill/label colour and small icon scale | no icon bounce; colour/cut |
| Scroll-to-selected day | 200 ms | ease-out | horizontal scroll | instant jump |

Rules: no continuous or looping animation; no motion longer than 300 ms; no animation that delays input (actions dispatch immediately; feedback is cosmetic); motion never the only signal (state is always conveyed by text/colour/shape too). `prefers-reduced-motion` / UIAccessibility reduced motion / Animator duration scale 0 must be honoured by every transition above (the web app already disables animations under reduced motion). Never animate a layout change that would push the action bar or toast under a finger.

### 7.2 Haptics (device only; NOT RUN on the host)

- Light impact on tab change and on selecting a day (subtle).
- Success notification on Approve and on Save page (after the core confirms); warning/error notification on Refuse and on a warn toast.
- No haptic on every row press; no repeated buzz; haptics never replace visual feedback and are not played when the action is disabled. Respect system haptics settings (platform does this).

### 7.3 Gestures

- **MVP:** taps only. Every action has a visible, labelled control; no action is gesture-only.
- **Swipe-back (future, device):** interactive edge pan from the leading edge on Review/Page only, mirroring the Back button and dispatching `back` on completion (cancelled drag stays). Not on tab roots. iOS UIKit/SwiftUI interactive pop; Android predictive back. The macOS host has no swipe-back and must not fake one; not in this MVP’s gates.
- **No swipe actions on rows, no pull-to-refresh, no long-press menus, no pinch/zoom** in the MVP. Refusing by swipe would be too easy to trigger accidentally for an irreversible decision; decisions live in Review.
- **Keyboard (host and hardware keyboards):** Tab/Shift-Tab focus, Space/Return activate, Escape = Back on a detail or Cancel in a dialog, arrow keys move within the day strip, Cmd+1–4 switch tabs (optional P2), Cmd+Return saves in Capture (optional P2). A visible focus ring is mandatory.

---

## 8. Accessibility

The bar is the plan’s §2.2 accessibility row: 100% of controls labelled with role and state; 0 blocker findings in core flows; ≥ 44 pt targets (iOS) / ≥ 48 dp (Android); essential text survives 200% text size; reduced motion honoured; WCAG 2.2 AA contrast. **On this host only static source checks are possible**: no VoiceOver/TalkBack, Dynamic Type, touch, focus traversal, or real motion verification (NOT RUN; Phase 2 device audit).

### 8.1 Labels, roles and state

| Element | Label | Role / state | Notes |
| --- | --- | --- | --- |
| Icon-only Back | “Back” | button | hint “Returns to the previous screen” optional; also via Escape on host |
| Tab items | “Today”, “Inbox”, “Capture”, “Settings” | tab/button + selected | Inbox value/hint includes waiting count (“5 waiting”) |
| Day cell | full `label` (“Thursday 31 December”) | button + selected | strip group “Days” |
| Waiting/task/news row | “{title}. {meta}. {status}.” composite | button (only if it navigates) | hint “Opens review”/“Opens page”; one focus stop |
| Section headings | the heading text | heading | “Waiting for you”, “Your day”, “Went without you”, “Comments” |
| Screen titles | screen name or h1 | heading | announce once; don’t duplicate topbar + h1 |
| Review actions | “Approve”, “Refuse”, “Keep for later” | button | context is the screen; hint where useful (“Records this change as refused”) |
| Confirm dialog | title as label, body as description | modal/alert | Cancel and Confirm labelled; focus trapped |
| Capture fields | “Title”, “Note” (persistent labels) | text field / text view | placeholder is a hint, not the label; error/helper associated |
| Save page | “Save page” | button + disabled state | helper “Add a title to save.” exposed when disabled |
| Toast | “{toast.text}” | live region, polite | optional dismiss button labelled “Dismiss”; warns may be assertive |
| Chips | text label | text | not focusable; status also in row label |
| Decorative icons / hero | hidden | — | no label, no focus |

### 8.2 Dynamic Type / font scale

- Use semantic text styles (or a scaled metrics wrapper) for every text role; no fixed-height text containers. Layouts grow: rows, chips, day cells, headers and action buttons must expand or wrap, not clip. Titles/summaries wrap (2+ lines allowed); only topbar titles may truncate as a last resort. Property values and stat numbers must not truncate; in a two-column grid, stack label above value at accessibility sizes. The Review action bar stacks vertically at large sizes. Essential text survives 200% (iOS AX sizes) and Android font scale 200%: verify on device (NOT RUN); static review checks for fixed heights/line limits on text.

### 8.3 Focus, keyboard and screen reader flow

- On tab switch / push, move accessibility focus to the new screen’s heading and announce the screen name (e.g. “Review, What a kilo of Chioggia costs us, in EUR”). On Back, return focus to the row/detail trigger where possible. After Approve/Refuse/Later, focus returns to the root list with an announcement of the toast and the new count (“Approved. 4 waiting.”).
- Modal dialogs trap focus; closing returns focus to the control that opened them (Refuse / Reset demo).
- Reading order follows visual order: topbar → header (chip, title, meta) → body → details → actions; Today: topbar → hero (skipped) → greeting → date → day strip → waiting → tasks → news → tab bar. Decorative items are skipped.
- Reduce Motion: all motion tokens degrade to fade/cut; scroll jumps are instant. Reduce Transparency: no blur/material; use solid `bg`/`side` (plan for the tab bar and dialogs). Bold Text/Increase Contrast are system-handled; token choices above already meet AA.
- Language: English only in the fixture. Use leading/trailing (not left/right) in layouts so RTL can mirror later; format dates/times from state, never re-format server strings in the view (the fixture’s `dateLabel`, `when` are display strings).

### 8.4 What cannot be claimed from this machine

VoiceOver/TalkBack walks, real touch target measurement, Dynamic Type rendering, real gestures, haptics, safe areas, keyboard/IME, focus traversal, contrast of rendered anti-aliased pixels, and iOS/Android accessibility APIs are **NOT RUN** on this host. Static label/role checks and token contrast are evidence of intent only. Device audit is Phase 1/2.

---

## 9. Copy and tone

### 9.1 Voice

- **Plain, calm, specific.** Short sentences. Say what happened and what it means. “Approved “What a kilo of Chioggia costs us, in EUR”.” not “Success!”.
- **“You” and “your”.** “Your agents ask when they need you.” “Waiting for you.” “Kept for later.”
- **Factkeep words, not app words.** waiting / waits, approve (a yes), refuse, page, note, agent, draft, review. Avoid internal words in the UI: item, entity, record, object, DTO, sync, payload, server error code. “Review” is the screen name; “item” is never shown to the person.
- **Sentence case** for headings, buttons, labels, toasts. No ALL CAPS. No exclamation marks. No “Oops”, “Whoops”, “Uh oh”, “Successfully”, “Please note”, “Are you sure?” without saying what happens. No blame (“You entered…”) — say what is needed: “Add a title to save.”
- **Quotes around titles** use curly quotes as the core does: `“{title}”`. Do not add a period after a toast ending in a quote if the core does not; render `toast.text` verbatim.
- **Truthfulness.** Demo mode says so. No “synced”, “saved to server”, “offline” or fake connectivity language. No fake timestamps: `when` comes from state.
- **Action labels are verbs** and match the outcome: Approve, Refuse, Keep for later, Save page, Reset demo, Sign out, Back, Cancel, Try again. Tabs are nouns: Today, Inbox, Capture, Settings.

### 9.2 Copy owned by the view (static UI labels)

| Where | Copy |
| --- | --- |
| Tabs | Today · Inbox · Capture · Settings |
| Today | “Waiting for you” (data) / “Nothing waits for you” + “Your agents ask when they need you.” (empty) · “Your day” · “Nothing planned for this week.” · “Went without you” · “Nothing new.” |
| Inbox | “Inbox” · “{n} waiting” · empty: “Nothing waits for you” + “Your agents ask when they need you.” |
| Review | “Review” · “Back” · “Approve” · “Refuse” · “Keep for later” · confirm: “Refuse this change?” / ““{title}” will be recorded as refused. This can’t be undone in the demo.” / “Cancel” / “Refuse” |
| Page | “Page” · “Back” · “Comments” · “Comments ({n})” · “No comments yet.” · status chips “Approved” / “Draft” |
| Capture | “Capture” · “Title” · “Note” · “What is this about?” · “Write the note. Each non-empty line becomes a paragraph.” · “Each non-empty line becomes a paragraph. It saves as a draft and opens the page.” · “Add a title to save.” · “Save page” |
| Settings | “Settings” · “Demo workspace” · “Workspace” · “Person” · “Server” · “Not connected” · “Activity” · “Waiting” · “Tasks” · “News” · “Pages” · “Approved” · “Refused” · “Added” · “Demo” · “Reset demo” · “Sign out” · “Demo mode only” · confirm: “Reset the demo?” / “Approvals, refusals, saved notes and the selected day go back to how the fixture started.” / “Cancel” / “Reset demo” |
| Host error | “The demo couldn’t start.” · “The fixture didn’t load. Try again.” · “Try again” |

### 9.3 Copy owned by the core (render verbatim from state)

| Source | Exact text |
| --- | --- |
| ok toast, approve | `Approved “{title}”` |
| warn toast, refuse | `Refused “{title}”` |
| info toast, later | `Kept for later` |
| ok toast, save | `Saved “{title}”` |
| warn toast, blank title | `A page needs a title.` |
| warn toast, stale id | `That item was already handled.` |
| info toast, sign out | `Demo mode only: no server session to sign out of.` |
| Today greeting/date | `greeting`, `dateLabel` |
| Sections/empty states | Waiting/tasks/news from state; Today empty copy from the spec |
| Settings demo | `demo.workspace`, `demo.person`, `demo.server`, `demo.note`, `savedStory.note` |
| Item/page/content | every string from `waiting[]`, `item`, `pages[]`, `page`, `tasks[]`, `news[]`, `comments[]`, `properties[]` |

### 9.4 Copy not yet in the core (needs one home; see §10.5)

These are view-owned in the MVP only because `AppState` carries no field for them today. They must move to the core/state in Phase 2 so both shells and future states stay consistent: Inbox empty heading/body and “{n} waiting” singular/plural, Today non-empty headings if they should differ from the view, Capture helpers/validation copy, Refuse and Reset confirm copy, “No comments yet.”, “No properties” (if a page has none), and any loading/error/offline/session-expired copy. A view that derives “empty” itself is acceptable for this MVP only where the state array is empty; it is not a precedent. Record it in the review if the host hard-codes domain rules rather than labels.

---

## 10. Loading, empty, error, offline and session-expired states

### 10.1 What exists in this MVP

The MVP is **fixture-backed and synchronous**: `fk_app_init` loads the fixture once, `fk_app_dispatch` returns the next state, there is no network, no async, no cache, no auth session. Therefore:

- **Loading:** none. Do not show spinners, skeletons or “Loading…” for fixture data. If a future transport is added, loading is Phase 1 work and must not be simulated here.
- **Empty:** real and reachable (Inbox with 0 waiting after deciding all 5 items; Today sections empty only via a different fixture, which is the captured spec empty state; Page comments empty; Capture blank form). Empty copy is in §4/§6.9.
- **Error:** the warn toast (stale item, blank title) and the host-level “demo couldn’t start” block for an invalid fixture. Nothing else.
- **Offline:** **not applicable and must not be shown.** There is no network; an offline banner or “No connection” toast would be a lie. Do not add one. Real offline is not in v1; a read-only cache is a separate security decision (plan §3.4).
- **Session expired:** **not applicable in the MVP.** Settings states “Demo fixture / Not connected” and the demo note. There is no sign-in, no key, no session; “Sign out” is demo info only. No expired-session screen should be invented for the fixture run.

### 10.2 Screen/state matrix

| Screen | Data (fixture) | Empty | Error | Loading | Offline | Session expired |
| --- | --- | --- | --- | --- | --- | --- |
| Today | 5 waiting, 3 tasks, 4 news | spec reference: no waiting, no tasks, no news; copy §4.1 | warn toast only (stale/blank); invalid fixture → host block | n/a | n/a — do not show | n/a |
| Inbox | 5 rows + count | “Nothing waits for you” + body | n/a (stale id on a row → core warn toast, stay) | n/a | n/a | n/a |
| Review (`item`) | item detail, 3 actions | n/a (item must exist; open missing id is ignored) | stale/already handled → warn toast; action bar guards double tap | n/a | n/a | n/a |
| Page | approved or draft page; comments 0/1 | comments: “No comments yet.” | missing id ignored; page stays current | n/a | n/a | n/a |
| Capture | blank form; title only; title+body | n/a (form) | blank title → Save disabled + helper; bypass → core warn toast; save failure keeps text | n/a | n/a | n/a |
| Settings | demo info + counts | n/a (always populated) | n/a; sign-out → info toast | n/a | n/a | n/a; “Not connected” is demo status only |

### 10.3 Required behaviour for the real app (Phase 1/3; NOT in this MVP)

Specified now so the screens do not need redesign later; none of this is implemented or claimed in this run:

- **Loading:** first load of Today/Inbox/Page shows a quiet skeleton or progress indicator that preserves layout, with a screen-reader label (“Loading what waits for you”); content never jumps under the action bar. Refresh is pull-to-refresh or a topbar refresh only if the server supports it; no idle polling.
- **Writes in flight:** Approve/Refuse/Save disable the action and show a progress state in place of the label (“Approving…”), keep the item visible, and only navigate/toast after the server confirms. A failed write keeps the item/unsent text and shows an error with a retry; never optimistically remove an item on a failed request; never duplicate a write (idempotence).
- **Offline:** read-only or unavailable; a persistent top inline banner “You’re offline. Changes aren’t saved.”; writes disabled with an explanation; no queue of unreviewed approvals unless a later decision explicitly adds one. No offline cache in v1.
- **Session expired / revoked key:** a non-dismissable banner or blocking screen “Your session has ended. Sign in again to keep reviewing.” with a single sign-in action; unsent Capture text retained in memory; no silent retry loop; never show another account’s data. This is auth work (Keychain/Keystore, sign-in) and out of scope here.
- **Errors:** an error says what is wrong and what to do next (per AGENTS.md), and never includes keys, tokens or private paths. A generic failure with a retry is acceptable only when nothing more specific is known.

### 10.4 State/event coverage (the walk the MVP must allow)

1. Launch → Today (5 waiting, 3 tasks, 4 news; Thu 31 selected).
2. Today waiting row → Review → Back → Today.
3. Today waiting row → Review → Approve → Today (4 waiting; news[0] “Approved by you”; toast ok; `approved` 1).
4. Inbox tab → Review → Refuse (confirm) → Inbox (4 waiting; `refused` 1; toast warn).
5. Inbox tab → Review → Keep for later → Inbox (item last; toast info “Kept for later”).
6. Today task/news with `pageId` → Page → Back → Today.
7. Capture → blank/title-only → Save → Page (Draft, “just now”, note body paragraphs, no properties, comments empty) → Back → Today (pages 4, news 5, added 1; toast ok).
8. Settings → Reset demo (confirm) → Today (fixture restored; counts back; no toast).
9. Settings → Sign out → Settings + info toast.
10. Select another day → selected moves; no other data changes.

### 10.5 Known gap: copy and derivation in the view

The core currently derives the waiting/tasks/news arrays, counts, selection and toast text, but it does not carry explicit empty-state fields for Inbox/a page’s comments, nor Capture helper/validation state. In this MVP the shells therefore branch on “array is empty” and render the static labels listed in §9.2. That is accepted as **MVP debt, not a precedent**: it must move into `AppState`/Rust (or a single shared copy source consumed by both shells) before a second screen state is added, so Swift and Compose cannot drift and so no domain rule lives in a view. The design review records where the host does this and whether it stays within the rule (presentation labels only → no finding; domain derivation beyond `isEmpty` → finding).

---

## 11. UX bar and checklist for the MVP

**How to read this.** P0 = must hold for the MVP to be usable/honest; P1 = should hold for a credible native MVP and is reported as a finding if missing; P2 = polish/next. “Verify” says how each line can be checked in this run: **S** = static/source inspection, **H** = host build + run (manual or scripted smoke), **R** = render/screenshot review, **G** = static gate in MVP gates, **D** = device only — **NOT RUN** here. A checked box means verified in this run with the stated method; anything not verified stays open and is listed in `mvp-review.md`.

### 11.1 P0 — must hold

- [ ] **NAV-1** All six screens reachable by taps: Today, Inbox, Capture, Settings tabs; Review from a waiting row in Today and Inbox; Page from a task/news row with `pageId`; Back returns to the tab root the detail was opened from. — S, H, G
- [ ] **NAV-2** Tab bar has exactly Today, Inbox, Capture, Settings; selected state is visible and exposed; Inbox badge equals `waitingCount` and hides at 0. — S, H, G
- [ ] **NAV-3** No dead controls: no Forward, “New task”, “Everything”, edit/comment/save-fake controls, or any button without a dispatched event. Every state/event in CONTRACT.md is reachable from the UI. — S, G
- [ ] **NAV-4** Back exists on Review and Page (leading, labelled “Back”); tab bar remains available; Escape on the host also goes back. — S, H
- [ ] **REV-1** Review shows the whole item: kind, title, summary, by/when, all body paragraphs, all properties; Approve, Refuse, Keep for later are present and dispatch `approve`/`refuse`/`later`. — S, H, G
- [ ] **REV-2** Approve removes the item, prepends the news entry, increments `savedStory.approved`, returns to the current tab root and shows the core ok toast; Refuse does the same with warn; Keep for later moves the item to the end and toasts “Kept for later”. — S, H
- [ ] **REV-3** A double-tapped action cannot apply twice (buttons disabled while a dispatch is in flight); a stale id shows the core warn toast instead of crashing. — S, H
- [ ] **PAGE-1** Page shows kind, title, meta (author · updated), approval status, summary, all properties, all body paragraphs, comments (or “No comments yet.”); no approve/refuse on Page. — S, H, G
- [ ] **PAGE-2** A saved note opens as Page with Draft status, title, body paragraphs, no properties, comments empty; Back → Today. — S, H
- [ ] **CAP-1** Capture has Title and Note fields, Save page, blank-title Save disabled with helper; a valid save adds a Note page + news entry, increments `added`, opens the Page with the core ok toast; save failure keeps the text. — S, H
- [ ] **SET-1** Settings shows workspace, person, server, demo note, stats, Reset demo, Sign out; Sign out is info-only (stays, core toast); Reset restores the fixture and goes to Today. — S, H
- [ ] **STATE-1** Empty Inbox renders its explicit empty state; Today empty sections render their copy; no region is silently blank. — S, H, G
- [ ] **A11Y-1** Every icon-only control has a label; rows are single labelled buttons; headings have heading traits; day cells expose full date + selected; tabs expose labels + selected; decorative icons are hidden; the toast is announced. — S, G
- [ ] **A11Y-2** Every interactive target is at least 44 × 44 pt in layout (iOS) / 48 × 48 dp (Android), including icon buttons, day cells, tabs and quiet actions. — S, G; D NOT RUN
- [ ] **VIS-1** Light and dark are both coherent: all surfaces/text/icons use the §5 tokens; no raw hex in views; no unreadable text (check the measured pairs in §5.3); selected day/tab and focus ring are clearly visible in both. — S, R
- [ ] **VIS-1b** The Today day cell selection uses the reference `grey` fill (#edebe8 light), not `sel` blue, and has no extra selection dot; any other divergence from the captured reference is recorded as a mapping gap. — S, R
- [ ] **VIS-2** 390 × 844 content: no horizontal cut-off, no clipped titles/values/buttons at default size; the content scrolls; the action/save bar and tab bar stay reachable; long page text scrolls under the fixed topbar. — R, H
- [ ] **COPY-1** Fact-derived text renders from `AppState` verbatim; toasts use `toast.text`; no fact text hard-coded in Swift/Compose views. — S, G
- [ ] **TRUTH-1** No network calls, no remote URLs, no keys, no fake loading/offline/synced/session UI; demo status visible in Settings. — S, G
- [ ] **BTN-1** No blank/whitespace-only title can create a page; `added` stays 0 and a warn is shown in that path. — S, H

### 11.2 P1 — should hold

- [ ] **SAFE-1** Refuse opens a confirm dialog naming the title and the consequence; Reset demo opens a confirm dialog; both can be cancelled with no state change, focus is trapped, Escape cancels. — S, H
- [ ] **DRAFT-1** Capture text survives switching tabs (and returning) without being cleared; it clears only after a successful save (and on Reset demo if the field is on screen). — S, H
- [ ] **FOCUS-1** Screen reader focus moves to the new heading on push/tab; Back returns focus to the trigger; after a decision focus is on the root with the toast/count announced. — S; D NOT RUN
- [ ] **MOTION-1** Press, push/pop, dialog, toast, selection motion match §7.1; Reduce Motion degrades every motion to fade/cut; no looping animation; no motion delays input. — S; D NOT RUN
- [ ] **TYPE-1** Text uses semantic/scaled styles; no fixed text heights; titles/values/buttons wrap at 200% and the action bar stacks; essential text is not truncated. — S; D NOT RUN
- [ ] **CONTRAST-1** Focus ring 2 pt `act` on every interactive element; field borders use `soft` not `line`; no soft-on-`sel`; disabled labels stay readable; status never colour-only. — S, G, R
- [ ] **ICON-1** Every fixture icon string and core `check`/`x` resolves to a vector icon in the shared style; unknown icons fall back safely; icons are 18/20/22–24/14–16/30 per §5.5. — S, R
- [ ] **SCROLL-1** Back from a detail returns to the root without a stale detail/toast; opening a detail starts at the top; selected day stays in view in the strip. — H
- [ ] **EMPTY-1** All empty-state copy for non-Today surfaces is in a single source (ideally core/state) and both shells read the same strings; view-side derivation is recorded as MVP debt. — S
- [ ] **DAY-1** Day strip is a single-select group: exactly one selected day, tapping a cell moves selection and dispatches `selectDay`; selection is visible and exposed; selected day is not colour-only (fill + number colour + selected trait). — S, H, G
- [ ] **KEYBOARD-1** Host keyboard: Tab reaches every control in visual order, Space/Return activates, Escape backs out/cancels, visible focus ring; no focus trap outside dialogs. — H
- [ ] **REDUCE-1** Reduce Transparency/dark: no blur-dependent legibility; dialogs/toasts remain readable on solid surfaces. — S

### 11.3 P2 — polish / next

- [ ] **DEEP-1** Deep links per §3.3 route through the core with unknown-id fallback; no link bypasses the session. — NOT IN MVP (future)
- [ ] **GEST-1** Interactive swipe-back on Review/Page and Android predictive back mirror Back. — D, future
- [ ] **HAPTIC-1** Haptics per §7.2 on device. — D NOT RUN
- [ ] **KEYS-1** Host shortcuts: Cmd+1–4 tabs, Cmd+Return save (optional). — S, H optional
- [ ] **HIST-1** Scroll position restored on Back to a root. — H optional
- [ ] **ABOUT-1** Settings About/version row. — S optional
- [ ] **I18N-1** Strings in a catalogue, RTL mirrored, dates from state. — future

### 11.4 Not verified in this run (do not claim)

| Check | Status | Reason |
| --- | --- | --- |
| iOS app build/run, simulator, safe areas, status bar, home indicator | **NOT RUN / NOT BUILT** | No Xcode/iOS SDK; macOS SwiftUI host only |
| Android build, Gradle, emulator, device | **NOT BUILT** | No Android SDK/JDK; Compose source only |
| VoiceOver / TalkBack walks, focus order, Switch Control, real touch targets | **NOT RUN** | Host macOS; static labels only |
| Dynamic Type / font scale 200% in rendered UI | **NOT RUN** | Host; static style review only |
| Real gestures (swipe-back, keyboard on device), haptics, motion timing | **NOT RUN** | Host has no touch/haptics; host render is static |
| Offline, session-expired, loading, real server errors | **NOT APPLICABLE / NOT RUN** | No network or auth in the MVP core; specified for Phase 1/3 only |
| Live server data, auth/TLS, push, WebView islands | **NOT RUN** | Out of scope for this MVP run |
| Performance, memory, frame timing, launch, app size | **NOT RUN** | No device builds |
| Human design/visual review sign-off | **PENDING** | See `mvp-review.md`; the owner decides |

### 11.5 Definition of done for the MVP UX

The MVP UX is ready for human review when: every P0 box above is verified by its stated method; every P1 miss is recorded as a finding with a clear owner; the visual review of every screen in light and dark (at least Today data, Inbox data/empty, Review, Page, Capture blank/valid, Settings, and the confirm dialogs) is attached or described in `mvp-review.md`; no unresolved P0 findings remain; and the final report says “host render only; iOS/Android NOT BUILT; human review PENDING”. Passing the checklist is not sign-off — the owner signs.

---

## 12. Decisions, open questions and handoff

### 12.1 Decisions taken in this contract

| # | Decision | Why |
| --- | --- | --- |
| D1 | Four tabs (Today, Inbox, Capture, Settings); Review and Page are pushed details; no forward history | Matches `AppState.tab` and `screen` exactly; no event exists for forward |
| D2 | Factkeep palette from `web/design` in light and dark; system font; 18 pt side padding; 24 pt section rhythm; 44+ targets | Keeps the web identity and the reference geometry; system font is the accepted native mapping gap |
| D3 | Chips: waits = yellow, approved = green, agent = teal, refused = red, neutral/draft = grey; text label always; ink on tint | Grounds in the web tokens (yellow banner/waits, teal agents, green ok) and the fixture’s chips; passes AA |
| D4 | Review is the confirmation for Approve; Refuse confirms once (no reason field in MVP); Keep for later is immediate | No undo and no refusal-reason event in the MVP core; protects the consequential action without adding events |
| D5 | No controls without an event (no New task, Everything, Forward, edit, comment, filter, search) | Dead controls are worse than absent features; the contract is the event list |
| D6 | Capture: Title required (Save disabled + helper; core still validates), Note optional, each non-empty line becomes a paragraph, save opens Page with Draft and a toast, draft survives tab switches | Mirrors `save_page` in `app.rs` exactly; no client-only rules |
| D7 | Fact-derived copy and toasts come from state/core; static labels are view-owned for now; non-Today empty/validation copy is MVP debt to move into the core | One home for each fact (AGENTS.md); avoids Swift/Compose drift in Phase 2 |
| D8 | Empty and error states are honest: no loading/offline/session UI in the fixture MVP; host blocks on invalid fixture; warn toasts only for the core’s real failure paths | No transport exists; a fake state would mislead |
| D9 | Accessibility bar: 44 pt, labels/roles/state, heading/focus order, Dynamic Type, AA contrast (with the measured exceptions avoided), reduced motion; device verification is NOT RUN | Plan §2.2 and skill guardrails; static checks only here |
| D10 | Tokens should live in one spec/generated home (light+dark). The MVP may not re-declare hex in views; if the host carries its own token table, record it as debt and align the values with §5 | `GeneratedTheme.swift` is light-only today; duplication is the drift risk |

### 12.2 Open questions for the owner (Phase 2/3)

1. Should Refuse capture “what is wrong?” (as the web does) in v1, with a `reason` in the event and a required field? The MVP has no field; the confirm dialog is a stopgap.
2. Should destructive Reset remain in Settings for the demo, or be limited to a debug build?
3. Are Today’s non-empty section headings (“Waiting for you”) and the Inbox empty copy approved as canonical Factkeep words, and should they move into the Rust core/state?
4. Should dark tokens and the wider chip/status tokens move into `mobile/spec/*.json` and the generator before more screens are built (recommended)?
5. Should the native shells adopt a platform tab bar (iOS `TabView`/Android `NavigationBar`) or the shared custom bar for visual parity? The contract allows either if labels, state and 44 pt targets hold; decide once for both.

### 12.3 Handoff

- **mvp-dx / gates:** use §11 as the source for static checks; the gate-able items are the ones marked G (labels/roles present, 44 pt layout, empty states, no raw hex, no dead handlers, event reachability). Do not claim device a11y, Dynamic Type, motion or touch from static checks.
- **Swift host / Compose MVP:** the review in [`mvp-review.md`](mvp-review.md) lists concrete gaps against this contract. Fixes belong in the app owners’ scopes, not in this file.
- **Review:** `mobile/design/mvp-review.md` is the review of the actual host app; it states exactly what was inspected and what was still pending at the time of writing. The live-mode extension is specified in §13 and reviewed in `mvp-review.md` §7.

---

## 13. Live-mode extension (added after the MVP review)

**Status.** The host MVP gained a live mode against a local seeded Factkeep server (keyfile, not Keychain; no production HTTPS/TLS; no iOS/Android build). The fixture mode and everything in §1–§12 is unchanged. This section is the UX/design contract for the live-specific surfaces reviewed in `mvp-review.md` §7. Live mode is **host-only**: real HTTPS/TLS, Keychain/Keystore, revocation, device builds and real screen-reader/keyboard walks are **NOT RUN**.

### 13.1 What live adds

| Surface | State | Contract |
| --- | --- | --- |
| Live identity | connection present, `mode: live` | Today footer and Settings note render `demo.note` (“Live server · real workspace data”); never render the API key. The demo caveat copy is fixture-only. |
| Blocking: signed out | `connection.status == signedOut` (sign-out or 401) | Full-screen, **no tab bar and no workspace data** (no rows, counts, or stale content). Lock tile (64, grey, decorative), heading “You’re signed out”, body explaining the key is not accepted and the app must be restarted with a valid key, server address, single primary **Quit app**, footer “No workspace data is shown while signed out.” Recovery is restart; no in-app re-auth in this run. |
| Blocking: first load error | not ready and `lastSync == nil` | Full-screen, no tab bar/data. Red X tile (64), kind-specific title (e.g. “The server didn’t answer”), plain-language message, grey “Live · Offline” chip (plus “Retrying” when pending), address, primary **Retry** (disabled “Retrying…” while pending), note “Nothing has been loaded yet… To change the address or key, quit and start the app again.” Data must not be fabricated. |
| Refresh failure with data | not ready, `lastSync != nil` | Keep the loaded workspace. Yellow banner under the topbar on all six screens: message, “Live · <status> · showing the last loaded workspace”, 44 pt secondary **Retry** (disabled “Retrying…”). Never blank the content on a refresh failure; never claim “offline” without the banner. |
| Live Refuse | live Review → Refuse | Bottom sheet, not the fixture alert: title “What is wrong?” (20/700), sentence naming the item and “Say what is wrong so an agent can fix it.”, reason field (label “What is wrong”; starts empty), helper “A reason is required before the refusal is sent.” → “The reason is sent with your refusal.”, **Cancel** + **Refuse** (disabled until a non-empty trimmed reason; red-tinted when enabled), X labelled “Cancel refusal” (44×44), scrim tap / Escape / Cancel dismiss. Nothing is dispatched until a reason exists. Invalid/blank reason never sends. |
| Live Settings | live | “Live workspace”: Workspace, User, Server + green “Connected” chip (offline → grey “Not connected”), Role, Last sync, `demo.note`. “Activity”: Waiting, Tasks, News, Pages (+ Approved/Refused/Added labelled as this session on this Mac). “Live session”: **Reload from server** (“Fetches the workspace again.”; dispatches refresh/reload, info toast “Reloaded from the server.”) and **Sign out** (“Ends this session on this Mac.”). Live caveat; no demo-only note. |
| Live day strip | one live day | Render whatever `days[]` carries; the single day “Thu 31” is selected with the reference `grey` pill; do not invent a week. |

### 13.2 Live copy (view-owned unless noted)

| Where | Copy |
| --- | --- |
| Refuse sheet | “What is wrong?” · “What is wrong” (field) · “Say what is wrong” (placeholder) · ““{title}” will be recorded as refused. Say what is wrong so an agent can fix it.” · “A reason is required before the refusal is sent.” · “The reason is sent with your refusal.” · “Cancel” · “Refuse” · “Cancel refusal” |
| Signed out | “You’re signed out” · “Your key is no longer accepted. Restart the app with a valid key to keep reviewing.” (prefer neutral “This key isn’t accepted.” for both revoked and never-valid keys; review L-06) · “Server: {address}” · “Quit app” (or “Quit” with a hint) · “No workspace data is shown while signed out.” |
| First-load error | titles by kind: “The server didn’t answer”, “This key can’t see this workspace”, “The app and server don’t match”, “The server is busy”, “The workspace wasn’t found”, “The server refused the request”, “The server had a problem”, “Connecting to the server…”, fallback “Can’t reach the server”. Chips “Live · Offline/Not allowed/Version mismatch/Server busy/Refused by the server/Not found/Server problem”. Button “Retry”/“Retrying…”. Note as above. |
| Refresh banner | message · “Live · {status} · showing the last loaded workspace” · “Retry”/“Retrying…” |
| Live Settings | “Live workspace” · “Workspace” · “User” · “Server” · “Connected”/“Not connected” · “Role” · “Last sync” · “Live session” · “Reload from server” · “Fetches the workspace again.” · “Sign out” · “Ends this session on this Mac.” · live caveat · “Factkeep live · macOS host · ⌘1–4 tabs · Esc back” |
| Core/server toasts | “Refused “{title}”” · “Reloaded from the server.” · live errors from the backend (map to plain words; see 13.3) |

**Error-copy rule.** The person sees a plain sentence: what failed, at which address if relevant, and what to do next. Raw transport detail (“io:”, “os error 61”, stack/status codes) is secondary/copyable, never the lead sentence; do not repeat the address in both the message and an address line. Do not show Retry for a kind that cannot succeed on retry without saying so.

### 13.3 Live accessibility and safety bar (P0/P1 for the live path)

- [ ] **L-A1 (P1) Live Sign out confirms once.** It clears the workspace and requires quit/restart with a valid key; one tap next to “Reload from server” is too easy to lose a session to. Dialog: “Sign out on this Mac?” / “You’ll need a valid key and a restart to review again.” / Cancel / Sign out (destructive), or add in-app re-auth.
- [ ] **L-A2 (P1) The refusal sheet is a true modal.** While it is open, the shell behind it (Review content, action bar incl. Approve, tab bar, shortcuts) is disabled and hidden from accessibility, Tab is trapped, focus moves to the reason field, Escape cancels, focus returns to Refuse on dismiss. A custom overlay with `.isModal` is not a focus trap. A keyboard/VoiceOver user must not be able to Approve behind a refusal sheet.
- [ ] **L-A3 (P1/P2) Blocking states and the banner are announced and focused.** Signed-out, first-load error and the refresh banner announce on appear and move focus to the heading/Retry; no focus is lost on a removed control. Announce “No workspace data is shown while signed out.” or the error title.
- [ ] **L-A4 (P2) Reason field is a persistent-labelled, wrapping 2–4 line editor** that grows, with the helper text associated; single-line truncation hides a real reason. Sheet accessibility label must match the visible title “What is wrong?” (not the old “Refuse this change?”). 2 pt `act` focus ring; full `soft` border or `side` fill; bottom safe-area inset on device.
- [ ] **L-A5 (P2) Plain-language transport errors** per 13.2; no “io:”, no “os error 61” in the lead sentence; no duplicate address; Retry only when retryable or explained.
- [ ] **L-A6 (P2) Signed-out copy is true for invalid and revoked keys** (“This key isn’t accepted.”), and the primary action says “Quit app” or carries a hint; “Quit” alone is ambiguous.
- [ ] **L-A7 (P2) Live Activity counts are scoped** (“This session on this Mac”) or Approved/Refused/Added are removed from live; the demo-number note stays hidden.
- [ ] **L-A8 (P2) Live visual checks** in light and dark: blocking screens, banner, refuse sheet empty/enabled, signed-out/bad-key, Today, Settings. Verify the sheet and dialogs in a running GUI (they are native sheets/alerts and cannot be judged from a static render alone).
- [ ] **L-A9 (NOT RUN) Production transport:** HTTPS/TLS with system roots, Keychain/Keystore, key revocation, real server error mapping on device, iOS/Android builds, VoiceOver/TalkBack, Dynamic Type, keyboard on device. The live smoke uses a local seeded server and a keyfile; do not present it as production readiness.

**Evidence model.** Live QA renders live in `mobile/out/mvp-live-shots/` (27 files: 24 PNG + `live-smoke.json` + `gui-action-signout-confirm.json` + `gui-action-refuse-modal.json`): live Today/Inbox/Review/Page/Capture/Settings, refuse-empty/refuse-reason, signed-out, bad-key 401, first-load error and refresh banner, light + dark. Fixture gates do not cover live; `live-smoke` covers the state walk (11 checks) against the local seeded server only; the two GUI-action JSONs cover the sign-out confirm (4/4) and the refusal modal’s focus/keys/Escape (5/5) in a real host window.

**Review status for this section (see `mvp-review.md` §7).** L-A1 (live sign-out confirm) and L-A2 (true-modal refusal sheet) are **verified fixed** in source and the scripted GUI-action checks; L-A4 (multiline labelled reason editor, matching title, border/ring) and L-A6/L-A7 (signed-out wording, Quit app, Activity scope) are **done**; L-A3 announcements are **done** but focus moves onto blocking headings remain open with the host focus debt; L-A5 is **partial** (address de-duplication and non-retryable note done; raw transport jargon from the core remains); L-A9 stays **NOT RUN** (production transport/TLS/Keychain/device). Human design sign-off remains PENDING.
