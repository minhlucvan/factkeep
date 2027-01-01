import Foundation
import SwiftUI
import AppKit

// Round 20 — headless live proof for UiTree mode (fresh lab): the FFI listener + worker
// refreshAsync, tree action routing (tab / openDevices / requestEndKey + cancel / back /
// refresh) and the tree error state after a failed async refresh. Read-only except the
// cancel-only end-key dialog; with --kill-server-pid PID the disposable lab is stopped to
// prove the refreshAsync error path (state + tree banner arrive through the listener).
// Exits 0 iff every check passed.

@MainActor
func fkRunUiTreeSmoke(options: FKRuntimeOptions) -> Int32 {
    var checks: [[String: Any]] = []
    var failures: [String] = []
    var steps: [[String: Any]] = []

    func check(_ name: String, _ condition: Bool, _ detail: String = "") {
        checks.append(["name": name, "ok": condition])
        if !condition { failures.append(detail.isEmpty ? name : "\(name): \(detail)") }
    }

    func step(_ name: String, _ extra: [String: Any] = [:]) {
        var entry: [String: Any] = ["name": name]
        for (k, v) in extra { entry[k] = v }
        steps.append(entry)
    }

    do {
        let live = try fkLoadLiveKey(options)
        let store = try AppStore(liveAddress: live.address, key: live.key, autoDismissToasts: false)
        store.enableUiTree()

        // 1. Initial tree: Today with the five tool pills and the waiting section.
        check("treeEnabled", store.uiTreeEnabled)
        check("initialTreeToday", store.uiTree?.screen == "today" && !(store.uiTree?.body ?? []).isEmpty, "screen \(store.uiTree?.screen ?? "nil")")
        let tools = store.uiTree?.tools ?? []
        let toolLabels = tools.map { $0.label ?? "" }
        check("todayTools", toolLabels == ["Search", "Journal", "Graph", "Members", "Trust"], "tools \(toolLabels)")
        let waitSection = (store.uiTree?.body ?? []).first(where: { $0.kind == "section" && $0.id == "today.waiting" })
        check("todayWaitingSection", waitSection != nil && (waitSection?.count ?? -1) == 1, "count \(waitSection?.count ?? -1)")
        let revision0 = store.uiRevision
        step("initial", ["screen": store.state.screen.rawValue, "treeScreen": store.uiTree?.screen ?? "nil", "tools": tools.count, "revision": Int(revision0)])

        // 2. tab action → Settings (legacy screen; the core still answers with its tree).
        store.handleUiAction(UiAction(id: "tab", params: ["tab": .string("settings")]))
        check("tabAction", store.state.screen == .settings, "screen \(store.state.screen.rawValue)")
        check("treeSettings", store.uiTree?.screen == "settings", "tree screen \(store.uiTree?.screen ?? "nil")")

        // 3. openDevices action → Devices tree with key rows + End action.
        store.handleUiAction(UiAction(id: "openDevices"))
        check("openDevicesAction", store.state.screen == .devices, "screen \(store.state.screen.rawValue)")
        let devTree = store.uiTree
        check("devicesTree", devTree?.screen == "devices", "tree screen \(devTree?.screen ?? "nil")")
        let devSections: [UiNode] = devTree?.body ?? []
        let devCards: [UiNode] = devSections.flatMap { $0.body ?? [] }
        let devNodes: [UiNode] = devCards.flatMap { $0.body ?? [] }
        let keyRows: [UiNode] = devNodes.filter { $0.kind == "row" && $0.rowKind == "key" }
        let activeKey = keyRows.first(where: { ($0.enabled ?? true) && $0.trailing?.kind == "button" })
        check("devicesKeyRows", !keyRows.isEmpty && activeKey != nil, "rows \(keyRows.count)")
        check("devicesTabbar", devTree?.tabbar?.selected == "settings", "tabbar \(devTree?.tabbar?.selected ?? "nil")")
        step("devices", ["keys": keyRows.count, "active": activeKey?.title ?? "nil", "revision": Int(store.uiRevision)])

        // 4. requestEndKey action → the existing native confirm dialog; Cancel closes it and
        //    changes nothing (the dialog itself stays shell-native for P2a).
        if let endAction = activeKey?.trailing?.button?.action {
            store.handleUiAction(endAction)
            var opened = false
            if case .endKey(_, let name)? = store.dialog { opened = (name == activeKey?.title) } else { opened = false }
            check("requestEndKeyOpensDialog", opened, "dialog \(String(describing: store.dialog))")
            store.handleUiAction(UiAction(id: "cancelDialog"))
            check("cancelDialogCloses", store.dialog == nil)
        } else {
            check("requestEndKeyOpensDialog", false, "no End action in tree")
        }

        // 5. back action → Settings; tree tab action → Today.
        store.handleUiAction(UiAction(id: "back"))
        check("backAction", store.state.screen == .settings, "screen \(store.state.screen.rawValue)")
        store.handleUiAction(UiAction(id: "tab", params: ["tab": .string("today")]))
        check("tabToday", store.state.screen == .today && store.uiTree?.screen == "today", "screen \(store.state.screen.rawValue) tree \(store.uiTree?.screen ?? "nil")")

        // 6. Worker refresh: the tree refresh action calls refreshAsync (not sync refresh);
        //    the core wakes the FFI listener; the store pulls stateJson + uiJson on main.
        let before = store.uiRevision
        let lastSyncBefore = store.state.connection?.lastSync ?? ""
        store.handleUiAction(UiAction(id: "refresh"))
        let deadline = Date().addingTimeInterval(12)
        while Date() < deadline && store.uiRevision <= before {
            RunLoop.main.run(until: Date().addingTimeInterval(0.05))
        }
        let after = store.uiRevision
        check("refreshAsyncListener", after > before, "revision \(before) -> \(after)")
        check("refreshStateReady", store.state.connection?.status == "ready", "status \(store.state.connection?.status ?? "nil")")
        check("refreshTreeStillToday", store.uiTree?.screen == "today" && !(store.uiTree?.body ?? []).isEmpty, "tree \(store.uiTree?.screen ?? "nil")")
        step("refresh", ["revisionBefore": Int(before), "revisionAfter": Int(after), "lastSyncBefore": lastSyncBefore, "lastSyncAfter": store.state.connection?.lastSync ?? ""])

        // 7. Async refresh error through the worker + listener: stop the disposable lab, then
        //    refresh again; the state connection turns non-ready and the tree carries a banner.
        if let pid = options.killServerPID {
            kill(pid, SIGTERM)
            RunLoop.main.run(until: Date().addingTimeInterval(1.0))
            let beforeErr = store.uiRevision
            store.handleUiAction(UiAction(id: "refresh"))
            let deadline2 = Date().addingTimeInterval(15)
            while Date() < deadline2 {
                if store.state.connection?.status != "ready" && store.uiTree?.banner != nil { break }
                RunLoop.main.run(until: Date().addingTimeInterval(0.1))
            }
            let banner = store.uiTree?.banner
            check("refreshErrorState", store.state.connection?.status != "ready", "status \(store.state.connection?.status ?? "nil")")
            check("refreshErrorTree", store.uiTree?.screen == "today" && banner != nil && !(store.uiTree?.body ?? []).isEmpty, "banner \(String(describing: banner))")
            step("refreshError", ["status": store.state.connection?.status ?? "nil", "bannerKind": banner?.kind ?? "nil", "bannerText": banner?.text ?? "nil", "revisionBefore": Int(beforeErr), "revisionAfter": Int(store.uiRevision)])
        } else {
            step("refreshError", ["skipped": "no --kill-server-pid"])
        }

        // The listener is dropped on deinit; clear it explicitly before the handles free.
        appHandleListenerClear(store)
        let ok = failures.isEmpty
        print(fkJSONLine(["ok": ok, "mode": "ui-tree-smoke", "revision": Int(store.uiRevision), "checks": checks, "failures": failures, "steps": steps]))
        if !ok {
            FileHandle.standardError.write(Data(("ui-tree-smoke failed: " + failures.joined(separator: "; ") + "\n").utf8))
        }
        return ok ? 0 : 1
    } catch {
        print(fkJSONLine(["ok": false, "mode": "ui-tree-smoke", "error": error.localizedDescription]))
        FileHandle.standardError.write(Data(("ui-tree-smoke failed: " + error.localizedDescription + "\n").utf8))
        return 1
    }
}

/// A no-op placeholder kept so the smoke leaves cleanup to deinit (the store clears its
/// listener when it goes away). Exists to make the intent explicit in the smoke flow.
@MainActor
private func appHandleListenerClear(_ store: AppStore) {
    _ = store
}
