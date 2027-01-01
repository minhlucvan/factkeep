# Round 5 — live page comments/threads on both native shells (2026-12-31)

**Status: PASS on the macOS SwiftUI host and the Android 16 emulator against a real lab server; read-only; NOT a release or web-parity claim.**

## What changed

- `mobile/live` (task-26): `open_page` and `refresh()` now fetch `GET /v1/page/threads?page=<key>` (open) and `...&resolved=true`, and map every `said` line with non-empty text into the existing `Page.comments` (`by` = `display_person`, `when` = `relative_when`, `text`). Open threads come first (server order), then resolved threads; each thread's `said` in order. A second open replaces the list (no duplicates).
- Best effort: a failed threads request leaves the page open with whatever loaded, keeps `connection.status = ready`, and shows a short `warn` toast `Comments couldn't load.` only when no other toast is showing.
- No state/type/UniFFI API change: both shells already render `page.comments` as by/when/text; only the live library and the shells were rebuilt.
- Tests: `mobile/live` **11/11** (`page_comments_list_open_threads_then_resolved`, `a_page_opens_with_a_warning_when_threads_fail`, `comments_keep_what_loaded_when_only_the_resolved_request_fails`, `refresh_picks_up_new_comments_and_reopen_does_not_duplicate` + the 7 existing); `mobile/live/lab.sh` **12/12**.

## SwiftUI host (macOS, generated UniFFI `LiveApp`)

- Fresh lab on `127.0.0.1:4691` (no threads): `live-snapshot` regenerated `mobile/out/mvp-live-shots/` (24 PNGs, incl. page without comments); `check-snapshots.mjs` **PASS — 67 entries, Hamming 0**; `live-smoke` **11/11**.
- Seeded two threads on `notes/chioggia` via the real API: open thread `Is this the current price?`, resolved thread `This price needs a source.` → reply `Added the source now.` → resolve.
- `factkeep-live … page notes/chioggia` state JSON: `page.comments` = [Ana "Is this the current price?" / "just now", Ana "This price needs a source." / "just now", Ana "Added the source now." / "just now"], `toast: null`.
- `live-snapshot --only page` → `mobile/out/mvp-live-comments/page-light.png` / `page-dark.png`: the live Chioggia page shows **Comments (3)** with the open thread first, then the resolved thread's two lines (Ana, relative time).

## Android (emulator-5554, Android 16 / API 36 arm64-v8a, debug APK)

- APK: `mobile/out/android/target/app-debug-live.apk` — **25,815,457 bytes**, sha256 `8ff700ad128646bf13b6bbcbaf0b622edac920613c617fbb6c2662681639a6cc`; installed hash verified `8ff700ad128646bf…`.
- Lab on `127.0.0.1:4692` (fresh `mobile/live/serve.sh`, one waiting item) + `adb reverse tcp:4692 tcp:4692`; two threads seeded on `notes/chioggia` as above (1 open, 1 resolved; `open 1 resolved 1`).
- Walk on the emulator: launch → Settings → fill **Server address** `http://127.0.0.1:4692` + masked key → **Connect** → live Today (Live chip, “Good morning, Ana”, 1 waiting, Chioggia news) → tap **Chioggia** → live **Page** shows `Comments (3)`, Ana “Is this the current price?”, Ana “This price needs a source.”, Ana “Added the source now.” (open thread first, then resolved).
- Evidence: `live-today-r5.png` / `live-today-r5-ui.xml` and `page-comments-live.png` / `page-comments-live-ui.xml` in this folder. `adb logcat -d` had **0 `FATAL EXCEPTION`** lines; the app process was alive while the page was captured (force-stopped afterwards for the cold-start re-measure).
- Tests on the final APK: **22/22 JVM** (`RustCoreTest` 12, `LiveJsonTest` 6, `LiveCallGateTest` 4) and **4/4 instrumented Compose UI** (`:app:connectedDebugAndroidTest`). R8 release APK rebuilt too: `app-release-r8.apk` 14,987,156 B, sha256 `138d8e4c544b2f92…`.

## Not covered

- Comments are **read-only**: no begin/reply/resolve UI, no thread grouping, no anchors (`at`), no `doc` answers, mentions, or resolved/thread metadata on each comment; open and resolved are one flat list.
- The comments-only failure path (page stays open, warn toast) is covered by mock tests, not on a device; the real-lab runs exercised working threads (open + resolved).
- No web reference for this state; the web has a full composer and thread UI, so this is a **narrower** read-only slice, not full parity. iOS NOT RUN; TalkBack/VoiceOver NOT RUN.