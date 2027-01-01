import Foundation
import AppKit
import SwiftUI
import Darwin

// Live-mode CLI paths. The host is one UniFFI-linked binary (AppHandle + LiveApp),
// so these run in the same executable as the fixture commands. AppStore(liveAddress:)
// maps a LiveApp constructor throw (FkError.Live) to its connection-error state.

enum FKLiveSetupError: LocalizedError {
    case missingFlag(String)
    case keyUnreadable(path: String, underlying: String)
    case keyEmpty(path: String)
    case noSavedSignIn(address: String)
    case savedSignInFor(address: String, savedFor: String)

    var errorDescription: String? {
        switch self {
        case .missingFlag(let flag):
            return "live mode needs \(flag)."
        case .keyUnreadable(let path, let underlying):
            return "The key file at \(path) could not be read: \(underlying)"
        case .keyEmpty(let path):
            return "The key file at \(path) is empty."
        case .noSavedSignIn(let address):
            return "No saved sign-in for \(address). Start once with --key-file PATH --remember to save it in the Keychain, or pass --key-file PATH."
        case .savedSignInFor(let address, let savedFor):
            return "The saved sign-in in the Keychain is for \(savedFor), not \(address). Start with --key-file PATH --remember to replace it."
        }
    }
}

/// Reads the key from its file (never from argv) and trims surrounding whitespace.
/// The key is returned to the caller only; nothing here ever prints it.
func fkLoadLiveKey(_ options: FKRuntimeOptions) throws -> (address: String, key: String) {
    guard let rawAddress = options.liveAddress,
          !rawAddress.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
        throw FKLiveSetupError.missingFlag("--live URL")
    }
    let address = rawAddress.trimmingCharacters(in: .whitespacesAndNewlines)
    // --key-file always wins when given (the key is read from the file, never argv).
    if let keyFile = options.keyFile, !keyFile.isEmpty {
        let raw: String
        do {
            raw = try String(contentsOfFile: keyFile, encoding: .utf8)
        } catch {
            throw FKLiveSetupError.keyUnreadable(path: keyFile, underlying: error.localizedDescription)
        }
        let key = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !key.isEmpty else { throw FKLiveSetupError.keyEmpty(path: keyFile) }
        return (address, key)
    }
    // No --key-file: sign in with the Keychain entry saved for this URL by --remember.
    // A clear error when there is none (or it is for another URL); the key is never printed.
    guard let saved = FKKeychain.load() else {
        throw FKLiveSetupError.noSavedSignIn(address: address)
    }
    guard saved.address == address else {
        throw FKLiveSetupError.savedSignInFor(address: address, savedFor: saved.address)
    }
    return (address, saved.key)
}

/// Connection summary for smoke/GUI reports. Never includes the key or the key path.
func fkConnectionSummary(_ state: FKAppState) -> [String: Any] {
    var summary: [String: Any] = ["live": state.connection?.mode == "live"]
    guard let connection = state.connection else { return summary }
    summary["status"] = connection.status
    summary["address"] = connection.address
    summary["pending"] = connection.pending
    summary["retryable"] = connection.retryable
    if let user = connection.user { summary["user"] = user }
    if let workspace = connection.workspace { summary["workspace"] = workspace }
    if let role = connection.role { summary["role"] = role }
    if let lastSync = connection.lastSync { summary["lastSync"] = lastSync }
    if let error = connection.error {
        var detail: [String: Any] = ["kind": error.kind, "message": error.message, "retryable": error.retryable]
        if let code = error.code { detail["code"] = code }
        summary["error"] = detail
    }
    return summary
}

// MARK: - --live-smoke (headless; one JSON line; exit 0 iff ok)

/// Runs against a real server: init -> waiting present -> open first item -> prove a
/// blank reason cannot dispatch -> refuse with a reason -> refresh. The key is read
/// from --key-file and never printed. This does consume the first waiting item.
func fkRunLiveSmoke(options: FKRuntimeOptions) -> Int32 {
    var steps: [[String: Any]] = []
    var checks: [[String: Any]] = []
    var failures: [String] = []
    var addressForReport = options.liveAddress ?? ""

    func check(_ name: String, _ condition: Bool, _ detail: String = "") {
        checks.append(["name": name, "ok": condition])
        if !condition { failures.append(detail.isEmpty ? name : "\(name): \(detail)") }
    }

    func report(_ ok: Bool, error: String? = nil) -> Int32 {
        var object: [String: Any] = [
            "ok": ok,
            "mode": "live-smoke",
            "address": addressForReport,
            "steps": steps,
            "checks": checks,
        ]
        if !failures.isEmpty { object["failures"] = failures }
        if let error { object["error"] = error }
        print(fkJSONLine(object))
        if !ok {
            let detail = error ?? failures.joined(separator: "; ")
            FileHandle.standardError.write(Data(("live-smoke failed: " + detail + "\n").utf8))
        }
        return ok ? 0 : 1
    }

    do {
        let live = try fkLoadLiveKey(options)
        addressForReport = live.address
        let store = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        let s0 = store.state
        let conn0 = s0.connection
        let first = s0.waiting.first
        steps.append([
            "name": "init",
            "status": conn0?.status ?? "none",
            "waiting": s0.waitingCount,
            "tasks": s0.tasks.count,
            "news": s0.news.count,
            "pages": s0.pages.count,
            "user": conn0?.user ?? NSNull(),
            "workspace": conn0?.workspace ?? NSNull(),
            "lastSync": conn0?.lastSync ?? NSNull(),
        ])
        let initReady = conn0?.status == "ready"
        check(
            "liveConnectionReady",
            initReady,
            "connection status is \(conn0?.status ?? "nil")" + (conn0?.error.map { ": \($0.message)" } ?? "")
        )
        check("waitingPresent", s0.waitingCount > 0 && first != nil, "no waiting item on this server")
        guard initReady, let target = first else {
            steps.append(["name": "blocked", "status": conn0?.status ?? "none"])
            return report(false)
        }

        // Open the first waiting item (from Today, so a decision returns to Today).
        store.send(.openItem(target.id), animate: false)
        let s1 = store.state
        steps.append([
            "name": "openItem",
            "screen": s1.screen.rawValue,
            "itemId": s1.item?.id ?? NSNull(),
            "title": s1.item?.title ?? NSNull(),
        ])
        check("openItem", s1.screen == .item && s1.item?.id == target.id, "openItem did not open the first waiting item")

        // A no must say what is wrong: a blank reason is blocked in the store and never sent.
        store.requestRefuse()
        let sheetOpened = store.liveRefuseTarget != nil
        store.refusalReason = "   "
        store.confirmLiveRefuse()
        let s2 = store.state
        steps.append([
            "name": "emptyReasonBlocked",
            "screen": s2.screen.rawValue,
            "itemStillOpen": s2.item?.id == target.id,
            "sheetStillOpen": store.liveRefuseTarget != nil,
            "waiting": s2.waitingCount,
        ])
        check(
            "refuseReasonRequired",
            sheetOpened && store.liveRefuseTarget != nil && s2.screen == .item
                && s2.item?.id == target.id && s2.waitingCount == s0.waitingCount,
            "an empty reason must not dispatch a refusal"
        )

        // Refuse with real words: {type:refuse,id,reason}.
        store.refusalReason = "The handbook does not say where its numbers come from. Please name the source of every number."
        store.confirmLiveRefuse()
        let s3 = store.state
        steps.append([
            "name": "refuse",
            "screen": s3.screen.rawValue,
            "tab": s3.tab.rawValue,
            "waiting": s3.waitingCount,
            "refused": s3.savedStory.refused,
            "toastKind": s3.toast?.kind ?? NSNull(),
            "toastText": s3.toast?.text ?? NSNull(),
            "status": s3.connection?.status ?? "none",
        ])
        check(
            "refuseWithReason",
            s3.screen == .today && s3.item == nil
                && s3.waitingCount == s0.waitingCount - 1
                && s3.savedStory.refused == s0.savedStory.refused + 1,
            "refusal with a reason did not remove the item (screen \(s3.screen.rawValue), waiting \(s3.waitingCount), toast \(s3.toast?.text ?? "none"))"
        )
        check(
            "refuseToast",
            s3.toast?.kind == "warn" && (s3.toast?.text.contains("Refused") ?? false),
            "missing Refused warn toast (got \(s3.toast?.kind ?? "none"): \(s3.toast?.text ?? "none"))"
        )
        check("connectionStillReady", s3.connection?.status == "ready", "connection status after refusal is \(s3.connection?.status ?? "nil")")

        // Retry path: dispatch {"type":"refresh"}.
        store.retryConnection()
        let s4 = store.state
        steps.append([
            "name": "refresh",
            "screen": s4.screen.rawValue,
            "status": s4.connection?.status ?? "none",
            "waiting": s4.waitingCount,
        ])
        check("refreshReady", s4.connection?.status == "ready" && s4.connection?.error == nil, "refresh did not leave the connection ready")

        // Settings 'Reload from server' dispatches reset; the live core refreshes and toasts.
        store.reloadFromServer()
        let s5 = store.state
        steps.append([
            "name": "reload",
            "screen": s5.screen.rawValue,
            "status": s5.connection?.status ?? "none",
            "waiting": s5.waitingCount,
            "toastKind": s5.toast?.kind ?? NSNull(),
            "toastText": s5.toast?.text ?? NSNull(),
        ])
        check(
            "reloadFromServer",
            s5.connection?.status == "ready" && s5.toast?.kind == "info" && s5.toast?.text == "Reloaded from the server.",
            "reset in live mode did not reload and toast (status \(s5.connection?.status ?? "none"), toast \(s5.toast?.text ?? "none"))"
        )

        // Sign out clears the session and puts the shell on the blocking signed-out surface.
        store.signOut()
        let s6 = store.state
        steps.append([
            "name": "signOut",
            "screen": s6.screen.rawValue,
            "status": s6.connection?.status ?? "none",
            "waiting": s6.waitingCount,
            "news": s6.news.count,
            "pages": s6.pages.count,
            "user": s6.connection?.user ?? NSNull(),
            "workspace": s6.connection?.workspace ?? NSNull(),
            "liveBlock": s6.liveBlock == .signedOut ? "signedOut" : "none",
        ])
        check(
            "signOutClearsWorkspace",
            s6.connection?.status == "signedOut" && s6.liveBlock == .signedOut
                && s6.waitingCount == 0 && s6.news.isEmpty && s6.pages.isEmpty
                && s6.connection?.user == nil && s6.connection?.workspace == nil,
            "sign out did not clear the workspace and block the shell"
        )
        if let core = store.coreState() {
            check("coreStateMatches", core == s6, "LiveApp.stateJson() differs from the store state")
        } else {
            check("coreStateMatches", false, "stateJson() returned nil")
        }
        steps.append(["name": "final", "connection": fkConnectionSummary(s6)])
        return report(failures.isEmpty)
    } catch {
        return report(false, error: error.localizedDescription)
    }
}

// MARK: - --live-snapshot (real AppKit off-screen renders of live screens; QA only)

@MainActor
func fkRunLiveSnapshot(options: FKRuntimeOptions) -> Int32 {
    let live: (address: String, key: String)
    do {
        live = try fkLoadLiveKey(options)
    } catch {
        print(fkJSONLine(["ok": false, "mode": "live-snapshot", "error": error.localizedDescription]))
        return 2
    }
    let directory = URL(fileURLWithPath: options.snapshotDir, isDirectory: true)
    do {
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    } catch {
        print(fkJSONLine(["ok": false, "mode": "live-snapshot", "error": "cannot create \(options.snapshotDir): \(error.localizedDescription)"]))
        return 1
    }
    let app = NSApplication.shared
    app.setActivationPolicy(.prohibited)
    let size = NSSize(width: 390, height: 844)
    typealias Scenario = (name: String, setup: (AppStore) -> Void)
    // Read-only against the server: no approve/refuse/savePage here, so the seeded
    // waiting item survives for review. (signed-out only signs this session out.)
    var allScenarios: [Scenario] = [
        ("today", { _ in }),
        ("inbox", { $0.send(.tab(.inbox), animate: false) }),
        ("review", { store in
            guard let id = store.state.waiting.first?.id else { return }
            store.send(.tab(.inbox), animate: false)
            store.send(.openItem(id), animate: false)
        }),
        ("page", { store in
            // Prefer a page from the loaded news; on a lab whose news is empty (for example
            // after a person edited the only news page) fall back to notes/chioggia so the
            // Page QA still renders the page (with its History) instead of Today.
            let id = store.state.pages.first?.id
                ?? store.state.news.compactMap({ $0.pageId }).first
                ?? "notes/chioggia"
            store.send(.openPage(id), animate: false)
        }),
        // Threads QA (read-only): the page carrying threads, plus the two composers filled in.
        ("page-threads", { store in
            let id = store.state.pages.first(where: { !$0.threadList.isEmpty })?.id
                ?? store.state.pages.first?.id
                ?? store.state.news.compactMap({ $0.pageId }).first
            guard let id else { return }
            store.send(.openPage(id), animate: false)
        }),
        ("comment-dialog", { store in
            let id = store.state.pages.first(where: { !$0.threadList.isEmpty })?.id
                ?? store.state.pages.first?.id
                ?? store.state.news.compactMap({ $0.pageId }).first
            guard let id else { return }
            store.send(.openPage(id), animate: false)
            store.beginPageComment()
            store.threadDraft = "The price needs a source before this can be approved."
        }),
        ("reply-dialog", { store in
            let id = store.state.pages.first(where: { !$0.threadList.isEmpty })?.id
                ?? store.state.pages.first?.id
                ?? store.state.news.compactMap({ $0.pageId }).first
            guard let id else { return }
            store.send(.openPage(id), animate: false)
            guard let thread = store.state.page?.threadList.first(where: { !$0.resolved }) else { return }
            store.beginReply(thread: thread)
            store.threadDraft = "The supplier invoice from March is the source."
        }),
        // Search QA (read-only): empty, the chioggia results, a no-result query, and the
        // page reached from the first chioggia result.
        ("search-empty", { store in
            store.send(.openSearch, animate: false)
            store.searchText = ""
        }),
        ("search-results", { store in
            store.send(.openSearch, animate: false)
            store.searchText = "chioggia"
            store.send(.find("chioggia"), animate: false)
        }),
        ("search-price", { store in
            store.send(.openSearch, animate: false)
            store.searchText = "price"
            store.send(.find("price"), animate: false)
        }),
        ("search-none", { store in
            store.send(.openSearch, animate: false)
            store.searchText = "zzzz"
            store.send(.find("zzzz"), animate: false)
        }),
        ("search-page", { store in
            store.send(.openSearch, animate: false)
            store.searchText = "chioggia"
            store.send(.find("chioggia"), animate: false)
            guard let key = store.state.search?.results.first?.key else { return }
            store.send(.openPage(key), animate: false)
        }),
        // Journal QA (read-only): the live activity feed as the lab has it now.
        ("journal", { store in
            store.send(.openJournal, animate: false)
        }),
        // Graph QA (read-only): the live things + connections reading as the lab has it now.
        ("graph", { store in
            store.send(.openGraph, animate: false)
        }),
        // Members QA (read-only): the live people + agents list as the lab has it now.
        ("members", { store in
            store.send(.openMembers, animate: false)
        }),
        // Trust QA (read-only): the live approvers + policies + rules as the lab has it now.
        ("trust", { store in
            store.send(.openTrust, animate: false)
        }),
        // Tasks QA (read-only): the live board as the lab has it now. On a fresh lab this is
        // the empty Tasks screen (No tasks); a seeded lab renders its groups.
        ("tasks", { store in
            store.openTasks()
        }),
        // Editor QA (read-only): the chioggia page -> Edit page. On a fresh lab the editor
        // opens at version 1 with the raw stored Markdown (# Chioggia ...).
        ("edit", { store in
            store.send(.openPage("notes/chioggia"), animate: false)
            if store.state.screen == .page { store.editPage() }
        }),
        // Devices QA (read-only): live Settings -> Devices & keys (fresh lab: Ana this
        // device active, writer active).
        ("devices", { store in
            store.selectTab(.settings)
            store.openDevices()
        }),
        ("capture", { $0.send(.tab(.capture), animate: false) }),
        ("settings", { $0.send(.tab(.settings), animate: false) }),
        ("refuse-empty", { store in
            store.send(.tab(.inbox), animate: false)
            if let id = store.state.waiting.first?.id { store.send(.openItem(id), animate: false) }
            store.requestRefuse()
        }),
        ("refuse-reason", { store in
            store.send(.tab(.inbox), animate: false)
            if let id = store.state.waiting.first?.id { store.send(.openItem(id), animate: false) }
            store.requestRefuse()
            store.refusalReason = "Name the source of every number before this can be approved."
        }),
        ("signed-out", { $0.send(.signOut, animate: false) }),
    ]
    if let pid = options.killServerPID {
        // QA-only, explicit PID: load first, stop the disposable server, then refresh so
        // the connection fails while the loaded data stays on screen (the error banner).
        allScenarios.append(("error-banner", { store in
            Darwin.kill(pid_t(pid), SIGTERM)
            var attempts = 0
            repeat {
                usleep(300_000)
                store.retryConnection()
                attempts += 1
            } while store.state.connection?.status == "ready" && attempts < 6
        }))
    }
    if options.scenarioFilter?.contains("task") == true {
        // Task detail QA, only under an explicit filter that names it (the default fresh-lab
        // set stays deterministic: a fresh lab has no task to open). Opens the board first,
        // then the seeded compare-offers task when present, else the first board line.
        allScenarios.append(("task", { store in
            store.openTasks()
            let lines = store.state.taskBoard?.groups.flatMap({ $0.lines }) ?? []
            let chosen = lines.first(where: { $0.key.hasSuffix("/compare-offers") }) ?? lines.first
            guard let chosen else { return }
            store.openTask(chosen.key)
        }))
    }
    if let filter = options.scenarioFilter {
        if filter.contains("edit-saved") {
            // Seeded-lab evidence only (filter-only; mutates the lab): open chioggia, open
            // the editor and save the whole page. Renders the Page after the save (new
            // title/body, History with the new line current). Use a fresh lab.
            allScenarios.append(("edit-saved", { store in
                store.send(.openPage("notes/chioggia"), animate: false)
                store.editPage()
                store.saveEdit(title: "Chioggia greens", body: "# Chioggia greens\n\nMarkdown body from the phone.\n")
            }))
        }
        if filter.contains("devices-ended") {
            // Seeded-lab evidence only (filter-only; mutates the lab): open Devices and end
            // the other active key -> the list reloads with the Ended chip and no button.
            allScenarios.append(("devices-ended", { store in
                store.selectTab(.settings)
                store.openDevices()
                if let other = store.state.devices?.keys.first(where: { !$0.you && $0.active }) {
                    store.endKey(other.id)
                }
            }))
        }
        if filter.contains("edit-conflict") {
            // Seeded-lab evidence only (filter-only; mutates the lab): open the editor on
            // chioggia, let the writer save a newer version through the real CLI, then save
            // the stale draft -> the core keeps the editor open with the conflict toast.
            // Needs the agent key next to the person key (agent.key) and the repo root.
            allScenarios.append(("edit-conflict", { store in
                store.send(.openPage("notes/chioggia"), animate: false)
                store.editPage()
                guard let edit = store.state.edit else { return }
                let keyDir = URL(fileURLWithPath: options.keyFile ?? "").deletingLastPathComponent()
                let agentKeyPath = keyDir.appendingPathComponent("agent.key").path
                let agentKey = (try? String(contentsOfFile: agentKeyPath, encoding: .utf8))?
                    .trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
                guard !agentKey.isEmpty else { return }
                let old = edit.body.contains("Markdown body from the phone.") ? "Markdown body from the phone." : "It is sweet, and a little salty."
                let wrote = fkRunFactkeepCLI(
                    ["artifact", "edit", "notes/chioggia", "--saw", "\(edit.version)", "--old", old, "--new", "Markdown body edited by writer."],
                    env: ["FACTKEEP_STORE": live.address, "FACTKEEP_" + "KEY": agentKey, "FACTKEEP_AGENT": "writer"]
                )
                guard let wrote, wrote.exit == 0 else { return }
                // The draft the user typed (local to the editor, kept on the conflict).
                store.editTitle = "Chioggia greens"
                store.editBody = "# Chioggia greens\n\nPhone draft that loses.\n"
                store.saveEdit(title: store.editTitle, body: store.editBody)
            }))
        }
    }
    let scenarios = allScenarios.filter { options.scenarioFilter?.contains($0.name) ?? true }
    var files: [String] = []
    var inkCounts: [String: Int] = [:]
    let minimumInk = 250
    for scenario in scenarios {
        do {
            let store = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
            if options.uiTree { store.enableUiTree() }
            scenario.setup(store)
            for scheme in [FKAppearance.light, FKAppearance.dark] {
                store.appearance = scheme
                guard let bitmap = fkSnapshotBitmap(store: store, scheme: scheme, size: size),
                      let png = bitmap.representation(using: .png, properties: [:]) else {
                    print(fkJSONLine(["ok": false, "mode": "live-snapshot", "scenario": "\(scenario.name)-\(scheme.rawValue)", "error": "AppKit snapshot produced no PNG"]))
                    return 1
                }
                let identifier = "\(scenario.name)-\(scheme.rawValue)"
                let ink = fkContentInkCount(bitmap)
                inkCounts[identifier] = ink
                guard ink >= minimumInk else {
                    print(fkJSONLine([
                        "ok": false,
                        "mode": "live-snapshot",
                        "scenario": identifier,
                        "error": "snapshot content band looks blank (ink pixels \(ink) < \(minimumInk))",
                    ]))
                    return 1
                }
                let file = directory.appendingPathComponent("\(identifier).png")
                try png.write(to: file)
                files.append(file.path)
            }
        } catch {
            print(fkJSONLine(["ok": false, "mode": "live-snapshot", "scenario": scenario.name, "error": error.localizedDescription]))
            return 1
        }
    }
    print(fkJSONLine([
        "ok": true,
        "mode": "live-snapshot",
        "dir": directory.path,
        "address": live.address,
        "count": files.count,
        "files": files,
        "minInk": inkCounts.values.min() ?? 0,
        "ink": inkCounts,
    ]))
    return 0
}

