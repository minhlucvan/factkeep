import AppKit
import SwiftUI
import Foundation

// Factkeep MVP — host-native AppKit + SwiftUI demo over the Rust headless core.
// Run from the repository root. This is a macOS host app, not an iOS build.

struct FKRuntimeOptions {
    var fixturePath: String = "mobile/mvp/fixture.json"
    var mode: FKRunMode = .gui
    var appearance: FKAppearance = .system
    var snapshotDir: String = "/tmp/fk-mvp-snapshots"
    /// Round 19: design-system gallery output directory (--gallery DIR; CLI only).
    var galleryDir: String = "mobile/out/design-system/swift"
    /// Round 20: render Today + Devices from the Rust UiTree instead of the legacy views.
    var uiTree: Bool = false
    /// QA only: render one golden tree JSON via the UiTree renderer (decoder/renderer check).
    var goldenPath: String? = nil
    var guiSmokeSeconds: Double = 1.5
    var scenarioFilter: Set<String>? = nil
    /// Live mode: --live URL --key-file PATH (the key is read from the file, never argv).
    var liveAddress: String? = nil
    var keyFile: String? = nil
    /// Live mode: after a successful connect, save address+key in the Keychain so a later
    /// `--live URL` with no --key-file signs in from it.
    var remember: Bool = false
    /// QA only: with --live-snapshot, stop this (disposable) server after load to
    /// render the refresh-failure banner with the already-loaded data still on screen.
    var killServerPID: Int32? = nil
    /// QA only: with --gui-smoke, scripted modal checks (signout-confirm | refuse-modal).
    var guiAction: String? = nil
    /// Round 21: --web URL hosts the current web app in a WKWebView shell instead of the
    /// native screens (default stays native). Honoured by the GUI, --gui-smoke and --snapshot.
    var webURL: String? = nil
}

enum FKRunMode { case gui, smoke, snapshot, gallery, uiTreeGolden, uiTreeSmoke, guiSmoke, liveSmoke, liveThreadSmoke, liveSearchSmoke, liveJournalSmoke, liveGraphSmoke, liveMembersSmoke, liveTrustSmoke, liveHistorySmoke, liveTasksSmoke, liveEditSmoke, liveDevicesSmoke, liveSnapshot, webCookieSmoke, help }

let fkHelpText = [
    "Factkeep MVP — host-native SwiftUI demo over the Rust core",
    "",
    "Usage: factkeep-mvp [options]   (one UniFFI-linked binary: fixture AppHandle + live LiveApp)",
    "  --fixture PATH        Fixture JSON (default mobile/mvp/fixture.json)",
    "  --smoke               Headless: init, tab, open, approve, back, capture, save, reset; JSON line; exit 0/1",
    "  --snapshot DIR        Headless: render QA PNGs for every screen/state in light and dark",
    "  --gallery DIR         Headless: render the design-system gallery (tokens/controls/patterns, light+dark; QA only, not in app navigation)",
    "  --ui-tree             Round 20: render Today + Devices from the Rust UiTree (legacy views for the other screens; default off)",
    "  --ui-tree-golden FILE QA only: render one golden UiTree JSON through the UiTree renderer into --snapshot DIR",
    "  --ui-tree-smoke       Headless live check for UiTree mode: listener, refreshAsync worker, tree actions, error state (fresh lab; --kill-server-pid to prove the error path)",
    "  --only a,b            With --snapshot or --live-snapshot, render only these scenarios",
    "  --gui-smoke SECONDS   Open the window, verify it is visible at 390x844 content, print JSON, exit",
    "  --appearance MODE     system | light | dark (default system)",
    "  --live URL            Live mode: server address (same binary; UniFFI LiveApp)",
    "  --key-file PATH       Live mode: file holding one key (never passed on the command line)",
    "  --remember            With --live URL --key-file PATH: save address+key in the Keychain after a successful connect; a later --live URL with no --key-file signs in from it",
    "  --live-smoke          Headless live check: load, open first item, prove reason required, refuse with reason, refresh",
    "  --live-thread-smoke   Headless live thread check: open notes/chioggia, Add comment, Reply, Resolve, Open again, server truth",
    "  --live-search-smoke   Headless live search check: openSearch, find chioggia/price/zzzz, open result, Back to results, server truth",
    "  --live-journal-smoke  Headless live journal check: openJournal, 3 fresh rows, open a row, Back, approve, reload, server truth",
    "  --live-graph-smoke    Headless live graph check: openGraph, 5 things/3 lines, page thing + Back, approve, reload, server truth",
    "  --live-members-smoke  Headless live members check: openMembers, 2 fresh rows (Ana, writer), labels, reload, cross-clear, Back, server truth",
    "  --live-trust-smoke    Headless live trust check: openTrust, approvers, 36 rules in 5 about groups, reload, cross-clear, Back, server truth",
    "  --live-history-smoke  Headless live page history check: open notes/chioggia (1 line), person edit, refresh (2 lines), Back, server truth",
    "  --live-tasks-smoke    Headless live tasks check: openTasks (empty), assign 3 tasks as the person, board 3 groups, open compare-offers, Back, server truth",
    "  --live-edit-smoke     Headless live page editor check: editPage (raw Markdown, v1), blank title, save (v2), writer edit, stale save (conflict), Back, server truth",
    "  --live-devices-smoke  Headless live devices check: Settings -> Devices, 2 keys, Back, end writer key, self-end refusal, Keychain round-trip, Sign out on this device",
    "  --live-snapshot DIR   Headless: render live screens (plus signed-out and refusal reason) with AppKit",
    "  --kill-server-pid PID QA only: with --live-snapshot, stop this disposable server after load to render the refresh-failure banner",
    "  --gui-action NAME     QA only with --gui-smoke: signout-confirm | refuse-modal (scripted modal checks in the real window)",
    "  --web URL             Round 21: host the current web app (the full product, phone-aware) in a WKWebView shell at 390x844; native sign-in POSTs to {origin}/sign-in and puts the session cookie in WKHTTPCookieStore, then loads the Location; with no key file / no saved sign-in the server sign-in page shows in the WebView",
    "  --web URL --key-file PATH   Native sign-in from a key file (--remember keeps it in the Keychain like --live)",
    "  --web URL --snapshot DIR    Headless: render web PNGs via WKWebView (sign-in page, Today, Page, Search; light+dark)",
    "  --web URL --gui-smoke SECS  Open the web shell window, verify the page is ready, print JSON, exit",
    "  --web-cookie-smoke    Round 26: pure check of the web session-cookie picker (factkeep-<port> and __Host-factkeep; no network)",
    "  --help                This text",
    "",
    "One binary supports fixture and live through generated UniFFI bindings (mobile/uniffi).",
    "This is a macOS host demo: not an iOS or Android build.",
].joined(separator: "\n")

