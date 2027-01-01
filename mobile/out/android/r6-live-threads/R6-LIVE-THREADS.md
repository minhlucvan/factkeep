# Android live thread actions — round 6 evidence (task-30, 2026-12-31)

**Status: PASS on the Android 16 / API 36 arm64 emulator against a fresh real lab server.** This is
emulator evidence, not a device/release/store claim. TalkBack is not installed (speech NOT RUN).

## Artifacts / environment

| Item | Value |
| --- | --- |
| Debug APK (installed, walked) | `mobile/out/android/target/app-debug-live.apk` — **25,930,145 bytes**, sha256 `62a5f1dc0d1c946be62b0a09ebec4afafd6661f6956e38a41f417ff3bdfbe86a` (hash of the installed base.apk matched) |
| Release R8 APK | `mobile/out/android/target/app-release-r8.apk` — **15,085,460 bytes**, sha256 `b3161b85daeceaa040f1010f9045434b0173bf5c2e05e51eb8f41516d436c46d` (built, not walked for threads) |
| History | round-5 debug 25,821,854 B `1fd72100…`, release 14,905,236 B `6285d986…`; round-4 debug 25,733,537 B `931e3cc5…`; round-3 25,836,495 B `699e488a…`; round-2 `app-debug-rust.apk` 25,769,789 B `588bbc02…` |
| Emulator | `fk-api36` (Android 16 / API 36, arm64-v8a, headless), serial `emulator-5554`, font_scale 1.0, night no, rotation 0 |
| Lab | fresh `mobile/live/serve.sh --dir /tmp/fk-r6-android-live --port 4703`, `adb reverse tcp:4703 tcp:4703`; person key read from `/tmp/fk-r6-android-live/person.key` (never committed, printed or screenshot; cleared from the form on connect). The 4700 lab was not touched. |
| Server libraries | existing `app/target/jniLibs` .so (timestamp 07:57, task-28); `scripts/build-rust.sh` was **not** run |
| App state at end | debug APK `62a5f1dc…` installed, fixture Today, pid alive, **0 app FATAL/AndroidRuntime** lines; emulator left running. Lab 4703 left running: `notes/chioggia` has **1 open thread, 2 said lines**, resolved 0. |

## What changed

- **Model/JSON** — `AppState.kt`: `CommentThread(id, whenLabel, resolved, mayResolve, said: List<Comment>)`; `PageDoc.threads: List<CommentThread> = emptyList()`. `StateJson.kt`: parses `page.threads` (absent → empty; `when` → whenLabel; `mayResolve`; `said[]` → `Comment`); flat `comments` parsing unchanged.
- **Events** — `AppEvents.kt`: `PageComment(text)` → `{"type":"pageComment","text":…}`, `ThreadReply(thread,text)` → `{"type":"threadReply","thread":…,"text":…}`, `ThreadResolve(thread)` → `{"type":"threadResolve","thread":…}`, `ThreadReopen(thread)` → `{"type":"threadReopen","thread":…}` (exact keys, tested). `parseEvent` round-trips them. `AppViewModel.onEvent`: the four are **live-only** — fixture mode returns early (like `Refresh`/`RefuseWithReason`); live mode uses the existing off-main `Dispatchers.IO` + `LiveCallGate` + `busy` path (no ViewModel/engine state-machine change; `LiveEngine` just forwards JSON).
- **Page UI** — `PageScreen.kt` + `FactkeepApp.kt` (`busy = current.busy`): heading stays `Comments` / `Comments (N)` (N = flat `page.comments.size`). Fixture pages (connection == null, `threads == []`) render exactly as before — flat comments card, no button, no spacer change. Live pages add **Add a comment** (even with no threads) and, when `page.threads` is non-empty, one card per thread: its `said` lines in the existing avatar/by/when/text style, a `Resolved` marker (green chip) on resolved threads, **Reply** + **Resolve** on open threads (Resolve only when `mayResolve`), **Open again** on resolved threads when `mayResolve`. Threads render in core order (open first, then resolved). Actions dispatch the live events; no optimistic UI; the core's toast reports the result (`Commented` / `Replied` / `Resolved` / `Opened again`).
- **Dialog** — `FkTextActionDialog` in `FactkeepWidgets.kt` (modelled on `FkReasonDialog`): title, intro, labelled multiline `FkTextField` with auto-focus, dynamic helper (`Write something first.` while blank → the action helper once text is typed), quiet **Cancel**, primary confirm (**Post** / **Reply**) disabled while trimmed text is empty. Used for Add a comment (title "Add a comment") and Reply (title "Reply", intro "Replying to Ana. Your reply is added to this thread."). Confirm closes the dialog and dispatches the event; blank text never sends.
- **Accessibility** — every thread action is one clickable node with a distinct `contentDescription` naming the thread's first author: **`Reply to Ana`**, **`Resolve thread started by Ana`**, **`Open thread started by Ana again`** (visible text stays short: Reply / Resolve / Open again). Dialog fields carry label semantics (`Comment` / `Reply` via `FkTextField`); Cancel/Post/Reply are labelled buttons; auto-focus on the field. 48 dp targets; actions stack full-width at `fontScale > 1.3`; dark-mode tokens only.

## Emulator walk (fresh lab 4703, debug APK `62a5f1dc…`)

