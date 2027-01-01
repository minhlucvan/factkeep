# Android live Journal route — round 8 evidence (task-36, 2026-12-31)

**Status: PASS on the Android 16 / API 36 arm64-v8a emulator against a fresh real lab server.**
This is emulator evidence, not a device, release or store claim. TalkBack is not installed, so
spoken labels and focus order are **NOT RUN**; labels and the busy live region are only checked in UI XML.

## Artifacts / environment

| Item | Value |
| --- | --- |
| Debug APK (installed, walked) | ¤mobile/out/android/target/app-debug-live.apk¤ — **26,290,593 bytes**, sha256 ¤4a31341035b573c9eb082a304040c512f8405e418bdc1641f72a10019a9ae506¤ (hash of the installed base.apk matched) |
| Release R8 APK | ¤mobile/out/android/target/app-release-r8.apk¤ — **15,413,140 bytes**, sha256 ¤9138fe2d2c367917f1ea68ee9c6cf85b5a89b9fd15d06d63cbf84d5370daacf9¤ (built; Journal not walked on R8) |
| History | r7 debug 26,061,217 B ¤3963a8f3…¤, release 15,200,148 B ¤ac775df5…¤; r6 debug 25,930,145 B ¤62a5f1dc…¤, release 15,085,460 B ¤b3161b85…¤; r5 debug 25,815,457 B ¤8ff700ad…¤, release 14,987,156 B ¤138d8e4c…¤; r5 perf build 25,821,854 B ¤1fd72100…¤; r4 25,733,537 B ¤931e3cc5…¤; r3 25,836,495 B ¤699e488a…¤; r2 ¤app-debug-rust.apk¤ 25,769,789 B ¤588bbc02…¤ |
| Emulator | ¤fk-api36¤ (Android 16 / API 36, arm64-v8a, headless), serial ¤emulator-5554¤; final font_scale 1.0, night no, rotation 0 |
| Lab | fresh ¤mobile/live/serve.sh --dir /tmp/fk-r8-android-live --port 4722¤, ¤adb reverse tcp:4722 tcp:4722¤; person key read from ¤/tmp/fk-r8-android-live/person.key¤ (never printed, committed or screenshotted; cleared from the form on connect). The 4700/4703/4717 labs were not touched. |
| Server libraries | existing ¤app/target/jniLibs¤ .so (timestamp 08:46, task-34 build); ¤scripts/build-rust.sh¤ was **not** run |

## What changed (¤mobile/android/mvp/¤)