func fkParseOptions(_ arguments: [String]) -> FKRuntimeOptions {
    var options = FKRuntimeOptions()
    var index = 0
    while index < arguments.count {
        let arg = arguments[index]
        func nextValue() -> String? {
            if index + 1 < arguments.count {
                index += 1
                return arguments[index]
            }
            return nil
        }
        switch arg {
        case "--web-cookie-smoke":
            options.mode = .webCookieSmoke
        case "--fixture":
            if let value = nextValue() { options.fixturePath = value }
        case "--smoke":
            options.mode = .smoke
        case "--snapshot":
            options.mode = .snapshot
            if let value = nextValue() { options.snapshotDir = value }
        case "--gallery":
            options.mode = .gallery
            if let value = nextValue() { options.galleryDir = value }
        case "--ui-tree":
            options.uiTree = true
        case "--ui-tree-golden":
            options.mode = .uiTreeGolden
            if let value = nextValue() { options.goldenPath = value }
        case "--ui-tree-smoke":
            options.mode = .uiTreeSmoke
        case "--gui-smoke":
            options.mode = .guiSmoke
            if let value = nextValue(), let seconds = Double(value) { options.guiSmokeSeconds = max(0.3, seconds) }
        case "--appearance":
            if let value = nextValue(), let appearance = FKAppearance(rawValue: value) { options.appearance = appearance }
        case "--only":
            if let value = nextValue() { options.scenarioFilter = Set(value.split(separator: ",").map(String.init)) }
        case "--web":
            if let value = nextValue() { options.webURL = value }
        case "--live":
            if let value = nextValue() { options.liveAddress = value }
        case "--key-file":
            if let value = nextValue() { options.keyFile = value }
        case "--remember":
            options.remember = true
        case "--live-smoke":
            options.mode = .liveSmoke
        case "--live-thread-smoke":
            options.mode = .liveThreadSmoke
        case "--live-search-smoke":
            options.mode = .liveSearchSmoke
        case "--live-journal-smoke":
            options.mode = .liveJournalSmoke
        case "--live-graph-smoke":
            options.mode = .liveGraphSmoke
        case "--live-members-smoke":
            options.mode = .liveMembersSmoke
        case "--live-trust-smoke":
            options.mode = .liveTrustSmoke
        case "--live-history-smoke":
            options.mode = .liveHistorySmoke
        case "--live-tasks-smoke":
            options.mode = .liveTasksSmoke
        case "--live-edit-smoke":
            options.mode = .liveEditSmoke
        case "--live-devices-smoke":
            options.mode = .liveDevicesSmoke
        case "--live-snapshot":
            options.mode = .liveSnapshot
            if let value = nextValue() { options.snapshotDir = value }
        case "--kill-server-pid":
            if let value = nextValue(), let pid = Int32(value) { options.killServerPID = pid }
        case "--gui-action":
            if let value = nextValue() { options.guiAction = value }
        case "--help", "-h":
            options.mode = .help
        default:
            if arg.hasPrefix("--") {
                FileHandle.standardError.write(Data("factkeep-mvp: unknown option \(arg)\n".utf8))
            }
        }
        index += 1
    }
    return options
}

func fkJSONLine(_ object: [String: Any]) -> String {
    let data = (try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys])) ?? Data("{}".utf8)
    return String(decoding: data, as: UTF8.self)
}

// MARK: - --smoke (headless; prints exactly one JSON line)

