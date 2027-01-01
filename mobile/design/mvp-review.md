# MVP design review — UX, visual, accessibility, motion

**Reviewer:** mvp-ux (design owner; did not write app code). **Date:** 31 December 2026. **Scope reviewed:** `mobile/design/mvp.md` against `mobile/mvp/CONTRACT.md`, `mobile/mvp/fixture.json`, `mobile/core/src/app.rs`, `mobile/core/src/include/factkeep_mobile.h`, `mobile/spec/today.json`, `mobile/reference/today/*`, `web/design/app.css`, `web/design/theme.ts` — and the actual SwiftUI host under `mobile/swift/Mvp/` as it landed during the review.

**Status: host review complete, including the re-checked live-mode extension — contract, fixture, core, reference, the Swift host (17 files), the fixture smoke + 26 QA renders, the live QA renders + live-smoke, and two scripted real-window GUI-action checks were reviewed. No P0. Live P1s L-01 and L-02 are FIXED and verified (source + `gui-action-signout-confirm.json` 4/4 + `gui-action-refuse-modal.json` 5/5); the 3 open P1s are host-only (Dynamic Type, focus ring/movement, Page reading hierarchy). Live P2 L-05/L-06/L-07 are resolved; L-03 is partial (raw transport jargon from the core), L-04 announcements are done (focus moves remain open with H-03), L-08 evidence refreshed. iOS/Android builds, real VoiceOver/TalkBack, Dynamic Type, touch, motion, haptics, production HTTPS/Keychain and production device runs are NOT RUN; human design sign-off is PENDING (the owner decides).**

This review follows the mobile-port skill guardrails: no gate was weakened, nothing here is a device or iOS claim, and the host app is not modified by the design owner.

---

## 1. Method and limits

**Read:** contract, fixture, core (`app.rs`, header), Today spec, Today reference (HTML/ARIA/text/styles/image), Factkeep web tokens (`app.css`, `theme.ts`), generated theme, icon catalogue, and every file under `mobile/swift/Mvp/` (see §5 for the exact list and evidence).

**Ran / checked:** static source inspection of the Swift host (labels, hit areas, states, events, tokens, motion, copy); build/run/snapshot evidence reported in §5 if present; contrast computed from the approved token values (WCAG formula, §5.3 of `mvp.md`); fixture walkthrough by hand against `app.rs` and `CONTRACT.md`.

**Not run / cannot be claimed here:** iOS build, simulator, device; Android build (no SDK/JDK); VoiceOver/TalkBack; Dynamic Type rendering; real touch targets; keyboard/IME on device; haptics; real gestures; safe areas; frame timing; performance; memory; live server/auth/TLS/push/WebView; store readiness. See `mvp.md` §11.4.

**Priority definitions.** **P0** = blocks the MVP being usable or honest (dead end, wrong data, broken state, unreadable, misleading). **P1** = should be fixed for a credible native MVP; report and owner decides if it can slide. **P2** = polish, debt, next iteration. Where a finding applies to the contract/fixture rather than the app, that is stated in **Owner**.

---

## 2. Artifacts and status at review time

| Artifact | State | Consequence for review |
| --- | --- | --- |
| `mobile/design/mvp.md` | Written (682 lines, 12 sections) | The contract this review measures against |
| `mobile/mvp/CONTRACT.md`, `fixture.json` | Present | Reviewed directly |
| `mobile/core/src/app.rs` | Present; 12 tests pass per lead (not re-run here) | State/event rules reviewed from source |
| `mobile/reference/today/*`, `mobile/spec/today.json` | Present (Today **empty** state, light, 390×844 @2×) | Reference/visual gate covers Today empty only |
| `mobile/swift/Mvp/` | 16 Swift files + `run.sh` after the live-mode extension (`LiveUI.swift`, `LiveBackend.swift`, `LiveModes.swift` added), built at `mobile/core/target/mvp/factkeep-mvp` | Full source review + fixture smoke + 26 fixture QA renders in §5; live extension in §7 |
| `mobile/out/mvp-live-shots/` | 25 files: 18 live renders (today/inbox/review/page/capture/settings/refuse-empty/refuse-reason/signed-out × light+dark), bad-key-signedout ×2 (real 401), first-load-error ×2 (dead address), error-banner ×2 (refresh failure, data kept), `live-smoke.json` | Live review evidence in §7; local seeded server only, host only |
| `mobile/android/mvp/` | Compose source being built by mvp-android; NOT BUILT | No Android review is claimed here |

---

## 3. Findings summary

### 3.1 Contract / fixture / core / reference (design review)