| Piece | Change |
| --- | --- |
| Model / JSON | ¤AppState.kt¤: ¤JournalEntryItem(id, whenLabel, day, sentence, act, by, title, pageKey)¤, ¤JournalState(entries, complete)¤, ¤AppState.journal: JournalState? = null¤. ¤StateJson.kt¤ parses ¤journal¤ (absent/null → null; ¤when¤ → whenLabel; ¤pageKey¤ as-is; empty strings kept; order kept); existing parsing intact. Fixture JSON carries ¤"journal": null¤. |
| Events | ¤AppEvents.kt¤: ¤OpenJournal¤ → ¤{"type":"openJournal"}¤; ¤parseEvent¤ round-trips it (extra members tolerated, unknown types → null). ¤AppViewModel.onEvent¤: live-only — fixture mode returns early (like Search/thread events); live mode dispatches through the existing off-main ¤Dispatchers.IO¤ + ¤LiveCallGate¤ + ¤busy¤ path. ¤LiveEngine¤ unchanged. |
| Today entry | ¤TodayScreen` passes ¤onJournal = { onEvent(AppEvent.OpenJournal) }¤ only when ¤state.connection != null¤. ¤FkTopBar¤ (`FactkeepChrome.kt`) gained optional ¤onJournal¤ (and ¤onReload¤) slots: Today renders a 48×48 dp clock/history ¤FkIconButton(FkIcon.Journal, label = "Journal", iconSize = 20.dp)¤ **beside** the Search icon, before the Live chip; every other topbar is unchanged. ¤FactkeepIcons.kt¤ adds the ¤Journal¤ glyph (clock hands + circular arrow). Fixture Today has neither icon. |
| Journal screen | new ¤ui/screens/JournalScreen.kt¤: ¤FkTopBar("Journal", onBack=Back, live=…, onReload={ OpenJournal })¤; subtitle ¤Everything that happened, the newest first¤; entries in server order grouped by **consecutive** ¤entry.day¤ labels (¤journalGroups¤), each group headed by ¤FkSectionHeading(day)¤; row = ¤sentence¤ (primary, ¤rowTitle¤) + ¤when¤ (soft meta); clickable only when ¤pageKey¤ is non-empty → ¤OpenPage(pageKey)¤; static otherwise; empty state ¤Nobody did anything yet.¤; while busy shows ¤Opening…¤ and holds taps; scrollable, dark tokens only, no raw hex. |
| Routing | ¤FactkeepApp.kt¤: ¤"journal" -> JournalScreen(state = stateNow, onEvent = viewModel::onEvent, busy = current.busy)¤; ¤BackHandler¤ enabled for ¤"journal"¤ too; tab bar stays visible; Today passes the journal action. Core owns navigation (OpenPage from a row → page; Back → ¤screen = "journal"¤ with the same entries; Back on Journal → Today and journal cleared; Tab/reset clear it). |
| Tests | new ¤core/JournalJsonTest.kt¤ (5) and ¤ui/screens/JournalGroupsTest.kt¤ (3). |

## Layout, labels and decisions

- **Entry:** live Today shows **Journal** at `[634,128][760,254]` and **Search** at `[760,128][886,254]`,
  both 48×48 dp; the order is Journal then Search then the Live chip. Fixture Today shows neither
  (¤r8-00¤; 4/4 instrumented unchanged).
- **Rows:** one node per row. With a ¤pageKey¤ the row is a button whose ¤contentDescription¤ is the
  sentence and whose click-action hint is **¤Opens the page¤** (¤onClickLabel¤); without a key it is a
  static single-label row with the same ¤contentDescription¤. Rows are ≥ 48 dp high (observed 63.2 dp
  at 1.0 font scale) and show a small chevron only when clickable.
- **Day groups:** consecutive equal ¤entry.day¤ labels share a group and the server order is kept; a
  later row with the same label does not merge into an earlier group (unit-tested). A blank day forms
  a header-less group. Headers use the section-heading style and heading semantics.
- **Reload action (decision):** the Journal topbar also has a 48×48 dp **Reload** icon (¤FkIcon.Restore¤,
  label ¤Reload¤) dispatching ¤openJournal¤. The core documents that calling ¤openJournal¤ again on the
  Journal reloads; the task asks for a reachable busy label, and without a trigger on the Journal
  screen the busy state is unreachable (the core sets ¤screen = "journal"¤ only after the first fetch
  succeeds). This adds no event/state beyond the contract; every other topbar is unchanged.
- **Busy:** while the live call is in flight the subtitle area shows ¤Opening…¤ (polite live region)
  and rows are not clickable; the existing entries stay visible until the core answers. On loopback
  the label is too fast to catch without help, so a temporary delay proxy (¤127.0.0.1:4799¤ →
  ¤4722¤, 4.0 s delay only on ¤/v1/journal¤, ¤adb reverse tcp:4799 tcp:4799¤) was used for the busy
  capture (`r8-12`); it was then stopped, the 4799 reverse removed, and the app reconnected directly
  to 4722.
- **200% font scale:** rows wrap and grow (¤You approved How we work here¤ 375.6×129.7 dp; ¤writer wrote
  Chioggia¤ 375.6×91 dp), the subtitle and day header wrap, no clipping seen (`r8-10`).
- **Empty state:** ¤Nobody did anything yet.¤ (web copy) is implemented; not seen on device because
  the fresh lab always had 3–4 entries.
- **No "Show older", filter, or by-kind view:** the response's ¤complete¤ flag is parsed but not drawn;
  pagination/filters are out of scope.

## Emulator walk (fresh lab 4722, debug APK `4a313410…`)

Connected via Settings (`http://127.0.0.1:4722` + key) → live Today. Evidence files are PNG + `-ui.xml`
pairs in `mobile/out/android/r8-live-journal/`.

