# Android page history/versions — round 12 evidence (task-48, 2026-12-31)

**Status: PASS on the Android 16 / API 36 arm64-v8a emulator against a fresh real lab server.**
This is emulator evidence, not a device, release or store claim. TalkBack is not installed, so
spoken labels and focus order are **NOT RUN**; labels are only checked in UI XML.

## Artifacts / environment

| Item | Value |
| --- | --- |
| Debug APK (installed, walked) | `mobile/out/android/target/app-debug-live.apk` — **27,158,945 bytes**, sha256 `6305af78bcad8d42fec80646363bf3c57e83c7997b9638e6dde3ea7102a4b349` (hash of the installed base.apk matched) |
| Release R8 APK | `mobile/out/android/target/app-release-r8.apk` — **16,248,724 bytes**, sha256 `b518cd03561a2683a5b349d5db22538cbddcd679ad0eb78bc696b755caeb46e1` (built; History not walked on R8) |
| History | r11 debug 27,027,873 B `c745a266…`, release 16,117,652 B `c2d1c237…`; r10 debug 26,732,961 B `ecd1e9d5…`, release 15,839,124 B `5811ff0b…`; r9 debug 26,487,201 B `28f2c8e2…`, release 15,593,364 B `81f02916…`; r8 debug 26,290,593 B `4a313410…`, release 15,413,140 B `9138fe2d…`; r7 debug 26,061,217 B `3963a8f3…`, release 15,200,148 B `ac775df5…`; r6 debug 25,930,145 B `62a5f1dc…`, release 15,085,460 B `b3161b85…`; r5 debug 25,815,457 B `8ff700ad…`, release 14,987,156 B `138d8e4c…`; r5 perf build 25,821,854 B `1fd72100…`; r4 25,733,537 B `931e3cc5…`; r3 25,836,495 B `699e488a…`; r2 `app-debug-rust.apk` 25,769,789 B `588bbc02…` |
| Emulator | `fk-api36` (Android 16 / API 36, arm64-v8a, headless), serial `emulator-5554`; final font_scale 1.0, night no, rotation 0 |
| Lab | fresh `mobile/live/serve.sh --dir /tmp/fk-r12-android-live --port 4766`, `adb reverse tcp:4766 tcp:4766`; person key read from `/tmp/fk-r12-android-live/person.key` (never printed, committed or screenshotted; cleared from the form on connect). The 4700/4703/4717/4722/4732/4742/4752 labs were not touched. **Note:** all factkeep lab processes (including this one) were stopped externally at ~10:22 while the first connect was in flight; the 4766 lab was restarted on the same data dir/port/keys and the app reconnected. |
| Server libraries | existing `app/target/jniLibs` .so (timestamp 10:19, task-46 build); `scripts/build-rust.sh` was **not** run |

## What changed (`mobile/android/mvp/`)

| Piece | Change |
| --- | --- |
| Model / JSON | `AppState.kt`: `PageVersionItem(version: Int, from: Int, by, whenLabel, current, folder)`; `PageDoc.history: List<PageVersionItem> = emptyList()`. `StateJson.kt` parses `page.history` (absent → empty; `when` → whenLabel; `from` absent defaults to `version`; order kept; every `pages[]` entry uses the same parser). Existing parsing intact. Fixture pages carry `"history": []`. |
| UI (PageScreen.kt) | After the comments section, live only (`state.connection != null`) and only when `page.history` is non-empty: heading `History (N)` (`FkSectionHeading`, N = history size), newest-first rows in the order given, hairline dividers, static non-interactive rows (no clickable, no chevron, no event/route change). Each row: primary `Version {version}` when `from == version` else `Versions {from}–{version}` (en dash, semibold); a small green `Current` chip when `current`; soft meta `by {by} · {when}` (empty parts omitted) with ` · from {folder}` appended when `folder` is non-empty. One `contentDescription` per row, e.g. `Version 2, current. by Ana, 5 min ago.` / `Version 1. by writer, 9 min ago.`; ≥ 48 dp; dark/light tokens only; no raw hex. Fixture pages have `history: []` and no connection → no History section (render exactly as before). |
| Helpers | pure helpers in `PageScreen.kt`: `pageHistoryTitle(version, from)` (Version / Versions A–B), `pageHistoryMeta(entry)`, `pageHistoryLabel(entry)` (spoken sentence incl. ", current"). Unit-tested. |
| Tests | new `core/PageHistoryJsonTest.kt` (5) and `ui/screens/PageHistoryLabelsTest.kt` (3). No event, model of other screens, routing or topbar changes. |

