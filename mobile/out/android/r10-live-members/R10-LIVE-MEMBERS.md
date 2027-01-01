# Android live Members route — round 10 evidence (task-42, 2026-12-31)

**Status: PASS on the Android 16 / API 36 arm64-v8a emulator against a fresh real lab server.**
This is emulator evidence, not a device, release or store claim. TalkBack is not installed, so
spoken labels and focus order are **NOT RUN**; labels and the busy live region are only checked in UI XML.

## Artifacts / environment

| Item | Value |
| --- | --- |
| Debug APK (installed, walked) | `mobile/out/android/target/app-debug-live.apk` — **26,732,961 bytes**, sha256 `ecd1e9d53f64a2a3796addeb12bae61822578eb744f14b6c98fe1550de3ba768` (hash of the installed base.apk matched) |
| Release R8 APK | `mobile/out/android/target/app-release-r8.apk` — **15,839,124 bytes**, sha256 `5811ff0b6693659984c33af38dd4f752bbea438baa53d549d078401c9a4ca730` (built; Members not walked on R8) |
| History | r9 debug 26,487,201 B `28f2c8e2…`, release 15,593,364 B `81f02916…`; r8 debug 26,290,593 B `4a313410…`, release 15,413,140 B `9138fe2d…`; r7 debug 26,061,217 B `3963a8f3…`, release 15,200,148 B `ac775df5…`; r6 debug 25,930,145 B `62a5f1dc…`, release 15,085,460 B `b3161b85…`; r5 debug 25,815,457 B `8ff700ad…`, release 14,987,156 B `138d8e4c…`; r5 perf build 25,821,854 B `1fd72100…`; r4 25,733,537 B `931e3cc5…`; r3 25,836,495 B `699e488a…`; r2 `app-debug-rust.apk` 25,769,789 B `588bbc02…` |
| Emulator | `fk-api36` (Android 16 / API 36, arm64-v8a, headless), serial `emulator-5554`; final font_scale 1.0, night no, rotation 0 |
| Lab | fresh `mobile/live/serve.sh --dir /tmp/fk-r10-android-live --port 4742`, `adb reverse tcp:4742 tcp:4742`; person key read from `/tmp/fk-r10-android-live/person.key` (never printed, committed or screenshotted; cleared from the form on connect). The 4700/4703/4717/4722/4732 labs were not touched. |
| Server libraries | existing `app/target/jniLibs` .so (timestamp 09:31, task-40 build); `scripts/build-rust.sh` was **not** run |

## What changed (`mobile/android/mvp/`)

| Piece | Change |
| --- | --- |
| Model / JSON | `AppState.kt`: `MemberItem(key, name, kind, role, may, you, stands, place, quiet, byHand, heard)`, `MembersState(members, complete)`, `AppState.members: MembersState? = null`. `StateJson.kt` parses `members` (absent/null → null; every field incl. `byHand`/`you`/`heard`; order kept); existing parsing intact. Fixture JSON carries `"members": null`. |
| Events | `AppEvents.kt`: `OpenMembers` → `{"type":"openMembers"}`; `parseEvent` round-trips it (extra members tolerated, unknown types → null). `AppViewModel.onEvent`: live-only — fixture mode returns early (like Search/Journal/Graph/thread events); live mode dispatches through the existing off-main `Dispatchers.IO` + `LiveCallGate` + `busy` path. `LiveEngine` unchanged. |
| Today entry | `FkTopBar` (`FactkeepChrome.kt`) gained optional `onMembers` (and `onReload`) slots: Today renders a 48×48 dp people/group `FkIconButton(FkIcon.Members, label = "Members", iconSize = 20.dp)` after Graph; every other topbar unchanged. `FactkeepIcons.kt` adds the `Members` glyph (two heads and shoulders). Today passes `onMembers = { onEvent(AppEvent.OpenMembers) }` only when `state.connection != null`; fixture Today has none of the four icons. |
| Members screen | new `ui/screens/MembersScreen.kt`: `FkTopBar("Members", onBack=Back, live=…, onReload={ OpenMembers })`; subtitle `Everyone in the space, what they may do here, and what they do now.`; rows for `members.members` in the order given (people first, then agents per core), each one static labelled node; name (semibold) + small `you` chip when `you` is true + meta (soft); hairline divider between rows; empty `Nobody is here yet.`; while busy `Opening…` (polite live region); scrollable, dark tokens only, no raw hex; no clickable rows and no chevrons. |
| Labels / meta | pure helpers in `MembersScreen.kt`: `membersKindLabel` (person→Person, agent→Agent; unknown→raw; blank→Member), `memberStanding` (agents only: stands=="out"→Let go; else quiet→Away since heard (or Away when heard is empty); else Here, nothing to do), `memberMeta` (kind · may · standing), `memberLabel` (name · you? · meta). Unit-tested. `role`, `place`, `byHand` are parsed but not drawn; `heard` is used in the quiet standing. |
| Routing | `FactkeepApp.kt`: `"members" -> MembersScreen(state = stateNow, onEvent = viewModel::onEvent, busy = current.busy)`; `BackHandler` enabled for `"members"` too; tab bar stays visible. Core owns navigation: Back on Members returns to Today and clears members; Members never dispatches OpenPage. |
| Tests | new `core/MembersJsonTest.kt` (5) and `ui/screens/MembersLabelsTest.kt` (5). |

