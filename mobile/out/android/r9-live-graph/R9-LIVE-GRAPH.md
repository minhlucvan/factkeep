# Android live Graph route — round 9 evidence (task-39, 2026-12-31)

**Status: PASS on the Android 16 / API 36 arm64-v8a emulator against a fresh real lab server.**
This is emulator evidence, not a device, release or store claim. TalkBack is not installed, so
spoken labels and focus order are **NOT RUN**; labels and the busy live region are only checked in UI XML.

## Artifacts / environment

| Item | Value |
| --- | --- |
| Debug APK (installed, walked) | `mobile/out/android/target/app-debug-live.apk` — **26,487,201 bytes**, sha256 `28f2c8e2b0da4a26e21ce99d510dbac64d8ffd1237bac49e7c8871853f3723d9` (hash of the installed base.apk matched) |
| Release R8 APK | `mobile/out/android/target/app-release-r8.apk` — **15,593,364 bytes**, sha256 `81f029165be33108c23cd86e7d36c1f27c474601a65d306d096b687e3da0d5fb` (built; Graph not walked on R8) |
| History | r8 debug 26,290,593 B `4a313410…`, release 15,413,140 B `9138fe2d…`; r7 debug 26,061,217 B `3963a8f3…`, release 15,200,148 B `ac775df5…`; r6 debug 25,930,145 B `62a5f1dc…`, release 15,085,460 B `b3161b85…`; r5 debug 25,815,457 B `8ff700ad…`, release 14,987,156 B `138d8e4c…`; r5 perf build 25,821,854 B `1fd72100…`; r4 25,733,537 B `931e3cc5…`; r3 25,836,495 B `699e488a…`; r2 `app-debug-rust.apk` 25,769,789 B `588bbc02…` |
| Emulator | `fk-api36` (Android 16 / API 36, arm64-v8a, headless), serial `emulator-5554`; final font_scale 1.0, night no, rotation 0 |
| Lab | fresh `mobile/live/serve.sh --dir /tmp/fk-r9-android-live --port 4732`, `adb reverse tcp:4732 tcp:4732`; person key read from `/tmp/fk-r9-android-live/person.key` (never printed, committed or screenshotted; cleared from the form on connect). The 4700/4703/4717/4722 labs were not touched. |
| Server libraries | existing `app/target/jniLibs` .so (timestamp 09:10, task-37 build); `scripts/build-rust.sh` was **not** run |

## What changed (`mobile/android/mvp/`)

| Piece | Change |
| --- | --- |
| Model / JSON | `AppState.kt`: `GraphThingItem(key, title, kind, place, standing, value, pageKey)`, `GraphLineItem(id, sentence, kind, fromKey, fromTitle, toKey, toTitle, behind)`, `GraphState(things, lines, total: Long, complete)`, `AppState.graph: GraphState? = null`. `StateJson.kt` parses `graph` (absent/null → null; every field; `total` as Long; order kept); existing parsing intact. Fixture JSON carries `"graph": null`. |
| Events | `AppEvents.kt`: `OpenGraph` → `{"type":"openGraph"}`; `parseEvent` round-trips it (extra members tolerated, unknown types → null). `AppViewModel.onEvent`: live-only — fixture mode returns early (like Search/Journal/thread events); live mode dispatches through the existing off-main `Dispatchers.IO` + `LiveCallGate` + `busy` path. `LiveEngine` unchanged. |
| Today entry | `FkTopBar` (`FactkeepChrome.kt`) gained optional `onGraph` (and `onReload`) slots: Today renders a 48×48 dp nodes/hierarchy `FkIconButton(FkIcon.Graph, label = "Graph", iconSize = 20.dp)` after Journal and Search; every other topbar unchanged. `FactkeepIcons.kt` adds the `Graph` glyph (three nodes joined to a root). Today passes `onGraph = { onEvent(AppEvent.OpenGraph) }` only when `state.connection != null`; fixture Today has none of the three icons. |
| Graph screen | new `ui/screens/GraphScreen.kt`: `FkTopBar("Graph", onBack=Back, live=…, onReload={ OpenGraph })`; subtitle `Everything here, and how it ties together.`; `Things (N)` then `Connections (M)` in server order; thing row = title (semibold) + meta (soft); only a thing with non-empty `pageKey` is clickable → `OpenPage(pageKey)`; connection row = sentence verbatim, static; empty `Nothing here yet.`; while busy `Opening…` (polite live region) and taps held; scrollable, dark tokens only, no raw hex. |
| Labels / meta | pure helpers in `GraphScreen.kt`: `graphKindLabel` (page→Page, value→Measured value, task→Task, agent→Agent, person→Person, mandate→Mandate; unknown→raw; blank→Thing), `graphStandingLabel` (approved→Approved, nobody→Nobody looked yet, waits→Waits for a yes, refused→A person said no; blank/unknown→""), `graphThingMeta` (kind · value (values only) · place · standing (never for people/agents/tasks)), `graphThingLabel` (title · meta). Unit-tested. |
| Routing | `FactkeepApp.kt`: `"graph" -> GraphScreen(state = stateNow, onEvent = viewModel::onEvent, busy = current.busy)`; `BackHandler` enabled for `"graph"` too; tab bar stays visible. Core owns navigation: OpenPage from a page thing → page; Back → `screen = "graph"` with the same graph (no refetch); Back on Graph → Today and graph cleared; Tab/reset clear it. |
| Tests | new `core/GraphJsonTest.kt` (5) and `ui/screens/GraphLabelsTest.kt` (6). |

