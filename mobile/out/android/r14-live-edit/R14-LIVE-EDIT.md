# Android live Page editor — round 14 evidence (task-55, 2026-12-31)

**Status: PASS on the Android 16 / API 36 arm64-v8a emulator against a fresh real lab server.**
This is emulator evidence, not a device, release or store claim. TalkBack is not installed, so
spoken labels and focus order are **NOT RUN**; labels are only checked in UI XML.

## Artifacts / environment

| Item | Value |
| --- | --- |
| Debug APK (installed, walked) | `mobile/out/android/target/app-debug-live.apk` — **28,037,378 bytes**, sha256 `e61e12a4b37f6cf43b28a384defc2937be3d62fbbff4241cf9e6475c7b8bbf46` (installed base.apk hash matched; final full Gradle build reproduced the same hash) |
| Release R8 APK | `mobile/out/android/target/app-release-r8.apk` — **16,871,316 bytes**, sha256 `9a05d4794d6974c398459c91085af61d0e327cb5d2532458dff55253f3ecfe82` (built; editor not walked on R8) |
| History | r13 debug 27,765,153 B `0b89daf0…`, release 16,822,164 B `5e1026fe…`; r12 debug 27,158,945 B `0348670d…`, release 16,248,724 B `d7288364…`; r11 debug 27,027,873 B `c745a266…`, release 16,117,652 B `c2d1c237…`; r10 debug 26,732,961 B `ecd1e9d5…`, release 15,839,124 B `5811ff0b…`; r9 debug 26,487,201 B `28f2c8e2…`, release 15,593,364 B `81f02916…`; r8 debug 26,290,593 B `4a313410…`, release 15,413,140 B `9138fe2d…`; r7 debug 26,061,217 B `3963a8f3…`, release 15,200,148 B `ac775df5…`; r6 debug 25,930,145 B `62a5f1dc…`, release 15,085,460 B `b3161b85…`; r5 debug 25,815,457 B `8ff700ad…`, release 14,987,156 B `138d8e4c…`; r5 perf build 25,821,854 B `1fd72100…`; r4 25,733,537 B `931e3cc5…`; r4 release 14,877,448 B `66c9522b…`; r3 25,836,495 B `699e488a…`; r2 `app-debug-rust…` |
| Lab | Fresh lab `4836`, own data dir `/tmp/fk-r14-android-live` (invented Larkmoor Seeds; person `people/ana` manage via `person.key`, agent `agents/writer` via `agent.key`); `adb reverse tcp:4836 tcp:4836` only. Page under test: `notes/chioggia`, seeded v1 `# Chioggia\n\nThe price of a kilo of Chioggia is 50.\n\nIt is sweet, and a little salty.\n`, title `Chioggia`, last written by `agents/writer`. |
| Emulator | `emulator-5554`, Android 16 / API 36, arm64-v8a; font scale 1.0, rotation 0, night mode no (reset after the 200% capture); app left on the live Chioggia page (v2, History (2)). |
| Build | Gradle 8.13 (`:app:assembleDebug :app:assembleRelease :app:testDebugUnitTest :app:connectedDebugAndroidTest`), source `/tmp/fk-android-toolchain/env-android-rust.sh`. `scripts/build-rust.sh` was **not** run; the Android `.so` at `app/target/jniLibs/arm64-v8a/libfactkeep_mobile_uniffi.so` (11:26) was used as landed by the lead. |

## What changed

