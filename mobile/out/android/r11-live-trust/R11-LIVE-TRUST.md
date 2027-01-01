# Android live Trust route — round 11 evidence (task-45, 2026-12-31)

**Status: PASS on the Android 16 / API 36 arm64-v8a emulator against a fresh real lab server.**
This is emulator evidence, not a device, release or store claim. TalkBack is not installed, so
spoken labels and focus order are **NOT RUN**; labels and the busy live region are only checked in UI XML.

## Artifacts / environment

| Item | Value |
| --- | --- |
| Debug APK (installed, walked) | `mobile/out/android/target/app-debug-live.apk` — **27,027,873 bytes**, sha256 `c745a2667d90f24049324dcc524e6748281f9b677de65de1884e3e979d467626` (hash of the installed base.apk matched) |
| Release R8 APK | `mobile/out/android/target/app-release-r8.apk` — **16,117,652 bytes**, sha256 `c2d1c237db5a450529b34e8d49888a181ffbdc67d9a7520de2fff494f2ced556` (built; Trust not walked on R8) |
| History | r10 debug 26,732,961 B `ecd1e9d5…`, release 15,839,124 B `5811ff0b…`; r9 debug 26,487,201 B `28f2c8e2…`, release 15,593,364 B `81f02916…`; r8 debug 26,290,593 B `4a313410…`, release 15,413,140 B `9138fe2d…`; r7 debug 26,061,217 B `3963a8f3…`, release 15,200,148 B `ac775df5…`; r6 debug 25,930,145 B `62a5f1dc…`, release 15,085,460 B `b3161b85…`; r5 debug 25,815,457 B `8ff700ad…`, release 14,987,156 B `138d8e4c…`; r5 perf build 25,821,854 B `1fd72100…`; r4 25,733,537 B `931e3cc5…`; r3 25,836,495 B `699e488a…`; r2 `app-debug-rust.apk` 25,769,789 B `588bbc02…` |
| Emulator | `fk-api36` (Android 16 / API 36, arm64-v8a, headless), serial `emulator-5554`; final font_scale 1.0, night no, rotation 0 |
| Lab | fresh `mobile/live/serve.sh --dir /tmp/fk-r11-android-live --port 4752`, `adb reverse tcp:4752 tcp:4752`; person key read from `/tmp/fk-r11-android-live/person.key` (never printed, committed or screenshotted; cleared from the form on connect). The 4700/4703/4717/4722/4732/4742 labs were not touched. |
| Server libraries | existing `app/target/jniLibs` .so (observed timestamp 09:51, task-43 build); `scripts/build-rust.sh` was **not** run |

## What changed (`mobile/android/mvp/`)