## Layout, labels and decisions

- **Entry:** live Today shows **Journal** at `[508,128][634,254]`, **Search** at `[634,128][760,254]` and
  **Graph** at `[760,128][886,254]` — each 126×126 px = 48×48 dp, order Journal → Search → Graph → Live
  chip. Fixture Today has none (`r9-00`; 4/4 instrumented unchanged).
- **Thing rows:** one node per row, ≥ 48 dp (observed 63.2 dp at 1.0 font scale). `contentDescription` =
  **title · meta**; when clickable the click hint is **`Opens the page`** (`onClickLabel` — the idiomatic
  a11y hint; uiautomator exposes the content-desc, not the click-action label). Non-page rows are
  static with the same single label and no chevron. A chevron appears only on clickable rows.
- **Meta format (decision):** `kind [· value] · place · standing` — value only for `kind == value`;
  standing only for kinds that have one (not people/agents/tasks). The task's walk shorthand listed the
  kind and standing but not `place`; `place` is included as the build spec lists it. Observed labels:
  `writer · Agent · agents`; `How we work here · Page · handbook · Waits for a yes`;
  `Chioggia · Page · notes · Nobody looked yet`; `ana · Person · people`;
  `chioggia · Measured value · 50 · price · Nobody looked yet`.
- **Connection rows:** static, min 48 dp (observed 48 dp), one labelled node with
  `contentDescription = sentence` and the sentence drawn verbatim in soft/summary style; they never
  dispatch `OpenPage`. Tapping the static `writer` row leaves the Graph as it was (`r9-11`).
- **Reload action:** Graph topbar has a 48×48 dp **Reload** (`FkIcon.Restore`, label `Reload`) dispatching
  `openGraph`; the task asked to use the core's reload-on-graph path. While loading, `Opening…` is shown
  under the subtitle and rows stay visible but non-clickable; the busy state is only reachable on
  reload because the core switches to Graph only after the first fetch.
- **Busy capture:** temporary delay proxy `127.0.0.1:4798` → 4732, 4.0 s delay only on `/v1/graph`,
  `adb reverse tcp:4798 tcp:4798` (`r9-14`: `Opening…`, Things (5) + Connections (4) visible, both page
  rows `clickable=false`; `r9-15`: clickable again). Then stopped, 4798 reverse removed, and the app
  reconnected directly to 4732.
- **200% font scale:** thing rows wrap and grow (`How we work here` 375.6×91.0 dp; `chioggia`
  375.6×125.3 dp — `r9-10`); connection rows wrap (`How we work here was made by writer` 375.6×95.6 dp;
  `Chioggia was made by writer` 375.6×56.0 dp — `r9-13`); section headers wrap; no clipping seen.
  Reset to 1.0 afterwards.
- **Empty state:** `Nothing here yet.` (view-owned copy) is implemented; not seen on device because the
  fresh lab graph had 5 things. `total`/`complete` are parsed but not drawn (no pagination/filters).

## Emulator walk (fresh lab 4732, debug APK `28f2c8e2…`)

Connected via Settings (`http://127.0.0.1:4732` + key) → live Today. Evidence files are PNG + `-ui.xml`
pairs in `mobile/out/android/r9-live-graph/`.