| ID | Pri | Area | Finding | Owner |
| --- | --- | --- | --- | --- |
| D-R01 | P1 | Evidence | No reference captures or specs exist for the five new MVP screens/states (Today data, Inbox data/empty, Review, Page, Capture, Settings, confirm dialogs, dark). The visual gate only compares Today empty. The new screens are reviewed by eye/code, not by the reference gate. | lead / harness |
| D-R02 | P1 | One home | `AppState` carries no derived empty-state/validation fields for Inbox (0 waiting), comments (none), Capture (blank title), or section headings. Views must branch on `isEmpty` and own copy, against “derived values live in core”. Accepted MVP debt only; both shells can drift. | core + both shells |
| D-R03 | P1 | Decision safety | `refuse` carries no reason and there is no undo; the web asks “What is wrong?” before a no (`web/app/deciding.tsx`). Design stopgap: a one-tap confirm dialog before `refuse`. Owner should decide whether v1 adds a reason field. | lead / owner |
| D-R04 | P2 | Feedback | `openItem`/`openPage` with an unknown id are silently ignored (`app.rs:243–257`); only stale `approve` gives a warn toast. A stale row tap or future deep-link miss has no visible feedback. | core |
| D-R05 | P2 | Spec drift | `mobile/spec/today.json` `behavior.actions` includes `newTask` / `openJournal` (New task, Everything) with no MVP event. They must not appear in the MVP; record the divergence so spec and native empty state do not disagree. | lead / spec |
| D-R06 | P2 | Derivation | `approved` is a display string (“Approved by Ana, just now” / “Draft”); choosing the green/grey chip by string prefix in a view is a domain rule in the view. Prefer a core-derived status enum/boolean. | core |
| D-R07 | P2 | Toast | `AppState.toast` has no id or duration; the host must own the auto-dismiss timer and `clearToast` without dismissing a newer toast. Verify timer replacement in the host. | host / core |
| D-R08 | P2 | Tokens | `GeneratedTheme.swift` is light-only (Today spec). Dark tokens exist only in `web/design/app.css` / `theme.ts`; the design sets them in `mvp.md` §5.1. One home should be the spec/generator, not two hand-written themes. | lead / harness |
| D-R09 | P2 | Layout | Day strip: 8 cells × 40.8 + 7 × 4 gap = **354.4 pt** > 354 pt content width (390 − 2×18). At default size the last day spills by 0.4 pt unless the strip scrolls or cells shrink; large text needs scrolling. Ensure the strip is scrollable and the selected/last day reachable. | host |
| D-R10 | P2 | A11y | Including `summary` in a waiting-row label makes the first row ≈150 characters (Voiced slowly). Recommended: label = “{title}, {by}, {when}, Waits”, summary as description/hint; `mvp.md` §6.3 updated to allow that. | host |
| D-R11 | P2 | Copy | UI actions say Approve/Refuse while fixture/web copy says “yes”/“a yes is for all of it”; the mismatch is acceptable but should be confirmed as Factkeep words. Also “Review” is the screen name and “item” must never appear in the UI. | lead / owner |
| D-R12 | P2 | Mapping | `item.kind` → chip label (price→Price, agent→Agent, note→Note, page→Page) is a small presentation map in the view. Fine for MVP if unknown kinds fall back without inventing meaning. | host |
| D-R13 | P2 | Truthfulness | “Demo fixture” plus a “Not connected” chip is a design addition (contract does not require it). Keep it neutral/grey and never green/red or “online”; Settings must still show `demo.note`. | host |
| D-R14 | P2 | Scale | Today and Inbox show the full waiting list (5 items). Today has no first-N/summary state in the core; if the server returns many, Today becomes a long list. Fine for the fixture; Phase 1 should cap/summarise in the core (cf. web `waits.ts`). | core / lead |
| D-R15 | P2 | Scope creep | `Models.swift` adds `waitingPosition` for a “2 of 5” marker — not in the contract or design. If shown, it must update after decisions (core changes the list) and not imply a queue order that does not exist. Optional; remove if it adds noise. | host |
| D-R16 | P2 | Demo truth | `demo.note` and `savedStory.note` exist in state but the contract does not require them on screen; the design requires them in Settings. Verify. | host |

**Positive contract/fixture findings (no action):** the fixture is coherent and invented — every `task.pageId` and `news.pageId` resolves to a page (`spring-catalogue`, `black-krim`, `seed-sleeps`), the Spring catalogue body refers to the waiting Chioggia price, authors/times agree (Black Krim/Ana, Seed that sleeps/Ines), and no private names, keys or paths appear. The core handles stale `approve` with a warn toast, ignores bad `selectDay`, trims title/body, splits body into non-empty paragraph lines, and has tests for invalid inputs and reset. `days[].label` full-date strings make day-strip accessibility straightforward.

### 3.2 Host app (`mobile/swift/Mvp/`)

