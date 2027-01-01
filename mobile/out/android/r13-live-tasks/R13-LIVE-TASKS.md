# Android live Tasks route — round 13 evidence (task-52, 2026-12-31)

**Status: PASS on the Android 16 / API 36 arm64-v8a emulator against a fresh real lab server.**
This is emulator evidence, not a device, release or store claim. TalkBack is not installed, so
spoken labels and focus order are **NOT RUN**; labels are only checked in UI XML.

## Artifacts / environment

| Item | Value |
| --- | --- |
| Debug APK (installed, walked) | `mobile/out/android/target/app-debug-live.apk` — **27,765,153 bytes**, sha256 `0b89daf01817f12ce43e43043d92e6980d16667e06b4afc98986399ff9786bc7` (installed base.apk hash matched) |
| Release R8 APK | `mobile/out/android/target/app-release-r8.apk` — **16,822,164 bytes**, sha256 `5e1026fe9e776a2283c58bffbad95f9f13ff59090bcec0a0186c46cd86186e5c` (built; Tasks not walked on R8) |
| History | r12 debug 27,158,945 B `6305af78…`, release 16,248,724 B `b518cd03…`; r11 debug 27,027,873 B `c745a266…`, release 16,117,652 B `c2d1c237…`; r10 debug 26,732,961 B `ecd1e9d5…`, release 15,839,124 B `5811ff0b…`; r9 debug 26,487,201 B `28f2c8e2…`, release 15,593,364 B `81f02916…`; r8 debug 26,290,593 B `4a313410…`, release 15,413,140 B `9138fe2d…`; r7 debug 26,061,217 B `3963a8f3…`, release 15,200,148 B `ac775df5…`; r6 debug 25,930,145 B `62a5f1dc…`, release 15,085,460 B `b3161b85…`; r5 debug 25,815,457 B `8ff700ad…`, release 14,987,156 B `138d8e4c…`; r5 perf build 25,821,854 B `1fd72100…`; r4 25,733,537 B `931e3cc5…`; r3 25,836,495 B `699e488a…`; r2 `app-debug-rust.apk` 25,769,789 B `588bbc02…` |
| Emulator | `fk-api36` (Android 16 / API 36, arm64-v8a, headless), serial `emulator-5554`; final font_scale 1.0, night no, rotation 0 |
| Lab | fresh `mobile/live/serve.sh --dir /tmp/fk-r13-android-live --port 4786` (port verified free, ownership verified; not 4760–4775, 4780–4783, 4785), `adb reverse tcp:4786 tcp:4786`; person key from `/tmp/fk-r13-android-live/person.key` (never printed/committed/screenshotted; cleared from the form on connect). The lab dir was reset once before the walk so B could be seeded by the writer key (see Seed). |
| Server libraries | existing `app/target/jniLibs` .so (observed timestamp 10:56, task-50 build); `scripts/build-rust.sh` was **not** run |

## What changed (`mobile/android/mvp/`)