func fkRunSmoke(fixturePath: String) -> Int32 {
    var steps: [[String: Any]] = []
    var checks: [[String: Any]] = []
    var failures: [String] = []

    func check(_ name: String, _ condition: Bool, _ detail: String = "") {
        checks.append(["name": name, "ok": condition])
        if !condition { failures.append(detail.isEmpty ? name : "\(name): \(detail)") }
    }

    func step(_ name: String, _ store: AppStore, extra: [String: Any] = [:]) -> [String: Any] {
        let s = store.state
        var entry: [String: Any] = ["name": name, "screen": s.screen.rawValue, "tab": s.tab.rawValue]
        for (key, value) in extra { entry[key] = value }
        return entry
    }

    func toastKind(_ store: AppStore) -> Any {
        if let kind = store.state.toast?.kind { return kind }
        return NSNull()
    }

    func finish() -> Int32 {
        let ok = failures.isEmpty
        var report: [String: Any] = ["ok": ok, "mode": "smoke", "steps": steps, "checks": checks]
        if !ok { report["failures"] = failures }
        print(fkJSONLine(report))
        if !ok {
            FileHandle.standardError.write(Data(("smoke failed: " + failures.joined(separator: "; ") + "\n").utf8))
        }
        return ok ? 0 : 1
    }

    do {
        // 1. init: decode AppState from AppHandle(fixtureJson:) (generated UniFFI).
        let store = try AppStore(fixturePath: fixturePath, autoDismissToasts: false)
        let s0 = store.state
        steps.append(step("init", store, extra: [
            "waiting": s0.waitingCount,
            "tasks": s0.stats.tasks,
            "news": s0.stats.news,
            "pages": s0.stats.pages,
            "approved": s0.savedStory.approved,
            "refused": s0.savedStory.refused,
            "added": s0.savedStory.added,
        ]))
        check(
            "initState",
            s0.screen == .today && s0.tab == .today
                && s0.waitingCount == 5 && s0.waiting.count == 5
                && s0.tasks.count == 3 && s0.news.count == 4 && s0.pages.count == 3
                && s0.stats.waiting == 5 && s0.stats.tasks == 3 && s0.stats.news == 4 && s0.stats.pages == 3
                && s0.stats.approved == 0 && s0.stats.refused == 0 && s0.stats.added == 0
                && s0.savedStory.approved == 0 && s0.savedStory.refused == 0 && s0.savedStory.added == 0,
            "initial fixture state does not match the contract"
        )
        check("selectedDay", s0.days.count == 8 && s0.selectedDayIndex == 1 && s0.days[1].selected, "initial selected day")
        if let core = store.coreState() {
            check("coreStateMatches", core == s0, "AppHandle.stateJson() differs from the state after init")
        } else {
            check("coreStateMatches", false, "AppHandle.stateJson() returned nil")
        }

        // 2. tab inbox.
        store.send(.tab(.inbox), animate: false)
        let s1 = store.state
        steps.append(step("inbox", store, extra: ["waiting": s1.waitingCount]))
        check("inboxTab", s1.screen == .inbox && s1.tab == .inbox && s1.waitingCount == 5, "tab inbox")

        // 3. open item chioggia.
        store.send(.openItem("chioggia"), animate: false)
        let s2 = store.state
        steps.append(step("openItem", store, extra: ["itemId": s2.item?.id ?? NSNull(), "waiting": s2.waitingCount]))
        check("openItem", s2.screen == .item && s2.tab == .inbox && s2.item?.id == "chioggia" && s2.waitingCount == 5, "openItem chioggia")

        // 4. approve: item leaves waiting, news is prepended, counts and toast update, back to Inbox root.
        store.send(.approve("chioggia"), animate: false)
        let s3 = store.state
        steps.append(step("approve", store, extra: [
            "waiting": s3.waitingCount,
            "approved": s3.savedStory.approved,
            "news": s3.news.count,
            "toastKind": toastKind(store),
        ]))
        check(
            "approve",
            s3.screen == .inbox && s3.tab == .inbox
                && s3.waitingCount == 4 && s3.waiting.count == 4
                && s3.savedStory.approved == 1 && s3.savedStory.refused == 0
                && s3.news.count == 5 && s3.news.first?.id == "you-approved-chioggia"
                && s3.news.first?.summary.contains("Approved") == true
                && s3.toast?.kind == "ok" && s3.item == nil,
            "approve changes state incorrectly"
        )

        // 5. back on the Inbox root is a no-op: there is no history to pop.
        store.send(.back, animate: false)
        let s3b = store.state
        check(
            "backAtRootIsNoOp",
            s3b.screen == .inbox && s3b.tab == .inbox && s3b.waitingCount == 4
                && s3b.savedStory.approved == 1 && s3b.news.count == 5 && s3b.item == nil,
            "back at the Inbox root changed state"
        )

        // 6. tab capture.
        store.send(.tab(.capture), animate: false)
        let s4 = store.state
        steps.append(step("capture", store))
        check("captureTab", s4.screen == .capture && s4.tab == .capture, "tab capture")

        // 7. blank title: the core rejects it, adds nothing and shows the warn toast.
        store.send(.savePage(title: "   ", body: "x"), animate: false)
        let s4b = store.state
        check(
            "emptyTitleRejected",
            s4b.screen == .capture && s4b.tab == .capture
                && s4b.savedStory.added == 0 && s4b.pages.count == 3
                && s4b.toast?.kind == "warn" && s4b.toast?.text == "A page needs a title.",
            "blank title was not rejected by the core"
        )

        // 8. real savePage opens the new Note page under tab today and clears nothing else.
        store.send(.savePage(title: "Trial note", body: "First line.\n\nSecond line."), animate: false)
        let s5 = store.state
        steps.append(step("savePage", store, extra: ["pages": s5.pages.count, "added": s5.savedStory.added]))
        check(
            "savePage",
            s5.screen == .page && s5.tab == .today
                && s5.page?.title == "Trial note" && s5.page?.kind == "Note"
                && s5.page?.body.count == 2 && s5.page?.approved == "Draft"
                && s5.pages.count == 4 && s5.news.count == 6 && s5.savedStory.added == 1
                && s5.toast?.kind == "ok",
            "savePage changes state incorrectly"
        )

        // 9. reset restores the fixture.
        store.send(.reset, animate: false)
        let s6 = store.state
        steps.append(step("reset", store, extra: [
            "waiting": s6.waitingCount,
            "approved": s6.savedStory.approved,
            "refused": s6.savedStory.refused,
            "added": s6.savedStory.added,
            "pages": s6.pages.count,
            "news": s6.news.count,
            "toastKind": toastKind(store),
        ]))
        check(
            "reset",
            s6.screen == .today && s6.tab == .today
                && s6.waitingCount == 5 && s6.waiting.count == 5
                && s6.savedStory.approved == 0 && s6.savedStory.refused == 0 && s6.savedStory.added == 0
                && s6.pages.count == 3 && s6.news.count == 4 && s6.tasks.count == 3
                && s6.item == nil && s6.page == nil && s6.toast == nil && s6.selectedDayIndex == 1,
            "reset does not restore the fixture"
        )
        let coreAfter = store.coreState()
        check("coreStateMatchesAfterReset", coreAfter == s6, "AppHandle.stateJson() differs from the final state")
        return finish()
    } catch {
        let report: [String: Any] = [
            "ok": false,
            "mode": "smoke",
            "steps": steps,
            "checks": checks,
            "error": error.localizedDescription,
            "failures": ["init: " + error.localizedDescription],
        ]
        print(fkJSONLine(report))
        FileHandle.standardError.write(Data("smoke failed: \(error.localizedDescription)\n".utf8))
        return 1
    }
}