| Step | UI evidence | Server truth (`GET /v1/page/threads?page=notes%2Fchioggia`[&resolved=true]) |
| --- | --- | --- |
| Connect: Settings → address `http://127.0.0.1:4703` + person key → Connect → live Today (Live chip, "Good morning, Ana") → tap **Chioggia** news | `r6-00-live-today.*`, `r6-01-page-before.*` (Page: Comments, **Add a comment**, "No comments yet.") | before: `{"threads":[],"open":0,"resolved":0,"newest":1}` |
| **Add a comment** → type `Where is the source for this price?` → **Post** | `r6-02-comment-dialog-filled.*` (dialog: title "Add a comment", intro, field text, helper, Cancel, Post), `r6-03-after-comment.*` (Comments (1), Ana "Where is the source for this price?"; actions **Reply to Ana**, **Resolve thread started by Ana**) | open **1**, resolved 0; thread `sys/reviews/notes/chioggia/c1`, `may_resolve:true`, said `[(people/ana, "Where is the source for this price?")]` |
| **Reply to Ana** → type `The market sheet says 50.` → **Reply** | `r6-04-reply-dialog-filled.*` (title "Reply", "Replying to Ana. Your reply is added to this thread.", Cancel, Reply), `r6-05-after-reply.*` (Comments (2), two said lines; Reply/Resolve still shown) | open 1, resolved 0; said **2 lines** = `[(people/ana, "Where is the source for this price?"), (people/ana, "The market sheet says 50.")]` |
| **Resolve thread started by Ana** | `r6-06-after-resolve.*` (Resolved chip + "just now" + two said lines; only action **Open thread started by Ana again**), `r6-08-toast-resolved.*` (toast `Resolved`) | open **0**, resolved **1**; resolved thread `…/c1`, `may_resolve:true`, 2 said lines |
| **Open thread started by Ana again** | `r6-07-after-reopen.*` (open again: two said lines, **Reply to Ana** + **Resolve thread started by Ana** back, no Resolved chip), `r6-09-toast-reopened.*` (toast `Opened again`) | open **1**, resolved **0**; 1 open thread, 2 said lines |
| 200% font scale on the live thread page (`settings put system font_scale 2.0`, live state kept through the config change) | `r6-10-font200-thread-actions.*`: **Reply to Ana** `[89,1723][991,1858]` = 343.6×51.4 dp and **Resolve thread started by Ana** `[89,1879][991,2014]` = 343.6×51.4 dp — stacked full-width; `r6-11-font200-reply-dialog.*`: Reply dialog fits (title, intro, label, helper "Write something first.", Cancel, Reply) | unchanged |
| Reset font 1.0; relaunch → fixture mode; fixture page (Black Krim) | `r6-12-fixture-page.*`: **no** Add a comment, **no** Reply/Resolve/Open again — fixture page unchanged; `r6-13-final-fixture-today.png` (fixture Today, 5 waiting) | — |
| Final | installed base.apk sha256 **`62a5f1dc…`**; `logcat-r6.txt` / `logcat-r6-final.txt`: **0** `FATAL EXCEPTION` / `AndroidRuntime` lines | open 1, resolved 0, 2 said |

Touch-target measurements from the dumps: **Reply to Ana** 171×126 px = 65.1×48 dp; **Resolve thread started by Ana** 213×126 px = 81.1×48 dp; **Open thread started by Ana again** 272×126 px = 103.6×48 dp; at 200% each action 343.6×51.4 dp. All ≥ 48 dp; contentDescription present on each clickable node in the XML.

## Tests / builds

- `:app:testDebugUnitTest`: **26/26** — `RustCoreTest` 12, `LiveJsonTest` 6, **new `ThreadsJsonTest` 4** (threads parsed: ids/when/resolved/mayResolve/said; flat comments still parsed; absent/empty threads → empty; exact JSON of the four events incl. key counts; parser round-trips and missing-field rejection), `LiveCallGateTest` 4.
- `:app:connectedDebugAndroidTest`: **4/4** instrumented Compose UI tests unchanged (fixture path).
- `:app:assembleDebug`: BUILD SUCCESSFUL → `app-debug-live.apk` **25,930,145 B**, sha256 `62a5f1dc…`.
- `:app:assembleRelease` (R8 + resource shrinking, debug-key signed, keep rules from round 5): BUILD SUCCESSFUL → `app-release-r8.apk` **15,085,460 B**, sha256 `b3161b85…` (not walked for threads; debug APK is the walked one).
- `mobile/mvp/smoke.sh`: **PASS — 20 pass, 0 fail, 4 not run, 1 pending**; `cargo xtask check`: **all 14 ok** (after cleaning `app/build`, `.gradle`, `.kotlin`). Evidence text files path-clean (no home paths, no key tokens).

## Not covered / caveats

- **Multiple threads on one page** were not walked (the fresh lab had one thread): the per-thread labels/actions are rendered per thread and the distinct-label logic is in code, but a page with an open + a resolved thread at once was not captured on the emulator.
- **Failure paths**: blank text is blocked by the disabled confirm + helper "Write something first." and by the core; a server-refused write (warn toast, resync, page kept), a page with `mayResolve:false` (no Resolve/Open again), and `threads` load failure are covered by the core's own tests, **not exercised on the device** here.
- **Toasts** for Commented/Replied were not captured (only `Resolved` and `Opened again` were caught before auto-dismiss); success is proven by UI state + server truth.
- **TalkBack/VoiceOver** is not installed on the emulator (no accessibility service) → speech, focus order and whether the contentDescriptions are announced are **NOT RUN**; only contentDescription presence in UI XML was checked. No keyboard/IME walk of the new dialogs beyond typing + auto-focus.
- **Dark mode on the new thread UI** was not re-captured (tokens only; dark mode of other screens was verified in round 4). **200% Add a comment dialog** was not opened (the same `FkTextActionDialog` was exercised via Reply at 200%).
- **Live threads on the R8 release APK**, HTTPS/TLS, physical device, store signing, iOS, performance of the new list: NOT RUN.
- Fixture pages look/behave as before (no new controls; 4/4 instrumented tests still pass; `r6-12-fixture-page.*`).