| ID | Pri | Area | Finding | Owner |
| --- | --- | --- | --- | --- |
| H-00 | Resolved | Evidence | `--snapshot` rendered every `ScrollView` blank (ImageRenderer on macOS); Page/page-draft were byte-identical. Fixed during review: off-screen AppKit `NSHostingView` + `cacheDisplay` and a non-blank content check; 26 unique non-blank PNGs (min ink 2362); real window renders content. No longer a finding. | mvp-swift |
| H-01 | Resolved | Visual/reference | Selected-day pill was `sel` blue vs the reference `grey` **#edebe8**. Fixed after the first review: `TodayScreen.swift:89` now fills `p.grey`, the fixture render `today-light.png` (05:49, `3e12706c…`) and the live Today render both show the grey pill; contract §4.1/§6.6 corrected. No longer a finding. | design / mvp-swift |
| H-02 | P1 | Accessibility | Dynamic Type / font scale not supported: all text is fixed `.font(.system(size:))`; buttons use `.lineLimit(1)` + `minimumScaleFactor(0.85)`; Settings label column is fixed 82 pt; Note editor fixed 180 pt. Acknowledged as debt in `mobile/swift/Mvp/README.md`; device NOT RUN. Violates TYPE-1; fix with semantic/scaled fonts and wrapping. | mvp-swift / Phase 2 |
| H-03 | P1 | Accessibility | No visible focus ring on Capture fields (`.textFieldStyle(.plain)` + custom border, no `FocusState`), no focus move to the new heading on push/tab, no focus return after Back/decision. Only toasts are announced (`NSAccessibility.post`). Static finding; VoiceOver/keyboard traversal NOT RUN. | mvp-swift |
| H-04 | P1 | UX/reading | Page: the 6-row label-over-value properties card (~350 pt) sits before the body, pushing the lead paragraph and comments below the fold (body starts ~600 pt down on Black Krim). Meta also repeats “Ana · just now” and “Approved by Ana, just now”. Contract §4.4 updated: lead/body first, compact 2-column property grid, avoid duplicate approval meta. | mvp-swift / design |
| H-05 | P2 | One home | View-side domain rules: approval chip from `approved.lowercased().hasPrefix("approved")`, and `summaryDuplicatesBody` (summary == body[0]). Both work, but belong in the core (status enum; lead dedupe). Recorded as MVP debt. | core |
| H-06 | P2 | Accessibility | Waiting-row label includes the ~110-char summary (`Components.swift:420`), e.g. ~150 chars for Chioggia. Use concise “title, by, when, Waits” + summary as description/hint; contract §6.3 updated. | mvp-swift |
| H-07 | P2 | UX/scale | First waiting row is ~135 pt tall; ~3.5 rows fit at 390×844. Fine for 5 items, but if the queue grows the Today list gets long; slice/limit in the core state, not the view. | core / owner |
| H-08 | P2 | Scope notes | Additions beyond the contract: Review “1 of 5” marker (updates, labelled), Capture “Cancel” (clears the draft and returns to Today with no confirm), Settings “Appearance” (System/Light/Dark, captioned host-demo-only), Today footnote “Demo fixture · no server connection”. All useful; document them; Appearance must stay host-only; Cancel discarding an unsaved draft is accepted but note it. | mvp-swift |
| H-09 | P2 | UX | Capture Return in the title field no longer saves (fixed); it also does not move focus to Note. Add `FocusState` so Return moves to Note (acknowledged debt). | mvp-swift |
| H-10 | P2 | Accessibility | Toast auto-dismisses after 4 s (warn 5 s) without pausing on hover/focus; announcement is posted, which covers screen readers, but long toasts (“Approved “What a kilo of Chioggia costs us, in EUR””) get little reading time when focused. Pause on hover/focus. | mvp-swift |
| H-11 | P2 | Evidence | Off-screen renders show no scrollbars; the earlier real window showed a prominent horizontal scroller under the day strip, now addressed by an NSScrollView overlay/autohide pass + 10 pt strip insets. Not re-captured by me on the final build — verify once in the GUI. | mvp-swift |
| H-12 | P2 | Evidence | Confirm dialogs (Refuse, Reset) have no snapshot because the native alert is a separate sheet; verified from source (`.alert`, Cancel default action, destructive confirm, Escape cancels, focus concept) but a manual GUI pass is recommended before owner sign-off. | mvp-swift / owner |
| H-13 | P2 | Visual | Dark mode: Today dark reviewed and coherent; other dark renders exist and are hash-distinct, but I did not eyeball every dark screen. Token contrast table passes and no raw hex lives outside `Theme.swift`. | mvp-swift |

---

## 4. Contract, fixture and reference review (detail)

### 4.1 State/event walk checked against `app.rs` and the contract

| Walk | Contract & core | Design expectation | Result |
| --- | --- | --- | --- |
| Launch | `state_from(fixture, today, today)`; 5 waiting, 3 tasks, 4 news, 3 pages; selected day index 1 | Today data state, Thu 31 selected, hero sun, greeting/date | Core OK |
| Today → Review → Back | `openItem` sets `item` + `screen:item`; `back` returns `root_for(tab)` | Push over current tab; Back returns | Core OK |
| Approve | remove waiting, prepend news “Approved by you”, `approved++`, ok toast, screen root | Return to root, toast, badge/count update | Core OK |
| Refuse | same with “Refused by you”, `refused++`, warn toast | Confirm dialog before dispatch (design) | Core OK; dialog is host-level |
| Later | move to end, screen root, info toast “Kept for later” | Item last; no confirm | Core OK |
| Open task/news page | `openPage` finds page; screen page; tab unchanged | Page pushes; Back returns to that tab | Core OK |
| Save page | title trimmed; empty title → warn toast, no add; non-empty → Note page, news, `added++`, tab today, page screen, ok toast | Save disabled for blank title + helper; success lands on Page; text cleared | Core OK; clearing is host |
| Reset | `state_from` → today/today, fixture, toast none | Confirm dialog, return to Today, counts restored | Core OK; confirm is host |
| Sign out | info toast only; stays on Settings | No navigation; honest demo | Core OK |
| `clearToast` | toast nil | Auto-dismiss + tap dismiss | Host timer needed |

### 4.2 Fixture content review

- **Working:** invented workspace “Larkmoor Seeds”, person “Me”, server “Demo fixture”; 5 waiting items with distinct kinds (`price`, `agent`, `note`, `page`, `agent`), 3 tasks, 4 news, 3 pages (approved Variety, approved Note, Draft Report), 8 days with `selectedDayIndex: 1` and `days[1].selected: true`.
- **Long strings to design around:** the Chioggia title is 43 characters and its row summary is 110 characters; Black Krim has 6 properties and a comment; the agent item title “labels” is intentionally lowercase and must render verbatim, not title-cased; “Saw: 50 → 70” uses an arrow that must survive layout/voiceover (“50 to 70” is acceptable as the accessible value but the visible value is data).
- **Time strings** (`just now`, `12 min ago`, `1 h ago`, `yesterday`, `Today`, `Tomorrow`) are display strings from state; views must not re-format or localise them in the MVP.
- **Page/status strings:** “Approved by Ana, just now”, “Approved by Ines”, “Draft”. The view should render the full line as secondary text and derive only the chip label (see D-R06).
- **Empty-state coherence:** the Today empty copy in the spec is the only authored empty state. Inbox empty, comments empty, task/news empty copy is view-owned for now (D-R02).

### 4.3 Today reference and spec (empty state) vs the MVP