| Piece | Change |
| --- | --- |
| Model / JSON | `AppState.kt`: `TrustPolicyItem(key, title, stands, standsLabel, approvedBy, whenLabel, onlyFor)`, `TrustWaitingItem(key, title, sentence, whenLabel, newer, trashed)`, `TrustRuleItem(about, aboutName, aboutSays, words, needs, sentence)`, `TrustState(approvers, policies, waiting, rules, more: Long, complete)`, `AppState.trust: TrustState? = null`. `StateJson.kt` parses `trust` (absent/null → null; all fields; `when` → whenLabel; `onlyFor` string list; order kept); existing parsing intact. Fixture JSON carries `"trust": null`. |
| Events | `AppEvents.kt`: `OpenTrust` → `{"type":"openTrust"}`; `parseEvent` round-trips it (extra members tolerated, unknown types → null). `AppViewModel.onEvent`: live-only — fixture mode returns early (like Search/Journal/Graph/Members/thread events); live mode dispatches through the existing off-main `Dispatchers.IO` + `LiveCallGate` + `busy` path. `LiveEngine` unchanged. |
| Today entry | `FkTopBar` (`FactkeepChrome.kt`) gained optional `onTrust` (and `onReload`) slots: Today renders a 48×48 dp shield/check `FkIconButton(FkIcon.Trust, label = "Trust", iconSize = 20.dp)` after Members; every other topbar unchanged. `FactkeepIcons.kt` adds the `Trust` glyph (a shield outline with a check). Today passes `onTrust = { onEvent(AppEvent.OpenTrust) }` only when `state.connection != null`; fixture Today has none of the five icons. |
| Trust screen | new `ui/screens/TrustScreen.kt`: `FkTopBar("Trust", onBack=Back, live=…, onReload={ OpenTrust })`; subtitle `Who may say yes, the policies that hold, and what always needs a person.`; four sections — **Who may say yes** (approvers joined ", ", empty `Nobody may say yes yet.`), **Policies (N)** (title + meta; empty `No policy holds now.`; `and N more` when `more > 0`), **Waiting for a yes (N)** (title + sentence + when; empty `Nothing waits for a yes.`), **Rules (N)** (grouped by consecutive `about`; group heading = aboutName + small aboutSays; one static sentence row per rule; empty `Nothing always needs a person.`); busy `Opening…` (polite live region); scrollable, dark tokens only, no raw hex; no clickable rows, no chevrons, never dispatches OpenPage. |
| Helpers | pure helpers in `TrustScreen.kt`: `trustApproversLine`, `trustPolicyMeta` (standsLabel · by? · for everyone/for names · when), `trustPolicyLabel` (title · meta), `trustWaitingLabel` (title · sentence · when), `trustRuleGroups` (consecutive `about` groups with aboutName fallback / aboutSays), plus `TrustRuleGroup`. Unit-tested. |
| Routing | `FactkeepApp.kt`: `"trust" -> TrustScreen(state = stateNow, onEvent = viewModel::onEvent, busy = current.busy)`; `BackHandler` enabled for `"trust"` too; tab bar stays visible. Core owns navigation: Back on Trust returns to Today and clears trust; Trust is read-only and never opens a page. |
| Tests | new `core/TrustJsonTest.kt` (5) and `ui/screens/TrustLabelsTest.kt` (6). |

## Layout, labels and decisions

- **Today topbar fit (5 icons):** live Today shows **Journal** at `[256,128][382,254]`, **Search** at
  `[382,128][508,254]`, **Graph** at `[508,128][634,254]`, **Members** at `[634,128][760,254]` and
  **Trust** at `[760,128][886,254]` — each 126×126 px = 48×48 dp, order Journal → Search → Graph →
  Members → Trust → Live chip. The title `Today` has bounds `[32,165][256,217]` (224 px wide) and is
  **not clipped or ellipsized** in the screenshot (`r11-01`); the Live chip text stays at
  `[962,171][1024,211]`. Fixture Today has none of the icons (`r11-00`; 4/4 instrumented unchanged).
- **Approvers:** heading `Who may say yes` then `Ana` (the mapped display names joined with ", ");
  empty list → `Nobody may say yes yet.` (unit-tested, not seen on device).
- **Policies:** heading `Policies (N)` (rows shown); row = title (semibold) + soft meta
  `standsLabel · by {approvedBy} · for everyone | for {onlyFor joined ", "} · when` —
  `by …` and `when` omitted when empty; `for everyone` / `for …` always present; `standsLabel`
  omitted when empty. Row label = `title · meta`. `more > 0` renders `and N more` after the list
  (omitted when 0). Fresh lab: `Policies (0)` + `No policy holds now.`; policy rows and the
  `and N more` line were **not seen on device** (unit-tested helpers only).
- **Waiting:** heading `Waiting for a yes (N)`; row = title + sentence + soft when; label
  `title · sentence · when`. Fresh lab: `Waiting for a yes (0)` + `Nothing waits for a yes.`;
  waiting rows were not seen on device (unit-tested helper only).
- **Rules:** heading `Rules (N)` = `Rules (36)`; rules are grouped by **consecutive** `about` values
  in server order (rules 7 → agents 3 → rights 9 → decided 6 → waits 11). Each group: heading
  `aboutName` (section-heading style + heading semantics) then small soft `aboutSays`. Observed:
  `The rules we work by` / `The handbook, policies, playbooks and how we work`; `What an agent is and
  may do` / `Its handbook, skills, tools and places`; `What gives rights` / `Mandates, plugins and
  keys`; `Approving, and moving what a person approved` / `An agent can suggest a newer version. It
  counts only after a yes`; `Work that waits for a person` / `Answering it, skipping a step, or
  stopping a run`. Each rule row is one static node, ≥ 48 dp, contentDescription = the sentence
  verbatim (`clickable=false`); hairline dividers between rules in a group; no tap, no OpenPage.
  First sentence: `Moving something into or out of the handbook needs a person who may approve.`
  Last: `Signing the results of work needs a person who may approve.`
