// Swift consumer for the LIVE UniFFI facade (LiveApp over mobile/live's LiveCore).
//
// This is a plain macOS executable: it imports the generated Swift bindings,
// links the Rust library, and drives the real server-backed core against the
// seeded lab server started by scripts/prove-live.sh. It is a host-only proof:
// no iOS/Android build, no SwiftUI.
//
// Usage: swift-live <refuse|approve> <address> <person-key-file>
//
//   refuse   load the workspace, open the first waiting item, refuse it with
//            a reason, and check the state and typed errors. The script then
//            edits the handbook as an agent so a new version waits.
//   approve  load the new waiting version, open it and approve it, checking
//            that nothing waits afterwards.
import Foundation

struct SmokeFailure: Error, CustomStringConvertible {
    let description: String
}

func require(_ condition: Bool, _ message: String, _ detail: @autoclosure () -> String = "") throws {
    if !condition {
        throw SmokeFailure(description: message + (detail().isEmpty ? "" : ": \(detail())"))
    }
}

func stateObject(_ json: String, _ what: String = "state") throws -> [String: Any] {
    guard let data = json.data(using: .utf8),
          let value = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
        throw SmokeFailure(description: "\(what) is not a JSON object: \(json.prefix(160))")
    }
    return value
}

func object(_ state: [String: Any], _ key: String) -> [String: Any]? {
    return state[key] as? [String: Any]
}

func int(_ state: [String: Any], _ key: String) -> Int {
    return (state[key] as? Int) ?? -1
}

func waitingIds(_ state: [String: Any]) -> [String] {
    return (state["waiting"] as? [[String: Any]] ?? []).compactMap { $0["id"] as? String }
}

func eventJson(_ fields: [String: Any]) throws -> String {
    let data = try JSONSerialization.data(withJSONObject: fields)
    guard let text = String(data: data, encoding: .utf8) else {
        throw SmokeFailure(description: "event JSON could not be encoded")
    }
    return text
}

func keyFromFile(_ path: String) throws -> String {
    let raw = try String(contentsOfFile: path, encoding: .utf8)
    let key = raw.trimmingCharacters(in: .whitespacesAndNewlines)
    guard !key.isEmpty, !key.contains(" "), !key.contains("\n") else {
        throw SmokeFailure(description: "the key file does not hold one key")
    }
    return key
}

func checkKeyAbsent(_ json: String, _ key: String, _ what: String) throws {
    try require(!json.contains(key), "the key is not in \(what)")
}

func connection(_ state: [String: Any]) -> [String: Any] {
    return state["connection"] as? [String: Any] ?? [:]
}

func assertReady(_ state: [String: Any], _ what: String) throws {
    let conn = connection(state)
    try require(conn["status"] as? String == "ready", "\(what): connection.status is ready", "\(conn["status"] ?? "nil")")
    try require(conn["mode"] as? String == "live", "\(what): connection.mode is live", "\(conn["mode"] ?? "nil")")
    try require(conn["pending"] as? Bool == false, "\(what): connection.pending is false")
    try require(conn["error"] == nil || conn["error"] is NSNull, "\(what): connection.error is empty", "\(String(describing: conn["error"] ?? "nil"))")
}