| Piece | Change |
| --- | --- |
| Model / JSON | `AppState.kt`: `TaskLineItem(key, title, where, whereLabel, forName, askedBy, pageTitle, made, madeMore, until)`, `TaskGroupItem(name, lines)`, `TaskBoardState(groups, total: Int, complete, more)`, `TaskRefItem(key, title)`, `TaskStepItem(version: Int, whenLabel, byName, action, words)`, `TaskDetailState(key, title, where, whereLabel, goal, forName, askedBy, askedWhen, pageKey, pageTitle, until, note, made, blockedBy, needsYes, missing, steps)`; `AppState.taskBoard`, `AppState.task`. `StateJson.kt` parses `taskBoard` and `task` tolerantly (absent/null → null; missing fields → "" / empty / 0 / false; `when` → whenLabel; order kept); fixture yields both null. |
| Events | `AppEvents.kt`: `OpenTasks` → `{"type":"openTasks"}`; `OpenTask(task)` → `{"type":"openTask","task":"<full key>"}`; `parseEvent` round-trips both (missing/non-string task → null). `AppViewModel.onEvent`: live-only (fixture returns early); live dispatches through the existing off-main `Dispatchers.IO` + `LiveCallGate` + `busy` guard. |
| Routing / shell | `FactkeepApp.kt`: `"tasks" -> TasksScreen(…)`, `"task" -> TaskScreen(…)` (same shell as Trust: tab bar stays visible); `BackHandler` covers both; no 6th topbar icon. |
| Today entry (live only) | At the end of "Your day" (after the tasks list or "Nothing planned for this week."), a hairline and a 48 dp clickable row **All tasks** with a chevron, one node labelled `All tasks` (Button role, action hint "Opens tasks"), dispatching `OpenTasks`. Hidden in fixture; existing Today task rows and the 5 topbar icons unchanged. |
| TasksScreen.kt | Topbar Back + `Tasks` + Reload (48 dp; Reload dispatches `Refresh`, re-fetching the current screen); in-content heading `Tasks`, subtitle `All tasks of all pages`, count line (`3 tasks` / `1 task` / `No tasks`), optional `Not all tasks are shown.` when `more`; per group a heading (group name, heading semantics) and rows: title (semibold) + `whereLabel` chip (grey To do/Dropped, blue In work, yellow Waits for a yes, green Done via FactkeepTokens) + soft meta; clickable rows (chevron, `OpenTask(key)`), >= 48 dp, hairline dividers; empty board `Nobody asked for anything yet.`; busy `Opening…`. |
| TaskScreen.kt | Topbar Back + `Task` + Reload; `whereLabel` chip; title (wraps, heading); meta `For {forName} · asked by {askedBy}, {askedWhen}`; place line `On {pageTitle}` / `Until {until}` / `On X · until Y`; goal paragraphs (blank-line split, wrap); sections only when non-empty: `What happened (n)` (action semibold, soft `by {byName} · {when}`, optional words paragraph; a11y label e.g. `started it. by You, just now.`), `What came out of it (n)`, `Needs a yes (n)`, `Waits for (n)`, `Missing results (n)`, `Note`. ALL static: no page/task links, no tick/state menu, no actions; section rows >= 48 dp; hairline dividers. |
| Helpers | pure helpers: `taskCountText`, `tasksStatusText`, `taskRowMeta`, `taskRowLabel`, `taskWhereTone` (grey/blue/yellow/green), `taskDetailMeta`, `taskDetailPlace`, `taskGoalParagraphs`, `taskStepMeta`, `taskStepLabel`. Unit-tested. |
| Tests | new `TasksJsonTest` (6), `TaskDetailJsonTest` (4), `TasksLabelsTest` (6). |

## Seed (fresh 4786, 3 tasks, as the person except B)

- A via person key: `{name:"compare-offers", title:"Compare the two offers", goal:"Compare the two offers\n\nCheck both offers line by line.\n\nSay which one is better and why.", for:"agents/writer", page:"notes/chioggia", after:[]}`.
- C via person key: `{name:"tidy-notes", title:"Tidy the notes", goal:"Tidy the notes\n\nPut the notes in order.", after:[]}`.
- B via the **writer** (agent) key: `{name:"check-price", title:"Check the price of Chioggia", goal:"Check the price of Chioggia\n\nMake sure the price is still 50.", for:"people/ana", until:"2027-01-15", after:[]}` (so `askedBy` is writer, as the walk asks).
- `/v1/tasks`: total 3, complete true, 3 lines — check-price (for people/ana, asked_by agents/writer, until 2027-01-15), compare-offers (for agents/writer, asked_by people/ana, page notes/chioggia), tidy-notes (no for, asked_by people/ana); all `is: to_do`. `/v1/task` stories each have one step (open, by the asker); goals carry the title line + paragraphs (the core strips the leading title line in the detail goal).

## Layout, labels and decisions

