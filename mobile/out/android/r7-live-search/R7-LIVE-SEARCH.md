# Android live Search route — round 7 evidence (task-33, 2026-12-31)

**Status: PASS on the Android 16 / API 36 arm64-v8a emulator against a fresh real lab server.**
This is emulator evidence, not a device, release or store claim. TalkBack is not installed, so
spoken labels and focus order are **NOT RUN**; labels and the live region are only checked in UI XML.

## Artifacts / environment

| Item | Value |
| --- | --- |
| Debug APK (installed, walked) | `mobile/out/android/target/app-debug-live.apk` — **26,061,217 bytes**, sha256 `3963a8f3ab622c2761107a24f9ae802ad8cf09379cf528ddda8211108a343764` (hash of the installed base.apk matched) |
| Release R8 APK | `mobile/out/android/target/app-release-r8.apk` — **15,200,148 bytes**, sha256 `ac775df5bc67886a928c3b0052dbe77d714e1dae3328b8e4d5208d2ab5381fea` (built; Search not walked on R8) |
| History | r6 debug 25,930,145 B `62a5f1dc…`, release 15,085,460 B `b3161b85…`; r5 debug 25,815,457 B `8ff700ad…`, release 14,987,156 B `138d8e4c…`; r5 perf build 25,821,854 B `1fd72100…`; r4 25,733,537 B `931e3cc5…`; r3 25,836,495 B `699e488a…`; r2 `app-debug-rust.apk` 25,769,789 B `588bbc02…` |
| Emulator | `fk-api36` (Android 16 / API 36, arm64-v8a, headless), serial `emulator-5554`, font_scale 1.0, night no, rotation 0 |
| Lab | fresh `mobile/live/serve.sh --dir /tmp/fk-r7-android-live --port 4717`, `adb reverse tcp:4717 tcp:4717`; person key read from `/tmp/fk-r7-android-live/person.key` (never printed, committed or screenshotted; cleared from the form on connect). The 4700/4703 labs were not touched. |
| Server libraries | existing `app/target/jniLibs` .so (timestamp 08:22, task-31 build); `scripts/build-rust.sh` was **not** run |

## What changed (`mobile/android/mvp/`)

| Piece | Change |
| --- | --- |
| Model / JSON | `AppState.kt`: `SearchResultItem(key, title, line, by, whenLabel)`, `SearchState(query, results, total: Long, complete)`, `AppState.search: SearchState? = null`. `StateJson.kt`: parses `search` (absent/null → null; `when` → whenLabel; `total` as Long; `complete`); all existing parsing intact. `screen` stays a String. |
| Events | `AppEvents.kt`: `OpenSearch` → `{"type":"openSearch"}`; `Find(query)` → `{"type":"find","query":…}`; `parseEvent` round-trips both (missing/non-string query → null). `AppViewModel.onEvent`: both are **live-only** — fixture mode returns early (like the thread events); live mode runs them on the existing off-main `Dispatchers.IO` + `LiveCallGate` + `busy` path (a slow `find` shows the busy label). `LiveEngine` unchanged. |
| Search entry | `FkTopBar` (`FactkeepChrome.kt`) gained an optional `onSearch: (() -> Unit)? = null` slot: a 48×48 dp magnifier `FkIconButton(FkIcon.Search, label = "Search", iconSize = 20.dp)` before the Live chip. `TodayScreen` passes `onEvent(AppEvent.OpenSearch)` **only when `state.connection != null`**; every other topbar is unchanged. `FactkeepIcons.kt` adds the `Search` glyph (circle + handle in the existing 24-unit stroke style). Fixture Today has no icon. |
| Search screen | new `ui/screens/SearchScreen.kt`: `FkTopBar("Search", onBack=Back, live=…)`, single-line `FkTextField` (label `Search pages`, placeholder `Words to find`, IME action Search → submit), `FkPrimaryButton` (`Search` / `Searching…`, disabled while trimmed input is empty or busy), live region summary, scrollable result cards, no optimistic UI. Local query is seeded from `state.search?.query` and re-synced when that value changes. |
| Routing | `FactkeepApp.kt`: `"search" -> SearchScreen(state = stateNow, onEvent = viewModel::onEvent, busy = current.busy)`; `BackHandler` enabled for `"search"` too; `TodayScreen` gets the search slot; tab bar stays visible. |
| Tests | new `core/SearchJsonTest.kt` (4) and `ui/screens/SearchSummaryTest.kt` (5, pure summary/empty copy). |

## Copy, label and layout decisions

- **Summary copy** matches the web's `web/app/found/index.tsx` wording: empty query → `Type a word.`; non-empty
  with no results → `No page has these words. Try fewer, or another one.`; results → `N page` / `N pages`
  for `results.size`, and `The best N of M pages` when `total > results.size` (plural on `total`).
  **Decision:** Android omits the web's " for <query>" suffix (the task copy lists the sentence without
  it). The query is still visible in the field; recorded as a deliberate difference.
- **Result row** is one clickable node (`fkClickable` + `clearAndSetSemantics`), min height 48 dp, with
  `contentDescription` `Open <title>` plus, when present, `. <line>` (line is hidden when blank or equal
  to the title) and `. <by> · <when>`. UI XML: `Open Chioggia. writer · 3 min ago` (375.6×68.9 dp with
  line hidden) and `Open Chioggia. The price of a kilo of Chioggia is 50. writer · 4 min ago`
  (375.6×91 dp). The card keeps the visible title (rowTitle), soft line, and `by · when` meta; empty
  parts are omitted.
