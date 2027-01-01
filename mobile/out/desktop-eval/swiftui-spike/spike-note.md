# Native SwiftUI desktop-shell evaluation spike (task-56, round 15)

Evaluation only. No product source, binary, baseline, spec, harness, core/live/uniffi, Android or root doc was changed. The scratch copy lived at `/tmp/fk-r15-swiftui-spike/Mvp` and was deleted after this note; the diff is kept in `spike.diff` and inlined below. Evidence lives only under `mobile/out/desktop-eval/swiftui-spike/`.

## What was built and rendered

- Copied `mobile/swift/Mvp` (25 `.swift` files, 9,600 lines) to `/tmp/fk-r15-swiftui-spike/Mvp`. Only the copy was edited.
- In the copy, `main.swift` got one env-driven desktop content size (`FK_SPIKE_WIDTH`/`FK_SPIKE_HEIGHT`, default **1200×900**) used for the **host window** (`contentRect`, `setContentSize`, the gui-smoke size check) and the **fixture snapshot content size** (`fkRunSnapshots` `NSSize`; `fkSnapshotBitmap` already takes the size and frames `FKRootView` at `size.width × size.height`). No view/layout code was changed.
- Built the spike binary with the same `swiftc` recipe as `mobile/mvp/run.sh` / `mobile/swift/Mvp/run.sh` (generated UniFFI Swift compiled in place + `libfactkeep_mobile_uniffi.a` linked), output `/tmp/fk-r15-swiftui-spike/factkeep-mvp-spike` (never the product binary).
- Rendered the **existing fixture snapshots offline** (`--fixture mobile/mvp/fixture.json --snapshot DIR`) at 1200×900, 1440×900 and 1024×768. No live mode, no real window, no `--gui-smoke` launch, no VoiceOver/perf claims. These are the same off-screen AppKit `NSHostingView` + `cacheDisplay` QA renders the product uses.
- Copy deleted after the run (`rm -rf /tmp/fk-r15-swiftui-spike`). Product binary untouched: `mobile/core/target/mvp/factkeep-mvp` still 32,415,968 B, mtime 11:46; `diff -ruN mobile/swift/Mvp /tmp/.../Mvp` showed **only `main.swift`** different.

### Build

```bash
SDK="$(xcrun --show-sdk-path)"
UNIFFI_GEN="$PWD/mobile/uniffi/generated/swift"
UNIFFI_SWIFT="$UNIFFI_GEN/factkeep_mobile_uniffi.swift"
UNIFFI_MODULEMAP="$UNIFFI_GEN/factkeep_mobile_uniffiFFI.modulemap"
UNIFFI_LIB="$PWD/mobile/uniffi/target/release/libfactkeep_mobile_uniffi.a"
SOURCES=(); while IFS= read -r f; do SOURCES+=("$f"); done < <(find /tmp/fk-r15-swiftui-spike/Mvp -maxdepth 1 -name "*.swift" | sort)
swiftc -sdk "$SDK" -target arm64-apple-macosx14.0 -module-cache-path /tmp/fk-mvp-swift-module-cache \
  -Xcc -fmodule-map-file="$UNIFFI_MODULEMAP" -Xcc -I"$UNIFFI_GEN" \
  "${SOURCES[@]}" "$UNIFFI_SWIFT" "$UNIFFI_LIB" -o /tmp/fk-r15-swiftui-spike/factkeep-mvp-spike
```

- Sources: 25 Swift files; generated UniFFI Swift 40,681 B (unchanged); UniFFI staticlib 139,890,248 B (11:26, unchanged; the recipe links it, cargo not involved).
- **Build wall time: 14 s** (warm module cache, `date +%s` around `swiftc`); **spike binary 32,416,112 B** (product 32,415,968 B; +144 B for the env constants); 144 benign `was built for newer macOS version` linker warnings.
- Build log kept at `spike-build.log`.

### Render

```bash
FK_SPIKE_WIDTH=1200 FK_SPIKE_HEIGHT=900 /tmp/fk-r15-swiftui-spike/factkeep-mvp-spike \
  --fixture mobile/mvp/fixture.json --snapshot /tmp/fk-r15-swiftui-spike/shots-1200x900
# likewise 1440x900 and 1024x768
```

- Each run renders the full fixture set: **26 PNGs / 13 scenarios × light+dark**, `ok: true`; **~11 s** per run at 1200×900 (26 off-screen AppKit renders, each with a 0.30 s settle).
- PNGs are 2× Retina pixels: 1200×900 → **2400×1800**, 1440×900 → **2880×1800**, 1024×768 → **2048×1536**.
- Ink from the host’s content-band heuristic (scaled by height/844; not comparable to the 390×844 baseline):