func runRefuse(live: LiveApp, address: String, key: String) throws {
    // 1. The constructor already loaded the workspace once.
    let initialJson = try live.stateJson()
    try checkKeyAbsent(initialJson, key, "the initial state JSON")
    var state = try stateObject(initialJson)
    try assertReady(state, "init")
    let waitingBefore = int(state, "waitingCount")
    let idsBefore = waitingIds(state)
    try require(waitingBefore >= 1, "init has at least one waiting item", "\(waitingBefore)")
    try require(idsBefore.count == waitingBefore, "the waiting list matches waitingCount", "\(idsBefore.count) vs \(waitingBefore)")
    guard let firstId = idsBefore.first else {
        throw SmokeFailure(description: "no waiting item to open")
    }
    let conn = connection(state)
    try require(conn["address"] as? String == address, "connection.address is the server", "\(conn["address"] ?? "nil")")
    print("PASS live init -> connection.status=ready waitingCount=\(waitingBefore) first=\(firstId)")

    // 2. refresh() asks the server again and returns the same state shape.
    let refreshed = try stateObject(try live.refresh())
    try assertReady(refreshed, "refresh")
    try require(int(refreshed, "waitingCount") == waitingBefore, "refresh keeps the waiting list", "\(int(refreshed, "waitingCount"))")
    print("PASS live refresh -> connection.status=ready waitingCount=\(waitingBefore)")

    // 3. Open the first waiting item.
    let openedJson = try live.dispatch(eventJson: try eventJson(["type": "openItem", "id": firstId]))
    try checkKeyAbsent(openedJson, key, "the opened state JSON")
    state = try stateObject(openedJson)
    let item = state["item"] as? [String: Any]
    try require(state["screen"] as? String == "item", "openItem shows the item screen", "\(state["screen"] ?? "nil")")
    try require(item?["id"] as? String == firstId, "openItem opens the first waiting item", "\(item?["id"] ?? "nil")")
    try require((item?["title"] as? String ?? "").isEmpty == false, "the opened item has a title")
    try assertReady(state, "openItem")
    print("PASS live openItem \(firstId) -> screen=item title=\(item?["title"] as? String ?? "nil")")

    // 4. Refuse it with a reason through the live path.
    let reason = "Name the source of every number, and say which page it came from."
    let refusedJson = try live.refuseWithReason(id: firstId, reason: reason)
    try checkKeyAbsent(refusedJson, key, "the refused state JSON")
    state = try stateObject(refusedJson)
    try assertReady(state, "refuse")
    let waitingAfter = int(state, "waitingCount")
    let idsAfter = waitingIds(state)
    try require(waitingAfter == waitingBefore - 1, "refuse leaves one fewer waiting item", "\(waitingAfter) vs \(waitingBefore - 1)")
    try require(!idsAfter.contains(firstId), "the refused item is no longer waiting", "\(idsAfter)")
    let saved = object(state, "savedStory")
    let stats = object(state, "stats")
    let toast = object(state, "toast")
    try require((saved?["refused"] as? Int) == 1, "savedStory.refused is 1", "\(saved?["refused"] ?? "nil")")
    try require((stats?["refused"] as? Int) == 1, "stats.refused is 1", "\(stats?["refused"] ?? "nil")")
    try require(toast?["kind"] as? String == "warn", "the toast is a warning", "\(toast?["kind"] ?? "nil")")
    try require((toast?["text"] as? String ?? "").contains("Refused"), "the toast says Refused", "\(toast?["text"] ?? "nil")")
    print("PASS live refuseWithReason \(firstId) -> waitingCount=\(waitingAfter) toast=\"\(toast?["text"] as? String ?? "")\" savedStory.refused=1")
}

func runApprove(live: LiveApp, key: String) throws {
    // The agent's edit must be waiting as the one new version.
    let initialJson = try live.stateJson()
    try checkKeyAbsent(initialJson, key, "the second-version state JSON")
    var state = try stateObject(initialJson)
    try assertReady(state, "init (second version)")
    let ids = waitingIds(state)
    try require(int(state, "waitingCount") == 1, "the edited handbook is the one waiting item", "\(int(state, "waitingCount"))")
    try require(ids == ["handbook/how-we-work"], "the waiting item is the edited handbook", "\(ids)")
    let waitingTitle = (state["waiting"] as? [[String: Any]])?.first?["title"] as? String ?? "nil"
    print("PASS live init (second version) -> connection.status=ready waitingCount=1 item=\(ids[0]) title=\(waitingTitle)")

    // Open the new version and check it carries the agent's edit.
    let firstId = ids[0]
    state = try stateObject(try live.dispatch(eventJson: try eventJson(["type": "openItem", "id": firstId])))
    let item = state["item"] as? [String: Any]
    try require(state["screen"] as? String == "item", "the new version opens", "\(state["screen"] ?? "nil")")
    try require(item?["id"] as? String == firstId, "the new version opens the handbook", "\(item?["id"] ?? "nil")")
    try require(item?["title"] as? String == "How we work here", "the handbook title is real", "\(item?["title"] ?? "nil")")
    let body = (item?["body"] as? [String] ?? []).joined(separator: " ")
    try require(body.contains("Name the source of every number"), "the opened version carries the agent's edit", body)
    print("PASS live openItem (new version) -> title=How we work here body=\"\(body)\"")

    // Approve it through the shared Event JSON.
    let approvedJson = try live.dispatch(eventJson: try eventJson(["type": "approve", "id": firstId]))
    try checkKeyAbsent(approvedJson, key, "the approved state JSON")
    state = try stateObject(approvedJson)
    try assertReady(state, "approve")
    let waitingAfter = int(state, "waitingCount")
    let idsAfter = waitingIds(state)
    try require(waitingAfter == 0 && idsAfter.isEmpty, "approve leaves nothing waiting", "\(waitingAfter) \(idsAfter)")
    let saved = object(state, "savedStory")
    let stats = object(state, "stats")
    let toast = object(state, "toast")
    try require((saved?["approved"] as? Int) == 1, "savedStory.approved is 1", "\(saved?["approved"] ?? "nil")")
    try require((stats?["approved"] as? Int) == 1, "stats.approved is 1", "\(stats?["approved"] ?? "nil")")
    try require(toast?["kind"] as? String == "ok", "the toast is ok", "\(toast?["kind"] ?? "nil")")
    try require((toast?["text"] as? String ?? "").contains("Approved"), "the toast says Approved", "\(toast?["text"] ?? "nil")")
    print("PASS live approve \(firstId) -> waitingCount=0 toast=\"\(toast?["text"] as? String ?? "")\" savedStory.approved=1")

    // stateJson() agrees with the last dispatch result and still has no key.
    let rereadJson = try live.stateJson()
    try checkKeyAbsent(rereadJson, key, "the reread state JSON")
    let reread = try stateObject(rereadJson)
    try require(int(reread, "waitingCount") == 0 && waitingIds(reread).isEmpty, "stateJson agrees nothing waits")
    print("PASS live stateJson -> waitingCount=0")
}