## Layout, labels and decisions

- **Entry:** live Today shows **Journal** at `[382,128][508,254]`, **Search** at `[508,128][634,254]`,
  **Graph** at `[634,128][760,254]` and **Members** at `[760,128][886,254]` — each 126×126 px = 48×48 dp,
  order Journal → Search → Graph → Members → Live chip (same Live chip position; the four icons shifted
  left when Members was added). Fixture Today has none (`r10-00`; 4/4 instrumented unchanged).
- **Rows:** one static node per row, ≥ 48 dp (observed Ana 375.6×69.7 dp, writer 375.6×63.2 dp at 1.0
  font scale), hairline divider, no clickable, no chevron. `contentDescription` = **name · you? · meta**:
  observed `Ana · you · Person · looks after it` and `writer · Agent · writes · Here, nothing to do`
  (both `clickable=false`).
- **Meta rule (documented):** kind label · the `may` word as-is (omitted when blank) · the agent standing
  for `kind == "agent"` only. Standing: `stands == "out"` → **Let go**; else `quiet` → **Away since
  <heard>** (or **Away** when `heard` is empty); otherwise **Here, nothing to do**. The fixed
  "Here, nothing to do" is used even when `heard` is non-empty — the deterministic choice the task allows
  (the alternative "Here · last here <heard>" was not used). People never show a standing even if
  agent-ish fields are present. `role`, `place` and `byHand` are parsed but not shown.
- **The `you` marker:** a small `FkChip(text = "you", tint = FkTheme.colors.sel)` beside the name of the
  signed-in person (ink on sel is an audited token pair); it is part of the row's single label.