| Step | Evidence | Observed |
| --- | --- | --- |
| Fixture Today | `r8-00-fixture-today` | No Journal or Search action in the fixture topbar |
| Live Today | `r8-01-live-today` | **Journal** `[634,128][760,254]` + **Search** `[760,128][886,254]` (48×48 dp), Live chip, "Good morning, Ana" |
| Open Journal | `r8-02-journal-list` | `Journal`, Live, `Everything that happened, the newest first`, `Today`; rows: `writer wrote How we work here`, `writer wrote Chioggia`, `You wrote price/chioggia` (all clickable, 375.6×63.2 dp); Back + Reload 48×48 dp |
| Tap `writer wrote Chioggia` | `r8-03-page-from-journal` | Live Chioggia Page (Not approved, title, body, Comments) |
| Back from the Page | `r8-04-back-to-journal` | Journal again with the same 3 rows (no refetch) |
| Back on Journal | `r8-05-today-after-journal` | Live Today with Journal + Search icons |
| Inbox → Review | `r8-06-inbox`, `r8-07-review` | 1 waiting: "How we work here" (writer), Waits; Review shows Approve / Refuse / Keep for later |
| Approve | `r8-08-after-approve` | Inbox: "Nothing waits for you"; server journal: 4 entries, top = `people/ana` `did` `How we work here` (01:54:12Z) |
| Today → Journal again | `r8-09-after-approve-journal` | 4 rows, top **`You approved How we work here`**, then `writer wrote How we work here`, `writer wrote Chioggia`, `You wrote price/chioggia`; `journal-after-approve.json` saved |
| 200% font scale | `r8-10-font200-journal` | Rows grow to 375.6×129.7 / 91 dp and wrap; day header + subtitle visible; reset to 1.0 |
| Tap `You wrote price/chioggia` (value key) | `r8-11-value-row-toast` | Stays on Journal; warn toast `That page has no readable text.`; all 4 rows still there |
| Busy label (delay proxy 4799) | `r8-12-busy-reload` | Journal with `Opening…` under the subtitle; 4 rows visible but `clickable=false`; Reload still present |
| After the delayed reload | `r8-13-after-reload` | `Opening…` gone, 4 rows clickable again, same content |
| Final state | `r8-14-final-live-today` | Reconnected directly to 4722; live Today with Journal + Search |

**Server truth** (`GET /v1/journal?limit=50` on 4722): before approval **3** entries, complete true —
writer "How we work here", writer "Chioggia", Ana "price/chioggia"; after approval **4** entries, top
= Ana "How we work here" (the approval act), then the same three (`journal-after-approve.json`).
**Logcat:** `logcat-r8.txt` — 0 `FATAL EXCEPTION` / `AndroidRuntime` lines; installed base.apk sha256
`4a31341035b573c9eb082a304040c512f8405e418bdc1641f72a10019a9ae506` (matches target).

## Tests and builds

| Check | Result |
| --- | --- |
| JVM unit tests | **43/43**, 0 failures/errors: `RustCoreTest` 12, `LiveJsonTest` 6, `SearchJsonTest` 4, `SearchSummaryTest` 5, `ThreadsJsonTest` 4, `LiveCallGateTest` 4, **`JournalJsonTest` 5**, **`JournalGroupsTest` 3** |
| Instrumented Compose UI tests | **4/4** `FactkeepUiTest` (fixture path, unchanged) on `emulator-5554` |
| `:app:assembleDebug` | **BUILD SUCCESSFUL** → `app-debug-live.apk` 26,290,593 B, sha256 `4a313410…` |
| `:app:assembleRelease` (R8) | **BUILD SUCCESSFUL** → `app-release-r8.apk` 15,413,140 B, sha256 `9138fe2d…` (not walked) |
| Fixture smoke | `smoke.sh` **20 pass / 0 fail / 4 not run / 1 pending** PASS (`fixture-smoke.txt`) |
| `cargo xtask check` | all 14 checks pass (run after the build dirs were cleaned) |
| `cargo xtask verify` | not run in this task; the lead runs the repo-wide verify |

## Not covered in round 8

- **Pagination / "Show older":** `complete¤ is parsed but not drawn; the app shows the first
  `/v1/journal?limit=50` page. Only 3–4 entries existed on the fresh lab.
- **Filters / by-kind / per-author views:** not implemented (web has Filter, By kind, Show older).
- **Web phrasing differences:** the Android rows draw the core's ready `sentence¤ verbatim and do not
  reproduce the web's extra avatar, kind label, place text or "Show older"; the core's sentence was not
  compared word-for-word against a rendered web page in this task.
- **Failed `openJournal` on device:** the core keeps the screen/journal and sets warn toast
  `Couldn't open the journal: …`; covered by core/JVM tests, not walked on the emulator.
- **`openJournal` when not ready / blank journal screen:** ignored by the core; not walked.
- **Empty journal (`Nobody did anything yet.`):** implemented but not seen on device (lab always had
  entries).
- **Dark mode of the Journal, rotation on Journal, 200% for the empty/busy states:** not exercised
  (200% was covered on the populated list).
- **Busy on the first open from Today:** the core switches to Journal only after the fetch, so
  `Opening…¤ is only observable on reload (captured via the delay proxy); a slow first open shows
  Today (with taps held by the busy guard), not Journal's busy label.
- **Journal on the R8 release APK; HTTPS/TLS; physical device; store signing; iOS; performance of
  the new screen; human design/UX review (PENDING).**