| Reference/spec fact | Value | MVP implication |
| --- | --- | --- |
| Capture | 780×1688 (390×844 @2×), light, Today empty | Visual gate applies to Today empty only; MVP data screens have no reference (D-R01) |
| Topbar | menu / back / forward / “Today” (14 pt) | No menu/forward events in the MVP → omit; Back only on Review/Page. Different from the web topbar by design; record as a mapping gap |
| Hero | yellow tile 64 pt, radius 14, sun 30 pt, decorative | Keep on Today data; hidden from a11y |
| Empty copy | “Nothing waits for you” / “Your agents ask when they need you.” / “Your day” / “Nothing planned for this week.” / “Went without you” / “Nothing new.” | Adopted verbatim in `mvp.md` §4.1 |
| Empty actions | “New task” (`newTask`), “Everything” (`openJournal`) | No MVP events → must not appear in the MVP (D-R05); the data state uses no such controls |
| Selected day | Thu 31 selected, number in `act`; full date labels in `days[].label` | Day strip a11y is straightforward; see D-R09 for width |
| Tokens | `bg #fff`, `ink #23211e`, `soft #6f6b64`, `line #e8e6e2`, `hover #f0eeeb`, `act #1f5fbf`, `on #fff`, `yellow #faefc3`, `grey #edebe8` | Extended in `mvp.md` §5.1 with dark counterparts and green/teal/red/orange/blue from `app.css`/`theme.ts` |

### 4.4 Contrast results from the design contract

Measured with the WCAG 2.x relative-luminance formula on the approved tokens (`mvp.md` §5.3 has the full table): all text pairs pass AA except **soft on `sel`** (4.31 light / 4.21 dark — do not place secondary text on the selected fill; use ink) and **`line` on `bg`** for non-text (1.25 / 1.37 — decorative only; input borders must use `soft` or `act`). Tint chips with ink text are 8.2–13.9:1. `on` on `act` is 6.09 / 7.43. This is a design-level check, not a measurement of rendered pixels.

---

## 5. Host app review (`mobile/swift/Mvp/`)

**Reviewed files (all read in full):** `Models.swift`, `Theme.swift`, `Icons.swift`, `Components.swift`, `AppStore.swift`, `TodayScreen.swift`, `InboxScreen.swift`, `ReviewScreen.swift`, `PageScreen.swift`, `CaptureScreen.swift`, `SettingsScreen.swift`, `RootView.swift`, `main.swift`, and `run.sh` (13 Swift files, ~3,050 lines).

**Evidence run in this review**

| Check | Command / artifact | Result |
| --- | --- | --- |
| Build present | `mobile/core/target/mvp/factkeep-mvp` (43,256,704 bytes, 05:47 build; sha256 `7e19f2f00e2d6f98…`) | Built with `swiftc` for `arm64-apple-macosx14.0`; host binary only |
| Host smoke | `factkeep-mvp --fixture mobile/mvp/fixture.json --smoke` | exit 0; **12/12 checks true**; steps init (5/3/4/3) → inbox → openItem(chioggia) → approve (4 waiting, approved 1, news 5, ok toast) → capture → blank title rejected (warn “A page needs a title.”) → savePage (page/today, 4 pages, added 1) → reset (5/3/4/3, toast null). Same run by mvp-dx as 12 checks; mvp-gates reports 20 PASS / 4 NOT RUN / 1 PENDING |
| QA renders | `mobile/out/mvp-shots/` and `/tmp/fk-mvp-final/` | 26 PNGs, 13 scenarios × light/dark, 780×1688, all non-blank (min ink 2362); unique hashes confirmed for today `2eb3b9f2`, page `189d5233`, page-draft `5b62874d`, page-added `0dd3b3c5`, today-empty `79bd2433`. **Not a visual-fidelity or device gate.** |
| Real window | `factkeep-mvp --fixture … --appearance light --gui-smoke 90` (05:44 build) + `screencapture -l` → `/tmp/fk-win-158398.png` (390×876 incl. 32 pt title bar = 390×844 content) | Visible window at 390×844 content (`--gui-smoke`: `ok:true`); Today content, rows, badge and tab bar rendered correctly. This proved the blank `--snapshot` issue was `ImageRenderer` + `ScrollView`, not the app. |
| Gates report | `mobile/out/mvp-report.md` (mvp-dx) | “automated MVP gates passed; host-only; iOS NOT RUN; Android NOT BUILT; human review PENDING”; static a11y/nav checks only; 4 NOT RUN are device/build/Android items |
| Screenshots inspected by me | light: Today data, Today empty, Inbox data, Inbox empty, Inbox approved+toast, Review, Page (Black Krim), Page added, Capture blank, Capture titled, Settings; dark: Today data; earlier real window: Today data | Confirm dialogs, Review dark, Page dark/draft dark, Capture dark, Settings dark, refused/empty dark not individually eyeballed (renders exist) |
| Accessibility tree | CUA app approval unavailable to a subagent (`APP_APPROVAL_UNAVAILABLE`) | macOS AX tree / VoiceOver not read; labels verified statically from source and the gates’ static check only |

**What works (verified in source and/or final renders)**