- **Reload action:** Members topbar has a 48×48 dp **Reload** (`FkIcon.Restore`, label `Reload`) dispatching
  `openMembers` (the core's reload-on-members path). While loading, `Opening…` is shown under the
  subtitle; the read-only rows stay visible and are never clickable. The busy state is only reachable on
  reload because the core switches to Members only after the first fetch.
- **Busy capture:** temporary delay proxy `127.0.0.1:4797` → 4742, 4.0 s delay only on `/v1/members`,
  `adb reverse tcp:4797 tcp:4797` (`r10-06`: `Opening…`, both rows still visible, Reload present; `r10-07`:
  `Opening…` gone, same two rows). Then stopped, 4797 reverse removed, and the app reconnected directly
  to 4742.
- **200% font scale:** subtitle wraps; rows grow and wrap (`Ana · you · Person · looks after it`
  375.6×97.5 dp; `writer · Agent · writes · Here, nothing to do` 375.6×125.3 dp — `r10-05`); no clipping
  seen. Reset to 1.0 afterwards.
- **Empty state:** `Nobody is here yet.` (view-owned copy) is implemented; not seen on device because the
  fresh lab had 2 members.

## Emulator walk (fresh lab 4742, debug APK `ecd1e9d5…`)

Connected via Settings (`http://127.0.0.1:4742` + key) → live Today. Evidence files are PNG + `-ui.xml`
pairs in `mobile/out/android/r10-live-members/`.

| Step | Evidence | Observed |
| --- | --- | --- |
| Fixture Today | `r10-00-fixture-today` | No Journal, Search, Graph or Members action in the fixture topbar |
| Live Today | `r10-01-live-today` | **Journal** `[382,128][508,254]`, **Search** `[508,128][634,254]`, **Graph** `[634,128][760,254]`, **Members** `[760,128][886,254]` (all 48×48 dp), Live chip, "Good morning, Ana" |
| Open Members | `r10-02-members-list` | `Members`, Live, `Everyone in the space, what they may do here, and what they do now.`; row `Ana · you · Person · looks after it` (static, 375.6×69.7 dp); row `writer · Agent · writes · Here, nothing to do` (static, 375.6×63.2 dp); hairline divider; Back + Reload 48×48 dp |
| Back on Members | `r10-03-today-after-members` | Live Today with Journal + Search + Graph + Members |
| Reopen Members | `r10-04-members-reopened` | Same subtitle and same two rows (server answer refetched; still 2 rows) |
| 200% font scale | `r10-05-font200-members` | Subtitle wraps; rows grow to 375.6×97.5 and 375.6×125.3 dp; no clipping; reset to 1.0 |
| Busy Reload (delay proxy 4797) | `r10-06-busy-reload` | `Opening…` under the subtitle; both rows still visible; Reload present |
| After delayed reload | `r10-07-after-reload` | `Opening…` gone; same two rows |
| Final state | `r10-08-final-live-today` | Reconnected directly to 4742; live Today with Journal + Search + Graph + Members |

**Server truth** (`GET /v1/members` + `/v1/agents` on 4742, saved as `members-server.json` and
`agents-server.json`): `/v1/members` → `agents/writer` (role `work`, stands `team`), `people/ana` (role
`manage`), `complete true`. `/v1/agents` → `agents/writer`: seat `place "writes"`, `stands "team"`,
`quiet false`, `by_hand true`, `heard_at "2026-12-31T02:31:29.216Z"`. Mapped state: Ana — kind person,
role manage, may "looks after it", you true, no standing; writer — kind agent, role work, may "writes",
stands team, place writes, quiet false, byHand true, heard "3 min ago" → "Here, nothing to do".
**Logcat:** `logcat-r10.txt` — 0 `FATAL EXCEPTION` / `AndroidRuntime` lines; installed base.apk sha256
`ecd1e9d53f64a2a3796addeb12bae61822578eb744f14b6c98fe1550de3ba768` (matches target).

## Tests and builds

| Check | Result |
| --- | --- |
| JVM unit tests | **64/64**, 0 failures/errors: `RustCoreTest` 12, `LiveJsonTest` 6, `SearchJsonTest` 4, `SearchSummaryTest` 5, `ThreadsJsonTest` 4, `JournalJsonTest` 5, `JournalGroupsTest` 3, `GraphJsonTest` 5, `GraphLabelsTest` 6, `LiveCallGateTest` 4, **`MembersJsonTest` 5**, **`MembersLabelsTest` 5** |
| Instrumented Compose UI tests | **4/4** `FactkeepUiTest` (fixture path, unchanged) on `emulator-5554` |
| `:app:assembleDebug` | **BUILD SUCCESSFUL** → `app-debug-live.apk` 26,732,961 B, sha256 `ecd1e9d5…` |
| `:app:assembleRelease` (R8) | **BUILD SUCCESSFUL** → `app-release-r8.apk` 15,839,124 B, sha256 `5811ff0b…` (not walked) |
| Fixture smoke | `smoke.sh` **20 pass / 0 fail / 4 not run / 1 pending** PASS (`fixture-smoke.txt`) |
| `cargo xtask check` | all 14 checks pass (run after the build dirs were cleaned) |
| `cargo xtask verify` | not run in this task; the lead runs the repo-wide verify |

## Not covered in round 10

- **Read-only list only:** no role editing, invite, remove, member detail page, "coming agents", at-work
  join, or any per-member action; Members never dispatches OpenPage (rows are static in UI XML).
- **Failed `openMembers` on device:** the core keeps the screen/members and sets warn toast
  `Couldn't open the members: …`; core/JVM only. A failed best-effort `/v1/agents` still shows the
  members with empty agent details (core-tested; not walked). `openMembers` when not ready is ignored.
- **Agent standing variants:** the fresh lab had only a present, non-quiet agent (`quiet false`), so
  "Let go" and "Away since <heard>" were exercised only by unit tests (`MembersLabelsTest`), not on
  device; the "Away" fallback (quiet with empty heard) is unit-tested only.
- **First-open busy label:** the core switches to Members only after the fetch, so `Opening…` is only
  observable on reload (captured via the delay proxy).
- **Empty Members (`Nobody is here yet.`):** implemented, not seen on device (2 members).
- **Dark mode of Members, rotation on Members, 200% busy/empty states:** not exercised (200% was
  covered on the populated list).
- **TalkBack speech / focus order / live-region announcement:** not installed; content descriptions,
  heading semantics and the busy live region are only checked in UI XML.
- **Members on the R8 release APK; HTTPS/TLS; physical device; store signing; iOS; performance of the
  new screen; human design/UX review (PENDING).**