| Piece | Where |
| --- | --- |
| Model / JSON | `AppState.kt`: `PageEditState(key, title, body, version: Int)`, `AppState.edit: PageEditState? = null`. `StateJson.kt`: `edit = o.optJSONObject("edit")?.let(::parseEdit)`, tolerant (absent/null → null; missing fields default `""`/0; fixture yields `edit: null`). |
| Events | `AppEvents.kt`: `EditPage` → `{"type":"editPage"}`; `SaveEdit(title, body)` → `{"type":"saveEdit","title":…,"body":…}`; `CancelEdit` → `{"type":"cancelEdit"}`; `parseEvent` handles all three (`saveEdit` requires string title + body). `AppViewModel.onEvent`: live-only guard now includes the three; live dispatches through the existing off-main `Dispatchers.IO` + `LiveCallGate` + `busy` path. |
| Routing / shell | `FactkeepApp.kt`: route `"edit" -> EditScreen(state, onEvent, busy)`; `BackHandler` adds `screen == "edit"` (→ `Back`, which the core treats as cancel); tab bar stays visible, same shell as Page/Trust. |
| Page entry (live only) | `PageScreen.kt`: `EditPageButton` after the author/updated line and before the summary/body, dispatching `EditPage` when not busy, 375.6×48 dp. Rendered only when live (`state.connection != null`); fixture Page unchanged (no button); five topbar icons untouched. |
| EditScreen.kt | New 162-line screen: topbar Back + `Edit page`; defensive empty state (`Nothing is being edited.` / `Go back to the page and choose Edit page.`); soft meta `Based on version {version}` (live region); `FkTextField` Title (persistent label `Title`, single line, prefilled, helper `Add a title to save.` while blank); `FkTextField` Body (label `Body (Markdown)`, multi-line, `minLines = 8`, raw Markdown prefilled) with helper `The body is Markdown. Every save keeps an older version.`; bottom primary `Save page` (`Saving…` while busy) disabled when trimmed title is empty or busy → `SaveEdit(editTitleToSave(title), body)`. Back / BackHandler → `Back` (cancel, no request). |
| Helpers | `EDIT_BODY_HELPER`, `editBasedOn(version)`, `editCanSave(title)`, `editTitleToSave(title)`, `editSaveButtonText(busy)`, `editTitleHelper(title)`. |
| Tests | New `EditJsonTest` (4) and `EditLabelsTest` (8, includes event JSON + round-trips). Full suite **111/111 JVM** (21 classes), **4/4 instrumented** `FactkeepUiTest`. |

## Decisions

- **Single-node `Edit page` button.** The first build used `FkSecondaryButton` with an outer
  `.semantics { contentDescription = "Edit page" }`; the XML showed the clickable node (a plain
  `View`) unlabelled and the contentDescription on a non-clickable child. `EditPageButton` is a custom
  48 dp outlined button (`Box` + `fkClickable(onClickLabel = "Edit page")` + `clearAndSetSemantics {
  contentDescription = "Edit page"; role = Role.Button }`) so the XML has **one** clickable
  `android.widget.Button` node with contentDescription `Edit page` and bounds `[47,520][1033,646]`
  (375.6×48 dp), matching the `All tasks` row pattern. The debug APK was rebuilt and re-walked.
- **Draft state.** Title/body live in `rememberSaveable(edit.key, edit.version)`, not in `AppState`:
  it survives recomposition after a conflict/failure toast (core keeps screen `edit` + same `edit`),
  resets when a newer edit opens (new version) and whenever the editor is entered again. No
  optimistic UI; the core owns the outcome.
- **Body field.** Multi-line `OutlinedTextField` with `minLines = 8`, no capped internal height: it
  grows with the text and the whole screen scrolls (helper + Save below). At 200% the fields grow and
  the helper wraps; Save stays on screen.
- **Save gating.** `Save page` is disabled when the trimmed title is empty or while busy; the title
  sent is trimmed. Empty-title warn (`A page needs a title.`) is therefore not reachable by tapping
  Save in this UI (core path is JVM/contract only).
- **Back on edit = cancel.** The topbar Back and system Back both dispatch `AppEvent.Back`; the live
  core's Back branch cancels (screen `page`, `edit` None, cached page kept, no request).

## Emulator walk (fresh 4836, final debug APK `e61e12a4…`)