- **Reload + busy:** 48×48 dp **Reload** (`FkIcon.Restore`, label `Reload`) dispatch `openTrust`; while
  loading `Opening…` is shown under the subtitle (polite live region) and the content stays visible.
  Captured with a temporary 4 s delay proxy `127.0.0.1:4796` → 4752 (only `/v1/trust` delayed,
  `adb reverse tcp:4796`): `r11-10` has `Opening…` + rule rows + Reload; `r11-11` has `Opening…` gone
  and the rows back. Then the proxy was stopped, the 4796 reverse removed, and the app reconnected
  directly to 4752.
- **200% font scale:** subtitle and headings wrap (`r11-07`); the long rule `Moving something into or
  out of the handbook needs a person who may approve.` wraps to 375.6×125.7 dp with the full sentence
  intact (`r11-07b`); no clipping seen. Reset to 1.0 afterwards.
- **Empty rules (`Nothing always needs a person.`):** implemented (view-owned copy); not seen on device
  (36 rules).

## Emulator walk (fresh lab 4752, debug APK `c745a266…`)

Connected via Settings (`http://127.0.0.1:4752` + key) → live Today. Evidence files are PNG + `-ui.xml`
pairs in `mobile/out/android/r11-live-trust/`.

| Step | Evidence | Observed |
| --- | --- | --- |
| Fixture Today | `r11-00-fixture-today` | No Journal, Search, Graph, Members or Trust action in the fixture topbar |
| Live Today | `r11-01-live-today` | **Journal** `[256,128][382,254]`, **Search** `[382,128][508,254]`, **Graph** `[508,128][634,254]`, **Members** `[634,128][760,254]`, **Trust** `[760,128][886,254]` (all 48×48 dp); title `Today` `[32,165][256,217]` not clipped; Live chip `[962,171][1024,211]` |
| Open Trust | `r11-02-trust-top` | `Trust`, Live, subtitle, `Who may say yes` → `Ana`, `Policies (0)` → `No policy holds now.`, `Waiting for a yes (0)` → `Nothing waits for a yes.`, `Rules (36)`, `The rules we work by` + `The handbook, policies, playbooks and how we work`, first 7 rule rows visible (static, e.g. `Moving something into or out of the handbook needs a person who may approve.`, 375.6×64.4 dp); Back + Reload 48×48 dp |
| Scroll: agents group | `r11-03-trust-rules-agents` | `What an agent is and may do` + `Its handbook, skills, tools and places`; `What gives rights` + `Mandates, plugins and keys` |
| Scroll: rights rows | `r11-04-trust-rules-rights` | `What gives rights` rows: `Moving a plugin …`, `Moving a mandate …`, `Letting a computer in needs a person with their own key, for themselves.`, `Letting changes count ahead of time, by a yes to a mandate needs a person who may approve.`, `Putting a mandate into the trash …`, `Pausing a mandate …` |
| Scroll: decided + waits | `r11-05-trust-rules-waits` | `Approving, and moving what a person approved` + its aboutSays; `Work that waits for a person` + `Answering it, skipping a step, or stopping a run`; rows … `Taking back what a mandate accepted …`, `Answering for a task …` |
| Scroll: end | `r11-06-trust-rules-end` | `Answering it, skipping a step, or stopping a run`; last rows `Sending work back without holding its step needs a person who may write.`, `Choosing the place of a result needs a person who may write.`, `Signing the results of work needs a person who may approve.` (static, 48–63 dp) |
| 200% font scale | `r11-07-font200-trust-top`, `r11-07b-font200-trust-rule` | Subtitle/sections wrap; long rule wraps to 375.6×125.7 dp, sentence intact; reset to 1.0 |
| Back on Trust | `r11-08-today-after-trust` | Live Today with all five icons |
| Reopen Trust | `r11-09-trust-reopened` | Same top content (Who may say yes → Ana; Policies (0); Waiting (0); Rules (36); first rule rows) |
| Busy Reload (delay proxy 4796) | `r11-10-busy-reload` | `Opening…` under the subtitle; rule rows still visible; Reload present |
| After delayed reload | `r11-11-after-reload` | `Opening…` gone; rule rows visible again |
| Final state | `r11-12-final-live-today` | Reconnected directly to 4752; live Today with Journal + Search + Graph + Members + Trust |