| size | count | minInk | today L/D | page L/D | review L/D | capture L | inbox L | settings L | page-draft L |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1200×900 | 26 | 2,235 | 19,172 / 19,197 | 10,562 / 10,768 | 18,060 / 18,276 | 5,081 | 16,369 | 11,746 | 7,058 |
| 1440×900 | 26 | 2,235 | 19,652 / 19,677 | 11,202 / 11,408 | 19,820 / 20,036 | 5,561 | 16,849 | 12,706 | 7,378 |
| 1024×768 | 26 | 2,549 | 15,549 / 15,567 | 8,985 / 9,123 | 26,996 / 27,226 | 4,606 | 16,115 | 9,128 | 7,165 |

Full per-file ink and the run output are in `snapshot-1200x900.json`, `snapshot-1440x900.json`, `snapshot-1024x768.json`.

## Exact diff in the copy (only `main.swift`)

```diff
@@ -24,6 +24,12 @@
 enum FKRunMode { case gui, smoke, snapshot, guiSmoke, liveSmoke, liveThreadSmoke, liveSearchSmoke, liveJournalSmoke, liveGraphSmoke, liveMembersSmoke, liveTrustSmoke, liveHistorySmoke, liveTasksSmoke, liveEditSmoke, liveSnapshot, help }
 
+// Desktop-eval spike only (scratch copy, not the product): the host window and fixture
+// snapshot content size are desktop-sized by default, overridable for the renders.
+// The product host keeps its 390x844 phone-shaped content size.
+let fkSpikeContentWidth = CGFloat(Double(ProcessInfo.processInfo.environment["FK_SPIKE_WIDTH"] ?? "") ?? 1200)
+let fkSpikeContentHeight = CGFloat(Double(ProcessInfo.processInfo.environment["FK_SPIKE_HEIGHT"] ?? "") ?? 900)
+
 let fkHelpText = [
@@ -463,7 +469,7 @@  (fkRunSnapshots)
-    let size = NSSize(width: 390, height: 844)
+    let size = NSSize(width: fkSpikeContentWidth, height: fkSpikeContentHeight)
@@ -528,7 +534,7 @@  (FKAppDelegate.applicationDidFinishLaunching)
-        let contentRect = NSRect(x: 0, y: 0, width: 390, height: 844)
+        let contentRect = NSRect(x: 0, y: 0, width: fkSpikeContentWidth, height: fkSpikeContentHeight)
@@ -541,7 +547,7 @@
-        window.setContentSize(NSSize(width: 390, height: 844))
+        window.setContentSize(NSSize(width: fkSpikeContentWidth, height: fkSpikeContentHeight))
@@ -725,7 +731,7 @@  (finishGUISmoke)
-        let ok = window.isVisible && abs(size.width - 390) < 0.5 && abs(size.height - 844) < 0.5
+        let ok = window.isVisible && abs(size.width - fkSpikeContentWidth) < 0.5 && abs(size.height - fkSpikeContentHeight) < 0.5
```

Unchanged on purpose: `Theme.swift` `screenWidth/screenHeight = 390/844` (grep shows only the declarations, no uses), the live snapshot size in `LiveModes.swift` (390×844, live not rendered), the help text, and the ink-band height/844 scale. Full diff: `spike.diff`.

## Reuse: what the native host is today

- **25 Swift files, 9,600 lines** under `mobile/swift/Mvp` (copy 9,606): AppStore, LiveBackend, LiveModes, LiveUI, ReasonEditor, Models, Theme, Icons, Components, RootView, main + 14 screen files (Today, Inbox, Review, Page, Capture, Settings, Search, Journal, Graph, Members, Trust, Tasks, Task, Edit).
- **14 screens** (`FKScreen`): `today, inbox, capture, settings` (roots), `item, page` (shared fixture+live), and 8 **live-only** routes: `search, journal, graph, members, trust, tasks, task, edit`.
- **29 event shapes** (`FKAppEvent`): the 12 shared core events + 17 live-only (`refresh`, `refuseWithReason`, 4 thread events, `openSearch`/`find`, `openJournal`, `openGraph`, `openMembers`, `openTrust`, `openTasks`/`openTask`, `editPage`/`saveEdit`/`cancelEdit`).
- Same Rust core via generated UniFFI (`AppHandle` fixture + `LiveApp` live); the host has fixture flows + live smokes on fresh labs (round 14: edit 14/14, tasks 11/11, history 7/7, trust 10/10, members 10/10, graph 15/15, journal 13/13, search 13/13, thread 17/17, live 11/11) — those were **not** re-run in this spike.
- Compared with the roadmap baseline: web client **~31.9k feature lines across 290 TS/TSX files** under `web/app` (~43k UI lines overall) and **24 prefix routes** (Today, pages, tasks, agents, trust, people, artifacts, graph, journal, kinds, plugins, start, tips, activity, trash, new, spaces, etc.). The Tauri desktop (`desktop/`, 297 lines Rust src + `ui/` web client) hosts the full web client in the system webview + embedded `factkeep` server and already has full web parity (its 4 packed-app tests pass per the lead: launch/self sign-in/persistence, origin confinement, page-cannot-call-shell, quit stops server; evidence under `mobile/out/desktop-eval/tauri/`).
- So the native host reuses the **core and 14 phone-shaped screens**, not the web client: it is far from the Tauri desktop’s feature surface (no Tiptap editor depth, artifacts, admin/mandates/plugins, multi-space, files/uploads, graph drawing, trash, activity, kinds, start/tips/new, agents/questions, trust actions, …).