// MARK: - --snapshot (real AppKit off-screen renders for QA; not a gate)

/// Host chrome only: SwiftUI ScrollViews back onto NSScrollViews, whose bars are persistent
/// under the system's legacy scrollbar preference. Overlay + autohide keeps the phone look.
func fkHideLegacyScrollers(in root: NSView?) {
    guard let root else { return }
    if let scroll = root as? NSScrollView {
        scroll.scrollerStyle = .overlay
        scroll.autohidesScrollers = true
        scroll.tile()
    }
    for subview in root.subviews { fkHideLegacyScrollers(in: subview) }
}

/// ImageRenderer does not draw NSScrollView-backed content, so QA snapshots go through
/// a real NSHostingView in an off-screen NSWindow and cacheDisplay, exactly as the GUI draws.
@MainActor
func fkSnapshotBitmap(store: AppStore, scheme: FKAppearance, size: NSSize) -> NSBitmapImageRep? {
    let view = FKRootView(store: store)
        .frame(width: size.width, height: size.height)
        .environment(\.colorScheme, scheme == .dark ? ColorScheme.dark : ColorScheme.light)
    // Round 18 follow-up (M1): a phone canvas must not reserve a 17.5 pt legacy scroller
    // gutter on scrollable screens (Today/Settings/Page); hide legacy scrollers below
    // (overlay + autohide) and re-layout so the content is measured at full 390 pt.
    let hosting = NSHostingView(rootView: view)
    hosting.frame = NSRect(origin: .zero, size: size)
    let window = NSWindow(
        contentRect: NSRect(origin: .zero, size: size),
        styleMask: [.borderless],
        backing: .buffered,
        defer: false
    )
    window.isReleasedWhenClosed = false
    window.backgroundColor = .clear
    window.contentView = hosting
    window.setFrameOrigin(NSPoint(x: -20000, y: -20000))
    window.orderFrontRegardless()
    hosting.layoutSubtreeIfNeeded()
    // Let SwiftUI create its NSScrollViews, then make them overlay as early as possible
    // (before the content is measured) so the document view gets the full 390 pt width.
    RunLoop.main.run(until: Date().addingTimeInterval(0.05))
    fkHideLegacyScrollers(in: window.contentView)
    // Let SwiftUI commit its first full layout pass (scroll views size their document view here).
    RunLoop.main.run(until: Date().addingTimeInterval(0.30))
    hosting.layoutSubtreeIfNeeded()
    hosting.displayIfNeeded()
    fkHideLegacyScrollers(in: window.contentView)
    hosting.layoutSubtreeIfNeeded()
    // Overlay scrollers give the clip view its full width; let SwiftUI re-measure the
    // document view at 390 pt, then hide/tile once more before the bitmap is captured.
    RunLoop.main.run(until: Date().addingTimeInterval(0.12))
    fkHideLegacyScrollers(in: window.contentView)
    hosting.layoutSubtreeIfNeeded()
    hosting.displayIfNeeded()
    // Hide/tile once more immediately before the capture (no layout pass after it).
    fkHideLegacyScrollers(in: window.contentView)
    guard let rep = hosting.bitmapImageRepForCachingDisplay(in: hosting.bounds) else {
        window.orderOut(nil)
        window.contentView = nil
        return nil
    }
    hosting.cacheDisplay(in: hosting.bounds, to: rep)
    window.orderOut(nil)
    window.contentView = nil
    return rep
}

/// Counts non-background pixels in the content band (below the topbar, above the bottom
/// bars). A blank ScrollView render yields ~0 here, so the snapshot command fails loudly.
func fkContentInkCount(_ rep: NSBitmapImageRep) -> Int {
    guard let data = rep.bitmapData, rep.samplesPerPixel >= 3 else { return 0 }
    let w = rep.pixelsWide
    let h = rep.pixelsHigh
    guard w > 10, h > 10 else { return 0 }
    let bytesPerRow = rep.bytesPerRow
    let samples = rep.samplesPerPixel
    let scale = CGFloat(h) / 844.0
    func sample(_ x: Int, _ y: Int) -> (Int, Int, Int) {
        let offset = y * bytesPerRow + x * samples
        return (Int(data[offset]), Int(data[offset + 1]), Int(data[offset + 2]))
    }
    let bg = sample(2, 2)
    let yStart = min(h - 1, Int(58 * scale))
    let yEnd = min(h - 1, Int(700 * scale))
    var ink = 0
    var y = yStart
    while y < yEnd {
        var x = 2
        while x < w - 2 {
            let c = sample(x, y)
            if abs(c.0 - bg.0) + abs(c.1 - bg.1) + abs(c.2 - bg.2) > 45 { ink += 1 }
            x += 3
        }
        y += 3
    }
    return ink
}

/// Writes a QA-only empty fixture derived from the real fixture: greeting, date and days
/// stay; waiting, tasks, news and pages are empty. The committed fixture is not changed.
func fkWriteEmptyFixture(from sourcePath: String) -> String? {
    guard let data = try? Data(contentsOf: URL(fileURLWithPath: sourcePath)),
          var object = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any] else { return nil }
    object["waiting"] = [[String: Any]]()
    object["tasks"] = [[String: Any]]()
    object["news"] = [[String: Any]]()
    object["pages"] = [[String: Any]]()
    let url = URL(fileURLWithPath: "/tmp/fk-mvp-empty-fixture.json")
    guard let out = try? JSONSerialization.data(withJSONObject: object, options: [.prettyPrinted, .sortedKeys]) else { return nil }
    do { try out.write(to: url) } catch { return nil }
    return url.path
}