- **Today (live):** 5 topbar icons unchanged + **All tasks** row at the end of "Your day":
  `All tasks` `[47,1445][1033,1571]` = 375.6×48 dp, clickable, Button, chevron, hairline above; fixture Today has no such row
  (`r13-00` vs `r13-01`). No 6th topbar icon was added.
- **Tasks list:** topbar Back + `Tasks` + Reload (48×48 dp), in-content heading `Tasks`, subtitle
  `All tasks of all pages`, count `3 tasks`; groups `You` → `writer` → `Nobody yet` (core order); rows
  375.6×69.7 dp, clickable, chevron, one node each:
  `Check the price of Chioggia. To do. asked by writer.`, `Compare the two offers. To do. asked by You, on Chioggia.`,
  `Tidy the notes. To do. asked by You.`. Visible meta is `asked by … · on … · until … · made … · and N more`
  with empty parts omitted; chips: To do / Dropped grey, In work blue, Waits for a yes yellow, Done green
  (helper `taskWhereTone`; only "To do" was seen live, the others are unit-tested).
- **Task detail:** topbar Back + `Task` + Reload; To do chip; title; meta `For writer · asked by You,
  4 min ago` (A), `For You · asked by writer, 4 min ago` (B), `For Nobody yet · asked by You, 5 min ago`
  (C); place line `On Chioggia` (A), `Until 2027-01-15` (B), absent (C); goal paragraphs (`Check both
  offers line by line.` / `Say which one is better and why.` for A; `Make sure the price is still 50.` for
  B; `Put the notes in order.` for C); `What happened (1)` with one static step row
  `started it. by You, 4 min ago.` (A, 375.6×63.2 dp) / `started it. by writer, 4 min ago.` (B) /
  `started it. by You, 5 min ago.` (C). All static; no page/task links, no tick/state menu, no actions;
  the tab bar stays visible (same shell as Trust).
- **200% font scale:** list rows grow/wrap to 375.6×164.2 dp (B), 375.6×130.0 dp (A), 375.6×97.5 dp (C)
  (`r13-07`); detail title/meta/goal wrap and the step row grows to 375.6×91.0 dp (`r13-08`); no clipping
  seen; reset to 1.0.
- **Empty/more copy:** `Nobody asked for anything yet.`, `Not all tasks are shown.` and the `1 task` /
  `No tasks` count forms are implemented; the fresh board had 3 tasks and `more false`, so only `3 tasks`
  was seen live (the other forms are unit-tested).
- **Ref sections / Note:** `What came out of it`, `Needs a yes`, `Waits for`, `Missing results` and `Note`
  are only emitted when non-empty; the seeded tasks had no refs and no note, so these sections were
  not seen on device (parsing + helper labels are unit-tested).
- **Reload / busy:** Reload on both screens dispatches `Refresh` (the core re-fetches the current
  screen); `Opening…` (polite live region) and tap-holding are implemented; loopback was fast and no
  delay proxy was used, so neither was captured (busy label pattern is the same as Trust/Members).

## Emulator walk (fresh lab 4786, debug APK `0b89daf0…`)

Connected via Settings (`http://127.0.0.1:4786` + key) → live Today. Evidence files are PNG + `-ui.xml`
pairs in `mobile/out/android/r13-live-tasks/`.