- **Search entry** is labelled `Search`, 48×48 dp at `[760,128][886,254]` on the emulator; the fixture
  Today has no such node.
- **Busy:** while a find is in flight the button reads `Searching…` and is disabled; the previous
  results stay until the core returns the new state.
- **200% font scale:** the result card grows to 375.6×172.2 dp and wraps title/line/meta without
  clipping (summary and field remain visible). Dark mode uses tokens only.

## Emulator walk (fresh lab 4717, debug APK `3963a8f3…`)

Connected via Settings (`http://127.0.0.1:4717` + key) → live Today. Evidence files are PNG + `-ui.xml`
pairs in `mobile/out/android/r7-live-search/`.

| Step | Evidence | Observed |
| --- | --- | --- |
| Fixture Today before connecting | `r7-00-fixture-today` | No Search action in the fixture topbar |
| Live Today | `r7-01-live-today` | Search action `Search` at `[760,128][886,254]` = 48×48 dp; Live chip; Ana / 1 waiting |
| Open Search | `r7-02-search-empty` | `Search`, Live, `Search pages`, `Words to find`, Search button, `Type a word.` |
| `chioggia` submitted with IME **Search** | `r7-03-search-results-chioggia` | `1 page`; one result `Open Chioggia. writer · 3 min ago`; field `chioggia` |
| Tap the result | `r7-04-page-from-search` | Live Chioggia Page (Not approved, title, body, Comments) |
| Back from the Page | `r7-05-search-back-results` | Search again with the same field `chioggia`, `1 page` and the same result (no refetch) |
| Back on Search | `r7-06-today-after-search-back` | Live Today with the Search icon |
| Open Search again | `r7-06b-search-reopened` | Empty field, `Type a word.` (core cleared search) |
| `price` submitted with the **Search button** | `r7-07-search-results-price` | `1 page`; `Open Chioggia. The price of a kilo of Chioggia is 50. writer · 4 min ago`; field `price` |
| 200% font scale on results | `r7-10-font200-search-results` | `1 page`; result wraps to 375.6×172.2 dp; reset to 1.0 afterwards |
| `zzzz` | `r7-08-search-no-results` | `No page has these words. Try fewer, or another one.`; no result rows |
| Blank field | `r7-09-search-blank-disabled` | Placeholder `Words to find`; Search button node `enabled=false` at `[47,504][1033,630]` (48 dp); previous summary kept; no request |
| System Back on Search | `r7-11-system-back-today` | Live Today with the Search icon |
| Open Search after Back | `r7-12-search-cleared` | Empty field, `Type a word.` (core cleared search) |

**Server truth** (`GET /v1/find?words=…` on 4717): `chioggia` → found 1 / total 1 / line "Chioggia";
`price` → found 1 / total 1 / line "The price of a kilo of Chioggia is 50."; `zzzz` → found 0 / total 0.
**Logcat:** `logcat-r7.txt` — 0 `FATAL EXCEPTION` / `AndroidRuntime` lines; pid 2447; installed
base.apk sha256 `3963a8f3ab622c2761107a24f9ae802ad8cf09379cf528ddda8211108a343764` (matches target).

## Tests and builds

| Check | Result |
| --- | --- |
| JVM unit tests | **35/35**, 0 failures/errors: `RustCoreTest` 12, `LiveJsonTest` 6, `LiveCallGateTest` 4, `ThreadsJsonTest` 4, **`SearchJsonTest` 4**, **`SearchSummaryTest` 5** |
| Instrumented Compose UI tests | **4/4** `FactkeepUiTest` (fixture path, unchanged) on `emulator-5554` |
| `:app:assembleDebug` | **BUILD SUCCESSFUL** → `app-debug-live.apk` 26,061,217 B, sha256 `3963a8f3…` |
| `:app:assembleRelease` (R8) | **BUILD SUCCESSFUL** → `app-release-r8.apk` 15,200,148 B, sha256 `ac775df5…` (not walked) |
| Fixture smoke | `smoke.sh` **20 pass / 0 fail / 4 not run / 1 pending** PASS (`fixture-smoke.txt`) |
| `cargo xtask check` | all 14 checks pass (run after the build dirs were cleaned) |
| `cargo xtask verify` | not run in this task; the lead runs the repo-wide verify |

## Not covered in round 7

- **Pagination / cursor:** the Android app lists whatever `results` the core returns; only the pure
  summary test covers `total > results.size` (the emulator queries all returned 0 or 1 results).
- **Highlighting, search-as-you-type, history and drafts:** not implemented (search runs on submit).
- **Failed `find` on device:** the core keeps the previous search and sets warn toast
  `Couldn't search: …`; covered by core/JVM tests, not walked on the emulator.
- **`find` outside the Search screen / `openSearch` when not ready:** ignored by the core; not walked.
- **Core clear-on-blank path:** the UI disables the button and guards submit, so a blank `find` is not
  dispatched (observed: disabled node, no request). The core's own blank-query clear is not walked.
- **TalkBack speech / focus order / live-region announcement:** not installed; content descriptions,
  labels and the summary live region are only checked in UI XML.
- **Dark mode of the Search screen, rotation on Search, 200% for the empty/no-results/field states,
  a multi-result list:** not exercised (single-result only; 200% covered on results).
- **Search on the R8 release APK; HTTPS/TLS; physical device; store signing; iOS; performance of the
  new screen; human design/UX review (PENDING).**