**Server truth** (`GET /v1/trust` on 4752, saved as `trust-server.json`): approvers `["people/ana"]`
(mapped `["Ana"]`); policies **0**; waiting **0**; rules **36** — `rules 7, agents 3, rights 9,
decided 6, waits 11`; `more 0`; `complete true`. The mapped `aboutName`/`aboutSays`/`sentence` values
are the five groups and sentences listed above.
**Logcat:** `logcat-r11.txt` — 0 `FATAL EXCEPTION` / `AndroidRuntime` lines; installed base.apk sha256
`c745a2667d90f24049324dcc524e6748281f9b677de65de1884e3e979d467626` (matches target).

## Tests and builds

| Check | Result |
| --- | --- |
| JVM unit tests | **75/75**, 0 failures/errors: `RustCoreTest` 12, `LiveJsonTest` 6, `SearchJsonTest` 4, `SearchSummaryTest` 5, `ThreadsJsonTest` 4, `JournalJsonTest` 5, `JournalGroupsTest` 3, `GraphJsonTest` 5, `GraphLabelsTest` 6, `MembersJsonTest` 5, `MembersLabelsTest` 5, `LiveCallGateTest` 4, **`TrustJsonTest` 5**, **`TrustLabelsTest` 6** |
| Instrumented Compose UI tests | **4/4** `FactkeepUiTest` (fixture path, unchanged) on `emulator-5554` |
| `:app:assembleDebug` | **BUILD SUCCESSFUL** → `app-debug-live.apk` 27,027,873 B, sha256 `c745a266…` |
| `:app:assembleRelease` (R8) | **BUILD SUCCESSFUL** → `app-release-r8.apk` 16,117,652 B, sha256 `c2d1c237…` (not walked) |
| Fixture smoke | `smoke.sh` **20 pass / 0 fail / 4 not run / 1 pending** PASS (`fixture-smoke.txt`) |
| `cargo xtask check` | all 14 checks pass (run after the build dirs were cleaned) |
| `cargo xtask verify` | not run in this task; the lead runs the repo-wide verify |

## Not covered in round 11

- **Read-only page:** no policy editing/creating, no mandates page, no approve/refuse of a waiting
  policy, no views or filters; rows never dispatch OpenPage (all rows static in UI XML).
- **Fresh lab had no policies and no waiting policies:** policy rows, waiting rows, and the
  `and N more` line were not seen on device; their meta/label helpers are unit-tested
  (`TrustLabelsTest`), but the rendered policy/waiting rows remain unexercised.
- **Failed `openTrust` on device:** the core keeps the screen/trust and sets warn toast
  `Couldn't open the trust page: …`; core/JVM only. `openTrust` when the workspace is not ready is
  ignored.
- **Empty Trust pieces:** `Nobody may say yes yet.` and `Nothing always needs a person.` are
  implemented (helpers unit-tested) but not seen on device; `No policy holds now.` and `Nothing waits
  for a yes.` were seen.
- **First-open busy label:** the core switches to Trust only after the fetch, so `Opening…` is only
  observable on reload (captured via the delay proxy).
- **Dark mode of Trust, rotation on Trust, 200% for the policies/waiting rows:** not exercised (200%
  was covered on the top sections and a long rule).
- **TalkBack speech / focus order / live-region announcement:** not installed; content descriptions,
  heading semantics and the busy live region are only checked in UI XML.
- **Trust on the R8 release APK; HTTPS/TLS; physical device; store signing; iOS; performance of the
  new screen; human design/UX review (PENDING).**