| Step | Evidence | Observed |
| --- | --- | --- |
| Fixture Today | `r13-00-fixture-today` | Fixture Today; no `All tasks` row |
| Live Today | `r13-01-live-today-all-tasks` | 5 icons (Journal/Search/Graph/Members/Trust) + `All tasks` row `[47,1445][1033,1571]` (375.6×48 dp, clickable=true) |
| Tap `All tasks` | `r13-02-tasks-list` | `Tasks` (topbar), Live, `Tasks` heading, `All tasks of all pages`, `3 tasks`, groups `You` / `writer` / `Nobody yet`; rows `Check the price of Chioggia. To do. asked by writer.` [47,555][1033,738], `Compare the two offers. To do. asked by You, on Chioggia.` [47,844][1033,1027], `Tidy the notes. To do. asked by You.` [47,1133][1033,1316] (all clickable, 375.6×69.7 dp); Back + Reload 48×48 dp |
| Open A | `r13-03-task-detail` | `To do` chip, `Compare the two offers`, `For writer · asked by You, 4 min ago`, `On Chioggia`, goal paragraphs, `What happened (1)`, step `started it. by You, 4 min ago.` [47,839][1033,1005] (375.6×63.2 dp, static); no ref sections/note (none seeded) |
| Back → board | `r13-05-back-tasks` | Same board: `3 tasks`, same 3 rows (board kept, no refetch) |
| Back → Today | `r13-06-back-today` | Live Today with `All tasks` row (`[47,1445][1033,1571]`) and 5 icons |
| Reopen board → B | `r13-04-task-b` | `To do`, `Check the price of Chioggia`, `For You · asked by writer, 4 min ago`, `Until 2027-01-15`, goal `Make sure the price is still 50.`, `What happened (1)`, step `started it. by writer, 4 min ago.` [47,764][1033,930] |
| Back → board → C | `r13-04b-task-c` | `To do`, `Tidy the notes`, `For Nobody yet · asked by You, 5 min ago`, goal `Put the notes in order.`, `What happened (1)`, step `started it. by You, 5 min ago.`; no place line |
| 200% list | `r13-07-font200-tasks-list` | Rows wrap/grow: B 375.6×164.2 dp, A 375.6×130.0 dp, C 375.6×97.5 dp; groups still readable |
| 200% detail A | `r13-08-font200-task-detail` | Title/meta/goal wrap; step `started it. by You, 5 min ago.` 375.6×91.0 dp; no clipping; reset to 1.0 |
| Final state | `r13-09-final-live-today` | Back ×2 → live Today with `All tasks` row |

**Server truth** (`/v1/tasks` + `/v1/task` on 4786, saved as `tasks-server.json`, `task-compare-offers.json`,
`task-check-price.json`, `task-tidy-notes.json`): total 3, complete true; lines as in Seed; task stories
one step each (open, by the asker); goals include the title line + paragraphs. **Logcat:** `logcat-r13.txt`
— 0 `FATAL EXCEPTION` / `AndroidRuntime` lines; installed base.apk sha256
`0b89daf01817f12ce43e43043d92e6980d16667e06b4afc98986399ff9786bc7` (matches target).

## Tests and builds

| Check | Result |
| --- | --- |
| JVM unit tests | **99/99**, 0 failures/errors: `RustCoreTest` 12, `LiveJsonTest` 6, `SearchJsonTest` 4, `SearchSummaryTest` 5, `ThreadsJsonTest` 4, `JournalJsonTest` 5, `JournalGroupsTest` 3, `GraphJsonTest` 5, `GraphLabelsTest` 6, `MembersJsonTest` 5, `MembersLabelsTest` 5, `TrustJsonTest` 5, `TrustLabelsTest` 6, `PageHistoryJsonTest` 5, `PageHistoryLabelsTest` 3, `LiveCallGateTest` 4, **`TasksJsonTest` 6**, **`TaskDetailJsonTest` 4**, **`TasksLabelsTest` 6** |
| New XML files | `TEST-dev.factkeep.mobile.mvp.core.TasksJsonTest.xml`, `TEST-dev.factkeep.mobile.mvp.core.TaskDetailJsonTest.xml`, `TEST-dev.factkeep.mobile.mvp.ui.screens.TasksLabelsTest.xml` (in `mobile/out/android/test-results/`) |
| Instrumented Compose UI tests | **4/4** `FactkeepUiTest` (fixture path unchanged) on `emulator-5554` |
| `:app:assembleDebug` | **BUILD SUCCESSFUL** → `app-debug-live.apk` 27,765,153 B, sha256 `0b89daf0…` |
| `:app:assembleRelease` (R8) | **BUILD SUCCESSFUL** → `app-release-r8.apk` 16,822,164 B, sha256 `5e1026fe…` (not walked) |
| Fixture smoke | `smoke.sh` **20 pass / 0 fail / 4 not run / 1 pending** PASS (`fixture-smoke.txt`) |
| `cargo xtask check` | all 14 checks pass (run after the build dirs were cleaned) |
| `cargo xtask verify` | not run in this task; the lead runs the repo-wide verify |