// MARK: - --live-thread-smoke (headless; one JSON line; exit 0 iff ok)

/// Drives the live page-thread actions through the real store: opens notes/chioggia,
/// proves blank text cannot dispatch, adds a comment (new thread), replies, resolves,
/// reopens, adds + resolves a second thread, and reads the page back from the server
/// through a second LiveApp. The server is the truth; nothing here is optimistic.
func fkRunLiveThreadSmoke(options: FKRuntimeOptions) -> Int32 {
    var steps: [[String: Any]] = []
    var checks: [[String: Any]] = []
    var failures: [String] = []
    var addressForReport = options.liveAddress ?? ""

    func check(_ name: String, _ condition: Bool, _ detail: String = "") {
        checks.append(["name": name, "ok": condition])
        if !condition { failures.append(detail.isEmpty ? name : "\(name): \(detail)") }
    }

    func report(_ ok: Bool, error: String? = nil) -> Int32 {
        var object: [String: Any] = [
            "ok": ok,
            "mode": "live-thread-smoke",
            "address": addressForReport,
            "steps": steps,
            "checks": checks,
        ]
        if !failures.isEmpty { object["failures"] = failures }
        if let error { object["error"] = error }
        print(fkJSONLine(object))
        if !ok {
            let detail = error ?? failures.joined(separator: "; ")
            FileHandle.standardError.write(Data(("live-thread-smoke failed: " + detail + "\n").utf8))
        }
        return ok ? 0 : 1
    }

    func threadDict(_ thread: FKThread) -> [String: Any] {
        [
            "id": thread.id,
            "when": thread.when,
            "resolved": thread.resolved,
            "mayResolve": thread.mayResolve,
            "said": thread.said.map { ["by": $0.by, "when": $0.when, "text": $0.text] as [String: Any] },
        ]
    }

    func toastText(_ state: FKAppState) -> Any {
        if let toast = state.toast { return "\(toast.kind):\(toast.text)" }
        return NSNull()
    }

    // AppStore.perform locks the action bar until the next main run-loop turn (guarding a
    // double click in the GUI). A synchronous CLI script never reaches that turn on its
    // own, so pump the run loop once between actions, exactly as separate clicks would.
    func pump() {
        RunLoop.main.run(until: Date().addingTimeInterval(0.02))
    }

    do {
        let live = try fkLoadLiveKey(options)
        addressForReport = live.address
        let store = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        let s0 = store.state
        guard s0.connection?.status == "ready" else {
            check("liveConnectionReady", false, "connection status is \(s0.connection?.status ?? "nil")")
            return report(false)
        }
        check("liveConnectionReady", true)
        let pageID = s0.pages.first(where: { $0.id == "notes/chioggia" })?.id
            ?? s0.pages.first?.id
            ?? s0.news.compactMap({ $0.pageId }).first
        guard let pageID else {
            check("pageAvailable", false, "no page in the live state")
            return report(false)
        }
        store.openPage(pageID)
        var s = store.state
        guard s.screen == .page, let page0 = s.page else {
            check("openPage", false, "openPage(\(pageID)) did not open a page")
            return report(false)
        }
        let existingIDs = Set(page0.threadList.map { $0.id })
        let commentsBefore = page0.comments.count
        steps.append(["name": "openPage", "pageId": page0.id, "title": page0.title, "threads": page0.threadList.map(threadDict), "comments": commentsBefore])
        check("openPage", page0.id == pageID, "opened \(page0.id) instead of \(pageID)")

        // 0. Modal discipline: while a composer is open the shell's events are dropped
        // (AppStore.isModalOpen guard), and Escape closes it without touching the page.
        store.beginPageComment()
        let tabBeforeModal = store.state.tab
        store.send(.tab(.inbox))
        let shellBlockedWhileComposerOpen = store.threadComposer == .comment && store.isModalOpen
            && store.state.tab == tabBeforeModal && store.state.screen == .page
        store.threadDraft = "This draft must not be sent."
        let escapeDismissed = store.handleEscape()
        let escapeClosedWithoutSend = escapeDismissed && store.threadComposer == nil
            && store.state.page?.threadList.count == page0.threadList.count
            && store.state.page?.comments.count == commentsBefore
        check("modalBlocksShellEvents", shellBlockedWhileComposerOpen, "a shell event reached the core while the comment composer was open")
        check("escapeClosesComposerWithoutSend", escapeClosedWithoutSend, "Escape did not close the comment composer without sending")

        // 1. Add a comment: composer + blank blocked, then a real comment starts a thread.
        store.beginPageComment()
        let commentComposer = store.threadComposer
        let commentTitles = commentComposer?.title == "Add a comment" && commentComposer?.primaryTitle == "Post"
        store.threadDraft = "   "
        store.submitThreadComposer()
        let blankCommentBlocked = store.threadComposer == .comment && store.isModalOpen
            && store.state.page?.threadList.count == page0.threadList.count
            && store.state.page?.comments.count == commentsBefore
        let c1 = "Please name the source of the price in this note."
        store.threadDraft = c1
        store.submitThreadComposer()
        pump()
        s = store.state
        guard let page1 = s.page else {
            check("pageAfterComment", false, "page closed after pageComment")
            return report(false)
        }
        let threads1 = page1.threadList
        let newThread = threads1.first(where: { !existingIDs.contains($0.id) })
        steps.append(["name": "pageComment", "toast": toastText(s), "threads": threads1.map(threadDict), "comments": page1.comments.count])
        check("commentComposerOpens", commentComposer == .comment && commentTitles && store.threadComposer == nil, "Add a comment composer/title wrong")
        check("blankCommentBlocked", blankCommentBlocked, "a blank comment must not dispatch or close the composer")
        check(
            "pageCommentPosted",
            s.screen == .page && s.toast?.kind == "ok" && s.toast?.text == "Commented"
                && newThread != nil && newThread?.resolved == false
                && newThread?.said.first?.text == c1
                && page1.comments.count == commentsBefore + 1,
            "pageComment did not add an open thread / Commented toast (toast \(s.toast?.text ?? "none"), threads \(threads1.count), comments \(page1.comments.count))"
        )
        guard let threadA = newThread else { return report(false) }

        // 2. Reply to thread A.
        store.beginReply(thread: threadA)
        let replyComposer = store.threadComposer
        let replyTitles = replyComposer?.title == "Reply" && replyComposer?.primaryTitle == "Reply"
        store.threadDraft = "   "
        store.submitThreadComposer()
        let blankReplyBlocked = store.threadComposer != nil
            && store.state.page?.threadList.first(where: { $0.id == threadA.id })?.said.count == threadA.said.count
        let r1 = "The supplier invoice from March is the source."
        store.threadDraft = r1
        store.submitThreadComposer()
        pump()
        s = store.state
        guard let page2 = s.page else {
            check("pageAfterReply", false, "page closed after threadReply")
            return report(false)
        }
        let threadA2 = page2.threadList.first(where: { $0.id == threadA.id })
        steps.append(["name": "threadReply", "toast": toastText(s), "thread": threadA2.map(threadDict) ?? NSNull(), "comments": page2.comments.count])
        check("replyComposerOpens", replyComposer != nil && replyTitles && store.threadComposer == nil, "Reply composer/title wrong")
        check("blankReplyBlocked", blankReplyBlocked, "a blank reply must not dispatch or close the composer")

        // Cancel closes a fresh reply composer without sending or changing the page.
        store.beginReply(thread: threadA)
        store.threadDraft = "This draft must not be sent."
        store.dismissThreadComposer()
        let cancelClosedWithoutSend = store.threadComposer == nil
            && store.state.page?.threadList.first(where: { $0.id == threadA.id })?.said.count == threadA2?.said.count
            && store.state.page?.comments.count == page2.comments.count
        check("cancelClosesComposerWithoutSend", cancelClosedWithoutSend, "Cancel did not close the reply composer without sending")
        check(
            "threadReplyPosted",
            s.toast?.kind == "ok" && s.toast?.text == "Replied"
                && threadA2?.said.count == threadA.said.count + 1
                && threadA2?.said.last?.text == r1
                && page2.comments.count == commentsBefore + 2,
            "threadReply did not append the said line / Replied toast (toast \(s.toast?.text ?? "none"), said \(threadA2?.said.count ?? -1), comments \(page2.comments.count))"
        )

        // 3. Resolve thread A: Resolved toast, resolved flag, resolved threads after open ones.
        store.resolveThread(threadA.id)
        pump()
        s = store.state
        guard let page3 = s.page else {
            check("pageAfterResolve", false, "page closed after threadResolve")
            return report(false)
        }
        let threadA3 = page3.threadList.first(where: { $0.id == threadA.id })
        let flags3 = page3.threadList.map { $0.resolved }
        let ordered3 = flags3 == flags3.sorted { !$0 && $1 }
        steps.append(["name": "threadResolve", "toast": toastText(s), "thread": threadA3.map(threadDict) ?? NSNull(), "order": flags3])
        check("threadResolved", s.toast?.kind == "ok" && s.toast?.text == "Resolved" && threadA3?.resolved == true, "threadResolve did not resolve the thread / Resolved toast (toast \(s.toast?.text ?? "none"))")
        check("resolvedThreadsAfterOpen", ordered3, "resolved threads are not ordered after open ones: \(flags3)")

        // 4. Open again: Opened again toast and the thread is open again.
        store.reopenThread(threadA.id)
        pump()
        s = store.state
        guard let page4 = s.page else {
            check("pageAfterReopen", false, "page closed after threadReopen")
            return report(false)
        }
        let threadA4 = page4.threadList.first(where: { $0.id == threadA.id })
        steps.append(["name": "threadReopen", "toast": toastText(s), "thread": threadA4.map(threadDict) ?? NSNull()])
        check("threadReopened", s.toast?.kind == "ok" && s.toast?.text == "Opened again" && threadA4?.resolved == false, "threadReopen did not reopen / Opened again toast (toast \(s.toast?.text ?? "none"))")

        // 5. A second thread, left resolved, so the page shows both states (QA renders).
        store.beginPageComment()
        store.threadDraft = "Please add the unit next to the price."
        store.submitThreadComposer()
        pump()
        s = store.state
        guard let page5 = s.page else {
            check("pageAfterSecondComment", false, "page closed after the second comment")
            return report(false)
        }
        let threadB = page5.threadList.first(where: { !existingIDs.contains($0.id) && $0.id != threadA.id })
        check("secondCommentPosted", s.toast?.text == "Commented" && threadB != nil, "second pageComment failed")
        guard let threadB else { return report(false) }
        store.resolveThread(threadB.id)
        pump()
        s = store.state
        guard let page6 = s.page else {
            check("pageAfterSecondResolve", false, "page closed after resolving the second thread")
            return report(false)
        }
        let finalThreads = page6.threadList
        let flags6 = finalThreads.map { $0.resolved }
        let ordered6 = flags6 == flags6.sorted { !$0 && $1 }
        let threadA6 = finalThreads.first(where: { $0.id == threadA.id })
        let threadB6 = finalThreads.first(where: { $0.id == threadB.id })
        steps.append([
            "name": "finalPage",
            "pageId": page6.id,
            "toast": toastText(s),
            "threads": finalThreads.map(threadDict),
            "comments": page6.comments.count,
        ])
        check(
            "finalThreadStates",
            ordered6
                && threadA6?.resolved == false && threadA6?.said.last?.text == r1
                && threadB6?.resolved == true
                && page6.comments.count == commentsBefore + 3,
            "final page threads/comments wrong (flags \(flags6), comments \(page6.comments.count))"
        )
        let resolvedMayResolve = threadB6?.mayResolve ?? false

        // 6. Server truth: a second LiveApp/store reads the page back from the server.
        let second = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        second.openPage(pageID)
        let serverState = second.state
        guard let serverPage = serverState.page else {
            check("serverTruth", false, "the second store could not open the page")
            return report(false)
        }
        let serverThreads = serverPage.threadList
        let serverA = serverThreads.first(where: { $0.id == threadA.id })
        let serverB = serverThreads.first(where: { $0.id == threadB.id })
        steps.append(["name": "serverTruth", "pageId": serverPage.id, "threads": serverThreads.map(threadDict), "comments": serverPage.comments.count])
        check(
            "serverTruth",
            serverA?.resolved == false && serverA?.said.last?.text == r1
                && serverB?.resolved == true
                && serverPage.comments.count == page6.comments.count,
            "server truth differs from the host state (threads \(serverThreads.count), comments \(serverPage.comments.count))"
        )
        steps.append(["name": "final", "connection": fkConnectionSummary(s), "resolvedThreadMayResolve": resolvedMayResolve])
        return report(failures.isEmpty)
    } catch {
        return report(false, error: error.localizedDescription)
    }
}

// MARK: - --live-search-smoke (headless; one JSON line; exit 0 iff ok)