@MainActor
func fkRunSnapshots(options: FKRuntimeOptions) -> Int32 {
    typealias Scenario = (name: String, fixture: String?, setup: (AppStore) -> Void)
    let emptyFixture = fkWriteEmptyFixture(from: options.fixturePath)
    let allScenarios: [Scenario] = [
        ("today", nil, { _ in }),
        ("today-empty", emptyFixture, { _ in }),
        ("inbox", nil, { $0.send(.tab(.inbox), animate: false) }),
        ("review", nil, { store in
            store.send(.tab(.inbox), animate: false)
            store.send(.openItem("chioggia"), animate: false)
        }),
        ("page", nil, { $0.send(.openPage("black-krim"), animate: false) }),
        ("page-draft", nil, { $0.send(.openPage("spring-catalogue"), animate: false) }),
        ("capture", nil, { $0.send(.tab(.capture), animate: false) }),
        ("capture-title", nil, { store in
            store.send(.tab(.capture), animate: false)
            store.captureTitle = "Trial note"
            store.captureBody = "First line.\n\nSecond line."
        }),
        ("settings", nil, { $0.send(.tab(.settings), animate: false) }),
        ("inbox-approved", nil, { store in
            store.send(.tab(.inbox), animate: false)
            store.send(.openItem("chioggia"), animate: false)
            store.send(.approve("chioggia"), animate: false)
        }),
        ("inbox-refused", nil, { store in
            store.send(.tab(.inbox), animate: false)
            store.send(.openItem("sown-march"), animate: false)
            store.send(.refuse("sown-march"), animate: false)
        }),
        ("inbox-empty", nil, { store in
            store.send(.tab(.inbox), animate: false)
            for id in store.state.waiting.map({ $0.id }) { store.send(.approve(id), animate: false) }
            store.send(.clearToast, animate: false)
        }),
        ("page-added", nil, { store in
            store.send(.tab(.capture), animate: false)
            store.captureTitle = "Trial note"
            store.captureBody = "First line.\n\nSecond line."
            store.saveCapture()
        }),
    ]
    let scenarios = allScenarios.filter { scenario in
        if scenario.name == "today-empty" && scenario.fixture == nil { return false }
        guard let filter = options.scenarioFilter else { return true }
        return filter.contains(scenario.name)
    }
    let directory = URL(fileURLWithPath: options.snapshotDir, isDirectory: true)
    do {
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    } catch {
        print(fkJSONLine(["ok": false, "mode": "snapshot", "error": "cannot create \(options.snapshotDir): \(error.localizedDescription)"]))
        return 1
    }
    // Snapshots use real AppKit views (an off-screen window), not NSApplication.run().
    let app = NSApplication.shared
    app.setActivationPolicy(.prohibited)

    let size = NSSize(width: 390, height: 844)
    var files: [String] = []
    var inkCounts: [String: Int] = [:]
    let minimumInk = 250
    for scenario in scenarios {
        for scheme in [FKAppearance.light, FKAppearance.dark] {
            do {
                let store = try AppStore(fixturePath: scenario.fixture ?? options.fixturePath, autoDismissToasts: false)
                if options.uiTree { store.enableUiTree() }
                scenario.setup(store)
                store.appearance = scheme
                guard let bitmap = fkSnapshotBitmap(store: store, scheme: scheme, size: size),
                      let png = bitmap.representation(using: .png, properties: [:]) else {
                    print(fkJSONLine(["ok": false, "mode": "snapshot", "scenario": "\(scenario.name)-\(scheme.rawValue)", "error": "AppKit snapshot produced no PNG"]))
                    return 1
                }
                let identifier = "\(scenario.name)-\(scheme.rawValue)"
                let ink = fkContentInkCount(bitmap)
                inkCounts[identifier] = ink
                guard ink >= minimumInk else {
                    print(fkJSONLine([
                        "ok": false,
                        "mode": "snapshot",
                        "scenario": identifier,
                        "error": "snapshot content band looks blank (ink pixels \(ink) < \(minimumInk))",
                        "pixels": [bitmap.pixelsWide, bitmap.pixelsHigh],
                    ]))
                    return 1
                }
                let file = directory.appendingPathComponent("\(identifier).png")
                try png.write(to: file)
                files.append(file.path)
            } catch {
                print(fkJSONLine(["ok": false, "mode": "snapshot", "scenario": "\(scenario.name)-\(scheme.rawValue)", "error": error.localizedDescription]))
                return 1
            }
        }
    }
    print(fkJSONLine([
        "ok": true,
        "mode": "snapshot",
        "dir": directory.path,
        "count": files.count,
        "files": files,
        "minInk": inkCounts.values.min() ?? 0,
        "ink": inkCounts,
    ]))
    return 0
}

// MARK: - AppKit host

@MainActor
final class FKAppDelegate: NSObject, NSApplicationDelegate {
    let store: AppStore
    let options: FKRuntimeOptions
    var window: NSWindow?
    private var keyMonitor: Any?

    init(store: AppStore, options: FKRuntimeOptions) {
        self.store = store
        self.options = options
        super.init()
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        let contentRect = NSRect(x: 0, y: 0, width: 390, height: 844)
        let window = NSWindow(
            contentRect: contentRect,
            styleMask: [.titled, .closable, .miniaturizable],
            backing: .buffered,
            defer: false
        )
        window.title = options.liveAddress != nil ? "Factkeep — live" : "Factkeep — MVP host demo"
        window.isReleasedWhenClosed = false
        let hosting = NSHostingView(rootView: FKRootView(store: store))
        hosting.frame = NSRect(origin: .zero, size: contentRect.size)
        hosting.autoresizingMask = [.width, .height]
        window.contentView = hosting
        window.setContentSize(NSSize(width: 390, height: 844))
        window.appearance = options.appearance.nsAppearance
        window.center()
        window.makeKeyAndOrderFront(nil)
        self.window = window
        NSApp.activate(ignoringOtherApps: true)

        // Host chrome: overlay scrollbars that auto-hide, matching a phone feel.
        fkHideLegacyScrollers(in: window.contentView)
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.35) { [weak self] in
            fkHideLegacyScrollers(in: self?.window?.contentView)
        }

