# Factkeep mobile MVP - gates

Status: **automated MVP gates passed; host-only; iOS NOT RUN; Android build NOT RUN (no complete debug APK artifact set); human review PENDING**

Generated: 2026-12-31T17:49:10.444Z

Host-only fixture demo; **not an iOS build**; Android debug APK built separately but **NOT installed/run on a device**; live server transport **NOT RUN in this fixture run** (separate live slice).

## Gates

| Gate | Status | Detail |
| --- | --- | --- |
| required-files | PASS | all 12 required MVP/contract/DX/doc files present |
| dx-scripts | PASS | run.sh and smoke.sh are executable bash scripts |
| fixture-shape | PASS | schema 1; 8 days / 5 waiting / 3 tasks / 4 news / 3 pages; unique ids; page refs resolve; savedStory zeroed; invented demo fixture only |
| contract-events | PASS | 12 fixture CONTRACT events match the Rust Event enum (camelCase type tag): tab, selectDay, openItem, openPage, back, approve, refuse, later, savePage, clearToast, reset, signOut; live-mode additions documented separately and handled in mobile/live: refresh, pageComment, threadReply, threadResolve, threadReopen, openSearch, find, openJournal, openGraph, openMembers, openTrust, openTasks, openTask, editPage, saveEdit, cancelEdit, openDevices, endKey |
| core-tests | PASS | 52 Rust core tests passed, 0 failed (cargo test exit 0) |
| abi-boundary | PASS | app/live C ABI retired: fk_app_*/fk_live_* gone from sources + header + staticlib (only Today-lab fk_today_view/fk_string_free remain, not linked by any app); Android, SwiftUI and the UniFFI crate use AppHandle/LiveApp |
| host-source | PASS | 33 Swift file(s) under mobile/swift/Mvp; use generated UniFFI AppHandle + LiveApp (stateJson/dispatch/refuseWithReason/refresh) and no fk_app_*/fk_live_* C ABI calls; screens Today/Inbox/Review/Page/Capture/Settings; no @State macros; 55 accessibilityLabel site(s) |
| host-events | PASS | all 12 CONTRACT event types are referenced in Swift host sources (static check; --smoke exercises inbox/approve/capture/reset) |
| host-a11y-static | PASS | static source only: 55 accessibilityLabel sites; 17 header trait(s); 16 hidden decorative icon(s); 21 hint(s); 44/48 pt hit-target constants; no raw hex outside mobile/swift/Mvp/GeneratedTokens.swift, mobile/swift/Mvp/Theme.swift; empty-state copy present |
| host-nav-static | PASS | static source only: FKTab = today,inbox,capture,settings; tab bar iterates all tabs; Inbox badge from waitingCount and hidden at 0; Back/Escape covers item + page |
| host-binary | PASS | mobile/core/target/mvp/factkeep-mvp present (39669616 bytes; Mach-O 64-bit executable arm64); newer than sources + generated UniFFI Swift + UniFFI staticlib |
| smoke-run | PASS | host --smoke exited 0 and printed ok:true JSON (7 steps) |
| smoke-transitions | PASS | init (5 waiting / 3 tasks / 4 news / 3 pages) -> inbox -> openItem(chioggia) -> approve (4 waiting, 1 approved, 5 news, ok toast) -> capture -> savePage (4 pages, 1 added, page screen on today tab) -> reset (5 waiting, 0 counts, 3 pages, 4 news, no toast) |
| smoke-checks | PASS | smoke checks passed: initState, selectedDay, coreStateMatches, inboxTab, openItem, approve, backAtRootIsNoOp, captureTab, emptyTitleRejected, savePage, reset, coreStateMatchesAfterReset |
| snapshot-scenarios | PASS | 26 QA PNGs for 13 scenarios x light/dark, all non-blank (ink 2531..15115; app minimum 250); off-screen AppKit renders; NOT a visual-fidelity, device or build gate |
| compose-source | PASS | 82 Kotlin files; Today/Inbox/Review/Page/Capture/SettingsScreen composables; Gradle project + manifest + README + shared fixture present; source checks only here (the Rust-core debug APK + 132 JVM tests + 4 Compose UI tests were built/run separately on an Android 16 emulator; see android-build) |
| compose-events | PASS | all 12 CONTRACT event types appear in Compose Kotlin sources (static check; debug APK evidence recorded separately) |
| compose-a11y-static | PASS | static source only (Rust-core debug APK ran on an Android 16 emulator; TalkBack/font scale NOT RUN): 77 contentDescription sites; semantics + heading() + Role; 48 dp target token in mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/theme/FactkeepTheme.kt, mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/theme/FactkeepTokens.kt, mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/theme/GeneratedTokens.kt; no raw colour outside tokens; empty-state copy present |
| fixture-only-clean | PASS | 138 demo/generated/host source files scanned: 0 remote URLs (loopback lab URLs allowed), 0 key patterns, 0 network/WebView APIs outside the round-21 web-shell allowlist (WKWebView/URLSession in WebShell.swift; Android WebView/HttpURLConnection in MainActivity/ui/web/web sign-in); ABI symbol names such as fk_app_* and fk_live_* are not keys; INTERNET permission for the Rust live mode: mobile/android/mvp/app/src/main/AndroidManifest.xml: android.permission.INTERNET |
| docs | PASS | README links plan, skill, Experiment 01, design spec + review, CONTRACT and fixture; documents run/smoke/gates commands; roles present; NOT RUN / NOT BUILT / PENDING stated honestly |
| ios-build | NOT RUN | No Xcode/iOS SDK/simulator/device on this host. The SwiftUI/AppKit host is a macOS app, not an iOS build. |
| android-build | NOT RUN | The gate does not build or install Android, and no complete debug-APK + JVM-test artifact set is present in this checkout (git-ignored mobile/out/android/); rebuild per mobile/android/mvp/README.md. Not installed or run on a device. |
| live-transport | NOT RUN | This MVP result is fixture-backed only: no server, HTTPS, bearer key, auth or sync path is exercised by the fixture smoke/gates. Live mode (mobile/live, --live host, task-15) is a separate slice, reported separately. |
| device-a11y | NOT RUN | VoiceOver/TalkBack, real touch targets, Dynamic Type, motion and haptics require a device; only static label/source checks ran. |
| human-review | PENDING | Owner/reviewer must review the running host app, design review and this report; automated gates never approve it. mobile/design/mvp-review.md present; findings remain for human review. |