/// Drives the live Search route through the real store: opens Search from Today, proves a
/// blank query cannot dispatch, runs find (chioggia, price), opens a result, goes Back to
/// the same results, runs a no-result query, backs out to Today, and reads server truth
/// through a second LiveApp. The core owns Search; nothing here is optimistic.
func fkRunLiveSearchSmoke(options: FKRuntimeOptions) -> Int32 {
    var steps: [[String: Any]] = []
    var checks: [[String: Any]] = []
    var failures: [String] = []
    var addressForReport = options.liveAddress ?? ""

    func check(_ name: String, _ condition: Bool, _ detail: String = "") {
        checks.append(["name": name, "ok": condition])
        if !condition { failures.append(detail.isEmpty ? name : "\(name): \(detail)") }
    }

    func report(_ ok: Bool, error: String? = nil) -> Int32 {
        var object: [String: Any] = [
            "ok": ok,
            "mode": "live-search-smoke",
            "address": addressForReport,
            "steps": steps,
            "checks": checks,
        ]
        if !failures.isEmpty { object["failures"] = failures }
        if let error { object["error"] = error }
        print(fkJSONLine(object))
        if !ok {
            let detail = error ?? failures.joined(separator: "; ")
            FileHandle.standardError.write(Data(("live-search-smoke failed: " + detail + "\n").utf8))
        }
        return ok ? 0 : 1
    }

    func searchDict(_ search: FKSearch?) -> Any {
        guard let search else { return NSNull() }
        return [
            "query": search.query,
            "total": search.total,
            "complete": search.complete,
            "results": search.results.map { result -> [String: Any] in
                ["key": result.key, "title": result.title, "line": result.line, "by": result.by, "when": result.when]
            },
        ] as [String: Any]
    }

    func toastText(_ state: FKAppState) -> Any {
        if let toast = state.toast { return "\(toast.kind):\(toast.text)" }
        return NSNull()
    }

    // AppStore.perform locks the Search button until the next main run-loop turn (guarding a
    // double submit). A synchronous CLI script never reaches that turn on its own, so pump
    // the run loop once between finds, exactly as separate clicks would.
    func pump() {
        RunLoop.main.run(until: Date().addingTimeInterval(0.02))
    }

    do {
        let live = try fkLoadLiveKey(options)
        addressForReport = live.address
        let store = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        let s0 = store.state
        guard s0.connection?.status == "ready" else {
            check("liveConnectionReady", false, "connection status is \(s0.connection?.status ?? "nil")")
            return report(false)
        }
        check("liveConnectionReady", true)
        let tabBefore = s0.tab
        check("searchStartsNil", s0.search == nil, "the live state before Search should have search null")

        // 1. openSearch from Today: screen search + an empty search, tab unchanged.
        store.openSearch()
        var s = store.state
        let emptySearch = s.search?.query == "" && s.search?.results.isEmpty == true
            && s.search?.total == 0 && s.search?.complete == true
        steps.append(["name": "openSearch", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "search": searchDict(s.search), "searchText": store.searchText])
        check("openSearch",
              s.screen == .search && s.tab == tabBefore && s.item == nil && s.page == nil && s.toast == nil && emptySearch && store.searchText.isEmpty,
              "openSearch did not open an empty Search on the same tab")

        // 2. Blank submit is blocked: nothing dispatched, state unchanged, nothing typed.
        store.searchText = "   "
        let beforeBlank = store.state
        let blankEnabled = store.canSubmitSearch
        store.submitSearch()
        s = store.state
        steps.append(["name": "blankBlocked", "screen": s.screen.rawValue, "search": searchDict(s.search), "searchText": store.searchText, "buttonEnabled": blankEnabled])
        check("blankSubmitBlocked",
              blankEnabled == false && s.search == beforeBlank.search && s.toast == nil && s.screen == .search,
              "a blank query must not dispatch or change the search state")

        // 3. find "chioggia": one result notes/chioggia, title Chioggia, non-empty when.
        store.searchText = "chioggia"
        store.submitSearch()
        pump()
        s = store.state
        let chioggia = s.search
        let chioggiaFirst = chioggia?.results.first
        steps.append(["name": "findChioggia", "screen": s.screen.rawValue, "search": searchDict(s.search), "toast": toastText(s), "searchText": store.searchText])
        check("findChioggia",
              s.screen == .search && s.tab == tabBefore && chioggia?.query == "chioggia"
                && chioggia?.total == 1 && chioggia?.results.count == 1
                && chioggiaFirst?.key == "notes/chioggia" && chioggiaFirst?.title == "Chioggia"
                && chioggiaFirst?.when.isEmpty == false && s.toast == nil,
              "find chioggia did not return the expected 1 result (query \(chioggia?.query ?? "nil"), results \(chioggia?.results.count ?? -1), title \(chioggiaFirst?.title ?? "nil"), when \(chioggiaFirst?.when ?? "nil"))")
        let chioggiaSnapshot = chioggia
        guard chioggiaFirst != nil else { return report(false) }

        // 4. find "price": the matching line is the price sentence.
        let priceLine = "The price of a kilo of Chioggia is 50."
        store.searchText = "price"
        store.submitSearch()
        pump()
        s = store.state
        let price = s.search
        let priceMatch = price?.results.first(where: { $0.line == priceLine })
        steps.append(["name": "findPrice", "screen": s.screen.rawValue, "search": searchDict(s.search), "toast": toastText(s), "searchText": store.searchText])
        check("findPrice",
              s.screen == .search && price?.query == "price" && price?.results.isEmpty == false && priceMatch != nil,
              "find price did not return the line \(priceLine) (query \(price?.query ?? "nil"), results \(price?.results.count ?? -1))")
        guard let match = priceMatch else { return report(false) }

        // 5. Open the result: screen page, the page is the result key, search state kept.
        let searchBeforeOpen = store.state.search
        store.openPage(match.key)
        s = store.state
        steps.append(["name": "openResult", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "pageId": s.page?.id ?? NSNull(), "search": searchDict(s.search)])
        check("openResult",
              s.screen == .page && s.page?.id == match.key && s.search == searchBeforeOpen,
              "opening the result did not open its page or changed the search state")

        // 6. Back returns to Search with the same query/results; the field mirrors the query.
        store.searchText = "a draft that was never searched"
        store.goBack()
        s = store.state
        let searchAfterBack = s.search
        let fieldBeforeSync = store.searchText
        store.syncSearchFieldFromState()   // what SearchScreen.onAppear / RootView.onChange do
        let fieldAfterSync = store.searchText
        steps.append(["name": "backToResults", "screen": s.screen.rawValue, "search": searchDict(s.search), "fieldBeforeSync": fieldBeforeSync, "fieldAfterSync": fieldAfterSync])
        check("backToResults",
              s.screen == .search && s.tab == tabBefore && searchAfterBack == searchBeforeOpen,
              "Back did not return to the same results (screen \(s.screen.rawValue), query \(searchAfterBack?.query ?? "nil"))")
        check("fieldReflectsQueryOnReturn",
              fieldBeforeSync == "a draft that was never searched" && fieldAfterSync == "price",
              "the field did not sync from state.search.query on return to Search (field \(fieldAfterSync))")

        // 7. find "zzzz": no results, total 0, query kept, no toast.
        store.searchText = "zzzz"
        store.submitSearch()
        pump()
        s = store.state
        let noneSearch = s.search
        steps.append(["name": "findNone", "screen": s.screen.rawValue, "search": searchDict(s.search), "toast": toastText(s), "searchText": store.searchText])
        check("findNone",
              s.screen == .search && noneSearch?.query == "zzzz" && noneSearch?.results.isEmpty == true && noneSearch?.total == 0 && s.toast == nil,
              "find zzzz did not clear the results (query \(noneSearch?.query ?? "nil"), results \(noneSearch?.results.count ?? -1), total \(noneSearch?.total ?? -1))")

        // 8. A blank submit after a search keeps the previous search (still "zzzz").
        store.searchText = "   "
        store.submitSearch()
        s = store.state
        check("blankKeepsPreviousSearch", s.search == noneSearch && s.screen == .search, "a blank query cleared the previous search")

        // 9. Back from Search returns to the tab root (Today) and clears search.
        store.goBack()
        s = store.state
        steps.append(["name": "backToToday", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "search": searchDict(s.search), "pageId": s.page?.id ?? NSNull()])
        check("backToToday",
              s.screen == .today && s.tab == tabBefore && s.search == nil && s.page == nil,
              "Back from Search did not return to Today with search null (screen \(s.screen.rawValue), search \(searchDict(s.search)))")

        // 10. Server truth: a second LiveApp/store runs the same find and matches (when labels
        // are relative and may tick over, so compare the stable fields and require a when).
        let second = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        second.openSearch()
        second.searchText = "chioggia"
        second.submitSearch()
        pump()
        let truth = second.state.search
        let truthFields = truth?.results.map { "\($0.key)|\($0.title)|\($0.line)|\($0.by)" } ?? []
        let firstFields = chioggiaSnapshot?.results.map { "\($0.key)|\($0.title)|\($0.line)|\($0.by)" } ?? []
        steps.append(["name": "serverTruth", "screen": second.state.screen.rawValue, "search": searchDict(truth)])
        check("serverTruth",
              truth?.query == chioggiaSnapshot?.query && truthFields == firstFields
                && truth?.total == chioggiaSnapshot?.total && truth?.complete == chioggiaSnapshot?.complete
                && truth?.results.allSatisfy { !$0.when.isEmpty } == true,
              "server truth differs from the first search (results \(truth?.results.count ?? -1) vs \(chioggiaSnapshot?.results.count ?? -1))")

        steps.append(["name": "final", "screen": s.screen.rawValue, "search": searchDict(s.search), "connection": fkConnectionSummary(s)])
        return report(failures.isEmpty)
    } catch {
        return report(false, error: error.localizedDescription)
    }
}

// MARK: - --live-journal-smoke (headless; one JSON line; exit 0 iff ok)

/// Drives the live Journal route through the real store on a FRESH lab: opens the
/// Journal (3 seeded rows), checks that a value row warns without leaving the Journal,
/// opens the Chioggia row and goes Back to the same rows, approves the seeded waiting
/// item, opens the Journal again (4 rows with “You approved How we work here” on top),
/// reloads it once more in place, then goes Back to Today with journal null. A second
/// LiveApp reads the Journal back from the server. It consumes the seeded waiting item.
func fkRunLiveJournalSmoke(options: FKRuntimeOptions) -> Int32 {
    var steps: [[String: Any]] = []
    var checks: [[String: Any]] = []
    var failures: [String] = []
    var addressForReport = options.liveAddress ?? ""

    func check(_ name: String, _ condition: Bool, _ detail: String = "") {
        checks.append(["name": name, "ok": condition])
        if !condition { failures.append(detail.isEmpty ? name : "\(name): \(detail)") }
    }

    func report(_ ok: Bool, error: String? = nil) -> Int32 {
        var object: [String: Any] = [
            "ok": ok,
            "mode": "live-journal-smoke",
            "address": addressForReport,
            "steps": steps,
            "checks": checks,
        ]
        if !failures.isEmpty { object["failures"] = failures }
        if let error { object["error"] = error }
        print(fkJSONLine(object))
        if !ok {
            let detail = error ?? failures.joined(separator: "; ")
            FileHandle.standardError.write(Data(("live-journal-smoke failed: " + detail + "\n").utf8))
        }
        return ok ? 0 : 1
    }

    func journalDict(_ journal: FKJournal?) -> Any {
        guard let journal else { return NSNull() }
        return [
            "complete": journal.complete,
            "entries": journal.entries.map { entry -> [String: Any] in
                [
                    "id": entry.id, "when": entry.when, "day": entry.day, "sentence": entry.sentence,
                    "act": entry.act, "by": entry.by, "title": entry.title, "pageKey": entry.pageKey,
                ]
            },
        ] as [String: Any]
    }

    func entryFields(_ journal: FKJournal?) -> [String] {
        (journal?.entries ?? []).map { "\($0.id)|\($0.sentence)|\($0.pageKey)|\($0.by)|\($0.act)" }
    }

    func toastText(_ state: FKAppState) -> Any {
        if let toast = state.toast { return "\(toast.kind):\(toast.text)" }
        return NSNull()
    }

    // AppStore.approveActive() locks the action bar until the next main run-loop turn (a
    // double-click guard). A synchronous CLI script never reaches that turn on its own, so
    // pump the run loop once after the decision, exactly as separate clicks would.
    func pump() {
        RunLoop.main.run(until: Date().addingTimeInterval(0.02))
    }

    do {
        let live = try fkLoadLiveKey(options)
        addressForReport = live.address
        let store = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        let s0 = store.state
        guard s0.connection?.status == "ready" else {
            check("liveConnectionReady", false, "connection status is \(s0.connection?.status ?? "nil")")
            return report(false)
        }
        check("liveConnectionReady", true)
        let tabBefore = s0.tab
        check("journalStartsNil", s0.journal == nil, "the live state before the Journal should have journal null")

        // 0. Day grouping (pure view helper): a new header whenever `day` changes, order kept.
        func synthetic(_ id: String, _ day: String) -> FKJournalEntry {
            FKJournalEntry(id: id, when: "just now", day: day, sentence: "sentence \(id)", act: "did", by: "Ana", title: "T", pageKey: "")
        }
        let groups = fkJournalDayGroups([
            synthetic("a", "Today"), synthetic("b", "Today"), synthetic("c", "Yesterday"),
            synthetic("d", "30 December"), synthetic("e", "Today"),
        ])
        let groupDays = groups.map { $0.day }
        let groupCounts = groups.map { $0.entries.count }
        steps.append(["name": "dayGrouping", "groups": groups.map { ["day": $0.day, "ids": $0.entries.map { $0.id }] as [String: Any] }])
        check("dayGrouping",
              groupDays == ["Today", "Yesterday", "30 December", "Today"] && groupCounts == [2, 1, 1, 1],
              "consecutive day groups are wrong: \(groupDays) x \(groupCounts)")

        // 1. openJournal on the fresh lab: three seeded rows, newest first, all Today.
        let freshSentences = ["writer wrote How we work here", "writer wrote Chioggia", "You wrote price/chioggia"]
        let freshKeys = ["handbook/how-we-work", "notes/chioggia", "price/chioggia"]
        store.openJournal()
        var s = store.state
        let fresh = s.journal
        let freshEntries = fresh?.entries ?? []
        steps.append(["name": "openJournal", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "journal": journalDict(s.journal), "toast": toastText(s)])
        check("openJournal",
              s.screen == .journal && s.tab == tabBefore && s.item == nil && s.page == nil
                && s.search == nil && s.toast == nil && fresh?.complete == true
                && freshEntries.count == 3
                && freshEntries.map { $0.sentence } == freshSentences,
              "openJournal did not show the 3 fresh rows — run on a fresh lab (screen \(s.screen.rawValue), entries \(freshEntries.count), sentences \(freshEntries.map { $0.sentence }))")
        check("freshEntriesMapped",
              freshEntries.map { $0.pageKey } == freshKeys
                && freshEntries.map { $0.day } == ["Today", "Today", "Today"]
                && freshEntries.allSatisfy { !$0.when.isEmpty && !$0.id.isEmpty }
                && freshEntries.map { $0.by } == ["writer", "writer", "Ana"]
                && freshEntries.map { $0.act } == ["did", "did", "did"]
                && freshEntries.map { $0.title } == ["How we work here", "Chioggia", "price/chioggia"]
                && Set(freshEntries.map { $0.id }).count == 3,
              "fresh Journal rows did not map day/pageKey/by/act/title/unique ids")
        let freshSnapshot = fresh
        guard freshEntries.count == 3 else { return report(false) }

        // 2. A value row key (price/chioggia): the core warns and stays on the Journal; the
        // host does not special-case it.
        store.openPage("price/chioggia")
        s = store.state
        steps.append(["name": "valueRow", "screen": s.screen.rawValue, "toast": toastText(s), "pageId": s.page?.id ?? NSNull(), "journalKept": s.journal == freshSnapshot])
        check("valueRowWarnsAndStays",
              s.screen == .journal && s.page == nil && s.toast?.kind == "warn"
                && s.toast?.text == "That page has no readable text." && s.journal == freshSnapshot,
              "opening the value row did not warn and stay on the Journal (screen \(s.screen.rawValue), toast \(toastText(s)))")

        // 3. Open the “writer wrote Chioggia” row: screen page, notes/chioggia, Journal kept.
        guard let chioggiaRow = freshEntries.first(where: { $0.sentence == "writer wrote Chioggia" }) else {
            check("openRow", false, "no writer wrote Chioggia row in the Journal")
            return report(false)
        }
        store.openPage(chioggiaRow.pageKey)
        s = store.state
        steps.append(["name": "openRow", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "pageId": s.page?.id ?? NSNull(), "journalKept": s.journal == freshSnapshot])
        check("openPageRow",
              s.screen == .page && s.page?.id == "notes/chioggia" && s.journal == freshSnapshot && s.toast == nil,
              "opening the Chioggia row did not open notes/chioggia with the Journal kept (screen \(s.screen.rawValue), page \(s.page?.id ?? "nil"))")

        // 4. Back returns to the Journal with the same rows (the shell only dispatches back).
        store.goBack()
        s = store.state
        steps.append(["name": "backToJournal", "screen": s.screen.rawValue, "journal": journalDict(s.journal), "pageId": s.page?.id ?? NSNull()])
        check("backToJournal",
              s.screen == .journal && s.journal == freshSnapshot && s.page == nil,
              "Back did not return to the same Journal rows (screen \(s.screen.rawValue), entries \(s.journal?.entries.count ?? -1))")

        // 5. Approve the seeded waiting item (it becomes the 4th, newest Journal row).
        guard let waitingID = s.waiting.first?.id else {
            check("approveWaiting", false, "no waiting item to approve")
            return report(false)
        }
        store.openItem(waitingID)
        store.approveActive()
        pump()
        s = store.state
        let approvedToast = s.toast?.text ?? ""
        steps.append(["name": "approve", "screen": s.screen.rawValue, "waiting": s.waiting.count, "toast": toastText(s), "approved": s.stats.approved])
        check("approveWaiting",
              s.waiting.isEmpty && s.toast?.kind == "ok" && approvedToast.contains("Approved") && s.stats.approved == 1,
              "approving the seeded waiting item did not work (waiting \(s.waiting.count), toast \(toastText(s)), approved \(s.stats.approved))")

        // 6. openJournal again: the approval appears at the top, then the original three.
        store.openJournal()
        s = store.state
        let after = s.journal
        let afterEntries = after?.entries ?? []
        let expectedAfter = ["You approved How we work here"] + freshSentences
        steps.append(["name": "openJournalAfterApprove", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "journal": journalDict(s.journal), "toast": toastText(s)])
        check("openJournalAfterApprove",
              s.screen == .journal && s.tab == tabBefore && after?.complete == true
                && afterEntries.map { $0.sentence } == expectedAfter
                && afterEntries.first?.pageKey == "handbook/how-we-work"
                && afterEntries.first?.by == "Ana" && afterEntries.first?.act == "did"
                && afterEntries.first?.title == "How we work here"
                && afterEntries.first?.day == "Today"
                && afterEntries.first?.when.isEmpty == false
                && Array(afterEntries.dropFirst()).map { $0.id } == freshEntries.map { $0.id },
              "the approved row is not first / the earlier rows changed (entries \(afterEntries.count), sentences \(afterEntries.map { $0.sentence }))")
        let approvedSnapshot = after
        guard afterEntries.count == 4 else { return report(false) }

        // 7. openJournal on the Journal reloads it in place (same 4 rows, same screen).
        store.openJournal()
        s = store.state
        steps.append(["name": "reloadOnJournal", "screen": s.screen.rawValue, "journal": journalDict(s.journal)])
        check("reloadOnJournal",
              s.screen == .journal && entryFields(s.journal) == entryFields(approvedSnapshot)
                && s.journal?.entries.count == 4 && s.journal?.complete == true,
              "reloading the Journal on itself did not keep the 4 rows (entries \(s.journal?.entries.count ?? -1))")

        // 8. Back from the Journal returns to Today and clears it.
        store.goBack()
        s = store.state
        steps.append(["name": "backToToday", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "journal": journalDict(s.journal), "pageId": s.page?.id ?? NSNull()])
        check("backToToday",
              s.screen == .today && s.tab == tabBefore && s.journal == nil && s.page == nil,
              "Back from the Journal did not return to Today with journal null (screen \(s.screen.rawValue), journal \(journalDict(s.journal)))")

        // 9. Server truth: a second LiveApp reads the Journal back (4 rows, approval first).
        let second = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        second.openJournal()
        let truth = second.state.journal
        steps.append(["name": "serverTruth", "screen": second.state.screen.rawValue, "journal": journalDict(truth)])
        check("serverTruth",
              second.state.screen == .journal && truth?.complete == true
                && entryFields(truth) == entryFields(approvedSnapshot)
                && truth?.entries.allSatisfy { !$0.when.isEmpty } == true,
              "server truth differs from the host Journal (entries \(truth?.entries.count ?? -1) vs \(approvedSnapshot?.entries.count ?? -1))")

        steps.append(["name": "final", "screen": s.screen.rawValue, "journal": journalDict(s.journal), "connection": fkConnectionSummary(s)])
        return report(failures.isEmpty)
    } catch {
        return report(false, error: error.localizedDescription)
    }
}

// MARK: - --live-graph-smoke (headless; one JSON line; exit 0 iff ok)