| Step | Evidence | Observed |
| --- | --- | --- |
| Fixture Today | `r9-00-fixture-today` | No Journal, Search or Graph action in the fixture topbar |
| Live Today | `r9-01-live-today` | **Journal** `[508,128][634,254]`, **Search** `[634,128][760,254]`, **Graph** `[760,128][886,254]` (all 48×48 dp), Live chip, "Good morning, Ana" |
| Open Graph (fresh) | `r9-02-graph-fresh` | `Graph`, Live, `Everything here, and how it ties together.`, `Things (5)`, `Connections (3)`; rows `writer · Agent · agents` (static), `How we work here · Page · handbook · Waits for a yes` (clickable), `Chioggia · Page · notes · Nobody looked yet` (clickable), `ana · Person · people` (static), `chioggia · Measured value · 50 · price · Nobody looked yet` (static); connections `How we work here was made by writer`, `Chioggia was made by writer`, `price/chioggia was made by Ana` (all static); Back + Reload 48×48 dp |
| Tap `How we work here` | `r9-03-page-from-graph` | Live Page "How we work here" (Waiting for approval, body, Comments) |
| Back from the Page | `r9-04-back-to-graph` | Graph again: same 5 things + 3 connections (no refetch) |
| Back on Graph | `r9-05-today-after-graph` | Live Today with Journal + Search + Graph |
| Inbox → Review | `r9-06-inbox`, `r9-07-review` | 1 waiting: "How we work here" (writer); Review: Rule, Waits, Approve / Refuse / Keep for later |
| Approve | `r9-08-inbox-after-approve` | Inbox "Nothing waits for you"; `/v1/graph`: 5 things, **4 lines** — raw order `(1,0,made), (1,3,approved), (2,0,made), (4,3,made)`, handbook `standing: approved` |
| Today → Graph again | `r9-09-graph-after-approve` | `Things (5)`: `How we work here · Page · handbook · Approved` (clickable), `Chioggia · Page · notes · Nobody looked yet`; `Connections (4)`: `How we work here was made by writer`, **`How we work here was approved by Ana`**, `Chioggia was made by writer`, `price/chioggia was made by Ana`; `graph-before.json` / `graph-after-approve.json` saved |
| 200% font scale | `r9-10-font200-graph`, `r9-13-font200-graph-connections` | Things wrap (375.6×91.0 / 125.3 dp); Connections wrap (375.6×95.6 / 56.0 dp); section headers visible; reset to 1.0 |
| Tap static `writer` row | `r9-11-static-row-tap` | Stays on Graph (still Things (5), Connections (4)); no OpenPage dispatched |
| Busy Reload (delay proxy 4798) | `r9-14-busy-reload` | `Opening…` under the subtitle; Things (5) + Connections (4) still visible; both page rows `clickable=false` |
| After delayed reload | `r9-15-after-reload` | `Opening…` gone; page rows clickable again |
| Final state | `r9-16-final-live-today` | Reconnected directly to 4732; live Today with Journal + Search + Graph |

**Server truth** (`GET /v1/graph` on 4732): before **5 things / 3 lines**, `total 5`, `complete true` —
sentences `How we work here was made by writer`, `Chioggia was made by writer`, `price/chioggia was made
by Ana`. After approval **5 things / 4 lines**, handbook `standing approved`; the mapped sentences are
`How we work here was made by writer`, `How we work here was approved by Ana`, `Chioggia was made by
writer`, `price/chioggia was made by Ana` (`graph-before.json`, `graph-after-approve.json`).
**Logcat:** `logcat-r9.txt` — 0 `FATAL EXCEPTION` / `AndroidRuntime` lines; installed base.apk sha256
`28f2c8e2b0da4a26e21ce99d510dbac64d8ffd1237bac49e7c8871853f3723d9` (matches target).

## Tests and builds

| Check | Result |
| --- | --- |
| JVM unit tests | **54/54**, 0 failures/errors: `RustCoreTest` 12, `LiveJsonTest` 6, `SearchJsonTest` 4, `SearchSummaryTest` 5, `ThreadsJsonTest` 4, `JournalJsonTest` 5, `JournalGroupsTest` 3, `LiveCallGateTest` 4, **`GraphJsonTest` 5**, **`GraphLabelsTest` 6** |
| Instrumented Compose UI tests | **4/4** `FactkeepUiTest` (fixture path, unchanged) on `emulator-5554` |
| `:app:assembleDebug` | **BUILD SUCCESSFUL** → `app-debug-live.apk` 26,487,201 B, sha256 `28f2c8e2…` |
| `:app:assembleRelease` (R8) | **BUILD SUCCESSFUL** → `app-release-r8.apk` 15,593,364 B, sha256 `81f02916…` (not walked) |
| Fixture smoke | `smoke.sh` **20 pass / 0 fail / 4 not run / 1 pending** PASS (`fixture-smoke.txt`) |
| `cargo xtask check` | all 14 checks pass (run after the build dirs were cleaned) |
| `cargo xtask verify` | not run in this task; the lead runs the repo-wide verify |

## Not covered in round 9

- **Web drawing positions / layout / filters / views:** Android is a plain list reading (Things then
  Connections), not the web's drawing; no By kind / waits / place filters or "too much" handling.
  `behind` lines (`"(older version)"`) are parsed and unit-tested but not seen on device (the fresh lab
  graph had no older-version lines).
- **Fixed `/v1/graph`, pagination / cursor:** the app opens the one answer; `total` and `complete` are
  parsed but not drawn; the lab graph had 5 things / 3–4 lines.
- **Only page things tappable:** static rows are non-clickable in UI XML and tapping `writer` did
  nothing; value/task/agent/person/mandate rows are not exercised as taps beyond that.
- **Failed `openGraph` on device:** the core keeps the screen/graph and sets warn toast
  `Couldn't open the graph: …`; core/JVM only. `openGraph` when the workspace is not ready: ignored.
- **First-open busy label:** the core switches to Graph only after the fetch, so `Opening…` is only
  observable on reload (captured via the delay proxy).
- **Empty graph (`Nothing here yet.`):** implemented, not seen on device.
- **Dark mode of the Graph, rotation on the Graph, 200% busy/empty states:** not exercised (200% was
  covered on the populated list, things + connections).
- **TalkBack speech / focus order / live-region announcement:** not installed; content descriptions,
  heading semantics and the busy live region are only checked in UI XML.
- **Graph on the R8 release APK; HTTPS/TLS; physical device; store signing; iOS; performance of the
  new screen; human design/UX review (PENDING).**