| Step | Evidence | Observed |
| --- | --- | --- |
| Fixture Page | `r14-00-fixture-page` | Fixture Today → scroll → `Check the Chioggia price` → Black Krim page; texts include `Black Krim`, `Ana · just now`, `Approved by Ana, just now`; **no** `Edit page` node. |
| Live Page | `r14-01-live-page-edit-button` | Settings → Connect to `http://127.0.0.1:4836` → live Today → Chioggia; page v1: `Page` / `Not approved` / `Chioggia` / `writer · 5 min ago` / body split into 3 paragraphs / `Comments` / `Add a comment` / `No comments yet.` / `History (1)` `Version 1, current. by writer, 5 min ago.`. **Edit page**: one node `content-desc="Edit page"`, `[47,520][1033,646]` = 375.6×48 dp, `clickable=true`, `class=android.widget.Button`. |
| Editor | `r14-02-editor` (and `r14-02b-editor-filled`) | Texts: `Edit page`, `Live`, `Based on version 1`, `Title`, `Chioggia`, `Body (Markdown)`, the raw stored Markdown `# Chioggia\n\nThe price of a kilo of Chioggia is 50.\n\nIt is sweet, and a little salty.\n`, helper `The body is Markdown. Every save keeps an older version.`, `Save page`. Fields: Title EditText `[47,399][1033,546]` (375.6×55.8 dp), Body EditText `[47,644][1033,1239]` (375.6×226.7 dp). Save `[442,2006][639,2055]`; Back `[32,128][158,254]` (48 dp). Body replaced with `It is sweet, salty and crisp.`; title kept `Chioggia`. |
| Save | `r14-03-saved-page-history2` | Page: `Chioggia`, `Ana · just now`, body `It is sweet, salty and crisp.`, `History (2)`: `Version 2, current. by Ana, just now.` then `Version 1. by writer, 7 min ago.`; toast node `Saved “Chioggia”` at `[47,1980][1033,2106]`; `Edit page` still present. |
| Re-edit | `r14-04-reedit` | Tap `Edit page` again: `Based on version 2`, Title field `Chioggia`, Body field `It is sweet, salty and crisp.` (the saved body, not the cached v1). |
| Cancel | `r14-05-after-cancel` | Topbar Back: back on the page, title `Chioggia`, `Ana · just now`, body unchanged, `History (2)`; no request, server still v2 (checked). |
| 200% | `r14-06-font200-editor` | `font_scale 2.0` → editor: `Based on version 2` `[47,275][602,353]`; Title field `[47,472][1033,642]` (375.6×63.2 dp); Body field `[47,777][1033,1745]` (375.6×359.2 dp); helper wraps two lines `[47,1761][1033,1914]` (375.6×56.6 dp); Save text `[371,1975][709,2061]`; Back `[32,128][158,254]`. Reset font to 1.0 → Back (cancel) → page unchanged. |
| Final state | `r14-07-final-page` | After the final full build + reinstall + reconnect (the page's news item is gone once saved — Today shows `Nothing new.`), Search `chioggia` → `1 page` → `Open Chioggia. Ana · 3 min ago` → page: `Chioggia`, `Ana · 3 min ago`, body `It is sweet, salty and crisp.`, `History (2)` (v2 current by Ana, v1 by writer), `Edit page` at `[47,520][1033,646]`. Screens `r14-search`, `r14-search-typed`, `r14-search-results`. |
| Logcat | `logcat-r14.txt` | 149 lines, **0** `FATAL EXCEPTION` / `AndroidRuntime` lines. |

## Server truth

- Before: `GET /v1/page?key=notes%2Fchioggia` → version 1, title `Chioggia`, markdown `# Chioggia\n\nThe price of a kilo of Chioggia is 50.\n\nIt is sweet, and a little salty.\n` (`page-before.json`).
- After save: `page-after-save.json` → version **2**, title `Chioggia`, markdown `It is sweet, salty and crisp.`.
- `versions-after.json`: 2 lines newest first — v2 from 2, by `people/ana` (session `mobile`); v1 from 1, by `agents/writer` (session `cli-06334d4c8fc6d6a0`).
- After cancel and at the end: the same page still version 2 with the same markdown.

## Tests / builds

- **JVM 111/111** (21 classes, 0 failures/errors): previous 99 + `EditJsonTest` **4** + `EditLabelsTest` **8**.
- **Instrumented 4/4** `dev.factkeep.mobile.mvp.FactkeepUiTest` (fixture UI unchanged).
- `mobile/out/android/test-results/` now **22** XMLs, including `TEST-dev.factkeep.mobile.mvp.core.EditJsonTest.xml`, `TEST-dev.factkeep.mobile.mvp.ui.screens.EditLabelsTest.xml` and `TEST-instrumented-FactkeepUiTest.xml`.
- APKs: debug **28,037,378 B** `e61e12a4b37f6cf43b28a384defc2937be3d62fbbff4241cf9e6475c7b8bbf46` (walked; installed hash matched); release **16,871,316 B** `9a05d4794d6974c398459c91085af61d0e327cb5d2532458dff55253f3ecfe82` (built only). Note: the release Gradle output is `app/build/outputs/apk/release/app-release.apk`, copied to the target name `app-release-r8.apk`.
- `bash mobile/mvp/smoke.sh`: **PASS (20 pass, 0 fail, 4 not run, 1 pending)**; `cargo xtask check`: 14/14 (see `fixture-smoke.txt`).

## Not run / not covered

- **Conflict (`both`)** path on device and draft persistence across a conflict toast (core-tested only; a concurrent edit was not seeded on the emulator). Other save failures (`Couldn't save the page: …`) not forced on device.
- Empty-title save attempt: Save is disabled and `Add a title to save.` shows; the core warn `A page needs a title.` was not exercised on device.
- Failed `editPage` (`Couldn't open the editor: …`), `refresh` while editing (no-op), Tab/routes clearing `edit`, and entering edit always refetching are core/JVM-only.
- TalkBack speech/focus order (not installed; labels/headings/live-region only in UI XML); dark mode; rotation; long body scroll beyond the 8-line minimum; 200% only on the editor; editing on the R8 release APK.
- HTTPS/TLS (loopback cleartext only); physical device; store signing (debug-key release); iOS; performance; human design/UX review (**PENDING**).

---

## Lead addendum (independent re-walk, final APK, fresh lab 4845)

- Lead installed the final debug APK (`28,037,378 B`, sha256 `e61e12a4…`), cleared app data (`pm clear`), connected to a fresh **4845** lab and re-walked: Today → Chioggia news → live Page (meta, **Edit page** `[47,520][1033,646]` = 375.6×48 dp, body, Comments, History (1)) → Edit page → editor (`Based on version 1`, Title `Chioggia`, Body raw `# Chioggia

…`, helper, Save page `[442,2006][639,2055]`) → body replaced with `It is sweet, salty and crisp.` (select-all + retype, verified in UI XML) → **Save page** → page `Ana · just now`, body `It is sweet, salty and crisp.`, **History (2)**: `Version 2, current. by Ana, just now.` + `Version 1. by writer, 1 min ago.`; server `GET /v1/page?key=notes%2Fchioggia` version 2, title `Chioggia`, markdown matches; `/v1/page/versions` `[(2,2,Ana),(1,1,writer)]` → re-edit shows `Based on version 2` → Back → page unchanged (server still v2); 0 `FATAL EXCEPTION`.
- Lead evidence in this folder: `lead-live-page.png` + `lead-live-page-ui.xml`, `lead-editor.png` + `lead-editor-ui.xml`, `lead-saved-page-history2.png` + `lead-saved-page-history2-ui.xml`, `lead-after-cancel.png`, `lead-page-after-save.json`, `lead-versions-after.json`. Lead also re-ran the Swift edit smoke and regressions on fresh labs; see `mobile/out/mvp-live-edit/R14-EDIT.md`.
- Not changed by the lead: JVM 111/111 + UI 4/4 on the agent build; R8 release not walked; conflict with a concurrent edit not seeded on device (core/JVM + Swift seeded conflict).