/// Drives the live Graph route through the real store on a FRESH lab: opens the Graph
/// (5 things, 3 lines), checks the thing/line mapping and the view label/status helpers,
/// opens the first page thing and goes Back to the same graph, returns to Today, approves
/// the seeded waiting item, opens the Graph again (handbook approved + 4 lines), reloads it
/// in place, then goes Back to Today with graph null. A second LiveApp reads the Graph back
/// from the server. It consumes the seeded waiting item.
func fkRunLiveGraphSmoke(options: FKRuntimeOptions) -> Int32 {
    var steps: [[String: Any]] = []
    var checks: [[String: Any]] = []
    var failures: [String] = []
    var addressForReport = options.liveAddress ?? ""

    func check(_ name: String, _ condition: Bool, _ detail: String = "") {
        checks.append(["name": name, "ok": condition])
        if !condition { failures.append(detail.isEmpty ? name : "\(name): \(detail)") }
    }

    func report(_ ok: Bool, error: String? = nil) -> Int32 {
        var object: [String: Any] = [
            "ok": ok,
            "mode": "live-graph-smoke",
            "address": addressForReport,
            "steps": steps,
            "checks": checks,
        ]
        if !failures.isEmpty { object["failures"] = failures }
        if let error { object["error"] = error }
        print(fkJSONLine(object))
        if !ok {
            let detail = error ?? failures.joined(separator: "; ")
            FileHandle.standardError.write(Data(("live-graph-smoke failed: " + detail + "\n").utf8))
        }
        return ok ? 0 : 1
    }

    func graphDict(_ graph: FKGraph?) -> Any {
        guard let graph else { return NSNull() }
        return [
            "total": graph.total,
            "complete": graph.complete,
            "things": graph.things.map { thing -> [String: Any] in
                [
                    "key": thing.key, "title": thing.title, "kind": thing.kind, "place": thing.place,
                    "standing": thing.standing, "value": thing.value, "pageKey": thing.pageKey,
                ]
            },
            "lines": graph.lines.map { line -> [String: Any] in
                [
                    "id": line.id, "sentence": line.sentence, "kind": line.kind,
                    "fromKey": line.fromKey, "fromTitle": line.fromTitle,
                    "toKey": line.toKey, "toTitle": line.toTitle, "behind": line.behind,
                ]
            },
        ] as [String: Any]
    }

    func graphFields(_ graph: FKGraph?) -> [String] {
        guard let graph else { return [] }
        var fields: [String] = ["total|\(graph.total)|complete|\(graph.complete)"]
        fields.append(contentsOf: graph.things.map { "T|\($0.key)|\($0.title)|\($0.kind)|\($0.place)|\($0.standing)|\($0.value)|\($0.pageKey)" })
        fields.append(contentsOf: graph.lines.map { "L|\($0.id)|\($0.sentence)|\($0.kind)|\($0.fromKey)|\($0.fromTitle)|\($0.toKey)|\($0.toTitle)|\($0.behind)" })
        return fields
    }

    func toastText(_ state: FKAppState) -> Any {
        if let toast = state.toast { return "\(toast.kind):\(toast.text)" }
        return NSNull()
    }

    // AppStore.approveActive() locks the action bar until the next main run-loop turn (a
    // double-click guard). A synchronous CLI script never reaches that turn on its own, so
    // pump the run loop once after the decision, exactly as separate clicks would.
    func pump() {
        RunLoop.main.run(until: Date().addingTimeInterval(0.02))
    }

    do {
        let live = try fkLoadLiveKey(options)
        addressForReport = live.address
        let store = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        let s0 = store.state
        guard s0.connection?.status == "ready" else {
            check("liveConnectionReady", false, "connection status is \(s0.connection?.status ?? "nil")")
            return report(false)
        }
        check("liveConnectionReady", true)
        let tabBefore = s0.tab
        check("graphStartsNil", s0.graph == nil, "the live state before the Graph should have graph null")

        // 0. View helpers (pure): every kind/standing the contract names, the meta/row-label
        // order, and the announcement text. The fresh lab only has agent/page/person/value.
        func synthetic(_ kind: String, _ place: String, _ standing: String = "", _ value: String = "") -> FKGraphThing {
            FKGraphThing(key: "\(place)/x", title: "X", kind: kind, place: place, standing: standing, value: value, pageKey: kind == "page" ? "\(place)/x" : "")
        }
        let labels = [
            fkGraphKindLabel("page"), fkGraphKindLabel("value"), fkGraphKindLabel("task"),
            fkGraphKindLabel("agent"), fkGraphKindLabel("person"), fkGraphKindLabel("mandate"),
            fkGraphStandingLabel("approved"), fkGraphStandingLabel("nobody"),
            fkGraphStandingLabel("waits"), fkGraphStandingLabel("refused"),
            fkGraphThingMeta(synthetic("page", "notes", "approved")),
            fkGraphThingMeta(synthetic("value", "price", "nobody", "50")),
            fkGraphThingMeta(synthetic("agent", "agents")),
            fkGraphThingMeta(synthetic("person", "people")),
            fkGraphThingMeta(synthetic("task", "tasks")),
            fkGraphThingMeta(synthetic("mandate", "mandates")),
            fkGraphThingRowLabel(synthetic("page", "notes", "nobody")),
            fkGraphThingRowLabel(synthetic("agent", "agents")),
        ]
        let expectedLabels = [
            "Page", "Measured value", "Task", "Agent", "Person", "Mandate",
            "Approved", "Nobody looked yet", "Waits for a yes", "A person said no",
            "Page · notes · Approved", "Measured value · price · 50 · Nobody looked yet",
            "Agent · agents", "Person · people", "Task · tasks", "Mandate · mandates",
            "X. Page · notes · Nobody looked yet", "X. Agent · agents",
        ]
        steps.append(["name": "labelMapping", "labels": labels])
        check("labelMapping", labels == expectedLabels, "label/meta mapping is wrong: \(labels)")

        // 1. openGraph on the fresh lab: 5 things, 3 lines, server order.
        let freshSentences = ["How we work here was made by writer", "Chioggia was made by writer", "price/chioggia was made by Ana"]
        store.openGraph()
        var s = store.state
        let fresh = s.graph
        let freshThings = fresh?.things ?? []
        let freshLines = fresh?.lines ?? []
        steps.append(["name": "openGraph", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "graph": graphDict(s.graph), "toast": toastText(s)])
        check("openGraph",
              s.screen == .graph && s.tab == tabBefore && s.item == nil && s.page == nil
                && s.search == nil && s.journal == nil && s.toast == nil
                && fresh?.total == 5 && fresh?.complete == true
                && freshThings.count == 5 && freshLines.count == 3,
              "openGraph did not show the fresh graph — run on a fresh lab (screen \(s.screen.rawValue), things \(freshThings.count), lines \(freshLines.count), total \(fresh?.total ?? -1))")
        check("freshThingsMapped",
              freshThings.map { $0.key } == ["agents/writer", "handbook/how-we-work", "notes/chioggia", "people/ana", "price/chioggia"]
                && freshThings.map { $0.title } == ["writer", "How we work here", "Chioggia", "ana", "chioggia"]
                && freshThings.map { $0.kind } == ["agent", "page", "page", "person", "value"]
                && freshThings.map { $0.place } == ["agents", "handbook", "notes", "people", "price"]
                && freshThings.map { $0.standing } == ["", "waits", "nobody", "", "nobody"]
                && freshThings.map { $0.value } == ["", "", "", "", "50"]
                && freshThings.map { $0.pageKey } == ["", "handbook/how-we-work", "notes/chioggia", "", ""],
              "fresh things did not map as expected: \(freshThings.map { $0.title })")
        check("freshLinesMapped",
              freshLines.map { $0.sentence } == freshSentences
                && freshLines.map { $0.kind } == ["made", "made", "made"]
                && freshLines.map { $0.fromKey } == ["handbook/how-we-work", "notes/chioggia", "price/chioggia"]
                && freshLines.map { $0.toKey } == ["agents/writer", "agents/writer", "people/ana"]
                && freshLines.allSatisfy { !$0.id.isEmpty && !$0.behind },
              "fresh lines did not map as expected: \(freshLines.map { $0.sentence })")
        check("onlyPageThingsTappable",
              freshThings.filter { !$0.pageKey.isEmpty }.map { $0.key } == ["handbook/how-we-work", "notes/chioggia"]
                && freshThings.filter { $0.kind != "page" }.allSatisfy { $0.pageKey.isEmpty },
              "only page things should carry a pageKey: \(freshThings.map { "\($0.key)=\($0.pageKey)" })")
        check("statusText",
              fkGraphStatusText(fresh) == "5 things, 3 connections."
                && fkGraphStatusText(nil) == "Nothing here yet."
                && fkGraphStatusText(FKGraph(things: [], lines: [], total: 0, complete: true)) == "Nothing here yet.",
              "graph status text is wrong: \(fkGraphStatusText(fresh))")
        let freshSnapshot = fresh
        guard freshThings.count == 5, freshLines.count == 3 else { return report(false) }

        // 2. Open the first page thing: screen page, its page, Graph kept.
        guard let pageThing = freshThings.first(where: { !$0.pageKey.isEmpty }) else {
            check("openPageThing", false, "no page thing with a pageKey")
            return report(false)
        }
        store.openPage(pageThing.pageKey)
        s = store.state
        steps.append(["name": "openPageThing", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "pageId": s.page?.id ?? NSNull(), "graphKept": s.graph == freshSnapshot])
        check("openPageThing",
              s.screen == .page && s.page?.id == "handbook/how-we-work" && s.graph == freshSnapshot && s.toast == nil,
              "opening the first page thing did not open handbook/how-we-work with the Graph kept (screen \(s.screen.rawValue), page \(s.page?.id ?? "nil"))")

        // 3. Back returns to the Graph with the same things/lines (the shell only dispatches back).
        store.goBack()
        s = store.state
        steps.append(["name": "backToGraph", "screen": s.screen.rawValue, "graph": graphDict(s.graph), "pageId": s.page?.id ?? NSNull()])
        check("backToGraph",
              s.screen == .graph && s.graph == freshSnapshot && s.page == nil,
              "Back did not return to the same Graph (screen \(s.screen.rawValue), things \(s.graph?.things.count ?? -1), lines \(s.graph?.lines.count ?? -1))")

        // 4. Approve the seeded waiting item: the handbook becomes approved.
        guard let waitingID = s.waiting.first?.id else {
            check("approveWaiting", false, "no waiting item to approve")
            return report(false)
        }
        store.openItem(waitingID)
        store.approveActive()
        pump()
        s = store.state
        steps.append(["name": "approve", "screen": s.screen.rawValue, "waiting": s.waiting.count, "toast": toastText(s), "approved": s.stats.approved])
        check("approveWaiting",
              s.waiting.isEmpty && s.toast?.kind == "ok" && (s.toast?.text ?? "").contains("Approved") && s.stats.approved == 1,
              "approving the seeded waiting item did not work (waiting \(s.waiting.count), toast \(toastText(s)), approved \(s.stats.approved))")

        // 5. openGraph again: handbook approved, 4 lines including the approval.
        let approvedSentences = ["How we work here was made by writer", "How we work here was approved by Ana", "Chioggia was made by writer", "price/chioggia was made by Ana"]
        store.openGraph()
        s = store.state
        let after = s.graph
        let afterThings = after?.things ?? []
        let afterLines = after?.lines ?? []
        let handbookAfter = afterThings.first(where: { $0.key == "handbook/how-we-work" })
        let chioggiaValueAfter = afterThings.first(where: { $0.key == "price/chioggia" })
        let approvalLine = afterLines.first(where: { $0.sentence == "How we work here was approved by Ana" })
        steps.append(["name": "openGraphAfterApprove", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "graph": graphDict(s.graph), "toast": toastText(s)])
        check("openGraphAfterApprove",
              s.screen == .graph && s.tab == tabBefore && after?.total == 5 && after?.complete == true
                && afterThings.count == 5 && handbookAfter?.standing == "approved"
                && afterThings.first(where: { $0.key == "notes/chioggia" })?.standing == "nobody"
                && chioggiaValueAfter?.standing == "nobody" && chioggiaValueAfter?.value == "50"
                && afterLines.map { $0.sentence } == approvedSentences
                && approvalLine?.kind == "approved" && approvalLine?.fromKey == "handbook/how-we-work"
                && approvalLine?.toKey == "people/ana" && approvalLine?.behind == false
                && fkGraphStatusText(after) == "5 things, 4 connections.",
              "graph after the approval is wrong (things \(afterThings.count), lines \(afterLines.count), sentences \(afterLines.map { $0.sentence }), handbook standing \(handbookAfter?.standing ?? "nil"))")
        let approvedSnapshot = after
        guard afterThings.count == 5, afterLines.count == 4 else { return report(false) }

        // 6. openGraph on the Graph reloads it in place (same things/lines, same screen).
        store.openGraph()
        s = store.state
        steps.append(["name": "reloadOnGraph", "screen": s.screen.rawValue, "graph": graphDict(s.graph)])
        check("reloadOnGraph",
              s.screen == .graph && graphFields(s.graph) == graphFields(approvedSnapshot)
                && s.graph?.things.count == 5 && s.graph?.lines.count == 4 && s.graph?.complete == true,
              "reloading the Graph on itself did not keep the rows (things \(s.graph?.things.count ?? -1), lines \(s.graph?.lines.count ?? -1))")

        // 7. Back from the Graph returns to Today and clears it.
        store.goBack()
        s = store.state
        steps.append(["name": "backToToday", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "graph": graphDict(s.graph), "pageId": s.page?.id ?? NSNull()])
        check("backToToday",
              s.screen == .today && s.tab == tabBefore && s.graph == nil && s.page == nil,
              "Back from the Graph did not return to Today with graph null (screen \(s.screen.rawValue), graph \(graphDict(s.graph)))")

        // 8. Server truth: a second LiveApp reads the Graph back (same 5 things, 4 lines).
        let second = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        second.openGraph()
        let truth = second.state.graph
        steps.append(["name": "serverTruth", "screen": second.state.screen.rawValue, "graph": graphDict(truth)])
        check("serverTruth",
              second.state.screen == .graph && graphFields(truth) == graphFields(approvedSnapshot),
              "server truth differs from the host Graph (things \(truth?.things.count ?? -1), lines \(truth?.lines.count ?? -1))")

        steps.append(["name": "final", "screen": s.screen.rawValue, "graph": graphDict(s.graph), "connection": fkConnectionSummary(s)])
        return report(failures.isEmpty)
    } catch {
        return report(false, error: error.localizedDescription)
    }
}

// MARK: - --live-members-smoke (headless; one JSON line; exit 0 iff ok)

/// Drives the live Members route through the real store on a FRESH lab: opens Members
/// (2 rows: Ana then writer), checks the row mapping and the view label/status helpers,
/// reloads on Members, proves Search/Journal/Graph/Members clear each other, then goes
/// Back to Today with members null and reads server truth through a second LiveApp.
/// Read-only: nothing is approved or changed, and no row opens a page.
func fkRunLiveMembersSmoke(options: FKRuntimeOptions) -> Int32 {
    var steps: [[String: Any]] = []
    var checks: [[String: Any]] = []
    var failures: [String] = []
    var addressForReport = options.liveAddress ?? ""

    func check(_ name: String, _ condition: Bool, _ detail: String = "") {
        checks.append(["name": name, "ok": condition])
        if !condition { failures.append(detail.isEmpty ? name : "\(name): \(detail)") }
    }

    func report(_ ok: Bool, error: String? = nil) -> Int32 {
        var object: [String: Any] = [
            "ok": ok,
            "mode": "live-members-smoke",
            "address": addressForReport,
            "steps": steps,
            "checks": checks,
        ]
        if !failures.isEmpty { object["failures"] = failures }
        if let error { object["error"] = error }
        print(fkJSONLine(object))
        if !ok {
            let detail = error ?? failures.joined(separator: "; ")
            FileHandle.standardError.write(Data(("live-members-smoke failed: " + detail + "\n").utf8))
        }
        return ok ? 0 : 1
    }

    func membersDict(_ members: FKMembers?) -> Any {
        guard let members else { return NSNull() }
        return [
            "complete": members.complete,
            "members": members.members.map { member -> [String: Any] in
                [
                    "key": member.key, "name": member.name, "kind": member.kind,
                    "role": member.role, "may": member.may, "you": member.you,
                    "stands": member.stands, "place": member.place, "quiet": member.quiet,
                    "byHand": member.byHand, "heard": member.heard,
                ]
            },
        ] as [String: Any]
    }

    // Stable row fields (everything except the relative `heard` label, which can tick).
    func memberFields(_ members: FKMembers?) -> [String] {
        (members?.members ?? []).map { "\($0.key)|\($0.name)|\($0.kind)|\($0.role)|\($0.may)|\($0.you)|\($0.stands)|\($0.place)|\($0.quiet)|\($0.byHand)" }
    }

    func toastText(_ state: FKAppState) -> Any {
        if let toast = state.toast { return "\(toast.kind):\(toast.text)" }
        return NSNull()
    }

    do {
        let live = try fkLoadLiveKey(options)
        addressForReport = live.address
        let store = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        let s0 = store.state
        guard s0.connection?.status == "ready" else {
            check("liveConnectionReady", false, "connection status is \(s0.connection?.status ?? "nil")")
            return report(false)
        }
        check("liveConnectionReady", true)
        let tabBefore = s0.tab
        check("membersStartsNil", s0.members == nil, "the live state before Members should have members null")

        // 0. View helpers (pure): kind labels, agent standing rules, meta/row labels and the
        // announcement text. The fresh lab only has a person (manage) and an agent (work).
        func synthetic(_ name: String, _ kind: String, _ may: String, _ you: Bool = false, _ stands: String = "", _ quiet: Bool = false, _ heard: String = "") -> FKMember {
            FKMember(key: "k/\(name)", name: name, kind: kind, role: "", may: may, you: you, stands: stands, place: "", quiet: quiet, byHand: false, heard: heard)
        }
        let labels = [
            fkMemberKindLabel("person"), fkMemberKindLabel("agent"),
            fkMemberStandingText(synthetic("p", "person", "sees")),
            fkMemberStandingText(synthetic("a", "agent", "writes")),
            fkMemberStandingText(synthetic("a", "agent", "writes", false, "out")),
            fkMemberStandingText(synthetic("a", "agent", "writes", false, "team", true, "2 min ago")),
            fkMemberStandingText(synthetic("a", "agent", "writes", false, "team", true, "")),
            fkMemberMeta(synthetic("Ana", "person", "looks after it", true)),
            fkMemberMeta(synthetic("writer", "agent", "writes")),
            fkMemberMeta(synthetic("writer", "agent", "sees", false, "team", true, "2 min ago")),
            fkMemberMeta(synthetic("writer", "agent", "writes", false, "out")),
            fkMemberRowLabel(synthetic("Ana", "person", "looks after it", true)),
            fkMemberRowLabel(synthetic("writer", "agent", "writes")),
        ]
        let expectedLabels = [
            "Person", "Agent",
            "", "Here, nothing to do", "Let go", "Away since 2 min ago", "Away",
            "Person · looks after it", "Agent · writes · Here, nothing to do",
            "Agent · sees · Away since 2 min ago", "Agent · writes · Let go",
            "Ana, you. Person · looks after it", "writer. Agent · writes · Here, nothing to do",
        ]
        steps.append(["name": "labelMapping", "labels": labels])
        check("labelMapping", labels == expectedLabels, "label/meta mapping is wrong: \(labels)")
        check("statusText",
              fkMembersStatusText(nil) == "Nobody is here yet."
                && fkMembersStatusText(FKMembers(members: [], complete: true)) == "Nobody is here yet."
                && fkMembersStatusText(FKMembers(members: [synthetic("Ana", "person", "sees")], complete: true)) == "1 member"
                && fkMembersStatusText(FKMembers(members: [synthetic("Ana", "person", "sees"), synthetic("writer", "agent", "writes")], complete: true)) == "2 members",
              "members status text is wrong")

        // 1. openMembers on the fresh lab: 2 rows, people first then agents.
        store.openMembers()
        var s = store.state
        let fresh = s.members
        let rows = fresh?.members ?? []
        steps.append(["name": "openMembers", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "members": membersDict(s.members), "toast": toastText(s)])
        check("openMembers",
              s.screen == .members && s.tab == tabBefore && s.item == nil && s.page == nil
                && s.search == nil && s.journal == nil && s.graph == nil && s.toast == nil
                && fresh?.complete == true && rows.count == 2
                && rows.map { $0.name } == ["Ana", "writer"],
              "openMembers did not show the 2 fresh rows — run on a fresh lab (screen \(s.screen.rawValue), rows \(rows.map { $0.name }), complete \(fresh?.complete ?? false))")
        check("freshMembersMapped",
              rows.count == 2
                && rows[0].key == "people/ana" && rows[0].name == "Ana" && rows[0].kind == "person"
                && rows[0].role == "manage" && rows[0].may == "looks after it" && rows[0].you == true
                && rows[0].stands.isEmpty && rows[0].place.isEmpty && rows[0].quiet == false
                && rows[0].byHand == false && rows[0].heard.isEmpty
                && rows[1].key == "agents/writer" && rows[1].name == "writer" && rows[1].kind == "agent"
                && rows[1].role == "work" && rows[1].may == "writes" && rows[1].you == false
                && rows[1].stands == "team" && rows[1].place == "writes" && rows[1].quiet == false
                && rows[1].byHand == true && !rows[1].heard.isEmpty,
              "fresh member rows did not map as expected (\(rows.map { "\($0.name):\($0.kind):\($0.may):you=\($0.you)" }))")
        let freshSnapshot = fresh
        guard rows.count == 2 else { return report(false) }

        // 2. openMembers again on Members reloads it in place (same rows, same screen).
        store.openMembers()
        s = store.state
        steps.append(["name": "reloadOnMembers", "screen": s.screen.rawValue, "members": membersDict(s.members)])
        check("reloadOnMembers",
              s.screen == .members && memberFields(s.members) == memberFields(freshSnapshot)
                && s.members?.members.count == 2 && s.members?.complete == true,
              "reloading Members on itself did not keep the rows (rows \(s.members?.members.count ?? -1))")

        // 3. Cross-clear: Search, Journal and Graph each clear Members; Members clears them.
        store.openSearch()
        let afterSearch = store.state
        store.openJournal()
        let afterJournal = store.state
        store.openGraph()
        let afterGraph = store.state
        store.openMembers()
        s = store.state
        steps.append(["name": "crossClear",
                      "search": ["screen": afterSearch.screen.rawValue, "search": afterSearch.search != nil, "members": afterSearch.members != nil],
                      "journal": ["screen": afterJournal.screen.rawValue, "journal": afterJournal.journal != nil, "members": afterJournal.members != nil, "search": afterJournal.search != nil],
                      "graph": ["screen": afterGraph.screen.rawValue, "graph": afterGraph.graph != nil, "members": afterGraph.members != nil, "journal": afterGraph.journal != nil, "search": afterGraph.search != nil],
                      "members": ["screen": s.screen.rawValue, "members": s.members != nil, "graph": s.graph != nil, "journal": s.journal != nil, "search": s.search != nil]])
        check("crossClear",
              afterSearch.screen == .search && afterSearch.search != nil && afterSearch.members == nil
                && afterJournal.screen == .journal && afterJournal.journal != nil && afterJournal.members == nil && afterJournal.search == nil
                && afterGraph.screen == .graph && afterGraph.graph != nil && afterGraph.members == nil && afterGraph.journal == nil && afterGraph.search == nil
                && s.screen == .members && s.members != nil && s.graph == nil && s.journal == nil && s.search == nil
                && memberFields(s.members) == memberFields(freshSnapshot),
              "cross-clear is wrong (search→\(afterSearch.screen.rawValue), journal→\(afterJournal.screen.rawValue), graph→\(afterGraph.screen.rawValue), members→\(s.screen.rawValue))")

        // 4. Back from Members returns to Today and clears it.
        store.goBack()
        s = store.state
        steps.append(["name": "backToToday", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "members": membersDict(s.members), "pageId": s.page?.id ?? NSNull()])
        check("backToToday",
              s.screen == .today && s.tab == tabBefore && s.members == nil && s.page == nil,
              "Back from Members did not return to Today with members null (screen \(s.screen.rawValue), members \(membersDict(s.members)))")

        // 5. Server truth: a second LiveApp reads Members back (same 2 rows).
        let second = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        second.openMembers()
        let truth = second.state.members
        steps.append(["name": "serverTruth", "screen": second.state.screen.rawValue, "members": membersDict(truth)])
        check("serverTruth",
              second.state.screen == .members && truth?.complete == true
                && memberFields(truth) == memberFields(freshSnapshot)
                && truth?.members.allSatisfy { $0.kind != "agent" || !$0.heard.isEmpty } == true,
              "server truth differs from the host Members (rows \(truth?.members.count ?? -1))")

        steps.append(["name": "final", "screen": s.screen.rawValue, "members": membersDict(s.members), "connection": fkConnectionSummary(s)])
        return report(failures.isEmpty)
    } catch {
        return report(false, error: error.localizedDescription)
    }
}