## Layout, labels and decisions

- **Where:** the History section sits after Comments (and after the comments/thread content / "No comments
  yet."), live mode only, when `page.history` is non-empty. Heading `History (1)` / `History (2)` with
  heading semantics. Fixture pages show nothing new (`r12-00`; 4/4 instrumented unchanged).
- **Rows:** newest first in the order given, one static labelled node per row, ≥ 48 dp (observed
  `Version 2, current` row 375.6×69.7 dp; `Version 1` row 375.6×63.2 dp at 1.0 font), hairline divider
  between rows, no clickable, no chevron, no tap event. Observed labels: `Version 1, current. by writer,
  4 min ago.`; `Version 2, current. by Ana, 2 min ago.`; `Version 1. by writer, 7 min ago.`.
- **Text:** `Version N` when `from == version`, else `Versions A–B` (en dash); the green `Current` chip
  marks the page's current version; meta is `by {by} · {when}` (empty parts omitted) plus
  ` · from {folder}` when `folder` is non-empty. The spoken row label uses commas and a trailing period
  (e.g. `Version 2, current. by Ana, just now.`); the visible chip and meta are inside the single row node.
- **200% font scale:** rows grow and wrap (`Version 2, current` 375.6×97.5 dp; `Version 1` 375.6×91.0 dp;
  both fully visible in `r12-08b`); no clipping seen. Reset to 1.0 afterwards.
- **Core behavior found during the walk (important):** after the CLI edit as Ana, **Back → Today →
  Chioggia again re-opened the page at the remembered version 1** (the core's `open_page` requests
  `page_versions[page]`; that memory is cleared only by a fresh session/sign-out, and a new version is
  re-read by `refresh()` while a page is open). So `r12-04` / `r12-05` show History (2) with the old body
  and `Version 1, current`, `Version 2` not current. The expected v2-current state was obtained in a
  **fresh session** (restart app → Settings → connect 4766): the server's newest version is read and
  `current` moves to v2 (`r12-07`: body `It is sweet, salty and crisp.`, History (2): `Version 2,
  current. by Ana` then `Version 1. by writer`). The in-app `refresh`-while-a-page-is-open path (live
  error banner Retry) and the core's plain-reopen behavior are documented here; no core changes were made.
- **Today after Ana's own edit:** `/v1/today` news list was empty (`Nothing new.` — "Went without you"
  excludes the signed-in person's own change), so the fresh session reached the page through **Search**
  (`chioggia` → `Open Chioggia. Ana · 2 min ago` → page). `r12-06` is Today after the edit; the final
  emulator state is left on the Chioggia page with History (2) for easy verification.
- **Merged lines (`Versions A–B`):** not produced live (the two seeded saves were by different authors:
  writer then Ana, so the server kept two separate lines); the label is covered by unit tests only.

## Emulator walk (fresh lab 4766, debug APK `6305af78…`)

Connected via Settings (`http://127.0.0.1:4766` + key) → live Today. Evidence files are PNG + `-ui.xml`
pairs in `mobile/out/android/r12-live-history/`.

| Step | Evidence | Observed |
| --- | --- | --- |
| Fixture Today | `r12-00-fixture-today` | Fixture Today; no live chrome |
| Live Today | `r12-01-live-today` | Live Today with Journal + Search + Graph + Members + Trust; "Went without you" has the Chioggia row before the edit |
| Open Chioggia (v1) | `r12-02-chioggia-v1-top` | Page: Not approved, Chioggia, writer · 4 min ago, body `It is sweet, and a little salty.`, Comments, Add a comment, No comments yet., **History (1)** |
| History (1) row | `r12-03-history1` | `Version 1` + green `Current` chip + `by writer · 4 min ago`; node `Version 1, current. by writer, 4 min ago.` [47,1238][1033,1421] (375.6×69.7 dp), `clickable=false` |
| CLI edit as Ana | console: `notes/chioggia version 2 written`; `versions-after.json` | line 5 old → new; server versions: v2 from 2 by `people/ana` (03:24:20Z), v1 from 1 by `agents/writer` (03:19:41Z); page version 2 markdown `It is sweet, salty and crisp.` |
| Back → Today → Chioggia again | `r12-04-reopen-remembered-v1`, `r12-05-history2-remembered-v1-current` | Re-opened at remembered v1: body still old; **History (2)** but rows are `Version 2. by Ana, just now.` (not current) and `Version 1, current. by writer, 4 min ago.` |
| Fresh session (restart + connect) | `r12-06-today-after-edit` | Today: "Went without you" → `Nothing new.` (own edit; `/v1/today` news list empty); Search → `chioggia` → `1 page` / `Open Chioggia. Ana · 2 min ago` |
| Open from Search (v2) | `r12-07-chioggia-v2-fresh` | body `It is sweet, salty and crisp.`; byline `Ana · 2 min ago`; **History (2)**: `Version 2, current. by Ana, 2 min ago.` [47,1238][1033,1421] (375.6×69.7 dp) then `Version 1. by writer, 7 min ago.` [47,1424][1033,1590] (375.6×63.2 dp); both `clickable=false` |
| 200% font scale | `r12-08-font200-history`, `r12-08b-font200-history-both` | Both rows wrap/grow: `Version 2, current. by Ana` 375.6×97.5 dp; `Version 1. by writer` 375.6×91.0 dp; full sentences intact; reset to 1.0 |
| Back ×2 | `r12-09-final-live-today` | Page → Search → Today (live) |
| Final state | `r12-10-final-chioggia-history2` | Left on the live Chioggia page: body `It is sweet, salty and crisp.`; History (2): `Version 2, current. by Ana, 5 min ago.` + `Version 1. by writer, 9 min ago.`; both static |

**Server truth** (`GET /v1/page/versions?key=notes%2Fchioggia` on 4766): before — 1 version, v1 from 1
by agent writer (`versions-before.json`); after — **2 versions, newest first**: v2 from 2 by person
`people/ana` at 03:24:20Z, v1 from 1 by `agents/writer` at 03:19:41Z; `complete true`
(`versions-after.json`). Page text at version 2 contains `It is sweet, salty and crisp.`
**Logcat:** `logcat-r12.txt` — 0 `FATAL EXCEPTION` / `AndroidRuntime` lines; installed base.apk sha256
`6305af78bcad8d42fec80646363bf3c57e83c7997b9638e6dde3ea7102a4b349` (matches target).

## Tests and builds

| Check | Result |
| --- | --- |
| JVM unit tests | **83/83**, 0 failures/errors: `RustCoreTest` 12, `LiveJsonTest` 6, `SearchJsonTest` 4, `SearchSummaryTest` 5, `ThreadsJsonTest` 4, `JournalJsonTest` 5, `JournalGroupsTest` 3, `GraphJsonTest` 5, `GraphLabelsTest` 6, `MembersJsonTest` 5, `MembersLabelsTest` 5, `TrustJsonTest` 5, `TrustLabelsTest` 6, `LiveCallGateTest` 4, **`PageHistoryJsonTest` 5**, **`PageHistoryLabelsTest` 3** |
| Instrumented Compose UI tests | **4/4** `FactkeepUiTest` (fixture path unchanged, no History section) on `emulator-5554` |
| `:app:assembleDebug` | **BUILD SUCCESSFUL** → `app-debug-live.apk` 27,158,945 B, sha256 `6305af78…` |
| `:app:assembleRelease` (R8) | **BUILD SUCCESSFUL** → `app-release-r8.apk` 16,248,724 B, sha256 `b518cd03…` (not walked) |
| Fixture smoke | `smoke.sh` **20 pass / 0 fail / 4 not run / 1 pending** PASS (`fixture-smoke.txt`) |
| `cargo xtask check` | all 14 checks pass (run after the build dirs were cleaned) |
| `cargo xtask verify` | not run in this task; the lead runs the repo-wide verify |

## Not covered in round 12

- **Read-only history:** no restore/rollback, no diff/compare, no opening a version, no paging/"more
  versions" (the whole list the core sends is drawn). Rows never tap or dispatch anything.
- **Merged `Versions A–B` lines:** not produced live (the two seeded saves were writer then Ana, kept
  separate); the label is unit-tested only. No same-author-within-10-minutes burst was seeded.
- **Failed history fetch on device:** `/v1/page/versions` failure is silent (page still opens; history
  empty or cached on refresh; connection stays ready; no toast) — core-tested only, not walked.
- **Refresh-while-a-page-is-open (banner Retry):** the core's `refresh()` re-reads the open page at its
  newest version; the app's in-app trigger (live error banner Retry after a failed call while on the
  page) was not exercised. The plain Back → Today → Chioggia reopen keeps the remembered version (see
  above); the v2-current state was obtained via a fresh session reconnect.