func runErrorChecks(address: String, key: String) throws {
    // A plain http address beyond loopback is refused before any call.
    do {
        _ = try LiveApp(address: "http://facts.example.test", key: key, offsetMinutes: 420)
        throw SmokeFailure(description: "a plain http address beyond loopback was accepted")
    } catch let error as FkError {
        guard case let .Live(kind, code, detail, retryable) = error else {
            throw SmokeFailure(description: "bad address gave the wrong FkError: \(error)")
        }
        try require(kind == "invalid", "bad address is invalid", kind)
        try require(code == "bad_address", "bad address code is bad_address", code ?? "nil")
        try require(retryable == false, "a bad address is not retryable")
        try require(detail.contains("https"), "bad address error says to use https", detail)
        print("PASS bad address -> FkError.Live(kind=\(kind) code=\(code ?? "nil") detail=\"\(detail.prefix(48))...\")")
    }

    // A key the server does not accept is a typed signedOut error from the constructor.
    let wrongKey = "fk_not_a_real_key"
    do {
        _ = try LiveApp(address: address, key: wrongKey, offsetMinutes: 420)
        throw SmokeFailure(description: "a key the server rejects was accepted")
    } catch let error as FkError {
        guard case let .Live(kind, code, detail, retryable) = error else {
            throw SmokeFailure(description: "wrong key gave the wrong FkError: \(error)")
        }
        try require(kind == "signedOut", "wrong key is signedOut", kind)
        try require(code == "no_key", "wrong key code is no_key", code ?? "nil")
        try require(retryable == false, "a rejected key is not retryable")
        try require(!detail.contains(wrongKey) && !detail.contains(key), "the wrong-key message does not echo a key")
        print("PASS wrong key -> FkError.Live(kind=\(kind) code=\(code ?? "nil") retryable=\(retryable))")
    }

    // A closed loopback port is a retryable offline error from the constructor.
    do {
        _ = try LiveApp(address: "http://127.0.0.1:1", key: key, offsetMinutes: 420)
        throw SmokeFailure(description: "a closed port was accepted")
    } catch let error as FkError {
        guard case let .Live(kind, _, _, retryable) = error else {
            throw SmokeFailure(description: "closed port gave the wrong FkError: \(error)")
        }
        try require(kind == "offline", "closed port is offline", kind)
        try require(retryable == true, "a closed port is retryable")
        print("PASS closed port -> FkError.Live(kind=\(kind) retryable=\(retryable))")
    }
}

func liveApp(address: String, key: String) throws -> LiveApp {
    do {
        return try LiveApp(address: address, key: key, offsetMinutes: 420)
    } catch {
        throw SmokeFailure(description: "LiveApp init failed: \(error)")
    }
}

func run() throws {
    let args = CommandLine.arguments
    guard args.count == 4 else {
        throw SmokeFailure(description: "usage: swift-live <refuse|approve> <address> <person-key-file>")
    }
    let phase = args[1]
    let address = args[2]
    let key = try keyFromFile(args[3])
    switch phase {
    case "refuse":
        let live = try liveApp(address: address, key: key)
        try runRefuse(live: live, address: address, key: key)
        try runErrorChecks(address: address, key: key)
    case "approve":
        let live = try liveApp(address: address, key: key)
        try runApprove(live: live, key: key)
    default:
        throw SmokeFailure(description: "unknown phase \(phase); use refuse or approve")
    }
    print("SWIFT UNIFFI LIVE SMOKE (\(phase)): ALL CHECKS PASSED")
}

@main
struct LiveSmoke {
    static func main() {
        do {
            try run()
        } catch {
            FileHandle.standardError.write(Data("SWIFT UNIFFI LIVE SMOKE FAILED: \(error)\n".utf8))
            exit(1)
        }
    }
}