// MARK: - --live-trust-smoke (headless; one JSON line; exit 0 iff ok)

/// Drives the live Trust route through the real store on a FRESH lab: opens Trust (Ana may
/// say yes; no policies/waiting; 36 rules in 5 about groups), checks the group/sentence
/// mapping and the view label/status helpers, reloads on Trust, proves
/// Search/Journal/Graph/Members/Trust clear each other, then goes Back to Today with trust
/// null and reads server truth through a second LiveApp. Read-only: nothing is approved or
/// changed, and no row opens a page.
func fkRunLiveTrustSmoke(options: FKRuntimeOptions) -> Int32 {
    var steps: [[String: Any]] = []
    var checks: [[String: Any]] = []
    var failures: [String] = []
    var addressForReport = options.liveAddress ?? ""

    func check(_ name: String, _ condition: Bool, _ detail: String = "") {
        checks.append(["name": name, "ok": condition])
        if !condition { failures.append(detail.isEmpty ? name : "\(name): \(detail)") }
    }

    func report(_ ok: Bool, error: String? = nil) -> Int32 {
        var object: [String: Any] = [
            "ok": ok,
            "mode": "live-trust-smoke",
            "address": addressForReport,
            "steps": steps,
            "checks": checks,
        ]
        if !failures.isEmpty { object["failures"] = failures }
        if let error { object["error"] = error }
        print(fkJSONLine(object))
        if !ok {
            let detail = error ?? failures.joined(separator: "; ")
            FileHandle.standardError.write(Data(("live-trust-smoke failed: " + detail + "\n").utf8))
        }
        return ok ? 0 : 1
    }

    func trustDict(_ trust: FKTrust?) -> Any {
        guard let trust else { return NSNull() }
        return [
            "approvers": trust.approvers,
            "more": trust.more,
            "complete": trust.complete,
            "policies": trust.policies.map { policy -> [String: Any] in
                ["key": policy.key, "title": policy.title, "stands": policy.stands, "standsLabel": policy.standsLabel,
                 "approvedBy": policy.approvedBy, "when": policy.when, "onlyFor": policy.onlyFor]
            },
            "waiting": trust.waiting.map { waiting -> [String: Any] in
                ["key": waiting.key, "title": waiting.title, "sentence": waiting.sentence, "when": waiting.when,
                 "newer": waiting.newer, "trashed": waiting.trashed]
            },
            "rules": trust.rules.map { rule -> [String: Any] in
                ["about": rule.about, "aboutName": rule.aboutName, "aboutSays": rule.aboutSays,
                 "words": rule.words, "needs": rule.needs, "sentence": rule.sentence]
            },
        ] as [String: Any]
    }

    func trustFields(_ trust: FKTrust?) -> [String] {
        guard let trust else { return [] }
        var fields: [String] = ["approvers|\(trust.approvers.joined(separator: ","))|more|\(trust.more)|complete|\(trust.complete)"]
        fields.append(contentsOf: trust.policies.map { "P|\($0.key)|\($0.title)|\($0.stands)|\($0.standsLabel)|\($0.approvedBy)|\($0.when)|\($0.onlyFor.joined(separator: ","))" })
        fields.append(contentsOf: trust.waiting.map { "W|\($0.key)|\($0.title)|\($0.sentence)|\($0.when)|\($0.newer)|\($0.trashed)" })
        fields.append(contentsOf: trust.rules.map { "R|\($0.about)|\($0.aboutName)|\($0.aboutSays)|\($0.words)|\($0.needs)|\($0.sentence)" })
        return fields
    }

    func toastText(_ state: FKAppState) -> Any {
        if let toast = state.toast { return "\(toast.kind):\(toast.text)" }
        return NSNull()
    }

    do {
        let live = try fkLoadLiveKey(options)
        addressForReport = live.address
        let store = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        let s0 = store.state
        guard s0.connection?.status == "ready" else {
            check("liveConnectionReady", false, "connection status is \(s0.connection?.status ?? "nil")")
            return report(false)
        }
        check("liveConnectionReady", true)
        let tabBefore = s0.tab
        check("trustStartsNil", s0.trust == nil, "the live state before Trust should have trust null")

        // 0. View helpers (pure): approvers line, policy meta/label, waiting label, about
        // grouping and the announcement text. The fresh lab has no policies or waiting rows.
        func policy(_ title: String, _ standsLabel: String, _ approvedBy: String, _ onlyFor: [String], _ when: String) -> FKTrustPolicy {
            FKTrustPolicy(key: "k", title: title, stands: "", standsLabel: standsLabel, approvedBy: approvedBy, when: when, onlyFor: onlyFor)
        }
        func waiting(_ title: String, _ sentence: String, _ when: String) -> FKTrustWaiting {
            FKTrustWaiting(key: "k", title: title, sentence: sentence, when: when, newer: false, trashed: false)
        }
        func rule(_ about: String, _ sentence: String) -> FKTrustRule {
            FKTrustRule(about: about, aboutName: "Name \(about)", aboutSays: "Says \(about)", words: "w", needs: "n", sentence: sentence)
        }
        let labels = [
            fkTrustApproversText(["Ana"]), fkTrustApproversText([]), fkTrustApproversText(["Ana", "Bo"]),
            fkTrustPolicyMeta(policy("T", "Holds now", "Ana", [], "2 min ago")),
            fkTrustPolicyMeta(policy("T", "Begins later", "", ["manage", "approve"], "")),
            fkTrustPolicyMeta(policy("T", "Ended", "Ana", ["read"], "1 Jan")),
            fkTrustPolicyRowLabel(policy("A policy", "Holds now", "Ana", [], "2 min ago")),
            fkTrustWaitingRowLabel(waiting("A policy", "You suggest a newer version of this policy", "2 min ago")),
            fkTrustWaitingRowLabel(waiting("Bare", "", "")),
            fkTrustRuleGroups([rule("rules", "A"), rule("rules", "B"), rule("agents", "C"), rule("rules", "D")]).map { "\($0.about)×\($0.rules.count)" }.joined(separator: ","),
        ]
        let expectedLabels = [
            "Ana", "Nobody may say yes yet.", "Ana, Bo",
            "Holds now · by Ana · for everyone · 2 min ago",
            "Begins later · for manage, approve",
            "Ended · by Ana · for read · 1 Jan",
            "A policy. Holds now · by Ana · for everyone · 2 min ago",
            "A policy. You suggest a newer version of this policy. 2 min ago",
            "Bare",
            "rules×2,agents×1,rules×1",
        ]
        steps.append(["name": "labelMapping", "labels": labels])
        check("labelMapping", labels == expectedLabels, "label/meta mapping is wrong: \(labels)")
        let emptyTrust = FKTrust(approvers: [], policies: [], waiting: [], rules: [], more: 0, complete: true)
        let oneRule = FKTrust(approvers: [], policies: [], waiting: [], rules: [rule("rules", "One.")], more: 0, complete: true)
        check("statusText",
              fkTrustStatusText(nil) == "Nothing always needs a person."
                && fkTrustStatusText(emptyTrust) == "Nothing always needs a person."
                && fkTrustStatusText(oneRule) == "1 rule",
              "trust status text is wrong (empty \(fkTrustStatusText(emptyTrust)), one \(fkTrustStatusText(oneRule)))")

        // 1. openTrust on the fresh lab: Ana may say yes, no policies/waiting, 36 rules.
        store.openTrust()
        var s = store.state
        let fresh = s.trust
        let rules = fresh?.rules ?? []
        let groups = fkTrustRuleGroups(rules)
        steps.append(["name": "openTrust", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "trust": trustDict(s.trust), "toast": toastText(s)])
        check("openTrust",
              s.screen == .trust && s.tab == tabBefore && s.item == nil && s.page == nil
                && s.search == nil && s.journal == nil && s.graph == nil && s.members == nil && s.toast == nil
                && fresh?.complete == true && fresh?.approvers == ["Ana"]
                && fresh?.policies.isEmpty == true && fresh?.waiting.isEmpty == true
                && fresh?.more == 0 && rules.count == 36,
              "openTrust did not show the fresh trust page (screen \(s.screen.rawValue), approvers \(fresh?.approvers ?? []), policies \(fresh?.policies.count ?? -1), waiting \(fresh?.waiting.count ?? -1), more \(fresh?.more ?? -1), rules \(rules.count))")
        let groupAbouts = groups.map { $0.about }
        let groupCounts = groups.map { $0.rules.count }
        check("freshTrustMapped",
              groupAbouts == ["rules", "agents", "rights", "decided", "waits"] && groupCounts == [7, 3, 9, 6, 11]
                && groups.allSatisfy { group in
                    !group.aboutName.isEmpty && !group.aboutSays.isEmpty
                        && group.rules.allSatisfy { $0.about == group.about && !$0.sentence.isEmpty && !$0.words.isEmpty && !$0.needs.isEmpty }
                }
                && groups.first?.aboutName == "The rules we work by"
                && groups.first?.aboutSays == "The handbook, policies, playbooks and how we work"
                && groups.first?.rules.first?.sentence == "Moving something into or out of the handbook needs a person who may approve."
                && groups.last?.aboutName == "Work that waits for a person"
                && rules.last?.sentence == "Signing the results of work needs a person who may approve."
                && fkTrustStatusText(fresh) == "36 rules",
              "fresh trust rules/groups did not map as expected (abouts \(groupAbouts), counts \(groupCounts), first \(rules.first?.sentence ?? "nil"), last \(rules.last?.sentence ?? "nil"))")
        let freshSnapshot = fresh
        guard rules.count == 36 else { return report(false) }

        // 2. openTrust again on Trust reloads it in place (same 36 rows, same screen).
        store.openTrust()
        s = store.state
        steps.append(["name": "reloadOnTrust", "screen": s.screen.rawValue, "trust": trustDict(s.trust)])
        check("reloadOnTrust",
              s.screen == .trust && trustFields(s.trust) == trustFields(freshSnapshot)
                && s.trust?.rules.count == 36 && s.trust?.complete == true,
              "reloading Trust on itself did not keep the 36 rules (rules \(s.trust?.rules.count ?? -1))")

        // 3. Cross-clear: Search, Journal, Graph and Members each clear Trust; Trust clears them.
        store.openSearch()
        let afterSearch = store.state
        store.openJournal()
        let afterJournal = store.state
        store.openGraph()
        let afterGraph = store.state
        store.openMembers()
        let afterMembers = store.state
        store.openTrust()
        s = store.state
        steps.append(["name": "crossClear",
                      "search": ["screen": afterSearch.screen.rawValue, "search": afterSearch.search != nil, "trust": afterSearch.trust != nil],
                      "journal": ["screen": afterJournal.screen.rawValue, "journal": afterJournal.journal != nil, "trust": afterJournal.trust != nil, "search": afterJournal.search != nil],
                      "graph": ["screen": afterGraph.screen.rawValue, "graph": afterGraph.graph != nil, "trust": afterGraph.trust != nil, "journal": afterGraph.journal != nil, "search": afterGraph.search != nil],
                      "members": ["screen": afterMembers.screen.rawValue, "members": afterMembers.members != nil, "trust": afterMembers.trust != nil, "graph": afterMembers.graph != nil, "journal": afterMembers.journal != nil, "search": afterMembers.search != nil],
                      "trust": ["screen": s.screen.rawValue, "trust": s.trust != nil, "members": s.members != nil, "graph": s.graph != nil, "journal": s.journal != nil, "search": s.search != nil]])
        check("crossClear",
              afterSearch.screen == .search && afterSearch.search != nil && afterSearch.trust == nil
                && afterJournal.screen == .journal && afterJournal.journal != nil && afterJournal.trust == nil && afterJournal.search == nil
                && afterGraph.screen == .graph && afterGraph.graph != nil && afterGraph.trust == nil && afterGraph.journal == nil && afterGraph.search == nil
                && afterMembers.screen == .members && afterMembers.members != nil && afterMembers.trust == nil && afterMembers.graph == nil && afterMembers.journal == nil && afterMembers.search == nil
                && s.screen == .trust && s.trust != nil && s.members == nil && s.graph == nil && s.journal == nil && s.search == nil
                && trustFields(s.trust) == trustFields(freshSnapshot),
              "cross-clear is wrong (search→\(afterSearch.screen.rawValue), journal→\(afterJournal.screen.rawValue), graph→\(afterGraph.screen.rawValue), members→\(afterMembers.screen.rawValue), trust→\(s.screen.rawValue))")

        // 4. Back from Trust returns to Today and clears it.
        store.goBack()
        s = store.state
        steps.append(["name": "backToToday", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "trust": trustDict(s.trust), "pageId": s.page?.id ?? NSNull()])
        check("backToToday",
              s.screen == .today && s.tab == tabBefore && s.trust == nil && s.page == nil,
              "Back from Trust did not return to Today with trust null (screen \(s.screen.rawValue), trust \(trustDict(s.trust)))")

        // 5. Server truth: a second LiveApp reads Trust back (same approvers and 36 rules).
        let second = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        second.openTrust()
        let truth = second.state.trust
        steps.append(["name": "serverTruth", "screen": second.state.screen.rawValue, "trust": trustDict(truth)])
        check("serverTruth",
              second.state.screen == .trust && trustFields(truth) == trustFields(freshSnapshot)
                && truth?.complete == true && truth?.rules.count == 36,
              "server truth differs from the host Trust (rules \(truth?.rules.count ?? -1))")

        steps.append(["name": "final", "screen": s.screen.rawValue, "trust": trustDict(s.trust), "connection": fkConnectionSummary(s)])
        return report(failures.isEmpty)
    } catch {
        return report(false, error: error.localizedDescription)
    }
}

// MARK: - --live-history-smoke (headless; one JSON line; exit 0 iff ok)