- **Navigation and honesty:** all six screens reachable; four tabs with labels, selected trait, Inbox badge `5`→`4`; no dead Forward / New task / Everything / edit / comment controls; Back on Review and Page (icon button labelled “Back”, 44×44); Escape backs out/cancels; ⌘1–4 implemented in `main.swift` (`handleKey`, lines 393–406); Sign out is info-only; Reset and Sign out confirm/behave as designed.
- **Review:** whole item shown (kind + status chips, title, summary, both body paragraphs, all properties), Approve primary full-width, Refuse danger-tinted, Keep for later quiet; confirm alert “Refuse this change?” with the title and consequence, Cancel default, destructive Refuse; `actionLocked` prevents double dispatch; `later`/`approve` return to the current tab root with the core toast. `1 of 5` marker is labelled for accessibility.
- **Page:** kind + Approved/Draft chips, title, author/time, approval line, properties, body, comments or “No comments yet.”; no Approve/Refuse on a page. **Duplicate lead fixed:** `page-added` shows “First line.” / “Second line.” once each; Black Krim shows the intro once (PageScreen lines 40–44 hide summary only when exactly equal to `body[0]`).
- **Capture:** Title/Note persistent labels; blank title → Save disabled (grey, readable) + “Add a title to save.” helper; titled → Save enabled; placeholder truly soft; single heading (topbar); Cancel; form clears only after a successful save; blank-title path still reaches the core warn toast as a safety net.
- **Settings:** demo truth above the fold — Workspace “Larkmoor Seeds”, Person “Me”, Server “Demo fixture” + grey “Not connected”, `demo.note` verbatim; Activity counts from `stats` + `savedStory.note`; Reset demo (confirm) and Sign out; caveat card states “Host-native SwiftUI MVP … NOT RUN / NOT BUILT. Human review pending.”; Appearance captioned host-demo-only.
- **Empty/error states:** Inbox empty shows check tile + “Nothing waits for you” + “Your agents ask when they need you.” and hides “0 waiting”; Today empty matches the spec copy; Page comments empty; no loading/offline/synced/session UI invented; no network calls or remote URLs.
- **Tokens/theme:** light+dark values match `mvp.md` §5.1; no raw hex outside `Theme.swift`; ink on tint chips; Today dark coherent (hero dark yellow, soft/meta readable, badges readable); no selected-day dot (removed).
- **Motion/gestures:** `FKPressStyle` honours Reduce Motion; RootView now uses `@Environment(\.accessibilityReduceMotion)` and switches push/toast to fade-only or `nil` animation, and sets `store.animationsEnabled`; edge-drag swipe-back and toast drag were removed (host no longer fakes gestures); no looping animation.
- **Accessibility static:** 44 pt hit areas (`FKIconButton` 44, buttons 44/48, day cells 44×58, tab items 56 tall); `accessibilityLabel` on icon buttons, rows, tabs (badge in label), toast, Capture fields; day cells expose full date + selected trait + hint; headings on Today/Inbox/Review/Page/Capture/Settings; decorative icons/tiles hidden (7); 17 label sites per gates; unknown icon strings fall back to `page`; icons are one 24×24 stroke family.
- **Robustness:** fixture decode errors become a thrown store error at init; invalid state is not silently rendered; toast timer cancels and guards by text; 12 Rust tests plus host smoke cover the state walk.

**P0 findings: none** in the sources, final renders or smoke walk reviewed. Issues that would have been P0 were fixed during the review (blank snapshots; Page duplicate lead; “0 waiting” above the empty state; fixed field borders; Reduce Motion).

**P1 findings (3 host; the 2 live-mode P1s were fixed on re-check — see §7)** — all actionable, none a dead end or wrong state:

0. **H-01 Selected-day pill colour — RESOLVED.** Now uses `p.grey` (matching the captured reference **#edebe8** with the `act` number); the blue dot is gone; verified in source (`TodayScreen.swift:89`), the current fixture render `today-light.png` (`3e12706c…`) and the live Today render. Design contract §4.1/§6.6/§5.1 corrected; no waiver added.
1. **H-02 Dynamic Type / font scale (P1 accessibility, device NOT RUN).** Fixed `.font(.system(size:))` everywhere; `.lineLimit(1)` + `.minimumScaleFactor(0.85)` on buttons; fixed 82 pt Settings label column; fixed 180 pt Note editor. On iOS, text will not follow Dynamic Type and essential labels can shrink/truncate at 200%. Acknowledged in `mobile/swift/Mvp/README.md`; fix in the Phase 2 scaled-font pass (semantic styles / `@ScaledMetric`, wrapping buttons, stacked grid at AX sizes), or the owner records it as a host-MVP gap. Do not claim TYPE-1.
3. **H-03 Focus visibility and focus movement (P1 accessibility).** No visible focus ring on Capture fields (`.textFieldStyle(.plain)` + custom border, no `FocusState`); no accessibility focus move to the new screen heading on push/tab, no focus return to the trigger on Back, no post-decision focus placement; only toast text is announced. Add a 2 pt `act` ring on focused fields, `FocusState`, and heading announcements/focus on screen change; until then FOCUS-1 stays open (static read; VoiceOver/keyboard NOT RUN).
4. **H-04 Page reading hierarchy (P1 UX).** On Black Krim the 6-row properties card (~350 pt) comes before the body, so the lead sentence “Dark, a bit salty…” starts ~600 pt down and comments are below the fold; the meta also says “Ana · just now” then “Approved by Ana, just now”. Fix: lead/body before properties (or a compact two-column property grid), and show the approval line only when it adds information; contract §4.4 updated. This directly serves job J2 (read a page).

**P2 findings (9):** view-side domain rules (approval prefix, summary dedupe) to move into the core (H-05); long waiting-row label ~150 chars (H-06); tall first Today row / 3.5 rows visible, cap/slice in core if the queue grows (H-07); contract additions (Review “1 of 5”, Capture Cancel discards draft, Appearance host-only, Today footnote) to document (H-08); Capture Return does not move focus to Note (H-09); toast auto-dismiss does not pause on hover/focus (H-10); final GUI scroller/no-scroller verification pending after the overlay change (H-11); confirm-dialog visuals have no snapshot — verify manually in the GUI (H-12); dark reviewed only on Today, other dark renders not individually eyeballed (H-13).

**Resolved during this review (recorded, no action):** blank `ImageRenderer` snapshots (H-00) fixed with off-screen AppKit rendering + non-blank check — 26 unique non-blank PNGs; Page repeated lead when summary == `body[0]` fixed and verified in `page-added` and `page-light`; Inbox hidden “0 waiting” verified in `inbox-empty-light`; field borders now `p.soft`; Reduce Motion honoured in RootView/store; edge-drag back + toast drag removed; selected-day dot removed; hero top padding 34, greeting gap 22; Capture single heading.

> **Lead resolution after review:** H-01 selected-day fill is fixed in `mobile/swift/Mvp/TodayScreen.swift` (`p.grey`, light `#edebe8`, dark `#373632`); a fresh QA render samples around `#eae8e5`. H-02 (Dynamic Type), H-03 (focus ring/movement) and H-04 (Page hierarchy/repeated meta) remain open for owner triage. No gate was weakened.

**Verdict.** The host MVP is a coherent, honest, usable fixture demo: the six screens, the decision flow, empty/toast/draft states and the demo truth all hold; the visual language reads as Factkeep in light and dark; no P0 was found. The four P1s above are fixable or owner-waivable (H-01 is a small visual correction; H-02/H-03 are device/accessibility debt; H-04 is a layout change). The automated MVP gates passed (mvp-dx, `mobile/out/mvp-report.md`), with 4 NOT RUN owning device/build gaps and human review **PENDING**. No device, iOS, Android, VoiceOver/TalkBack, Dynamic Type, motion, haptics or confirm-dialog visual claim is made from this host.

---

## 6. What this review does not cover / claims

| Item | Status |
| --- | --- |
| Contract/fixture/core/reference review | Done in §3.1 and §4 |
| Swift host source review | Done in §5 for the fixture host and §7 for the live extension (17 files, re-checked after the L-01/L-02 fixes); no P0; 3 open host P1; live P1s resolved; 9 host P2 + live P2s as listed in §7 |
| Host build/run/snapshot | Fixture smoke 12/12 + 26 renders + real window capture (§5); live smoke 11/11 + 24 live PNGs + live-smoke + 2 scripted GUI-action JSONs (§7). Host only; not a device or iOS claim |
| Android Compose source | Owned by mvp-android; **NOT BUILT**; no design sign-off here |
| iOS build, simulator, device; Android build, device | **NOT RUN / NOT BUILT** |
| VoiceOver/TalkBack, Dynamic Type, real targets, haptics, motion timing, safe areas, IME | **NOT RUN** |
| Live extension (local seeded server) | Refresh-failure banner with data kept, signed-out/401, first-load error, live refuse reason sheet, live Settings: renders + `live-smoke` 11/11; **production HTTPS/TLS, Keychain/Keystore, revocation, real server error mapping, push and WebView islands are NOT RUN** |
| Fixture offline/session-expired/loading | **NOT APPLICABLE** in the fixture mode (no transport); live mode covers its own connection states above |
| Human design sign-off | **PENDING** — the owner reads this review and decides |

**Bottom line:** the design contract is concrete and honest about the fixture MVP; contract/fixture/core findings are mostly one-home and evidence gaps. The host MVP review in §5 finds **no P0**, **3 open host P1** (Dynamic Type; focus ring/movement; Page reading hierarchy), **9 host P2**; the selected-day fill was fixed during review and the blank-snapshot and Page-duplicate issues are resolved. The live extension review in §7 finds **no P0**; its **2 P1s are fixed and verified** on re-check (confirmed live sign-out; true-modal refusal sheet with scripted focus/keys checks); **4 live P2s resolved, 1 partial** (raw transport jargon from the core + no in-app re-auth) and **focus moves, evidence scope, and the host Dynamic Type/focus P1s remain open**. Automated fixture gates passed (20 PASS / 0 FAIL / 4 NOT RUN / 1 PENDING) and live-smoke 11/11; iOS NOT RUN, Android NOT BUILT; live is a local host demo (HTTPS/Keychain/device NOT RUN); human review PENDING. Passing this review is not acceptance: the owner still signs, and device accessibility remains unverified.

---

## 7. Live-mode extension review (added after the MVP review)

**Scope.** After the MVP review, mvp-swift added a live mode to the same host (now 17 Swift files; new `LiveUI.swift`, `LiveBackend.swift`, `LiveModes.swift`, `ReasonEditor.swift`): live AppState with a `connection` object, optional `liveBlock` (signed out / first-load error), refresh-failure banner keeping data, a live refusal bottom sheet because the real server requires a reason, live Settings, live truth footer. Fixture behaviour and copy are unchanged. Reviewed against the live QA images at `mobile/out/mvp-live-shots/` (25 files), `live-smoke.json`, and the new source.

**Evidence reviewed**

| Check | Evidence | Result |
| --- | --- | --- |
| Live smoke | `mobile/out/mvp-live-shots/live-smoke.json` | `ok:true`; 11/11 checks: live connection ready, waiting present, open item, refuse reason required (empty reason blocked, sheet stays open, item stays), refuse with reason, refuse toast, connection still ready, refresh ready, reload from server (info toast “Reloaded from the server.”), sign out clears workspace (signed-out block, no user/workspace/news/pages/waiting), core state matches. Local seeded server only. |
| Scripted GUI checks (re-check) | `gui-action-signout-confirm.json` · `gui-action-refuse-modal.json` | signout-confirm **4/4**: confirm sheet present, reopens, Escape cancels without state change, confirm clears workspace & blocks (`connectionStatus: signedOut`). refuse-modal **5/5**: sheet open on Review, reason editor focused (`firstResponder is NSTextView`), Cmd+1 blocked while open, Tab stays in the editor, Escape closes the sheet without Back or dispatch (`screen: item`, `waiting: 1`). Real-window scripted checks, host only. |
| Renders viewed (re-check) | light: live Today, Settings, refuse-empty, refuse-reason, signed-out, bad-key signed-out, first-load error, error banner; dark: refuse-empty, error banner (previous pass); refreshed 24 PNGs are 06:25 | Re-checked the refreshed refusal (multiline editor with persistent “What is wrong” label, 2 pt ring in source, enabled/disabled Refuse), signed-out (neutral copy + “Quit app”), first-load error (address de-duplicated) and refusal-empty in light. Other live light/dark renders exist and are hash-distinct but were not individually eyeballed; refreshed dark refusal/error not re-eyeballed. |
| Source read | `LiveUI.swift` (all), `AppStore.swift` live paths, `RootView.swift` shell/overlay, `SettingsScreen.swift` live rows, `main.swift` key handling, `LiveModes.swift` smoke/snapshot, `Models.swift` connection | Findings below are source-grounded; device VoiceOver/keyboard, production HTTPS/Keychain are NOT RUN. |

**What works (verified in renders/source)**

- **Truthful live identity:** Today footer renders `demo.note` (“Live server · real workspace data”); Settings shows Live workspace (Workspace/User/Server + green “Connected” chip/Role/Last sync/note), live caveat, and Live session (Reload from server; Sign out “Ends this session on this Mac.”). No API key or secret is displayed. The fixture copy and demo caveat remain intact for the fixture path.
- **Blocking states keep data private:** signed-out and first-load error replace the whole shell — no tab bar, no workspace rows, no counts. Signed-out page: lock tile, “You’re signed out”, explanation, server address, single primary “Quit”, footer “No workspace data is shown while signed out.” First-load error: red X tile, kind-specific title, message, “Live · Offline” chip, address, primary Retry, note that nothing is loaded and how to change address/key. Real 401 (`bad-key-signedout`) lands on the same signed-out screen.
- **Refresh failure keeps data:** the yellow banner under the topbar on all six screens shows the message + “Live · Offline · showing the last loaded workspace” + a 44 pt Retry; data remains; dark banner is readable. Retrying shows a disabled “Retrying…” label; no fake progress on the content.
- **Live refusal is the real decision surface:** the Review row opens a bottom sheet titled “What is wrong?” (20/700), with a dimmed scrim, X labelled “Cancel refusal” (44×44), the targeted title in the sentence, a reason field with placeholder, live helper “A reason is required before the refusal is sent.” → “The reason is sent with your refusal.”, Cancel and a Refuse button that stays disabled (grey) until a non-empty trimmed reason and turns red-tinted when enabled. Empty reason dispatches nothing (smoke); a refusal sends the reason and shows the core warn toast. Escape/X/scrim/Cancel dismiss. This matches the web’s “What is wrong?” and is a better fit than the fixture’s confirm alert.
- **Live settings:** Reload from server dispatches `reset` which in live mode refreshes and toasts “Reloaded from the server.”; Sign out ends the session onto the signed-out screen with workspace cleared; no demo-number note is shown in live Activity; the caveat says live; the host footer says “Factkeep live”.
- **Consistency:** live Today uses the same components, tokens and dark theme; the day strip gracefully renders the single live day “Thu 31” selected (grey pill); kind “Rule” is capitalised via the existing fallback; the tab bar badge 1 matches `waitingCount`; the live footnote is present. No raw colours outside `Theme.swift`; no remote URLs or keys in views; the live sheet is gated by `liveRefuseTarget` and never shows a toast under it.

**P1 findings — both RESOLVED on re-check (kept for the record)**

1. **L-01 Live Sign out confirmation — RESOLVED.** Live Settings “Sign out” now calls `store.requestSignOut()` (`SettingsScreen.swift:203–213`), which opens the existing native alert as `FKDialog.signOut`: title **“Sign out on this Mac?”**, message “The workspace data on screen is cleared. You’ll need a valid key and a restart to review again.”, **Cancel** (default Return, `role: .cancel` + `.keyboardShortcut(.defaultAction)`) and destructive **Sign out**; only `confirmDialog()` dispatches `signOut` (`AppStore.swift`), which clears the workspace and lands on the blocking signed-out screen. Escape cancels with no state change. The fixture “Sign out” is unchanged (info toast). Verified in source + real-window `gui-action-signout-confirm.json` **4/4** (`signOutConfirmSheetPresent`, `signOutConfirmReopens`, `escapeCancelsSignOutConfirmWithoutChange`, `confirmClearsWorkspaceAndBlocks`, `connectionStatus: signedOut`). The native alert is a separate sheet and therefore not in the offscreen PNGs; it is covered by the scripted GUI JSON and can be eyeballed via `run.sh live URL KEYFILE`. No in-app re-auth remains out of scope for this run (documented in L-03/known debt).
2. **L-02 Live refusal sheet as a true modal — RESOLVED.** While `liveRefuseTarget != nil`, RootView applies `.disabled(true)` + `.allowsHitTesting(false)` + `.accessibilityHidden(true)` to the shell (tab bar included), hides the toast, and leaves only the sheet interactive (`RootView.swift:80–92`); `AppStore.send()` drops every event while the sheet is open, with `confirmLiveRefuse()` clearing the target first so only the refusal goes through; the key handler swallows **Cmd+1–4** and **Tab** while open, Escape closes the sheet (not Back) (`main.swift`); the new `ReasonEditor.swift` is an AppKit `NSTextView` that takes first responder on open, draws a **2 pt `act`** ring while editing, keeps Tab in the editor, sends on **Cmd+Return** when enabled, and restores the previous responder best-effort. Real-window `gui-action-refuse-modal.json` **5/5** (`sheetOpenOnReview`, `reasonEditorFocused` via `firstResponder is NSTextView`, `cmd1BlockedWhileSheetOpen`, `tabStaysInReasonEditor`, `escapeClosesSheetWithoutBackOrDispatch` with `screen: item`, `waiting: 1`). Refreshed renders show the multiline wrapping editor, persistent visible “What is wrong” label, helper transition and disabled/enabled Refuse. Residual: no real VoiceOver/TalkBack walk is claimed (NOT RUN); the sheet still lets the dimmed tab bar peek out beneath its bottom edge on the host (cosmetic; the shell is disabled/hidden) — optional P2.

**P2 findings — status after re-check**

1. **L-03 Raw transport errors — PARTIAL.** Address de-duplication is done (`LiveUI.swift:196–207`, first-load error no longer repeats the address) and a non-retryable note now says “Retrying will repeat this answer. To change the address or key, quit and start the app again.” The lead error text still shows the backend message verbatim — “…gave no answer: io: Connection refused (os error 61). Check the address, and whether the server runs” — because that string comes from the core, not the view. **Still open:** map transport failures to plain copy in the backend/core (keep raw detail secondary), and add the missing full stop. **Known debt:** no in-app re-auth; recovery is quit/restart. Neither is a view fix; both are recorded for the core/Phase-1 owner.
2. **L-04 Blocking-state and banner announcements — RESOLVED (announcements); focus moves remain open.** `announceLiveState()` now announces signed-out, first-load error and the refresh banner on appear/change, and opening the refusal sheet announces “What is wrong? …”; `RootView.swift:116–152`. Moving accessibility/keyboard focus onto the new heading on sign-out/error/401 (and restoring it on dismiss) is **not implemented** — no `@FocusState`; documented in source and README. Carry as the live part of the host focus debt (H-03); real VoiceOver/TalkBack NOT RUN.
3. **L-05 Refusal sheet details — RESOLVED.** The reason is now a wrapping multiline AppKit editor (96 pt, grows internally) with a persistent visible “What is wrong” label, placeholder “Say what is wrong”, a 2 pt `act` editing ring, helper association, Cancel full `p.soft` border, and bottom padding raised to 14 pt; the container label that disagreed (“Refuse this change?”) was removed so the visible heading “What is wrong?” is the title. Verified in source and refreshed refuse-empty/refuse-reason renders (the long reason now wraps to two lines). Device bottom safe-area inset remains a device check (NOT RUN).
4. **L-06 Signed-out wording — RESOLVED.** Copy is now neutral: “This key isn’t accepted. Restart the app with a valid key to keep reviewing.” and the primary action is “Quit app”; verified in `LiveUI.swift:146/161` and the refreshed signed-out and bad-key renders.
5. **L-07 Live Activity scope — RESOLVED.** Live Activity now says “Approved, Refused and Added count this session on this Mac only.” (`SettingsScreen.swift:147`); the demo-only note stays hidden in live. Verified in source; refreshed settings render exists.
6. **L-08 Evidence — refreshed, gaps narrowed.** `mobile/out/mvp-live-shots/` now has 27 files: 24 live PNGs, `live-smoke.json` (11/11), `gui-action-signout-confirm.json` (4/4) and `gui-action-refuse-modal.json` (5/5). The sheet’s focus/keys/Escape and the sign-out confirm are now covered by real-window scripted checks, not only source. Still NOT RUN / not eyeballed: a human VoiceOver/TalkBack walk, device keyboard/Tab order on iOS/Android, production HTTPS/TLS, Keychain/Keystore, revocation, device builds and real server error mapping; the confirm alert and sheet are native/overlay surfaces not present in the offscreen PNGs (use `run.sh live URL KEYFILE` to eyeball them); refreshed dark renders were not individually re-eyeballed by me.

**Live verdict (re-checked).** The live extension is honest and well-scoped: it keeps data when a refresh fails, shows nothing when signed out or before the first load, maps “a no needs a reason” to the web’s “What is wrong?” sheet, and never displays the key. **No P0. Both live P1s are fixed and verified** — L-01 by the native confirm alert (4/4 scripted real-window checks) and L-02 by a disabled/accessibility-hidden shell, store send guard, swallowed Cmd+1–4/Tab, auto-focused AppKit reason editor with 2 pt ring, Escape closes only the sheet (5/5 checks). P2s: L-04, L-05, L-06, L-07 resolved; L-01’s residual is the out-of-scope in-app re-auth; **L-03 remains partial** (raw transport jargon comes from the core); L-04’s focus moves and the host H-02/H-03 accessibility P1s remain open. Live is a macOS host demo against a local seeded server: production transport, TLS, Keychain, device builds, real screen-reader/keyboard walks and Dynamic Type are **NOT RUN**; human review remains **PENDING**. No device or production-readiness claim is made.

**Freeze note (mvp-swift, final).** `mobile/swift/Mvp` is frozen as reviewed — no further edits after the L-01/L-02 re-check. Evidence set unchanged: `mobile/out/mvp-live-shots` (27 files), fixture suite 20 PASS / 0 FAIL / 4 NOT RUN / 1 PENDING, live smoke 11/11, GUI actions 4/4 and 5/5. The dimmed tab-bar sliver under the refusal sheet’s bottom edge is left as an **accepted host cosmetic** (the shell is disabled and accessibility-hidden, so it is not functional); it is recorded here and in the Swift README debt. No device, VoiceOver/TalkBack, Dynamic Type or production transport claim is made. Open items at freeze: the 3 host P1s (H-02, H-03, H-04), live P2 residual L-03 (raw transport jargon from the core, no in-app re-auth), the focus-move part of L-04/H-03, and evidence gaps L-08/H-11–H-13 (human eyeball of the native alert/sheet, refreshed dark renders, scroller verification). Human design sign-off remains **PENDING**.