- **Today's Chioggia news row after the edit:** Ana's own edit empties "Went without you" (`Nothing
  new.`), so the page was re-opened through Search rather than the news row.
- **Dark mode of the page/history, rotation, 200% for the page body around history:** not exercised
  (200% was covered on the two history rows). Fixture pages never show History.
- **TalkBack speech / focus order:** not installed; content descriptions and heading semantics are only
  checked in UI XML.
- **History on the R8 release APK; HTTPS/TLS; physical device; store signing; iOS; performance of the
  new section; human design/UX review (PENDING).**

---

## Lead addendum (final artifacts, after the freshness fix)

- **Finding fixed.** The pre-fix APK's walk above found that Back → Today → Chioggia re-opened the
  remembered v1. `mobile/live` (task-49) now fetches the newest version when a page is opened from
  Search/Journal/Graph, updates the remembered version from Today news lines, and updates it on
  refresh-while-open (74/74 live tests, red-proven). Everything above describing the remembered-v1
  reopen (`r12-04`/`r12-05`, the fresh-session workaround) is the **pre-fix** observation; those
  captures are kept as history.
- **Final APKs** rebuilt 10:35 with the fixed core: debug `app-debug-live.apk` **27,158,945 B**,
  sha256 `0348670dfd74b0eb168716dc98c3219fcffbc40bbd615c4bb82f2400fa9f36c1`; R8 release
  `app-release-r8.apk` **16,248,724 B**, sha256 `d7288364ec818828f508ad0f908615d1c34349848a96bf41d15ebe79e09ef444`.
  JVM **83/83**, instrumented UI **4/4** re-run on this build. (The earlier debug `6305af78…` and
  release `b518cd03…` were the pre-fix builds.)