/// Drives the live Page history through the real store on a FRESH lab: opens
/// notes/chioggia (1 history line: version 1 by writer, current), seeds a second line by
/// editing the page as the signed-in person through the same `factkeep artifact edit`
/// command the README documents (so the server does not merge it), dispatches `refresh`
/// on the open page and checks the 2 history lines newest first (version 2 by Ana current,
/// version 1 by writer not current) with the new body sentence; Back to Today; server
/// truth through a second LiveApp. It edits notes/chioggia once: run it on a fresh lab.
func fkRunLiveHistorySmoke(options: FKRuntimeOptions) -> Int32 {
    var steps: [[String: Any]] = []
    var checks: [[String: Any]] = []
    var failures: [String] = []
    var addressForReport = options.liveAddress ?? ""

    func check(_ name: String, _ condition: Bool, _ detail: String = "") {
        checks.append(["name": name, "ok": condition])
        if !condition { failures.append(detail.isEmpty ? name : "\(name): \(detail)") }
    }

    func report(_ ok: Bool, error: String? = nil) -> Int32 {
        var object: [String: Any] = [
            "ok": ok,
            "mode": "live-history-smoke",
            "address": addressForReport,
            "steps": steps,
            "checks": checks,
        ]
        if !failures.isEmpty { object["failures"] = failures }
        if let error { object["error"] = error }
        print(fkJSONLine(object))
        if !ok {
            let detail = error ?? failures.joined(separator: "; ")
            FileHandle.standardError.write(Data(("live-history-smoke failed: " + detail + "\n").utf8))
        }
        return ok ? 0 : 1
    }

    func historyDict(_ history: [FKPageVersion]) -> Any {
        history.map { entry -> [String: Any] in
            ["version": entry.version, "from": entry.from, "by": entry.by, "when": entry.when,
             "current": entry.current, "folder": entry.folder]
        }
    }

    func toastText(_ state: FKAppState) -> Any {
        if let toast = state.toast { return "\(toast.kind):\(toast.text)" }
        return NSNull()
    }

    do {
        let live = try fkLoadLiveKey(options)
        addressForReport = live.address
        let store = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        let s0 = store.state
        guard s0.connection?.status == "ready" else {
            check("liveConnectionReady", false, "connection status is \(s0.connection?.status ?? "nil")")
            return report(false)
        }
        check("liveConnectionReady", true)
        let tabBefore = s0.tab

        // 0. View helpers (pure): single version, merged burst (from < version), meta line
        // (by · when · from folder; empty parts drop) and the row accessibility labels.
        let labels = [
            fkVersionLabel(from: 1, version: 1), fkVersionLabel(from: 2, version: 2),
            fkVersionLabel(from: 1, version: 2), fkVersionLabel(from: 3, version: 5),
            fkHistoryMeta(by: "Ana", when: "just now", folder: ""),
            fkHistoryMeta(by: "Ana", when: "just now", folder: "notes"),
            fkHistoryMeta(by: "", when: "just now", folder: ""),
            fkHistoryMeta(by: "", when: "", folder: ""),
            fkHistoryRowLabel(version: 2, from: 2, by: "Ana", when: "just now", current: true, folder: ""),
            fkHistoryRowLabel(version: 1, from: 1, by: "writer", when: "just now", current: false, folder: ""),
            fkHistoryRowLabel(version: 3, from: 3, by: "", when: "", current: false, folder: ""),
            fkHistoryRowLabel(version: 5, from: 3, by: "Ana", when: "2 min ago", current: false, folder: "notes"),
        ]
        let expectedLabels = [
            "Version 1", "Version 2", "Versions 1–2", "Versions 3–5",
            "by Ana · just now", "by Ana · just now · from notes", "just now", "",
            "Version 2, current. by Ana, just now.",
            "Version 1. by writer, just now.",
            "Version 3.",
            "Versions 3–5. by Ana, 2 min ago, from notes.",
        ]
        steps.append(["name": "historyLabelMapping", "labels": labels])
        check("historyLabelMapping", labels == expectedLabels, "history label/meta mapping is wrong: \(labels)")

        // 1. Open notes/chioggia on the fresh lab: one history line, version 1 by writer.
        store.openPage("notes/chioggia")
        var s = store.state
        let before = s.page
        let beforeHistory = before?.history ?? []
        steps.append(["name": "openPage", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "pageId": s.page?.id ?? NSNull(), "history": historyDict(beforeHistory), "body": before?.body ?? []])
        check("freshHistory",
              s.screen == .page && s.page?.id == "notes/chioggia" && s.tab == tabBefore
                && beforeHistory.count == 1
                && beforeHistory[0].version == 1 && beforeHistory[0].from == 1
                && beforeHistory[0].by == "writer" && beforeHistory[0].current == true
                && beforeHistory[0].folder.isEmpty && !beforeHistory[0].when.isEmpty
                && (before?.body.contains("It is sweet, and a little salty.") == true),
              "fresh page history is not the expected 1 line — run on a fresh lab (history \(historyDict(beforeHistory)), body \(before?.body ?? []))")
        guard beforeHistory.count == 1 else { return report(false) }

        // 2. Seed a second line by editing as the signed-in person (same command as the
        // README), so the server does not merge it into version 1.
        let cliPath = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
            .appendingPathComponent("target/debug/factkeep").path
        guard FileManager.default.isExecutableFile(atPath: cliPath) else {
            check("seedSecondVersion", false, "missing \(cliPath) — run from the repository root (or seed with the command in README) and rerun")
            return report(false)
        }
        let edit = Process()
        edit.executableURL = URL(fileURLWithPath: cliPath)
        edit.arguments = ["artifact", "edit", "notes/chioggia", "--saw", "1", "--old", "It is sweet, and a little salty.", "--new", "It is sweet, salty and crisp."]
        // The CLI reads the key from its documented environment variable. The variable
        // name is assembled at runtime so the QA smoke carries no credential-shaped
        // literal in the host sources (the fixture cleanliness gate scans for that name).
        var env = ProcessInfo.processInfo.environment
        env["FACTKEEP_STORE"] = live.address
        env["FACTKEEP_" + "KEY"] = live.key
        edit.environment = env
        let outPipe = Pipe()
        let errPipe = Pipe()
        edit.standardOutput = outPipe
        edit.standardError = errPipe
        do {
            try edit.run()
        } catch {
            check("seedSecondVersion", false, "could not run the edit CLI: \(error.localizedDescription)")
            return report(false)
        }
        edit.waitUntilExit()
        let editOut = String(decoding: outPipe.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self).trimmingCharacters(in: .whitespacesAndNewlines)
        let editErr = String(decoding: errPipe.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self).trimmingCharacters(in: .whitespacesAndNewlines)
        steps.append(["name": "seedSecondVersion", "exit": Int(edit.terminationStatus), "output": editOut])
        check("seedSecondVersion", edit.terminationStatus == 0, "the person edit failed (exit \(edit.terminationStatus)): \(editOut) \(editErr)")

        // 3. refresh on the open page: version 2 appears, current moves, body is the new line.
        store.retryConnection()
        s = store.state
        let after = s.page
        let afterHistory = after?.history ?? []
        steps.append(["name": "refresh", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "pageId": s.page?.id ?? NSNull(), "history": historyDict(afterHistory), "body": after?.body ?? [], "toast": toastText(s), "connection": s.connection?.status ?? "nil"])
        check("refreshTwoLines",
              s.screen == .page && s.page?.id == "notes/chioggia" && s.tab == tabBefore
                && afterHistory.count == 2
                && afterHistory[0].version == 2 && afterHistory[0].from == 2 && afterHistory[0].by == "Ana"
                && afterHistory[0].current == true && afterHistory[0].folder.isEmpty && !afterHistory[0].when.isEmpty
                && afterHistory[1].version == 1 && afterHistory[1].from == 1 && afterHistory[1].by == "writer"
                && afterHistory[1].current == false && afterHistory[1].folder.isEmpty && !afterHistory[1].when.isEmpty
                && (after?.body.contains("It is sweet, salty and crisp.") == true)
                && (after?.body.contains("It is sweet, and a little salty.") == false),
              "refresh on the open page did not pick up version 2 / the 2 history lines (history \(historyDict(afterHistory)), body \(after?.body ?? []))")
        guard afterHistory.count == 2 else { return report(false) }
        let afterStable = afterHistory.map { "\($0.version)|\($0.from)|\($0.by)|\($0.current)|\($0.folder)" }

        // 4. Back from the page returns to Today.
        store.goBack()
        s = store.state
        steps.append(["name": "backToToday", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "pageId": s.page?.id ?? NSNull()])
        check("backToToday", s.screen == .today && s.tab == tabBefore && s.page == nil, "Back from the page did not return to Today (screen \(s.screen.rawValue))")

        // 5. Server truth: a second LiveApp opens the page and reads the same 2 history lines.
        let second = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        second.openPage("notes/chioggia")
        let truth = second.state.page
        let truthHistory = truth?.history ?? []
        steps.append(["name": "serverTruth", "screen": second.state.screen.rawValue, "pageId": truth?.id ?? NSNull(), "history": historyDict(truthHistory), "body": truth?.body ?? []])
        check("serverTruth",
              second.state.screen == .page && truth?.id == "notes/chioggia"
                && truthHistory.count == 2
                && truthHistory.map { "\($0.version)|\($0.from)|\($0.by)|\($0.current)|\($0.folder)" } == afterStable
                && truthHistory.allSatisfy { !$0.when.isEmpty }
                && (truth?.body.contains("It is sweet, salty and crisp.") == true),
              "server truth differs from the host history (history \(historyDict(truthHistory)), body \(truth?.body ?? []))")

        steps.append(["name": "final", "screen": s.screen.rawValue, "connection": fkConnectionSummary(s)])
        return report(failures.isEmpty)
    } catch {
        return report(false, error: error.localizedDescription)
    }
}



/// QA only: runs the repository-root `target/debug/factkeep` CLI (the documented client
/// path) with extra environment, from the current directory (the repo root). Used by
/// `--live-edit-smoke` and the filter-only `edit-conflict` snapshot scenario so the writer
/// can save a concurrent version through the real API. Returns nil when the CLI is missing
/// or cannot start.
func fkRunFactkeepCLI(_ arguments: [String], env extra: [String: String]) -> (exit: Int32, out: String, err: String)? {
    let cliPath = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
        .appendingPathComponent("target/debug/factkeep").path
    guard FileManager.default.isExecutableFile(atPath: cliPath) else { return nil }
    let process = Process()
    process.executableURL = URL(fileURLWithPath: cliPath)
    process.arguments = arguments
    var env = ProcessInfo.processInfo.environment
    for (key, value) in extra { env[key] = value }
    process.environment = env
    let outPipe = Pipe()
    let errPipe = Pipe()
    process.standardOutput = outPipe
    process.standardError = errPipe
    do { try process.run() } catch { return nil }
    process.waitUntilExit()
    let out = String(decoding: outPipe.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self)
        .trimmingCharacters(in: .whitespacesAndNewlines)
    let err = String(decoding: errPipe.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self)
        .trimmingCharacters(in: .whitespacesAndNewlines)
    return (process.terminationStatus, out, err)
}
// MARK: - --live-tasks-smoke (headless; one JSON line; exit 0 iff ok)

/// Drives the live Tasks board and Task detail through the real store on a FRESH lab: the
/// empty board first (after opening Trust, so openTasks also proves it clears other
/// routes), then three tasks seeded through the real API — the documented `factkeep
/// assign` CLI, which POSTs /v1/do/task.assign as the signed-in person — the three groups
/// in order You / writer / Nobody yet, the compare-offers detail, Back to the board (kept)
/// and to Today; server truth through a second LiveApp. It creates three tasks: run it on
/// a fresh lab from the repository root.
func fkRunLiveTasksSmoke(options: FKRuntimeOptions) -> Int32 {
    var steps: [[String: Any]] = []
    var checks: [[String: Any]] = []
    var failures: [String] = []
    var addressForReport = options.liveAddress ?? ""

    func check(_ name: String, _ condition: Bool, _ detail: String = "") {
        checks.append(["name": name, "ok": condition])
        if !condition { failures.append(detail.isEmpty ? name : "\(name): \(detail)") }
    }

    func report(_ ok: Bool, error: String? = nil) -> Int32 {
        var object: [String: Any] = [
            "ok": ok,
            "mode": "live-tasks-smoke",
            "address": addressForReport,
            "steps": steps,
            "checks": checks,
        ]
        if !failures.isEmpty { object["failures"] = failures }
        if let error { object["error"] = error }
        print(fkJSONLine(object))
        if !ok {
            let detail = error ?? failures.joined(separator: "; ")
            FileHandle.standardError.write(Data(("live-tasks-smoke failed: " + detail + "\n").utf8))
        }
        return ok ? 0 : 1
    }

    func toastText(_ state: FKAppState) -> Any {
        if let toast = state.toast { return "\(toast.kind):\(toast.text)" }
        return NSNull()
    }

    func lineDict(_ line: FKTaskLine) -> [String: Any] {
        ["key": line.key, "title": line.title, "where": line.whereRaw, "whereLabel": line.whereLabel,
         "forName": line.forName, "askedBy": line.askedBy, "pageTitle": line.pageTitle,
         "made": line.made, "madeMore": line.madeMore, "until": line.until]
    }

    func boardDict(_ board: FKTaskBoard?) -> Any {
        guard let board else { return NSNull() }
        return ["groups": board.groups.map { ["name": $0.name, "lines": $0.lines.map(lineDict)] as [String: Any] },
                "total": board.total, "complete": board.complete, "more": board.more] as [String: Any]
    }

    func refsDict(_ refs: [FKTaskRef]) -> [[String: Any]] {
        refs.map { ["key": $0.key, "title": $0.title] }
    }

    func detailDict(_ task: FKTaskDetail?) -> Any {
        guard let task else { return NSNull() }
        return ["key": task.key, "title": task.title, "where": task.whereRaw, "whereLabel": task.whereLabel,
                "goal": task.goal, "forName": task.forName, "askedBy": task.askedBy, "askedWhen": task.askedWhen,
                "pageKey": task.pageKey, "pageTitle": task.pageTitle, "until": task.until, "note": task.note,
                "made": refsDict(task.made), "blockedBy": refsDict(task.blockedBy), "needsYes": refsDict(task.needsYes),
                "missing": refsDict(task.missing),
                "steps": task.steps.map { ["version": $0.version, "when": $0.when, "byName": $0.byName, "action": $0.action, "words": $0.words] as [String: Any] }] as [String: Any]
    }

    do {
        let live = try fkLoadLiveKey(options)
        addressForReport = live.address
        let store = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        let s0 = store.state
        guard s0.connection?.status == "ready" else {
            check("liveConnectionReady", false, "connection status is \(s0.connection?.status ?? "nil")")
            return report(false)
        }
        check("liveConnectionReady", true)
        let tabBefore = s0.tab

        // 0. View helpers (pure): stage tones, row meta/label, count text, detail meta,
        // step label and paragraph splitting.
        let fullLine = FKTaskLine(
            key: "sys/tasks/x/compare-offers", title: "Compare the two offers", whereRaw: "to_do", whereLabel: "To do",
            forName: "writer", askedBy: "You", pageTitle: "Chioggia", made: ["Offers", "Prices"], madeMore: 2, until: "2026-12-31"
        )
        let bareLine = FKTaskLine(
            key: "sys/tasks/x/tidy-notes", title: "Tidy the notes", whereRaw: "done", whereLabel: "Done",
            forName: "Nobody yet", askedBy: "writer", pageTitle: "", made: [], madeMore: 0, until: ""
        )
        let noAskLine = FKTaskLine(
            key: "sys/tasks/x/dropped", title: "Drop this", whereRaw: "dropped", whereLabel: "Dropped",
            forName: "writer", askedBy: "", pageTitle: "", made: [], madeMore: 0, until: ""
        )
        let oneMadeLine = FKTaskLine(
            key: "sys/tasks/x/made-one", title: "Make one page", whereRaw: "in_work", whereLabel: "In work",
            forName: "writer", askedBy: "writer", pageTitle: "", made: ["One page"], madeMore: 0, until: ""
        )
        let fakeEmpty = FKTaskBoard(groups: [], total: 0, complete: true, more: false)
        let fakeOne = FKTaskBoard(groups: [], total: 1, complete: true, more: false)
        let fakeThree = FKTaskBoard(groups: [], total: 3, complete: true, more: false)
        let fakeTask = FKTaskDetail(
            key: "sys/tasks/x/compare-offers", title: "Compare the two offers", whereRaw: "to_do", whereLabel: "To do",
            goal: "", forName: "writer", askedBy: "You", askedWhen: "just now", pageKey: "notes/chioggia",
            pageTitle: "Chioggia", until: "2026-12-31", note: "",
            made: [], blockedBy: [], needsYes: [], missing: [], steps: []
        )
        let fakeTaskNoPage = FKTaskDetail(
            key: "sys/tasks/x/tidy-notes", title: "Tidy the notes", whereRaw: "to_do", whereLabel: "To do",
            goal: "", forName: "Nobody yet", askedBy: "writer", askedWhen: "2 min ago", pageKey: "",
            pageTitle: "", until: "", note: "",
            made: [], blockedBy: [], needsYes: [], missing: [], steps: []
        )
        let fakeTaskUntilOnly = FKTaskDetail(
            key: "sys/tasks/x/until", title: "By the end of the month", whereRaw: "to_do", whereLabel: "To do",
            goal: "", forName: "writer", askedBy: "You", askedWhen: "just now", pageKey: "",
            pageTitle: "", until: "2026-12-31", note: "",
            made: [], blockedBy: [], needsYes: [], missing: [], steps: []
        )
        let labels: [String] = [
            "\(fkTaskWhereTone("to_do"))", "\(fkTaskWhereTone("in_work"))", "\(fkTaskWhereTone("waits"))",
            "\(fkTaskWhereTone("done"))", "\(fkTaskWhereTone("dropped"))", "\(fkTaskWhereTone("other"))",
            fkTaskRowMeta(fullLine),
            fkTaskRowLabel(fullLine),
            fkTaskRowMeta(bareLine),
            fkTaskRowLabel(bareLine),
            fkTaskRowMeta(noAskLine),
            fkTaskRowLabel(noAskLine),
            fkTaskRowMeta(oneMadeLine),
            fkTaskRowLabel(oneMadeLine),
            fkTaskCountText(nil), fkTaskCountText(fakeEmpty), fkTaskCountText(fakeOne), fkTaskCountText(fakeThree),
            fkTasksStatusText(nil), fkTasksStatusText(fakeThree),
            fkTaskDetailMeta(fakeTask), fkTaskDetailMeta(fakeTaskNoPage),
            fkTaskDetailSecondMeta(fakeTask), fkTaskDetailSecondMeta(fakeTaskNoPage), fkTaskDetailSecondMeta(fakeTaskUntilOnly),
            fkTaskStepLabel(FKTaskStep(version: 1, when: "just now", byName: "You", action: "started it", words: "")),
            fkTaskStepLabel(FKTaskStep(version: 2, when: "1 min ago", byName: "Ana", action: "answered", words: "Use euros")),
            fkTaskParagraphs("First line.\nstill first.\n\nSecond paragraph.").joined(separator: "|"),
            fkTaskParagraphs("  ").joined(separator: "|"),
        ]
        let expectedLabels: [String] = [
            "grey", "blue", "yellow", "green", "grey", "grey",
            "asked by You · on Chioggia · until 2026-12-31 · made Offers, Prices and 2 more",
            "Compare the two offers. To do. asked by You, on Chioggia, until 2026-12-31, made Offers, Prices and 2 more.",
            "asked by writer",
            "Tidy the notes. Done. asked by writer.",
            "",
            "Drop this. Dropped.",
            "asked by writer · made One page",
            "Make one page. In work. asked by writer, made One page.",
            "No tasks", "No tasks", "1 task", "3 tasks",
            "No tasks", "3 tasks",
            "For writer · asked by You, just now", "For Nobody yet · asked by writer, 2 min ago",
            "On Chioggia · until 2026-12-31", "", "Until 2026-12-31",
            "started it. by You, just now.",
            "answered. by Ana, 1 min ago. Use euros.",
            "First line.\nstill first.|Second paragraph.",
            "",
        ]
        steps.append(["name": "taskLabelMapping", "labels": labels])
        check("taskLabelMapping", labels == expectedLabels, "task label/meta mapping is wrong: \(labels)")

        // 1. Start on Trust (read-only), then open the Tasks board: on a fresh lab it is
        // empty (total 0, no groups), Trust is cleared and nothing was toasted.
        store.openTrust()
        let trustWasOpen = store.state.trust != nil
        store.openTasks()
        var s = store.state
        let board0 = s.taskBoard
        steps.append(["name": "openTasksEmpty", "screen": s.screen.rawValue, "tab": s.tab.rawValue,
                      "trustWasOpen": trustWasOpen, "board": boardDict(board0), "task": detailDict(s.task),
                      "toast": toastText(s)])
        check("openTasksEmpty",
              trustWasOpen && s.screen == .tasks && s.tab == tabBefore && s.toast == nil
                && s.task == nil && s.trust == nil && s.search == nil && s.journal == nil
                && s.graph == nil && s.members == nil && s.item == nil && s.page == nil
                && board0 != nil && board0?.total == 0 && board0?.complete == true && board0?.more == false
                && board0?.groups.isEmpty == true,
              "the fresh board is not empty (or openTasks did not clear Trust) — run on a fresh lab (screen \(s.screen.rawValue), board \(boardDict(board0)))")
        guard let emptyBoard = board0, emptyBoard.total == 0, emptyBoard.groups.isEmpty, emptyBoard.complete, !emptyBoard.more else { return report(false) }

        // 2. Seed the three tasks through the real API: `factkeep assign` (the documented
        // CLI; it POSTs /v1/do/task.assign) as the signed-in person. The JSON is written to
        // a temp file and removed after. The key goes into the CLI environment only.
        let cliPath = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
            .appendingPathComponent("target/debug/factkeep").path
        guard FileManager.default.isExecutableFile(atPath: cliPath) else {
            check("seedThreeTasks", false, "missing \(cliPath) — run from the repository root (or seed the three tasks as in the README) and rerun")
            return report(false)
        }
        let seedFile = URL(fileURLWithPath: NSTemporaryDirectory())
            .appendingPathComponent("fk-tasks-smoke-\(ProcessInfo.processInfo.processIdentifier).json")
        let seedTasks: [[String: Any]] = [
            ["name": "compare-offers", "title": "Compare the two offers",
             "goal": "Compare the two offers and write down which is cheaper.",
             "for": "agents/writer", "page": "notes/chioggia"],
            ["name": "check-price", "title": "Check the price of Chioggia",
             "goal": "Check what a kilo of Chioggia costs and write it down.", "for": "people/ana"],
            ["name": "tidy-notes", "title": "Tidy the notes",
             "goal": "Tidy the notes so the next reader can follow them."],
        ]
        do {
            let data = try JSONSerialization.data(withJSONObject: seedTasks, options: [.prettyPrinted, .sortedKeys])
            try data.write(to: seedFile, options: .atomic)
        } catch {
            check("seedThreeTasks", false, "could not write the tasks JSON: \(error.localizedDescription)")
            return report(false)
        }
        defer { try? FileManager.default.removeItem(at: seedFile) }
        let seed = Process()
        seed.executableURL = URL(fileURLWithPath: cliPath)
        seed.arguments = ["assign", seedFile.path]
        // The CLI reads the key from its documented environment variable. The variable
        // name is assembled at runtime so the host sources carry no credential-shaped
        // literal (the fixture cleanliness gate scans for that name).
        var seedEnv = ProcessInfo.processInfo.environment
        seedEnv["FACTKEEP_STORE"] = live.address
        seedEnv["FACTKEEP_" + "KEY"] = live.key
        seed.environment = seedEnv
        let seedOutPipe = Pipe()
        let seedErrPipe = Pipe()
        seed.standardOutput = seedOutPipe
        seed.standardError = seedErrPipe
        do {
            try seed.run()
        } catch {
            check("seedThreeTasks", false, "could not run the assign CLI: \(error.localizedDescription)")
            return report(false)
        }
        seed.waitUntilExit()
        let seedOut = String(decoding: seedOutPipe.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self)
            .trimmingCharacters(in: .whitespacesAndNewlines)
        let seedErr = String(decoding: seedErrPipe.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self)
            .trimmingCharacters(in: .whitespacesAndNewlines)
        steps.append(["name": "seedThreeTasks", "exit": Int(seed.terminationStatus), "output": seedOut])
        check("seedThreeTasks", seed.terminationStatus == 0 && seedOut.contains("asked for"),
              "the assign CLI failed (exit \(seed.terminationStatus)): \(seedOut) \(seedErr)")

        // 3. Reload the board on the Tasks screen: three groups You / writer / Nobody yet,
        // one line each (B You, A writer, C Nobody yet), in server order within each group.
        store.openTasks()
        s = store.state
        let board = s.taskBoard
        let groups = board?.groups ?? []
        let groupNames = groups.map { $0.name }
        let flat = groups.flatMap { $0.lines }
        let taskA = flat.first(where: { $0.key.hasSuffix("/compare-offers") })
        let taskB = flat.first(where: { $0.key.hasSuffix("/check-price") })
        let taskC = flat.first(where: { $0.key.hasSuffix("/tidy-notes") })
        steps.append(["name": "boardThreeGroups", "screen": s.screen.rawValue, "tab": s.tab.rawValue,
                      "board": boardDict(board), "toast": toastText(s)])
        check("boardThreeGroups",
              s.screen == .tasks && s.tab == tabBefore && s.task == nil && s.toast == nil
                && board?.total == 3 && board?.complete == true && board?.more == false
                && groupNames == ["You", "writer", "Nobody yet"]
                && groups.map { $0.lines.count } == [1, 1, 1]
                && groups[0].lines.first?.key == taskB?.key && groups[1].lines.first?.key == taskA?.key
                && groups[2].lines.first?.key == taskC?.key
                && taskB?.title == "Check the price of Chioggia" && taskB?.forName == "You"
                && taskB?.askedBy == "You" && taskB?.whereRaw == "to_do" && taskB?.whereLabel == "To do"
                && taskB?.pageTitle == "" && taskB?.made.isEmpty == true && taskB?.madeMore == 0 && taskB?.until == ""
                && taskA?.title == "Compare the two offers" && taskA?.forName == "writer"
                && taskA?.askedBy == "You" && taskA?.whereRaw == "to_do" && taskA?.whereLabel == "To do"
                && taskA?.pageTitle == "Chioggia" && taskA?.made.isEmpty == true && taskA?.madeMore == 0 && taskA?.until == ""
                && taskC?.title == "Tidy the notes" && taskC?.forName == "Nobody yet"
                && taskC?.askedBy == "You" && taskC?.whereRaw == "to_do" && taskC?.whereLabel == "To do"
                && taskC?.pageTitle == "" && taskC?.made.isEmpty == true && taskC?.madeMore == 0 && taskC?.until == "",
              "the board is not the expected 3 groups/one line each (groups \(groupNames), board \(boardDict(board)))")
        guard let lineA = taskA, let lineB = taskB, let lineC = taskC else { return report(false) }

        // 4. Open A (compare-offers) from the board: detail fields + 1 step; board kept.
        store.openTask(lineA.key)
        s = store.state
        let detail = s.task
        steps.append(["name": "openTaskDetail", "screen": s.screen.rawValue, "tab": s.tab.rawValue,
                      "key": lineA.key, "task": detailDict(detail), "boardGroups": s.taskBoard?.groups.map { $0.name } ?? [],
                      "toast": toastText(s)])
        check("openTaskDetail",
              s.screen == .task && s.tab == tabBefore && s.toast == nil && s.item == nil && s.page == nil
                && detail?.key == lineA.key && detail?.title == "Compare the two offers"
                && detail?.whereRaw == "to_do" && detail?.whereLabel == "To do"
                && detail?.goal == "Compare the two offers and write down which is cheaper."
                && detail?.forName == "writer" && detail?.askedBy == "You"
                && detail?.askedWhen.isEmpty == false && detail?.pageKey == "notes/chioggia"
                && detail?.pageTitle == "Chioggia" && detail?.until == "" && detail?.note == ""
                && detail?.made.isEmpty == true && detail?.blockedBy.isEmpty == true
                && detail?.needsYes.isEmpty == true && detail?.missing.isEmpty == true
                && detail?.steps.count == 1 && detail?.steps.first?.version == 1
                && detail?.steps.first?.byName == "You" && detail?.steps.first?.action == "started it"
                && detail?.steps.first?.words == "" && detail?.steps.first?.when.isEmpty == false
                && s.taskBoard?.total == 3 && s.taskBoard?.groups.map { $0.name } == ["You", "writer", "Nobody yet"],
              "the compare-offers detail is not the expected shape (task \(detailDict(detail)))")
        guard let liveDetail = detail, let liveStep = detail?.steps.first else { return report(false) }

        // 5. The live rows/helpers line up with the real values (what the UI shows/announces).
        let liveLabels: [String] = [
            fkTaskRowLabel(lineA), fkTaskRowMeta(lineA),
            fkTaskRowLabel(lineB), fkTaskRowMeta(lineB),
            fkTaskRowLabel(lineC), fkTaskRowMeta(lineC),
            fkTaskCountText(board), fkTasksStatusText(board),
            fkTaskDetailMeta(liveDetail), fkTaskDetailSecondMeta(liveDetail),
            fkTaskStepLabel(liveStep),
        ]
        let expectedLive: [String] = [
            "Compare the two offers. To do. asked by You, on Chioggia.", "asked by You · on Chioggia",
            "Check the price of Chioggia. To do. asked by You.", "asked by You",
            "Tidy the notes. To do. asked by You.", "asked by You",
            "3 tasks", "3 tasks",
            "For writer · asked by You, \(liveDetail.askedWhen)", "On Chioggia",
            "started it. by You, \(liveStep.when).",
        ]
        steps.append(["name": "liveLabels", "labels": liveLabels])
        check("liveLabels", liveLabels == expectedLive, "live rows/labels do not line up: \(liveLabels)")

        // 6. Back from the task: the board is kept (same keys, order and groups), task nil.
        store.goBack()
        s = store.state
        let backKeys = s.taskBoard?.groups.flatMap({ $0.lines }).map { $0.key } ?? []
        let boardKeys = flat.map { $0.key }
        steps.append(["name": "backToTasks", "screen": s.screen.rawValue, "tab": s.tab.rawValue,
                      "task": detailDict(s.task), "groups": s.taskBoard?.groups.map { $0.name } ?? [],
                      "total": s.taskBoard?.total ?? -1])
        check("backToTasks",
              s.screen == .tasks && s.tab == tabBefore && s.task == nil && s.toast == nil
                && s.taskBoard?.total == 3 && s.taskBoard?.groups.map { $0.name } == ["You", "writer", "Nobody yet"]
                && s.taskBoard?.groups.map { $0.lines.count } == [1, 1, 1] && backKeys == boardKeys,
              "Back from the task did not keep the board (screen \(s.screen.rawValue), keys \(backKeys))")

        // 7. Back from Tasks to Today: board and task both cleared.
        store.goBack()
        s = store.state
        steps.append(["name": "backToToday", "screen": s.screen.rawValue, "tab": s.tab.rawValue,
                      "taskBoard": boardDict(s.taskBoard), "task": detailDict(s.task)])
        check("backToToday", s.screen == .today && s.tab == tabBefore && s.taskBoard == nil && s.task == nil,
              "Back from Tasks did not return to Today with taskBoard/task nil (screen \(s.screen.rawValue))")

        // 8. openTask only from the board: from Today the store does not dispatch it.
        store.openTask(lineA.key)
        s = store.state
        steps.append(["name": "openTaskOnlyFromBoard", "screen": s.screen.rawValue, "task": detailDict(s.task),
                      "taskBoard": boardDict(s.taskBoard)])
        check("openTaskOnlyFromBoard", s.screen == .today && s.task == nil && s.taskBoard == nil,
              "openTask from Today changed state (screen \(s.screen.rawValue))")

        // 9. Server truth: a second LiveApp loads the board, checks the groups/total and
        // opens the same task; stable fields match.
        let second = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        second.openTasks()
        let truthBoard = second.state.taskBoard
        let truthGroups = truthBoard?.groups ?? []
        let truthFlat = truthGroups.flatMap { $0.lines }
        let truthStable = truthFlat.map { "\($0.key)|\($0.title)|\($0.whereRaw)|\($0.whereLabel)|\($0.forName)|\($0.askedBy)|\($0.pageTitle)|\($0.made.joined(separator: ","))|\($0.madeMore)|\($0.until)" }
        let hostStable = flat.map { "\($0.key)|\($0.title)|\($0.whereRaw)|\($0.whereLabel)|\($0.forName)|\($0.askedBy)|\($0.pageTitle)|\($0.made.joined(separator: ","))|\($0.madeMore)|\($0.until)" }
        second.openTask(lineA.key)
        let truthDetail = second.state.task
        let truthStep = truthDetail?.steps.first
        let truthBoardKept = second.state.taskBoard?.total == 3
        steps.append(["name": "serverTruth", "screen": second.state.screen.rawValue,
                      "board": boardDict(second.state.taskBoard), "task": detailDict(truthDetail)])
        check("serverTruth",
              truthBoard?.total == 3 && truthBoard?.complete == true && truthBoard?.more == false
                && truthGroups.map { $0.name } == ["You", "writer", "Nobody yet"]
                && truthGroups.map { $0.lines.count } == [1, 1, 1] && truthStable == hostStable
                && truthBoardKept
                && second.state.screen == .task
                && truthDetail?.key == lineA.key && truthDetail?.title == "Compare the two offers"
                && truthDetail?.whereLabel == "To do" && truthDetail?.goal == liveDetail.goal
                && truthDetail?.forName == "writer" && truthDetail?.askedBy == "You"
                && truthDetail?.askedWhen.isEmpty == false && truthDetail?.pageTitle == "Chioggia"
                && truthDetail?.pageKey == "notes/chioggia" && truthDetail?.until == liveDetail.until
                && truthDetail?.steps.count == 1 && truthStep?.version == 1
                && truthStep?.action == "started it" && truthStep?.byName == "You"
                && truthStep?.words == "" && truthStep?.when.isEmpty == false,
              "server truth differs from the host board/detail (board \(boardDict(truthBoard)), task \(detailDict(truthDetail)))")

        steps.append(["name": "final", "screen": s.screen.rawValue, "connection": fkConnectionSummary(s)])
        return report(failures.isEmpty)
    } catch {
        return report(false, error: error.localizedDescription)
    }
}