## Not covered in round 13

- **Read-only Tasks:** no task creation/editing/assigning, no tick/state menu, no page/task links, no
  actions on the detail; list rows only open the task story.
- **Other board states/labels:** all 3 seeded tasks were `To do` in groups `You`, `writer`, `Nobody yet`;
  `In work` / `Waits for a yes` / `Done` / `Dropped` chips, `more > 0` + `Not all tasks are shown.`, the
  empty board (`Nobody asked for anything yet.`), `1 task` / `No tasks` count forms were not seen live
  (unit-tested helpers only).
- **Ref sections and `Note`:** `What came out of it`, `Needs a yes`, `Waits for`, `Missing results` and
  `Note` were empty for the seeded tasks and not seen on device; parsing and helper labels are unit-tested.
- **Reload / busy:** `Opening…` and the in-flight tap hold were not captured (loopback fast; no delay
  proxy). Reload dispatches `Refresh` to re-fetch the current screen; not exercised on device.
- **Failure paths:** a failed `openTasks` (warn `Couldn't open tasks: …`, keeps screen/state) and a
  failed `openTask` (keeps the board + screen tasks, warn `Couldn't open the task: …`) are core/JVM only;
  `openTask` outside the board / when not ready is ignored by the core.
- **Back semantics:** seen on device: task → board (same board), board → Today; opening B/C from the
  board also worked. The board is only re-fetched by Reload, not on Back.
- **Dark mode/rotation, 200% for detail ref sections/note, TalkBack speech/focus (labels and headings
  only in UI XML), Tasks on the R8 release APK, HTTPS/TLS, physical device, store signing, iOS,
  performance, human design/UX review (PENDING).**

---

## Lead addendum (independent re-walk, final APK, fresh lab 4812)

- Lead installed the final debug APK (`27,765,153 B`, sha256 `0b89daf0…`, installed hash matched),
  cleared app data (`pm clear`) and connected to a fresh **4812** lab seeded with 3 tasks: A `Compare
  the two offers` for writer on `notes/chioggia` with a 2-paragraph goal; B `Check the price of
  Chioggia` for Ana asked by writer, `until 2027-01-15`; C `Tidy the notes` with no for.
- Walk: Today (5 icons + `All tasks` row `[47,1445][1033,1571]`, 375.6×48 dp) → Tasks (`3 tasks`;
  groups `You` / `writer` / `Nobody yet`; labels incl. `Compare the two offers. To do. asked by You,
  on Chioggia.`) → Task detail (`To do`, title, `For writer · asked by You, just now`, `On Chioggia`,
  two goal paragraphs, `What happened (1)` → `started it. by You, just now.`) → Back → same board →
  Back → Today. Server `/v1/tasks` (3 lines) + `/v1/task` (for `agents/writer`, asked_by
  `people/ana`, page `notes/chioggia`, 1 step) matched; 0 `FATAL EXCEPTION`.
- Lead evidence in this folder: `lead-live-today.png`, `lead-tasks-list.png` + `lead-tasks-list-ui.xml`,
  `lead-task-detail.png` + `lead-task-detail-ui.xml`, `lead-back-today.png`, `lead-tasks-server.json`,
  `lead-task-server.json`. Lead also re-ran the Swift smokes/snapshot on fresh labs; see
  `mobile/out/mvp-live-tasks/R13-TASKS.md`.
- Not changed by the lead: JVM 99/99 + UI 4/4 on the agent build; R8 release not walked.