- **Lead re-walk** on fresh lab 4775 with the final debug APK: Today (5 icons) → Chioggia
  **History (1)** (`Version 1, current. by writer, 1 min ago.`) → person edit `notes/chioggia` v2
  (`It is sweet, salty and crisp.`) → server `/v1/page/versions` 2 lines newest first (v2/from 2/Ana,
  v1/from 1/writer) → **Back → Today → Search → `chioggia`** → v2 body (`Ana · just now`) +
  **History (2)**: `Version 2, current. by Ana, just now.` then `Version 1. by writer, 1 min ago.`
  (`Version 2, current. by Ana, just now.` label is the row contentDescription; row bounds
  [47,1238][1033,1421] and [47,1424][1033,1590]). `GET /v1/page?key=notes%2Fchioggia` version 2;
  0 `FATAL EXCEPTION`; installed base.apk hash matched the final debug APK.
- **Lead evidence**: `lead-today-fresh.png`, `lead-history1.png` + `lead-history1-ui.xml`,
  `lead-search-reopen-v2.png` + `lead-search-reopen-v2-ui.xml`, `lead-versions-before.json`,
  `lead-versions-after.json` (lab 4775). The agent's 4766 lab and the lead's 4775 lab were stopped
  after verification.
- **Still not run on device**: reopen from Journal/Graph (Search only), refresh-while-open Retry
  banner, failed history fetch, dark/rotation, History on R8. TalkBack speech/focus not run.
- See `mobile/out/mvp-live-history/R12-HISTORY.md` for the combined Swift + Android round-12 record.