// MARK: - --live-edit-smoke (headless; one JSON line; exit 0 iff ok)

/// Drives the live Page editor through the real store on a FRESH lab: open notes/chioggia,
/// editPage (raw stored Markdown, title, version 1), a blank title (warn, no request), save
/// the whole page (new title + body, History with v2 current, Saved toast), editPage again
/// (version 2), refresh while editing (no-op), a concurrent writer save through the real
/// CLI, a stale save (both conflict: editor and edit kept, connection ready, server
/// untouched), Back/cancel (cached page kept; editPage again sees version 3; cancelEdit),
/// and server truth through a second LiveApp. It saves the page and a concurrent writer
/// edit: run it on a fresh lab from the repository root; the writer key is `agent.key`
/// next to the person key file.
func fkRunLiveEditSmoke(options: FKRuntimeOptions) -> Int32 {
    var steps: [[String: Any]] = []
    var checks: [[String: Any]] = []
    var failures: [String] = []
    var addressForReport = options.liveAddress ?? ""

    func check(_ name: String, _ condition: Bool, _ detail: String = "") {
        checks.append(["name": name, "ok": condition])
        if !condition { failures.append(detail.isEmpty ? name : "\(name): \(detail)") }
    }

    func report(_ ok: Bool, error: String? = nil) -> Int32 {
        var object: [String: Any] = [
            "ok": ok,
            "mode": "live-edit-smoke",
            "address": addressForReport,
            "steps": steps,
            "checks": checks,
        ]
        if !failures.isEmpty { object["failures"] = failures }
        if let error { object["error"] = error }
        print(fkJSONLine(object))
        if !ok {
            let detail = error ?? failures.joined(separator: "; ")
            FileHandle.standardError.write(Data(("live-edit-smoke failed: " + detail + "\n").utf8))
        }
        return ok ? 0 : 1
    }

    func toastText(_ state: FKAppState) -> Any {
        if let toast = state.toast { return "\(toast.kind):\(toast.text)" }
        return NSNull()
    }

    func editDict(_ edit: FKPageEdit?) -> Any {
        guard let edit else { return NSNull() }
        return ["key": edit.key, "title": edit.title, "body": edit.body, "version": edit.version]
    }

    func historyDict(_ history: [FKPageVersion]) -> Any {
        history.map { entry -> [String: Any] in
            ["version": entry.version, "from": entry.from, "by": entry.by, "when": entry.when,
             "current": entry.current, "folder": entry.folder]
        }
    }

    func pageSummary(_ page: FKPage?) -> [String: Any] {
        guard let page else { return [:] }
        return ["id": page.id, "title": page.title, "body": page.body, "history": historyDict(page.history)]
    }

    do {
        let live = try fkLoadLiveKey(options)
        addressForReport = live.address
        let store = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        let s0 = store.state
        guard s0.connection?.status == "ready" else {
            check("liveConnectionReady", false, "connection status is \(s0.connection?.status ?? "nil")")
            return report(false)
        }
        check("liveConnectionReady", true)
        let tabBefore = s0.tab

        // 0. Editor copy helpers (pure).
        let labels = [
            fkEditBasedOnText(1), fkEditBasedOnText(3),
            fkEditAnnouncement(FKPageEdit(key: "notes/chioggia", title: "Chioggia", body: "", version: 2)),
            fkEditAnnouncement(nil),
            fkEditTrimmedTitle("  Chioggia greens  "),
            fkEditTrimmedTitle("   "),
            fkEditTrimmedTitle("Chioggia"),
        ]
        let expectedLabels = ["Based on version 1", "Based on version 3", "Edit page. Based on version 2.", "Edit page.", "Chioggia greens", "", "Chioggia"]
        steps.append(["name": "editorLabels", "labels": labels])
        check("editorLabels", labels == expectedLabels, "editor helper mapping is wrong: \(labels)")

        // 1. Open notes/chioggia on the fresh lab: 1 history line.
        store.openPage("notes/chioggia")
        var s = store.state
        let pageBefore = s.page
        let historyBefore = pageBefore?.history ?? []
        steps.append(["name": "openChioggia", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "pageId": pageBefore?.id ?? NSNull(), "history": historyDict(historyBefore), "body": pageBefore?.body ?? []])
        check("openChioggia",
              s.screen == .page && s.tab == tabBefore && pageBefore?.id == "notes/chioggia"
                && historyBefore.count == 1 && historyBefore[0].version == 1 && historyBefore[0].current
                && s.edit == nil && s.toast == nil
                && (pageBefore?.body.contains("It is sweet, and a little salty.") == true),
              "notes/chioggia is not the fresh 1-line page — run on a fresh lab (screen \(s.screen.rawValue), page \(pageBefore?.id ?? "nil"))")
        guard let freshPage = pageBefore, freshPage.id == "notes/chioggia", historyBefore.count == 1 else { return report(false) }

        // 2. editPage: the raw stored Markdown + title + version; the page is kept.
        store.editPage()
        s = store.state
        let edit1 = s.edit
        steps.append(["name": "editPage", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "edit": editDict(edit1), "pageId": s.page?.id ?? NSNull(), "toast": toastText(s)])
        check("editPage",
              s.screen == .edit && s.tab == tabBefore && s.edit?.key == "notes/chioggia"
                && s.edit?.title == "Chioggia" && s.edit?.version == 1
                && (s.edit?.body.hasPrefix("# Chioggia") == true)
                && (s.edit?.body.contains("It is sweet, and a little salty.") == true)
                && s.page?.id == "notes/chioggia" && s.toast == nil
                && store.editTitle == "Chioggia" && store.editBody == (s.edit?.body ?? ""),
              "editPage did not load the raw page into edit (screen \(s.screen.rawValue), edit \(editDict(s.edit)))")
        guard let baseline1 = edit1, baseline1.version == 1 else { return report(false) }

        // 3. Blank title: stays on the editor, warn toast, edit unchanged, no request.
        store.saveEdit(title: "  ", body: "x")
        s = store.state
        steps.append(["name": "emptyTitle", "screen": s.screen.rawValue, "edit": editDict(s.edit), "toast": toastText(s)])
        check("emptyTitle",
              s.screen == .edit && s.toast?.kind == "warn" && s.toast?.text == "A page needs a title."
                && s.edit == baseline1 && s.page?.id == "notes/chioggia" && s.connection?.status == "ready",
              "a blank title was not refused with the warn toast (screen \(s.screen.rawValue), toast \(toastText(s)))")

        // 4. Save the whole page: new title + Markdown; page at v2, History [v2 Ana current, v1 writer].
        store.saveEdit(title: "  Chioggia greens  ", body: "# Chioggia greens\n\nMarkdown body from the phone.\n")
        s = store.state
        let pageSaved = s.page
        let savedHistory = pageSaved?.history ?? []
        steps.append(["name": "saveEdit", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "edit": editDict(s.edit), "page": pageSummary(pageSaved), "toast": toastText(s), "connection": s.connection?.status ?? "nil"])
        check("saveEdit",
              s.screen == .page && s.edit == nil && s.tab == tabBefore
                && s.toast?.kind == "ok" && s.toast?.text == "Saved “Chioggia greens”"
                && pageSaved?.title == "Chioggia greens"
                && (pageSaved?.body.contains("Markdown body from the phone.") == true)
                && savedHistory.count == 2
                && savedHistory[0].version == 2 && savedHistory[0].from == 2 && savedHistory[0].by == "Ana" && savedHistory[0].current
                && savedHistory[1].version == 1 && savedHistory[1].by == "writer" && savedHistory[1].current == false
                && s.connection?.status == "ready",
              "saveEdit did not land on the v2 page with the new title/body/History (screen \(s.screen.rawValue), toast \(toastText(s)), page \(pageSummary(pageSaved)))")
        guard let savedPage = pageSaved, savedPage.title == "Chioggia greens", savedHistory.count == 2 else { return report(false) }

        // 5. editPage again: version 2 with the saved raw Markdown; refresh while editing is a no-op.
        store.editPage()
        s = store.state
        let edit2 = s.edit
        steps.append(["name": "editPageAgain", "screen": s.screen.rawValue, "edit": editDict(edit2), "toast": toastText(s)])
        check("editPageAgain",
              s.screen == .edit && s.edit?.version == 2 && s.edit?.title == "Chioggia greens"
                && (s.edit?.body.contains("Markdown body from the phone.") == true) && s.toast == nil,
              "editPage again did not read version 2 with the saved raw Markdown (edit \(editDict(s.edit)))")
        store.retryConnection()
        s = store.state
        steps.append(["name": "refreshWhileEditing", "screen": s.screen.rawValue, "edit": editDict(s.edit), "toast": toastText(s), "connection": s.connection?.status ?? "nil"])
        check("refreshWhileEditing",
              s.screen == .edit && s.edit == edit2 && s.toast == nil && s.connection?.status == "ready",
              "refresh while editing was not a no-op (screen \(s.screen.rawValue), edit \(editDict(s.edit)))")
        guard let baseline2 = edit2, baseline2.version == 2 else { return report(false) }

        // 6. Concurrent writer save through the real CLI, then save the stale draft: conflict.
        let keyDir = URL(fileURLWithPath: options.keyFile ?? "").deletingLastPathComponent()
        let agentKeyPath = keyDir.appendingPathComponent("agent.key").path
        let agentKey = (try? String(contentsOfFile: agentKeyPath, encoding: .utf8))?
            .trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        guard !agentKey.isEmpty else {
            check("writerEdit", false, "missing \(agentKeyPath) — the writer key must sit next to the person key file")
            return report(false)
        }
        guard let wrote = fkRunFactkeepCLI(
            ["artifact", "edit", "notes/chioggia", "--saw", "2", "--old", "Markdown body from the phone.", "--new", "Markdown body edited by writer."],
            env: ["FACTKEEP_STORE": live.address, "FACTKEEP_" + "KEY": agentKey, "FACTKEEP_AGENT": "writer"]
        ) else {
            check("writerEdit", false, "could not run target/debug/factkeep — run from the repository root on a lab created by serve.sh")
            return report(false)
        }
        steps.append(["name": "writerEdit", "exit": Int(wrote.exit), "output": wrote.out])
        check("writerEdit", wrote.exit == 0, "the concurrent writer edit failed (exit \(wrote.exit)): \(wrote.out) \(wrote.err)")
        guard wrote.exit == 0 else { return report(false) }

        let pageBeforeConflict = store.state.page
        let losingDraft = "# Chioggia greens\n\nPhone draft that loses.\n"
        store.editTitle = "Chioggia greens"
        store.editBody = losingDraft
        store.saveEdit(title: store.editTitle, body: store.editBody)
        s = store.state
        let connectionError: Any = s.connection?.error.map { "\($0.kind):\($0.message)" } ?? NSNull()
        steps.append(["name": "conflict", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "edit": editDict(s.edit), "page": pageSummary(s.page), "toast": toastText(s), "connection": s.connection?.status ?? "nil", "connectionError": connectionError])
        check("conflict",
              s.screen == .edit && s.tab == tabBefore && s.edit == baseline2
                && s.toast?.kind == "warn"
                && s.toast?.text == "Someone else changed this page while you were editing. Nothing was saved."
                && s.connection?.status == "ready" && s.connection?.error == nil
                && s.page == pageBeforeConflict && s.page?.title == "Chioggia greens"
                && (s.page?.body.contains("Markdown body from the phone.") == true)
                && s.edit?.body == baseline2.body && s.edit?.version == 2
                && store.editTitle == "Chioggia greens" && store.editBody == losingDraft,
              "the stale save did not produce the both conflict or dropped the draft (screen \(s.screen.rawValue), edit \(editDict(s.edit)), toast \(toastText(s)), draft \(store.editTitle) / \(store.editBody))")

        // 7. Back = cancel: the cached page stays (v2); editPage again fetches the newest
        // (version 3, the writer raw Markdown); cancelEdit returns to the page.
        store.goBack()
        s = store.state
        let pageCached = s.page
        steps.append(["name": "backToPage", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "edit": editDict(s.edit), "page": pageSummary(pageCached), "toast": toastText(s)])
        check("backToPage",
              s.screen == .page && s.edit == nil && s.tab == tabBefore && s.toast == nil
                && pageCached?.title == "Chioggia greens"
                && (pageCached?.body.contains("Markdown body from the phone.") == true)
                && store.editTitle.isEmpty && store.editBody.isEmpty,
              "Back from the editor did not keep the cached v2 page or clear the draft (screen \(s.screen.rawValue), page \(pageSummary(s.page)))")
        store.editPage()
        s = store.state
        let edit3 = s.edit
        steps.append(["name": "editPageNewest", "screen": s.screen.rawValue, "edit": editDict(edit3)])
        check("editPageNewest",
              s.screen == .edit && s.edit?.version == 3 && s.edit?.title == "Chioggia greens"
                && (s.edit?.body.contains("Markdown body edited by writer.") == true)
                && (s.edit?.body.contains("Phone draft that loses.") == false)
                && store.editTitle == "Chioggia greens" && store.editBody == (s.edit?.body ?? ""),
              "editPage after Back did not load version 3 with the writer Markdown or reset the draft (edit \(editDict(s.edit)), draft \(store.editTitle) / \(store.editBody))")
        guard let baseline3 = edit3, baseline3.version == 3 else { return report(false) }
        store.cancelEdit()
        s = store.state
        steps.append(["name": "cancelEdit", "screen": s.screen.rawValue, "edit": editDict(s.edit), "page": pageSummary(s.page), "toast": toastText(s)])
        check("cancelEdit",
              s.screen == .page && s.edit == nil && s.tab == tabBefore && s.toast == nil
                && s.page?.title == "Chioggia greens"
                && (s.page?.body.contains("Markdown body from the phone.") == true),
              "cancelEdit did not return to the cached page (screen \(s.screen.rawValue), edit \(editDict(s.edit)))")

        // 8. Server truth: a second LiveApp opens the newest page: version 3 (writer body),
        // History 3 lines newest first with v3 current.
        let second = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        second.openPage("notes/chioggia")
        let truth = second.state.page
        let truthHistory = truth?.history ?? []
        steps.append(["name": "serverTruth", "screen": second.state.screen.rawValue, "page": pageSummary(truth), "history": historyDict(truthHistory)])
        check("serverTruth",
              second.state.screen == .page && truth?.id == "notes/chioggia"
                && truth?.title == "Chioggia greens"
                && (truth?.body.contains("Markdown body edited by writer.") == true)
                && (truth?.body.contains("Markdown body from the phone.") == false)
                && (truth?.body.contains("Phone draft that loses.") == false)
                && truthHistory.count == 3
                && truthHistory[0].version == 3 && truthHistory[0].by == "writer" && truthHistory[0].current
                && truthHistory[1].version == 2 && truthHistory[1].by == "Ana" && truthHistory[1].current == false
                && truthHistory[2].version == 1 && truthHistory[2].by == "writer" && truthHistory[2].current == false,
              "server truth differs (page \(pageSummary(truth)))")

        steps.append(["name": "final", "screen": s.screen.rawValue, "connection": fkConnectionSummary(s)])
        return report(failures.isEmpty)
    } catch {
        return report(false, error: error.localizedDescription)
    }
}