        // Settings -> Appearance updates the window appearance (and the palette follows).
        store.onAppearanceChange = { [weak window] appearance in
            window?.appearance = appearance.nsAppearance
        }
        store.setAppearance(options.appearance)

        // Escape: cancel dialog / back out of a detail. Cmd+1..4: switch tabs.
        keyMonitor = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { [weak self] event in
            guard let self else { return event }
            return self.handleKey(event) ? nil : event
        }

        if options.mode == .guiSmoke {
            if let action = options.guiAction {
                runGUIAction(action)
            } else {
                DispatchQueue.main.asyncAfter(deadline: .now() + options.guiSmokeSeconds) { [weak self] in
                    self?.finishGUISmoke()
                }
            }
        }
    }

    /// Sends a synthetic key event through NSApplication so the window's local key
    /// monitor (Escape / Cmd+1–4 / modal Tab trap) is exercised exactly as for a person.
    private func captureKey(keyCode: UInt16, characters: String, modifiers: NSEvent.ModifierFlags = []) {
        guard let window = self.window,
              let event = NSEvent.keyEvent(
                with: .keyDown,
                location: .zero,
                modifierFlags: modifiers,
                timestamp: ProcessInfo.processInfo.systemUptime,
                windowNumber: window.windowNumber,
                context: nil,
                characters: characters,
                charactersIgnoringModifiers: characters,
                isARepeat: false,
                keyCode: keyCode
              ) else { return }
        NSApp.sendEvent(event)
    }

    private func finishGUIAction(_ action: String, checks: [[String: Any]], extra: [String: Any] = [:]) {
        let ok = checks.allSatisfy { ($0["ok"] as? Bool) == true }
        var report: [String: Any] = [
            "ok": ok,
            "mode": "gui-action",
            "action": action,
            "windowVisible": window?.isVisible ?? false,
            "checks": checks,
        ]
        for (key, value) in extra { report[key] = value }
        print(fkJSONLine(report))
        fflush(stdout)
        exit(ok ? 0 : 1)
    }

    /// QA-only scripted checks of the two live modal paths in the real window. Not run
    /// by plain --gui-smoke. Exits 0 iff every check passed; exits 1 on the first timeout.
    private func runGUIAction(_ action: String) {
        func after(_ seconds: Double, _ block: @escaping () -> Void) {
            DispatchQueue.main.asyncAfter(deadline: .now() + seconds, execute: block)
        }
        if action == "signout-confirm" {
            after(0.4) { [weak self] in self?.store.selectTab(.settings) }
            after(0.9) { [weak self] in self?.store.requestSignOut() }
            after(1.6) { [weak self] in
                guard let self, let window = self.window else { return }
                let sheetPresent = window.attachedSheet != nil
                // Escape cancels the native confirm: no state change, alert gone.
                self.captureKey(keyCode: 53, characters: "\u{1b}")
                after(0.6) { [weak self] in
                    guard let self else { return }
                    let s = self.store.state
                    let cancelled = s.connection?.status == "ready" && s.screen == .settings
                        && self.store.dialog == nil && self.window?.attachedSheet == nil
                    let cancelCheck: [String: Any] = ["name": "escapeCancelsSignOutConfirmWithoutChange", "ok": cancelled]
                    // Re-open, then confirm through the same dialog path the alert button uses.
                    self.store.requestSignOut()
                    after(0.7) { [weak self] in
                        guard let self else { return }
                        let reopened = self.window?.attachedSheet != nil
                        self.store.confirmDialog()
                        after(0.5) { [weak self] in
                            guard let self else { return }
                            let final = self.store.state
                            let signedOut = final.connection?.status == "signedOut" && final.liveBlock == .signedOut && final.waitingCount == 0
                            self.finishGUIAction("signout-confirm", checks: [
                                ["name": "signOutConfirmSheetPresent", "ok": sheetPresent],
                                ["name": "signOutConfirmReopens", "ok": reopened],
                                cancelCheck,
                                ["name": "confirmClearsWorkspaceAndBlocks", "ok": signedOut],
                            ], extra: ["connectionStatus": final.connection?.status ?? "none"])
                        }
                    }
                }
            }
        } else if action == "refuse-modal" {
            after(0.5) { [weak self] in
                guard let self, let id = self.store.state.waiting.first?.id else { return }
                self.store.send(.openItem(id))
            }
            after(1.1) { [weak self] in self?.store.requestRefuse() }
            after(1.8) { [weak self] in
                guard let self, let window = self.window else { return }
                let sheetOpen = self.store.liveRefuseTarget != nil && self.store.state.screen == .item
                // The reason editor must hold focus when the sheet opens.
                let editorFocused = window.firstResponder is NSTextView
                // Cmd+1 normally switches tabs; Tab normally moves focus. Both must be
                // swallowed while the modal sheet is open, so nothing behind is reached.
                self.captureKey(keyCode: 18, characters: "1", modifiers: [.command])
                self.captureKey(keyCode: 48, characters: "\t")
                let stillModal = self.store.state.screen == .item && self.store.liveRefuseTarget != nil
                let focusStillEditor = window.firstResponder is NSTextView
                // Escape closes the sheet without going Back and without dispatching.
                self.captureKey(keyCode: 53, characters: "\u{1b}")
                after(0.6) { [weak self] in
                    guard let self else { return }
                    let s = self.store.state
                    let closed = self.store.liveRefuseTarget == nil && s.screen == .item
                        && s.item != nil && s.waitingCount == 1
                    self.finishGUIAction("refuse-modal", checks: [
                        ["name": "sheetOpenOnReview", "ok": sheetOpen],
                        ["name": "reasonEditorFocused", "ok": editorFocused],
                        ["name": "cmd1BlockedWhileSheetOpen", "ok": stillModal],
                        ["name": "tabStaysInReasonEditor", "ok": focusStillEditor],
                        ["name": "escapeClosesSheetWithoutBackOrDispatch", "ok": closed],
                    ], extra: ["screen": s.screen.rawValue, "waiting": s.waitingCount])
                }
            }
        } else {
            finishGUIAction("unknown", checks: [["name": "knownGuiAction", "ok": false]], extra: ["error": "use signout-confirm or refuse-modal"])
        }
    }

    private func handleKey(_ event: NSEvent) -> Bool {
        // Escape closes the live refusal sheet, cancels a dialog, or backs out of a detail.
        if event.keyCode == 53 {
            return store.handleEscape()
        }
        // The live refusal sheet is a true modal: no tab switching; Tab stays in its
        // reason editor (it neither inserts a tab nor reaches the disabled shell behind).
        if store.isModalOpen {
            if event.keyCode == 48 { return true }
            if event.modifierFlags.contains(.command),
               let characters = event.charactersIgnoringModifiers,
               characters.count == 1,
               let number = Int(characters),
               number >= 1, number <= FKTab.allCases.count {
                return true
            }
            return false
        }
        if event.modifierFlags.contains(.command),
           let characters = event.charactersIgnoringModifiers,
           characters.count == 1,
           let number = Int(characters),
           number >= 1, number <= FKTab.allCases.count {
            store.selectTab(FKTab.allCases[number - 1])
            return true
        }
        return false
    }

    private func finishGUISmoke() {
        guard let window = self.window, let content = window.contentView else {
            print(fkJSONLine(["ok": false, "mode": "gui-smoke", "error": "no window"]))
            fflush(stdout)
            exit(1)
        }
        let size = content.bounds.size
        let ok = window.isVisible && abs(size.width - 390) < 0.5 && abs(size.height - 844) < 0.5
        var report: [String: Any] = [
            "ok": ok,
            "mode": "gui-smoke",
            "windowVisible": window.isVisible,
            "contentWidth": Int(size.width.rounded()),
            "contentHeight": Int(size.height.rounded()),
            "title": window.title,
            "screen": store.state.screen.rawValue,
            "tab": store.state.tab.rawValue,
            "waiting": store.state.waitingCount,
        ]
        if let connection = store.state.connection {
            report["live"] = true
            report["connectionStatus"] = connection.status
            report["address"] = connection.address
            if let user = connection.user { report["user"] = user }
            if let workspace = connection.workspace { report["workspace"] = workspace }
            if let lastSync = connection.lastSync { report["lastSync"] = lastSync }
        }
        print(fkJSONLine(report))
        fflush(stdout)
        exit(ok ? 0 : 1)
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }

    func applicationWillTerminate(_ notification: Notification) {
        if let keyMonitor { NSEvent.removeMonitor(keyMonitor) }
    }
}