## Evidence

```json
{
  "requiredFiles": {
    "required": 12,
    "missing": []
  },
  "fixture": {
    "schema": 1,
    "counts": {
      "days": 8,
      "waiting": 5,
      "tasks": 3,
      "news": 4,
      "pages": 3
    },
    "selectedDayIndex": 1,
    "demo": {
      "workspace": "Larkmoor Seeds",
      "person": "Me",
      "server": "Demo fixture",
      "note": "Invented data. No server connection in this MVP run."
    },
    "savedStory": {
      "approved": 0,
      "refused": 0,
      "added": 0,
      "note": "Numbers only; no facts are changed on a server in demo mode."
    }
  },
  "contract": {
    "events": [
      "tab",
      "selectDay",
      "openItem",
      "openPage",
      "back",
      "approve",
      "refuse",
      "later",
      "savePage",
      "clearToast",
      "reset",
      "signOut",
      "refresh",
      "pageComment",
      "threadReply",
      "threadResolve",
      "threadReopen",
      "openSearch",
      "find",
      "openJournal",
      "openGraph",
      "openMembers",
      "openTrust",
      "openTasks",
      "openTask",
      "editPage",
      "saveEdit",
      "cancelEdit",
      "openDevices",
      "endKey"
    ],
    "fixtureEvents": [
      "tab",
      "selectDay",
      "openItem",
      "openPage",
      "back",
      "approve",
      "refuse",
      "later",
      "savePage",
      "clearToast",
      "reset",
      "signOut"
    ],
    "liveEvents": [
      "refresh",
      "pageComment",
      "threadReply",
      "threadResolve",
      "threadReopen",
      "openSearch",
      "find",
      "openJournal",
      "openGraph",
      "openMembers",
      "openTrust",
      "openTasks",
      "openTask",
      "editPage",
      "saveEdit",
      "cancelEdit",
      "openDevices",
      "endKey"
    ],
    "liveHandled": [
      "refresh",
      "pageComment",
      "threadReply",
      "threadResolve",
      "threadReopen",
      "openSearch",
      "find",
      "openJournal",
      "openGraph",
      "openMembers",
      "openTrust",
      "openTasks",
      "openTask",
      "editPage",
      "saveEdit",
      "cancelEdit",
      "openDevices",
      "endKey"
    ],
    "rustVariants": [
      "Tab",
      "SelectDay",
      "OpenItem",
      "OpenPage",
      "Back",
      "Approve",
      "Refuse",
      "Later",
      "SavePage",
      "ClearToast",
      "Reset",
      "SignOut"
    ]
  },
  "boundary": {
    "headerDeclared": [
      "fk_today_view",
      "fk_string_free"
    ],
    "staticlibExports": [
      "_fk_string_free",
      "_fk_today_view"
    ],
    "retiredCAbi": "absent",
    "hostsUseUniffi": true,
    "testsPassed": 52,
    "testsFailed": 0
  },
  "hostSource": {
    "files": [
      "mobile/swift/Mvp/AppStore.swift",
      "mobile/swift/Mvp/CaptureScreen.swift",
      "mobile/swift/Mvp/Components.swift",
      "mobile/swift/Mvp/DevicesScreen.swift",
      "mobile/swift/Mvp/EditScreen.swift",
      "mobile/swift/Mvp/FKKeychain.swift",
      "mobile/swift/Mvp/GalleryScreen.swift",
      "mobile/swift/Mvp/GeneratedTokens.swift",
      "mobile/swift/Mvp/GraphScreen.swift",
      "mobile/swift/Mvp/Icons.swift",
      "mobile/swift/Mvp/InboxScreen.swift",
      "mobile/swift/Mvp/JournalScreen.swift",
      "mobile/swift/Mvp/LiveBackend.swift",
      "mobile/swift/Mvp/LiveModes.swift",
      "mobile/swift/Mvp/LiveUI.swift",
      "mobile/swift/Mvp/MembersScreen.swift",
      "mobile/swift/Mvp/Models.swift",
      "mobile/swift/Mvp/PageScreen.swift",
      "mobile/swift/Mvp/ReasonEditor.swift",
      "mobile/swift/Mvp/ReviewScreen.swift",
      "mobile/swift/Mvp/RootView.swift",
      "mobile/swift/Mvp/SearchScreen.swift",
      "mobile/swift/Mvp/SettingsScreen.swift",
      "mobile/swift/Mvp/TaskScreen.swift",
      "mobile/swift/Mvp/TasksScreen.swift",
      "mobile/swift/Mvp/Theme.swift",
      "mobile/swift/Mvp/TodayScreen.swift",
      "mobile/swift/Mvp/TrustScreen.swift",
      "mobile/swift/Mvp/UiRenderer.swift",
      "mobile/swift/Mvp/UiTree.swift",
      "mobile/swift/Mvp/UiTreeSmoke.swift",
      "mobile/swift/Mvp/WebShell.swift",
      "mobile/swift/Mvp/main.swift"
    ],
    "bytes": 656256,
    "accessibilityLabelSites": 55,
    "usesStateMacros": false,
    "uniffiEntryPoints": [
      "AppHandle(",
      "LiveApp(",
      "stateJson()",
      "dispatch(eventJson"
    ],
    "cAbiCalls": 0
  },
  "hostEvents": {
    "referenced": [
      "tab",
      "selectDay",
      "openItem",
      "openPage",
      "back",
      "approve",
      "refuse",
      "later",
      "savePage",
      "clearToast",
      "reset",
      "signOut"
    ],
    "missing": []
  },
  "hostA11y": {
    "accessibilityLabelSites": 55,
    "headerTraits": 17,
    "hiddenDecorative": 16,
    "hints": 21,
    "hitTargetConstants": 5,
    "rawHexOutsideTokens": [],
    "emptyStates": [
      "Nothing waits for you",
      "Nothing planned for this week.",
      "Nothing new.",
      "No comments yet."
    ]
  },
  "hostNav": {
    "tabCases": [
      "today",
      "inbox",
      "capture",
      "settings"
    ],
    "hasTabBar": true,
    "hasEscapeBack": true
  },
  "hostBinary": {
    "path": "mobile/core/target/mvp/factkeep-mvp",
    "exists": true,
    "executable": true,
    "bytes": 39669616,
    "kind": "Mach-O 64-bit executable arm64",
    "staleSources": [],
    "staleUniffi": false,
    "staleUniffiSwift": false,
    "uniffiArchive": "mobile/uniffi/target/release/libfactkeep_mobile_uniffi.a",
    "uniffiSwift": "mobile/uniffi/generated/swift/factkeep_mobile_uniffi.swift"
  },
  "smoke": {
    "exit": 0,
    "signal": null,
    "timedOut": false,
    "stdout": "{\"checks\":[{\"name\":\"initState\",\"ok\":true},{\"name\":\"selectedDay\",\"ok\":true},{\"name\":\"coreStateMatches\",\"ok\":true},{\"name\":\"inboxTab\",\"ok\":true},{\"name\":\"openItem\",\"ok\":true},{\"name\":\"approve\",\"ok\":true},{\"name\":\"backAtRootIsNoOp\",\"ok\":true},{\"name\":\"captureTab\",\"ok\":true},{\"name\":\"emptyTitleRejected\",\"ok\":true},{\"name\":\"savePage\",\"ok\":true},{\"name\":\"reset\",\"ok\":true},{\"name\":\"coreStateMatchesAfterReset\",\"ok\":true}],\"mode\":\"smoke\",\"ok\":true,\"steps\":[{\"added\":0,\"approved\":0,\"name\":\"init\",\"news\":4,\"pages\":3,\"refused\":0,\"screen\":\"today\",\"tab\":\"today\",\"tasks\":3,\"waiting\":5},{\"name\":\"inbox\",\"screen\":\"inbox\",\"tab\":\"inbox\",\"waiting\":5},{\"itemId\":\"chioggia\",\"name\":\"openItem\",\"screen\":\"item\",\"tab\":\"inbox\",\"waiting\":5},{\"approved\":1,\"name\":\"approve\",\"news\":5,\"screen\":\"inbox\",\"tab\":\"inbox\",\"toastKind\":\"ok\",\"waiting\":4},{\"name\":\"capture\",\"screen\":\"capture\",\"tab\":\"capture\"},{\"added\":1,\"name\":\"savePage\",\"pages\":4,\"screen\":\"page\",\"tab\":\"today\"},{\"added\":0,\"approved\":0,\"name\":\"reset\",\"news\":4,\"pages\":3,\"refused\":0,\"screen\":\"today\",\"tab\":\"today\",\"toastKind\":null,\"waiting\":5}]}",
    "stderr": ""
  },
  "smokeTransitions": {
    "steps": [
      "init",
      "inbox",
      "openItem",
      "approve",
      "capture",
      "savePage",
      "reset"
    ],
    "problems": []
  },
  "smokeChecks": [
    {
      "name": "initState",
      "ok": true
    },
    {
      "name": "selectedDay",
      "ok": true
    },
    {
      "name": "coreStateMatches",
      "ok": true
    },
    {
      "name": "inboxTab",
      "ok": true
    },
    {
      "name": "openItem",
      "ok": true
    },
    {
      "name": "approve",
      "ok": true
    },
    {
      "name": "backAtRootIsNoOp",
      "ok": true
    },
    {
      "name": "captureTab",
      "ok": true
    },
    {
      "name": "emptyTitleRejected",
      "ok": true
    },
    {
      "name": "savePage",
      "ok": true
    },
    {
      "name": "reset",
      "ok": true
    },
    {
      "name": "coreStateMatchesAfterReset",
      "ok": true
    }
  ],
  "snapshots": {
    "dir": "mobile/out/mvp-gate-shots-xAI5el",
    "expected": 26,
    "exit": 0,
    "count": 26,
    "files": 26,
    "scenarios": [
      "today",
      "today-empty",
      "inbox",
      "inbox-approved",
      "inbox-refused",
      "inbox-empty",
      "review",
      "page",
      "page-draft",
      "page-added",
      "capture",
      "capture-title",
      "settings"
    ],
    "ink": {
      "capture-dark": 3855,
      "capture-light": 3966,
      "capture-title-dark": 2847,
      "capture-title-light": 2923,
      "inbox-approved-dark": 10727,
      "inbox-approved-light": 10887,
      "inbox-dark": 14845,
      "inbox-empty-dark": 3022,
      "inbox-empty-light": 3072,
      "inbox-light": 15115,
      "inbox-refused-dark": 12181,
      "inbox-refused-light": 12453,
      "page-added-dark": 2531,
      "page-added-light": 2532,
      "page-dark": 7333,
      "page-draft-dark": 6957,
      "page-draft-light": 6819,
      "page-light": 7250,
      "review-dark": 14465,
      "review-light": 14197,
      "settings-dark": 8073,
      "settings-light": 8236,
      "today-dark": 13582,
      "today-empty-dark": 7304,
      "today-empty-light": 7407,
      "today-light": 13710
    },
    "sizes": {
      "today-light": {
        "bytes": 212940,
        "width": 780,
        "height": 1688
      },
      "today-dark": {
        "bytes": 209459,
        "width": 780,
        "height": 1688
      },
      "today-empty-light": {
        "bytes": 129577,
        "width": 780,
        "height": 1688
      },
      "today-empty-dark": {
        "bytes": 127276,
        "width": 780,
        "height": 1688
      },
      "inbox-light": {
        "bytes": 211132,
        "width": 780,
        "height": 1688
      },
      "inbox-dark": {
        "bytes": 206611,
        "width": 780,
        "height": 1688
      },
      "inbox-approved-light": {
        "bytes": 180141,
        "width": 780,
        "height": 1688
      },
      "inbox-approved-dark": {
        "bytes": 191583,
        "width": 780,
        "height": 1688
      },
      "inbox-refused-light": {
        "bytes": 197324,
        "width": 780,
        "height": 1688
      },
      "inbox-refused-dark": {
        "bytes": 203923,
        "width": 780,
        "height": 1688
      },
      "inbox-empty-light": {
        "bytes": 66402,
        "width": 780,
        "height": 1688
      },
      "inbox-empty-dark": {
        "bytes": 65343,
        "width": 780,
        "height": 1688
      },
      "review-light": {
        "bytes": 195564,
        "width": 780,
        "height": 1688
      },
      "review-dark": {
        "bytes": 195658,
        "width": 780,
        "height": 1688
      },
      "page-light": {
        "bytes": 154137,
        "width": 780,
        "height": 1688
      },
      "page-dark": {
        "bytes": 153660,
        "width": 780,
        "height": 1688
      },
      "page-draft-light": {
        "bytes": 133809,
        "width": 780,
        "height": 1688
      },
      "page-draft-dark": {
        "bytes": 133445,
        "width": 780,
        "height": 1688
      },
      "page-added-light": {
        "bytes": 89659,
        "width": 780,
        "height": 1688
      },
      "page-added-dark": {
        "bytes": 96365,
        "width": 780,
        "height": 1688
      },
      "capture-light": {
        "bytes": 109432,
        "width": 780,
        "height": 1688
      },
      "capture-dark": {
        "bytes": 107599,
        "width": 780,
        "height": 1688
      },
      "capture-title-light": {
        "bytes": 93068,
        "width": 780,
        "height": 1688
      },
      "capture-title-dark": {
        "bytes": 92117,
        "width": 780,
        "height": 1688
      },
      "settings-light": {
        "bytes": 166981,
        "width": 780,
        "height": 1688
      },
      "settings-dark": {
        "bytes": 163583,
        "width": 780,
        "height": 1688
      }
    },
    "minInk": 2531,
    "maxInk": 15115,
    "cleanedUp": true
  },
  "compose": {
    "files": [
      "mobile/android/mvp/app/src/androidTest/java/dev/factkeep/mobile/mvp/FactkeepUiTest.kt",
      "mobile/android/mvp/app/src/androidTest/java/dev/factkeep/mobile/mvp/ShellRulesInstrumentedTest.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/FactkeepApp.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/MainActivity.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/core/AppEvents.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/core/FactkeepCore.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/core/LiveEngine.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/core/RustCore.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/model/AppState.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/model/StateJson.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/state/AppViewModel.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/state/LiveCallGate.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/state/SignInCrypto.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/state/SignInStore.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/state/ViewModeStore.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/components/FactkeepChrome.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/components/FactkeepRows.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/components/FactkeepWidgets.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/design/DesignGallery.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/icons/FactkeepIcons.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/CaptureScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/DevicesScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/EditScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/GraphScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/InboxScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/JournalScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/MembersScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/PageScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/ReviewScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/SearchScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/SettingsScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/TaskScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/TasksScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/TodayScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/TrustScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/theme/FactkeepTheme.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/theme/FactkeepTokens.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/theme/GeneratedTokens.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/tree/UiTree.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/tree/UiTreeScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/web/WebAppScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/web/DeepLink.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/web/IntentOnce.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/web/SessionReauthGuard.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/web/SignInFallback.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/web/WebSession.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/web/WebShare.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/web/WebSignIn.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/web/WebTextZoom.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/core/DevicesJsonTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/core/EditJsonTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/core/GraphJsonTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/core/JournalJsonTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/core/LiveJsonTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/core/MembersJsonTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/core/PageHistoryJsonTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/core/RustCoreTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/core/SearchJsonTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/core/TaskDetailJsonTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/core/TasksJsonTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/core/ThreadsJsonTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/core/TrustJsonTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/state/LiveCallGateTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/state/SignInCryptoTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/ui/screens/DevicesLabelsTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/ui/screens/EditLabelsTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/ui/screens/GraphLabelsTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/ui/screens/JournalGroupsTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/ui/screens/MembersLabelsTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/ui/screens/PageHistoryLabelsTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/ui/screens/SearchSummaryTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/ui/screens/TasksLabelsTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/ui/screens/TrustLabelsTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/ui/theme/ThemeTokensTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/ui/tree/UiTreeJsonTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/web/DeepLinkTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/web/IntentOnceTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/web/SessionReauthGuardTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/web/SignInFallbackTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/web/WebShareTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/web/WebSignInTest.kt",
      "mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/web/WebTextZoomTest.kt"
    ],
    "projectFiles": [
      "mobile/android/mvp/README.md",
      "mobile/android/mvp/settings.gradle.kts",
      "mobile/android/mvp/build.gradle.kts",
      "mobile/android/mvp/app/build.gradle.kts",
      "mobile/android/mvp/app/src/main/AndroidManifest.xml",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/TodayScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/InboxScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/ReviewScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/PageScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/CaptureScreen.kt",
      "mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/SettingsScreen.kt"
    ],
    "compiledByGate": false,
    "note": "Source checks in this gate; the Android app runs the Rust core in fixture + live modes through generated Kotlin + JNA. A debug APK, 132 JVM tests and 4 instrumented Compose UI tests were built/run separately on an Android 16 emulator; recorded under evidence.androidArtifacts. The gate itself does not build or install."
  },
  "composeEvents": {
    "referenced": [
      "tab",
      "selectDay",
      "openItem",
      "openPage",
      "back",
      "approve",
      "refuse",
      "later",
      "savePage",
      "clearToast",
      "reset",
      "signOut"
    ],
    "missing": []
  },
  "composeA11y": {
    "contentDescriptionSites": 77,
    "semanticsSites": 229,
    "headingSites": 12,
    "roleSites": 32,
    "has48dpTarget": true,
    "rawHexOutsideTokens": [],
    "emptyStates": [
      "Nothing waits for you",
      "Nothing planned for this week.",
      "Nothing new.",
      "No comments yet."
    ]
  },
  "androidArtifacts": {
    "apk": "mobile/out/android/target/app-debug-live.apk",
    "apkPresent": true,
    "jvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.RustCoreTest.xml",
    "jvmTestsXmlPresent": true,
    "liveJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.LiveJsonTest.xml",
    "liveJvmTestsXmlPresent": true,
    "liveCallGateJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.state.LiveCallGateTest.xml",
    "liveCallGateJvmTestsXmlPresent": true,
    "threadsJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.ThreadsJsonTest.xml",
    "threadsJvmTestsXmlPresent": true,
    "searchJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.SearchJsonTest.xml",
    "searchJvmTestsXmlPresent": true,
    "searchSummaryJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.ui.screens.SearchSummaryTest.xml",
    "searchSummaryJvmTestsXmlPresent": true,
    "journalJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.JournalJsonTest.xml",
    "journalJvmTestsXmlPresent": true,
    "journalGroupsJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.ui.screens.JournalGroupsTest.xml",
    "journalGroupsJvmTestsXmlPresent": true,
    "graphJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.GraphJsonTest.xml",
    "graphJvmTestsXmlPresent": true,
    "graphLabelsJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.ui.screens.GraphLabelsTest.xml",
    "graphLabelsJvmTestsXmlPresent": true,
    "membersJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.MembersJsonTest.xml",
    "membersJvmTestsXmlPresent": true,
    "membersLabelsJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.ui.screens.MembersLabelsTest.xml",
    "membersLabelsJvmTestsXmlPresent": true,
    "trustJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.TrustJsonTest.xml",
    "trustJvmTestsXmlPresent": true,
    "trustLabelsJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.ui.screens.TrustLabelsTest.xml",
    "trustLabelsJvmTestsXmlPresent": true,
    "pageHistoryJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.PageHistoryJsonTest.xml",
    "pageHistoryJvmTestsXmlPresent": true,
    "pageHistoryLabelsJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.ui.screens.PageHistoryLabelsTest.xml",
    "pageHistoryLabelsJvmTestsXmlPresent": true,
    "tasksJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.TasksJsonTest.xml",
    "tasksJvmTestsXmlPresent": true,
    "taskDetailJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.TaskDetailJsonTest.xml",
    "taskDetailJvmTestsXmlPresent": true,
    "tasksLabelsJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.ui.screens.TasksLabelsTest.xml",
    "tasksLabelsJvmTestsXmlPresent": true,
    "editJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.EditJsonTest.xml",
    "editJvmTestsXmlPresent": true,
    "editLabelsJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.ui.screens.EditLabelsTest.xml",
    "editLabelsJvmTestsXmlPresent": true,
    "devicesJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.DevicesJsonTest.xml",
    "devicesJvmTestsXmlPresent": true,
    "devicesLabelsJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.ui.screens.DevicesLabelsTest.xml",
    "devicesLabelsJvmTestsXmlPresent": true,
    "signInCryptoJvmTestsXml": "mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.state.SignInCryptoTest.xml",
    "signInCryptoJvmTestsXmlPresent": true,
    "instrumentedUiTestsXml": "mobile/out/android/test-results/TEST-instrumented-FactkeepUiTest.xml",
    "instrumentedUiTestsXmlPresent": true,
    "emulator": {
      "dir": "mobile/out/android/emulator",
      "screenshots": 11,
      "ranOnEmulator": true
    },
    "builtByThisGate": false,
    "installedOrRunOnDevice": true,
    "apkBytes": 29064278,
    "apkIsZip": true,
    "apkSha256": "1d6858f06977886cf4a44aced31f6880eea3a603d2b9c07e5fc1457b3b60704b",
    "jvmTests": {
      "tests": 12,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "liveJvmTests": {
      "tests": 6,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "liveCallGateJvmTests": {
      "tests": 4,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "threadsJvmTests": {
      "tests": 4,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "searchJvmTests": {
      "tests": 4,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "searchSummaryJvmTests": {
      "tests": 5,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "journalJvmTests": {
      "tests": 5,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "journalGroupsJvmTests": {
      "tests": 3,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "graphJvmTests": {
      "tests": 5,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "graphLabelsJvmTests": {
      "tests": 6,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "membersJvmTests": {
      "tests": 5,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "membersLabelsJvmTests": {
      "tests": 5,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "trustJvmTests": {
      "tests": 5,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "trustLabelsJvmTests": {
      "tests": 6,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "pageHistoryJvmTests": {
      "tests": 5,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "pageHistoryLabelsJvmTests": {
      "tests": 3,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "tasksJvmTests": {
      "tests": 6,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "taskDetailJvmTests": {
      "tests": 4,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "tasksLabelsJvmTests": {
      "tests": 6,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "editJvmTests": {
      "tests": 4,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "editLabelsJvmTests": {
      "tests": 8,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "devicesJvmTests": {
      "tests": 5,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "devicesLabelsJvmTests": {
      "tests": 6,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "signInCryptoJvmTests": {
      "tests": 6,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "jvmTestsTotal": {
      "tests": 128,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "instrumentedUiTests": {
      "tests": 4,
      "skipped": 0,
      "failures": 0,
      "errors": 0
    },
    "artifactSetComplete": false
  },
  "clean": {
    "scanned": 138,
    "remoteUrls": [],
    "keyPatterns": [],
    "networkApis": [],
    "internetPermissions": [
      "mobile/android/mvp/app/src/main/AndroidManifest.xml: android.permission.INTERNET"
    ]
  },
  "docs": {
    "readme": "mobile/mvp/README.md",
    "links": [
      {
        "label": "program plan",
        "target": "../../docs/research/mobile/plan.md"
      },
      {
        "label": "mobile-port skill",
        "target": "../../.agents/skills/mobile-port/SKILL.md"
      },
      {
        "label": "Experiment 01",
        "target": "../../docs/research/mobile/experiment-01-today.md"
      },
      {
        "label": "MVP design spec",
        "target": "../design/mvp.md"
      },
      {
        "label": "MVP design review",
        "target": "../design/mvp-review.md"
      },
      {
        "label": "CONTRACT.md",
        "target": "CONTRACT.md"
      },
      {
        "label": "fixture.json",
        "target": "fixture.json"
      }
    ],
    "designReview": "mobile/design/mvp-review.md present"
  }
}
```

Human review is PENDING and cannot be approved by this script.