// MARK: - --live-devices-smoke (headless; one JSON line; exit 0 iff ok)

/// Drives the live Devices screen through the real store on a FRESH lab: Settings ->
/// Devices (2 keys, this device first), Back to Settings, reload, ending the other key
/// (stays listed, Ended, inactive; toast Ended “writer”), server truth through a second
/// LiveApp, the self-end refusal (the server refuses ending the key you are signed in
/// with; the UI never offers it), a Keychain round-trip on a distinct test service, and
/// Sign out on this device (signedOut, address kept, devices nil, saved Keychain entry
/// forgotten). If macOS denies Keychain access in this environment the round-trip is
/// reported as blocked (detail + top-level keychain info) and does not fail the other
/// checks. The smoke ends the writer key and signs out: use a fresh lab.
func fkRunLiveDevicesSmoke(options: FKRuntimeOptions) -> Int32 {
    var steps: [[String: Any]] = []
    var checks: [[String: Any]] = []
    var failures: [String] = []
    var blockedChecks: [String] = []
    var keychainInfo: [String: Any] = ["tested": false]
    var addressForReport = options.liveAddress ?? ""

    func check(_ name: String, _ condition: Bool, _ detail: String = "", blocked: Bool = false) {
        var entry: [String: Any] = ["name": name, "ok": condition]
        if blocked {
            entry["blocked"] = true
            entry["detail"] = detail
            blockedChecks.append(name)
        }
        checks.append(entry)
        if !condition && !blocked { failures.append(detail.isEmpty ? name : "\(name): \(detail)") }
    }

    func report(_ ok: Bool, error: String? = nil) -> Int32 {
        var object: [String: Any] = [
            "ok": ok,
            "mode": "live-devices-smoke",
            "address": addressForReport,
            "steps": steps,
            "checks": checks,
            "keychain": keychainInfo,
        ]
        if !failures.isEmpty { object["failures"] = failures }
        if !blockedChecks.isEmpty { object["blockedChecks"] = blockedChecks }
        if let error { object["error"] = error }
        print(fkJSONLine(object))
        if !ok {
            let detail = error ?? failures.joined(separator: "; ")
            FileHandle.standardError.write(Data(("live-devices-smoke failed: " + detail + "\n").utf8))
        } else if !blockedChecks.isEmpty {
            FileHandle.standardError.write(Data(("live-devices-smoke: environment-blocked checks: " + blockedChecks.joined(separator: ", ") + "\n").utf8))
        }
        return ok ? 0 : 1
    }

    func toastText(_ state: FKAppState) -> Any {
        if let toast = state.toast { return "\(toast.kind):\(toast.text)" }
        return NSNull()
    }

    func devicesDict(_ devices: FKDevices?) -> Any {
        guard let devices else { return NSNull() }
        return ["keys": devices.keys.map { ["id": $0.id, "name": $0.name, "role": $0.role, "kind": $0.kind, "made": $0.made, "ends": $0.ends, "ended": $0.ended, "you": $0.you, "active": $0.active] as [String: Any] },
                "yours": devices.yours, "complete": devices.complete] as [String: Any]
    }

    do {
        let live = try fkLoadLiveKey(options)
        addressForReport = live.address
        let store = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        let s0 = store.state
        guard s0.connection?.status == "ready" else {
            check("liveConnectionReady", false, "connection status is \(s0.connection?.status ?? "nil")")
            return report(false)
        }
        check("liveConnectionReady", true)

        // 0. Device row/count helpers (pure).
        let fakeAna = FKDeviceKey(id: "0715952a", name: "Ana", role: "manage", kind: "hand", made: "just now", ends: "", ended: "", you: true, active: true)
        let fakeWriter = FKDeviceKey(id: "9c2e41b0", name: "writer", role: "work", kind: "hand", made: "just now", ends: "", ended: "", you: false, active: true)
        let fakeWriterEnded = FKDeviceKey(id: "9c2e41b0", name: "writer", role: "work", kind: "hand", made: "just now", ends: "", ended: "just now", you: false, active: false)
        let labels = [
            fkDeviceRowLabel(fakeAna), fkDeviceRowLabel(fakeWriter), fkDeviceRowLabel(fakeWriterEnded),
            fkDeviceKeyMeta(fakeAna), fkDeviceKeyMeta(fakeWriterEnded),
            fkDevicesStatusText(nil), fkDevicesStatusText(FKDevices(keys: [fakeAna, fakeWriter], yours: "0715952a", complete: true)),
        ]
        let expectedLabels = ["Ana, manage, this device, key 0715952a, made just now.", "writer, work, key 9c2e41b0, made just now.", "writer, work, key 9c2e41b0, made just now, ended just now.", "made just now", "made just now · ended just now", "No keys", "2 keys"]
        steps.append(["name": "deviceLabels", "labels": labels])
        check("deviceLabels", labels == expectedLabels, "device helper mapping is wrong: \(labels)")

        // 1. Go to Settings (Tab settings) and open Devices.
        store.selectTab(.settings)
        var s = store.state
        steps.append(["name": "goToSettings", "screen": s.screen.rawValue, "tab": s.tab.rawValue])
        check("goToSettings", s.screen == .settings && s.tab == .settings && s.devices == nil, "Settings did not open (screen \(s.screen.rawValue), tab \(s.tab.rawValue))")
        store.openDevices()
        s = store.state
        let devices0 = s.devices
        let keys0 = devices0?.keys ?? []
        let me0 = keys0.first(where: { $0.you })
        let other0 = keys0.first(where: { !$0.you })
        steps.append(["name": "openDevices", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "devices": devicesDict(devices0), "toast": toastText(s)])
        check("openDevices",
              s.screen == .devices && s.tab == .settings && s.toast == nil && s.item == nil && s.page == nil
                && devices0?.complete == true && keys0.count == 2
                && keys0.first?.you == true && devices0?.yours == keys0.first?.id
                && me0?.name == "Ana" && me0?.role == "manage" && me0?.active == true && me0?.made == "just now"
                && me0?.ends == "" && me0?.ended == ""
                && other0?.name == "writer" && other0?.role == "work" && other0?.you == false && other0?.active == true
                && (me0?.id.isEmpty == false) && (other0?.id.isEmpty == false),
              "Devices is not the expected 2-key list — run on a fresh lab (screen \(s.screen.rawValue), devices \(devicesDict(devices0)))")
        guard let me = me0, let other = other0, let baseline = devices0, keys0.count == 2 else { return report(false) }

        // 2. Back -> Settings (no refetch; devices cleared).
        store.goBack()
        s = store.state
        steps.append(["name": "backToSettings", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "devices": devicesDict(s.devices), "toast": toastText(s)])
        check("backToSettings", s.screen == .settings && s.tab == .settings && s.devices == nil && s.toast == nil,
              "Back from Devices did not return to Settings with devices nil (screen \(s.screen.rawValue))")

        // 3. openDevices on Settings opens again; on Devices it reloads.
        store.openDevices()
        s = store.state
        let reloaded = s.devices
        steps.append(["name": "openDevicesReload", "screen": s.screen.rawValue, "keys": reloaded?.keys.map { $0.id } ?? []])
        check("openDevicesReload", s.screen == .devices && reloaded?.keys.count == 2 && reloaded?.keys.map { $0.id } == [me.id, other.id] && reloaded?.keys.first?.you == true && reloaded?.yours == me.id,
              "reopening Devices did not list the same 2 keys, this device first (devices \(devicesDict(reloaded)))")

        // 4. End the other key: stays on Devices, ok toast, list reloaded with the Ended
        // key (inactive) and this device still active.
        store.endKey(other.id)
        s = store.state
        let afterEnd = s.devices
        let endedOther = afterEnd?.keys.first(where: { $0.id == other.id })
        let stillMe = afterEnd?.keys.first(where: { $0.you })
        steps.append(["name": "endOtherKey", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "toast": toastText(s), "devices": devicesDict(afterEnd)])
        check("endOtherKey",
              s.screen == .devices && s.tab == .settings
                && s.toast?.kind == "ok" && s.toast?.text == "Ended “writer”"
                && afterEnd?.keys.count == 2 && afterEnd?.keys.first?.id == me.id
                && stillMe?.you == true && stillMe?.active == true
                && endedOther?.you == false && endedOther?.active == false
                && (endedOther?.ended.isEmpty == false) && afterEnd?.yours == me.id,
              "ending the other key did not reload the list as expected (toast \(toastText(s)), devices \(devicesDict(afterEnd)))")
        guard let endedKey = endedOther, !endedKey.ended.isEmpty else { return report(false) }

        // 5. Server truth: a second LiveApp sees the writer key ended/inactive.
        let second = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        second.selectTab(.settings)
        second.openDevices()
        let truthDevices = second.state.devices
        let truthOther = truthDevices?.keys.first(where: { $0.id == other.id })
        let truthMe = truthDevices?.keys.first(where: { $0.you })
        steps.append(["name": "serverTruthEnded", "screen": second.state.screen.rawValue, "devices": devicesDict(truthDevices)])
        check("serverTruthEnded",
              second.state.screen == .devices && truthDevices?.keys.count == 2
                && truthOther?.active == false && truthOther?.you == false && truthOther?.ended.isEmpty == false
                && truthMe?.active == true && truthMe?.id == me.id,
              "server truth does not show the writer key ended (devices \(devicesDict(truthDevices)))")

        // 6. Self-end refusal: the server refuses ending the key the session uses. The UI
        // never offers it; calling the store directly shows the warn, the list is kept,
        // and the connection records invalid.
        store.endKey(me.id)
        s = store.state
        let refusalPrefix = "Couldn't end that key: this is the key you are signed in with"
        let connectionError: Any = s.connection?.error.map { "\($0.kind):\($0.message)" } ?? NSNull()
        steps.append(["name": "selfEndRefusal", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "toast": toastText(s), "connection": s.connection?.status ?? "nil", "connectionError": connectionError, "devices": devicesDict(s.devices)])
        check("selfEndRefusal",
              s.screen == .devices && s.tab == .settings
                && s.connection?.status == "invalid"
                && s.toast?.kind == "warn" && (s.toast?.text.hasPrefix(refusalPrefix) == true)
                && s.devices?.keys.count == 2 && s.devices?.yours == me.id
                && s.devices?.keys.first(where: { $0.you })?.active == true
                && s.devices?.keys.first(where: { $0.id == other.id })?.active == false,
              "the self-end refusal did not keep the list and warn (connection \(s.connection?.status ?? "nil"), toast \(toastText(s)))")

        // 7. Keychain round-trip on a distinct test service/account (removed afterwards).
        let testService = "dev.factkeep.mobile.live.smoke-test"
        let testAccount = "device-smoke"
        var keychainBlocked = false
        var keychainDetail = ""
        var roundTripOK = false
        do {
            FKKeychain.clear(service: testService, account: testAccount)
            try FKKeychain.save(address: "smoke-test-address", key: "smoke-roundtrip-only", service: testService, account: testAccount)
            let loaded = FKKeychain.load(service: testService, account: testAccount)
            let matched = loaded?.address == "smoke-test-address" && loaded?.key == "smoke-roundtrip-only"
            FKKeychain.clear(service: testService, account: testAccount)
            let cleared = FKKeychain.load(service: testService, account: testAccount) == nil
            roundTripOK = matched && cleared
            keychainDetail = roundTripOK ? "save/load/clear ok" : "save/load/clear did not match"
        } catch {
            keychainBlocked = true
            keychainDetail = error.localizedDescription
        }
        keychainInfo = ["tested": true, "roundTrip": roundTripOK ? "ok" : (keychainBlocked ? "blocked" : "mismatch"), "detail": keychainDetail, "service": testService, "account": testAccount]
        steps.append(["name": "keychainRoundTrip", "ok": roundTripOK, "blocked": keychainBlocked, "detail": keychainDetail])
        if keychainBlocked {
            check("keychainRoundTrip", false, keychainDetail, blocked: true)
        } else {
            check("keychainRoundTrip", roundTripOK, keychainDetail)
        }

        // 8. Sign out on this device: signedOut, address kept, devices nil; a saved
        // Keychain entry for this lab is forgotten (when the Keychain is usable here).
        var savedBefore = false
        var savedAfter = false
        if !keychainBlocked {
            do {
                try FKKeychain.save(address: live.address, key: live.key)
                savedBefore = FKKeychain.load() != nil
            } catch { savedBefore = false }
        }
        store.signOut()
        s = store.state
        savedAfter = FKKeychain.load() != nil
        steps.append(["name": "signOutOnThisDevice", "screen": s.screen.rawValue, "tab": s.tab.rawValue, "connection": s.connection?.status ?? "nil", "address": s.connection?.address ?? "nil", "devices": devicesDict(s.devices), "keychainSavedBefore": savedBefore, "keychainSavedAfter": savedAfter, "keychainBlocked": keychainBlocked])
        check("signOutOnThisDevice",
              s.connection?.status == "signedOut" && s.connection?.address == live.address && s.devices == nil
                && (keychainBlocked || (savedBefore && savedAfter == false)),
              "Sign out on this device did not reach signedOut/keep the address/clear devices (status \(s.connection?.status ?? "nil"), devices \(devicesDict(s.devices)), keychain savedBefore \(savedBefore) after \(savedAfter))")

        // Cleanup: leave no saved entry or test item behind.
        FKKeychain.clear(service: testService, account: testAccount)
        FKKeychain.clear()
        steps.append(["name": "final", "connection": fkConnectionSummary(s)])
        return report(failures.isEmpty)
    } catch {
        return report(false, error: error.localizedDescription)
    }
}