// MARK: - --ui-tree-golden (QA: render one golden tree through the UiTree renderer)

@MainActor
func fkRunUiTreeGolden(options: FKRuntimeOptions) -> Int32 {
    guard let path = options.goldenPath else {
        print(fkJSONLine(["ok": false, "mode": "ui-tree-golden", "error": "--ui-tree-golden needs a golden JSON path"]))
        return 1
    }
    let directory = URL(fileURLWithPath: options.snapshotDir, isDirectory: true)
    do {
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    } catch {
        print(fkJSONLine(["ok": false, "mode": "ui-tree-golden", "error": "cannot create \(options.snapshotDir): \(error.localizedDescription)"]))
        return 1
    }
    let app = NSApplication.shared
    app.setActivationPolicy(.prohibited)
    let name = URL(fileURLWithPath: path).deletingPathExtension().lastPathComponent
    do {
        let json = try String(contentsOfFile: path, encoding: .utf8)
        let tree = try fkDecodeUiTree(json)
        let store = try AppStore(fixturePath: options.fixturePath, autoDismissToasts: false)
        var files: [String] = []
        var inkCounts: [String: Int] = [:]
        for scheme in [FKAppearance.light, FKAppearance.dark] {
            let palette = FKP(dark: scheme == .dark)
            let view = FKUiTreeScreen(store: store, p: palette, tree: tree, onAction: { _ in })
            guard let bitmap = fkGalleryBitmap(view, scheme: scheme, size: NSSize(width: 390, height: 844)),
                  let png = bitmap.representation(using: .png, properties: [:]) else {
                print(fkJSONLine(["ok": false, "mode": "ui-tree-golden", "golden": name, "error": "render produced no PNG"]))
                return 1
            }
            let identifier = "\(name)-\(scheme.rawValue)"
            let ink = fkContentInkCount(bitmap)
            inkCounts[identifier] = ink
            let file = directory.appendingPathComponent("\(identifier).png")
            try png.write(to: file)
            files.append(file.path)
        }
        print(fkJSONLine(["ok": true, "mode": "ui-tree-golden", "golden": name, "screen": tree.screen ?? "", "count": files.count, "files": files, "ink": inkCounts]))
        return 0
    } catch {
        print(fkJSONLine(["ok": false, "mode": "ui-tree-golden", "golden": name, "error": error.localizedDescription]))
        return 1
    }
}

// MARK: - --gallery (design-system style guide; CLI only, never in app navigation)

