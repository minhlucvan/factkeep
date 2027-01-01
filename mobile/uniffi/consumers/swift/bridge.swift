import Foundation

// Round-20 bridge smoke (architecture phase 2a, additive): generated UiListener,
// uiJson(contextJson:), revision(), setListener(listener:) and refreshAsync().
// Runs against the fixture AppHandle + the static archive; needs no server.

final class BridgeListener: UiListener, @unchecked Sendable {
    private let lock = NSLock()
    private var seen: [UInt64] = []
    private var uiInCallback = 0
    private var stateInCallback = 0
    weak var app: AppHandle?

    func onUiChanged(revision: UInt64) {
        // Re-entrant reads inside the callback must not deadlock: no lock is held
        // while the listener runs.
        if let ui = try? app?.uiJson(contextJson: "{}") {
            uiInCallback += ui.contains("\"schema\":1") ? 1 : 0
        }
        if let state = try? app?.stateJson() {
            stateInCallback += state.contains("\"screen\":") ? 1 : 0
        }
        lock.lock()
        seen.append(revision)
        lock.unlock()
    }

    func revisions() -> [UInt64] {
        lock.lock()
        defer { lock.unlock() }
        return seen
    }

    func callbackReads() -> (Int, Int) {
        lock.lock()
        defer { lock.unlock() }
        return (uiInCallback, stateInCallback)
    }
}

@main
struct BridgeSmoke {
    static func main() throws {
        let fixture = try String(contentsOfFile: CommandLine.arguments[1], encoding: .utf8)
        let handle = try AppHandle(fixtureJson: fixture)
        precondition(handle.revision() == 0, "the revision starts at 0")

        // Fixture Today: the golden-shaped tree; default contexts are {}, empty, whitespace.
        let today = try handle.uiJson(contextJson: "{}")
        precondition(today.contains("\"schema\":1") && today.contains("\"screen\":\"today\"") && today.contains("\"today.greeting\""), "fixture Today tree")
        let emptyContext = try handle.uiJson(contextJson: "")
        precondition(emptyContext == today, "empty context is the default context")
        precondition(today.contains("Good morning, Me") && today.contains("Waiting for you"), "fixture Today content")
        precondition(!today.contains("fk_") && !today.contains("Bearer"), "no key in the tree")
        print("PASS fixture uiJson({}) -> schema=1 today tree (\(today.utf8.count) bytes)")

        // Dispatch + revision + listener (the listener reads uiJson/stateJson inside the callback).
        let listener = BridgeListener()
        listener.app = handle
        handle.setListener(listener: listener)
        _ = try handle.dispatch(eventJson: "{\"type\":\"tab\",\"tab\":\"settings\"}")
        precondition(handle.revision() == 1, "dispatch bumps the revision")
        precondition(listener.revisions() == [1], "listener called with the new revision: \(listener.revisions())")
        let (uiReads, stateReads) = listener.callbackReads()
        precondition(uiReads == 1 && stateReads == 1, "re-entrant reads inside the callback: \(uiReads), \(stateReads)")
        print("PASS dispatch -> revision=1 listener=[1] re-entrant ui/state reads=\(uiReads)/\(stateReads)")

        // Settings tree + connect/busy contexts.
        let settings = try handle.uiJson(contextJson: "{}")
        precondition(settings.contains("\"screen\":\"settings\"") && settings.contains("Demo workspace") && settings.contains("Live server"), "fixture Settings tree")
        let connect = try handle.uiJson(contextJson: "{\"connect\":{\"address\":\"https://factkeep.example\",\"keyPresent\":true,\"savedKey\":true}}")
        precondition(connect.contains("\"id\":\"connectAddress\"") && connect.contains("\"id\":\"connectKey\"") && connect.contains("\"value\":\"\"") && connect.contains("\"submitConnect\""), "connect form tree")
        precondition(!connect.contains("fk_"), "no key in the connect tree")
        let busy = try handle.uiJson(contextJson: "{\"busy\":true}")
        precondition(busy.contains("\"enabled\":false"), "busy context disables rows")
        print("PASS contexts -> settings tree, connect form (empty secure value), busy rows disabled")

        // Legacy sentinel for any screen without a phase-1 presenter.
        _ = try handle.dispatch(eventJson: "{\"type\":\"tab\",\"tab\":\"inbox\"}")
        let legacy = try handle.uiJson(contextJson: "{}")
        precondition(legacy == "{\"schema\":1,\"screen\":\"inbox\",\"renderer\":\"legacy\"}", "legacy sentinel: \(legacy)")
        precondition(handle.revision() == 2 && listener.revisions() == [1, 2], "second dispatch -> revision 2 + notification")
        print("PASS legacy sentinel -> \(legacy) revision=2")

        // Clearing the listener stops calls; the revision still moves.
        handle.setListener(listener: nil)
        _ = try handle.dispatch(eventJson: "{\"type\":\"tab\",\"tab\":\"settings\"}")
        precondition(handle.revision() == 3 && listener.revisions() == [1, 2], "cleared listener stops calls; revision still moves")
        print("PASS setListener(nil) -> listener stopped; revision=3")

        // Fixture refreshAsync is a no-op (uniform API with LiveApp).
        handle.refreshAsync()
        precondition(handle.revision() == 3, "fixture refreshAsync is a no-op")
        print("PASS refreshAsync() on AppHandle -> no-op")

        // Invalid context JSON is a typed error and changes nothing.
        do {
            _ = try handle.uiJson(contextJson: "not json")
            precondition(false, "a bad context must throw")
        } catch let error as FkError {
            if case .InvalidInput(let detail) = error {
                precondition(detail.contains("context is not valid"), "bad context message: \(detail)")
                print("PASS bad context -> FkError.InvalidInput(\(detail.prefix(40))...)")
            } else {
                precondition(false, "expected InvalidInput, got \(error)")
            }
        }
        print("SWIFT BRIDGE SMOKE: ALL CHECKS PASSED")
    }
}