## What the phone layout does at desktop width (from the renders)

Rendered and inspected (light unless noted): `today-1200x900.png`, `page-1200x900.png`, `review-1200x900.png`, `capture-1200x900.png`, `today-1440x900.png`, `today-1024x768.png`; selected dark variants (`today/page/review/capture-dark-1200x900.png`) and `inbox/settings/page-draft-1200x900.png` were copied but not all viewed.

- **It stretches, it does not reflow.** `FKRootView`/`ScrollView` take the whole window; there is no max-width reading column. At 1200 pt the Today/Review/Page text runs edge to edge with only ~18 pt padding: description and body lines reach ~90–115 characters, and cards/hairlines span the full width (Review properties card ~1,180 pt; Page property rows ~1,160 pt).
- **Rows lose their association:** in Today the right-side `Waits` chips and chevrons sit ~1,100 pt (1440: ~1,370 pt) from the title; a page comment’s `1 h ago` sits at the far right of a 1,160 pt row. Capture’s Title/Note fields stretch to ~1,160 pt with the placeholder at the left; its helper line becomes one very long line; the disabled `Save page` bar and `Approve` are full-width 48 pt bars; Review’s `Refuse`/`Keep for later` split 50/50 across the whole window.
- **The shell stays phone-like:** a full-width bottom tab bar with four tabs spread across 1,200/1,440 pt (Today / Inbox / Capture / Settings), a single-row topbar (fixture: just the title; the five live-only icons — Graph, Journal, Search, Members, Trust — are hidden in fixture mode and would sit at the far right in live mode), no sidebar, no multi-pane list+detail, no toolbar/menu bar, no keyboard-shortcut affordance beyond the local Cmd+1–4/Escape monitor (source read; not exercised here).
- **Fixed phone type/tokens:** text and controls keep the 390×844 sizes (16 pt body, 19 pt section heads, 44/48 pt controls); nothing scales with the window.
- **Height behaviour:** at 1024×768 only 4 of Today’s 5 waiting rows fit (scrolls); at 1200×900 and 1440×900 all 5 fit, leaving large empty space to the right and below short content. Capture/Page/Review have large empty vertical areas.
- Dark mode renders with the same tokens (no layout difference observed).
- Net: the reuse gives a working, recognizable Factkeep UI at desktop size for free, but it reads as a stretched phone app, not a desktop app.

## What a real native desktop shell would still need

1. **Desktop layout:** max-width/reading column or 2–3 panes (sidebar/navigation + list + detail), toolbar, density/spacing breakpoints, window-size-responsive typography; the 14 phone screens would need desktop variants or a new desktop layer.
2. **Menus + keyboard:** a real macOS main menu (File/Edit/View/Window/Help), standard shortcuts beyond Cmd+1–4/Escape (Cmd+N, Cmd+F, Cmd+Z, Cmd+W, …), menu-item enablement/validation, focus order.
3. **Window/session state:** size/position persistence, multiple windows or tabs, state restoration; review/compare panes.
4. **Local server + sign-in like Tauri:** start/stop the embedded `factkeep` server, self sign-in (key/cookie handling, origin confinement, page-cannot-call-shell equivalent), port/lifecycle management, quit-stops-server; the current host expects someone else to run a lab and a key file.
5. **Packaging/signing/updates:** `.app` bundling, Info.plist/entitlements, codesign/notarization, update channel, crash reporting; the spike binary is an unsigned `/tmp` executable.
6. **Feature parity with the web client:** the 24 prefix routes and web-only surface — Tiptap rich-text editor depth (formatting, parts, mentions, attachments), artifacts, admin/mandates/plugins, multi-space switching, files/uploads, graph drawing (the native Graph is a list), trash, activity, kinds, start/tips/new, agent questions, trust actions, page history restore/diff, settings depth, etc.
7. **Verification:** real-window GUI walk, VoiceOver/accessibility audits (all 14 screens), Dynamic Type/scale, keyboard traversal, cold start/memory/large-page/large-graph/scroll/typing performance on desktop hardware, crash/offline/HTTPS behaviour, store/update signing.
8. **Maintenance:** a third (with Android + iOS planned) / fourth (with Tauri) UI surface — every product change would have to be implemented/verified in SwiftUI too; the Tauri app already gets the web client’s changes.