@MainActor
func fkRunGallery(options: FKRuntimeOptions) -> Int32 {
    let directory = URL(fileURLWithPath: options.galleryDir, isDirectory: true)
    do {
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    } catch {
        print(fkJSONLine(["ok": false, "mode": "gallery", "error": "cannot create \(options.galleryDir): \(error.localizedDescription)"]))
        return 1
    }
    // Gallery renders use real AppKit views (an off-screen window), not NSApplication.run().
    let app = NSApplication.shared
    app.setActivationPolicy(.prohibited)
    let size = NSSize(width: 390, height: 844)
    var files: [String] = []
    var inkCounts: [String: Int] = [:]
    let minimumInk = 250
    do {
        let store = try AppStore(fixturePath: options.fixturePath, autoDismissToasts: false)
        let state = store.state
        for page in FKGalleryPage.allCases {
            for scheme in [FKAppearance.light, FKAppearance.dark] {
                let palette = FKP(dark: scheme == .dark)
                for part in 0..<page.parts {
                    let view = FKDesignGallery(p: palette, page: page, part: part, state: state)
                    guard let bitmap = fkGalleryBitmap(view, scheme: scheme, size: size),
                          let png = bitmap.representation(using: .png, properties: [:]) else {
                        print(fkJSONLine(["ok": false, "mode": "gallery", "page": "\(page.rawValue)-\(scheme.rawValue)-\(part + 1)", "error": "AppKit gallery render produced no PNG"]))
                        return 1
                    }
                    let identifier = "gallery-\(page.rawValue)-\(scheme.rawValue)" + (part == 0 ? "" : "-\(part + 1)")
                    let ink = fkContentInkCount(bitmap)
                    inkCounts[identifier] = ink
                    guard ink >= minimumInk else {
                        print(fkJSONLine(["ok": false, "mode": "gallery", "page": identifier, "error": "gallery page looks blank (ink pixels \(ink) < \(minimumInk))"]))
                        return 1
                    }
                    let file = directory.appendingPathComponent("\(identifier).png")
                    try png.write(to: file)
                    files.append(file.path)
                }
            }
        }
    } catch {
        print(fkJSONLine(["ok": false, "mode": "gallery", "error": error.localizedDescription]))
        return 1
    }
    print(fkJSONLine([
        "ok": true,
        "mode": "gallery",
        "dir": directory.path,
        "count": files.count,
        "files": files,
        "minInk": inkCounts.values.min() ?? 0,
        "ink": inkCounts,
    ]))
    return 0
}

@MainActor
func fkRunGUI(options: FKRuntimeOptions) -> Int32 {
    do {
        let store: AppStore
        if options.liveAddress != nil {
            let live = try fkLoadLiveKey(options)
            store = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: true)
            let status = store.state.connection?.status
            if status == "ready" {
                // --remember: keep the sign-in in the Keychain once the live connect worked.
                // A refusal there (e.g. a locked/denied Keychain) is reported, never fatal.
                if options.remember {
                    do {
                        try FKKeychain.save(address: live.address, key: live.key)
                    } catch {
                        FileHandle.standardError.write(Data("factkeep-mvp: the saved sign-in was not kept in the Keychain: \(error.localizedDescription)\n".utf8))
                    }
                }
            } else if status == "signedOut" && options.keyFile == nil {
                // The Keychain sign-in no longer works: forget it (a key file was not used).
                FKKeychain.clear()
            }
        } else {
            store = try AppStore(fixturePath: options.fixturePath, autoDismissToasts: true)
        }
        if options.uiTree { store.enableUiTree() }
        store.appearance = options.appearance
        let app = NSApplication.shared
        app.setActivationPolicy(.regular)
        let delegate = FKAppDelegate(store: store, options: options)
        app.delegate = delegate
        app.run()
        return 0
    } catch {
        FileHandle.standardError.write(Data("factkeep-mvp: \(error.localizedDescription)\n".utf8))
        return 1
    }
}

@MainActor
func fkMain(_ options: FKRuntimeOptions) -> Int32 {
    // Round 21: --web selects the WKWebView web-app shell for the GUI, --gui-smoke and
    // --snapshot. Every other mode (native smokes, --live-snapshot, etc.) ignores it; the
    // default (no --web) is the native host, unchanged.
    if options.webURL != nil {
        switch options.mode {
        case .help:
            print(fkHelpText)
            return 0
        case .snapshot:
            return fkRunWebSnapshots(options: options)
        case .gui, .guiSmoke:
            return fkRunWebGUI(options: options)
        default:
            FileHandle.standardError.write(Data("factkeep-mvp: --web works with the window, --gui-smoke and --snapshot; the native smokes ignore it.\n".utf8))
            return 2
        }
    }
    switch options.mode {
    case .help:
        print(fkHelpText)
        return 0
    case .smoke:
        return fkRunSmoke(fixturePath: options.fixturePath)
    case .snapshot:
        return fkRunSnapshots(options: options)
    case .gallery:
        return fkRunGallery(options: options)
    case .uiTreeGolden:
        return fkRunUiTreeGolden(options: options)
    case .uiTreeSmoke:
        return fkRunUiTreeSmoke(options: options)
    case .liveSmoke:
        return fkRunLiveSmoke(options: options)
    case .liveThreadSmoke:
        return fkRunLiveThreadSmoke(options: options)
    case .liveSearchSmoke:
        return fkRunLiveSearchSmoke(options: options)
    case .liveJournalSmoke:
        return fkRunLiveJournalSmoke(options: options)
    case .liveGraphSmoke:
        return fkRunLiveGraphSmoke(options: options)
    case .liveMembersSmoke:
        return fkRunLiveMembersSmoke(options: options)
    case .liveTrustSmoke:
        return fkRunLiveTrustSmoke(options: options)
    case .liveHistorySmoke:
        return fkRunLiveHistorySmoke(options: options)
    case .liveTasksSmoke:
        return fkRunLiveTasksSmoke(options: options)
    case .liveEditSmoke:
        return fkRunLiveEditSmoke(options: options)
    case .liveDevicesSmoke:
        return fkRunLiveDevicesSmoke(options: options)
    case .liveSnapshot:
        return fkRunLiveSnapshot(options: options)
    case .webCookieSmoke:
        return fkRunWebCookieSmoke()
    case .gui, .guiSmoke:
        return fkRunGUI(options: options)
    }
}

let fkOptions = fkParseOptions(Array(CommandLine.arguments.dropFirst()))
let fkExitCode: Int32 = MainActor.assumeIsolated { fkMain(fkOptions) }
exit(fkExitCode)