## Honest limits of this spike

- **No desktop layout was built** — only the existing phone layout at desktop size (constants changed in a scratch copy).
- **No live mode rendered** (tasks/task/edit/trust/… are live-only; skipped as instructed). Fixture snapshots only: Today, Inbox, Review, Page, Page-draft, Capture, Settings (+ the other 6 fixture scenarios exist in the JSON/registry but were not copied).
- **No real window launched**; `--gui-smoke` was not run. The window-size change compiles but was only exercised through the fixture snapshot size and the gui-smoke size check source; no claim about the real window/menus.
- **No VoiceOver, Accessibility Inspector, Dynamic Type, performance/memory/cold-start measurements.** Ink is the host’s content-band heuristic, not a readability/visual-fidelity measure; no baseline was re-recorded and no snapshot gate was run on these renders (they are evidence, not a gate).
- **No Tauri runs here:** the Tauri comparison uses the roadmap baseline and the lead’s packed-app results (evidence under `mobile/out/desktop-eval/tauri/`), not a re-run by this spike.
- **Timeboxed (~30 min):** one scratch copy, one build, three fixture renders, selected renders inspected. The exact 14-screen/29-event counts and LOC are from the product source; the phone-at-desktop observations are from the inspected PNGs listed above.
- `/tmp/fk-r15-swiftui-spike` removed after the note; diff preserved (`spike.diff` + above).

## Finding (evaluation only; no product change made)

- **What reuse gives:** a real, working Factkeep UI on the same Rust core via UniFFI at low cost — 25 files / 9,600 lines compile in **14 s** to a **32.4 MB** single binary (no webview/JS/server bundled), covering **14 screens** (6 fixture+live roots/details + 8 live-only routes) with the existing fixture+live verification.
- **What it does not give:** a desktop shell. At 1200×900/1440×900 the phone layout simply stretches (long full-width text/rows, far-away actions, full-width bottom tab bar, no sidebar/panes/menus/window state); and the feature surface is 14 screens vs the Tauri desktop’s full web parity (24 prefix routes, ~31.9k feature lines; Tiptap, artifacts, admin, multi-space, files, graph drawing, plugins, trash, activity, …). A real native desktop shell would need the list above (desktop layout layer, menus/shortcuts, server/sign-in, packaging, all web-only routes, accessibility/perf, and a third/fourth UI surface to maintain).
- **Recommendation for the Phase-5 go/no-go:** **no concrete win for replacing Tauri on desktop today** — keep Tauri as the desktop app and treat the SwiftUI host as the mobile/phone UI that already shares the core; revisit a native desktop shell only if/when the mobile parity waves bring the SwiftUI surface to feature parity and a dedicated desktop layout/menu/server/packaging layer is funded. (Owner decision; not committed.)

## Evidence files (`mobile/out/desktop-eval/swiftui-spike/`)

- Renders at 1200×900: `today-1200x900.png`, `page-1200x900.png`, `review-1200x900.png`, `capture-1200x900.png`, `inbox-1200x900.png`, `settings-1200x900.png`, `page-draft-1200x900.png`; dark: `today-dark-1200x900.png`, `page-dark-1200x900.png`, `review-dark-1200x900.png`, `capture-dark-1200x900.png`.
- 1440×900: `today-1440x900.png`, `page-1440x900.png`, `review-1440x900.png`, dark `today-dark-1440x900.png`.
- 1024×768: `today-1024x768.png`, `page-1024x768.png`, `review-1024x768.png`, `capture-1024x768.png`.
- `snapshot-1200x900.json`, `snapshot-1440x900.json`, `snapshot-1024x768.json` (full per-file ink, count 26 each), `spike-build.log`, `spike.diff`, `spike-note.md`.

All PNGs are 2× pixel renders (2400×1800 / 2880×1800 / 2048×1536) of the unmodified product views at the desktop content size. Nothing under `mobile/swift/Mvp`, `mobile/core`, `mobile/live`, `mobile/uniffi`, `mobile/android`, `mobile/harness`, `mobile/reference`, specs or root docs was changed; `/tmp/fk-r15-swiftui-spike` is deleted.
