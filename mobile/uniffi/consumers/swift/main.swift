// Swift consumer for the UniFFI facade over the shared Factkeep mobile core.
//
// This is a plain macOS executable: it imports the generated Swift bindings,
// links the Rust cdylib, drives the app through its real state machine, and
// checks the state JSON the core returns. It is a lab proof, not an iOS app:
// no Xcode, no device, no SwiftUI.
import Foundation

struct SmokeFailure: Error, CustomStringConvertible {
    let description: String
}

func require(_ condition: Bool, _ message: String, _ detail: @autoclosure () -> String = "") throws {
    if !condition {
        throw SmokeFailure(description: message + (detail().isEmpty ? "" : ": \(detail())"))
    }
}

func stateObject(_ json: String) throws -> [String: Any] {
    guard let data = json.data(using: .utf8),
          let value = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
        throw SmokeFailure(description: "state is not a JSON object: \(json.prefix(160))")
    }
    return value
}

func int(_ state: [String: Any], _ key: String) -> Int {
    return (state[key] as? Int) ?? -1
}

func run() throws {
    let args = CommandLine.arguments
    guard args.count == 3 else {
        throw SmokeFailure(description: "usage: swift-smoke <mvp fixture.json> <today spec.json>")
    }
    let fixture = try String(contentsOfFile: args[1], encoding: .utf8)
    let today = try String(contentsOfFile: args[2], encoding: .utf8)

    // 1. init from the shared fixture.
    let handle: AppHandle
    do {
        handle = try AppHandle(fixtureJson: fixture)
    } catch {
        throw SmokeFailure(description: "init failed: \(error)")
    }
    var state = try stateObject(try handle.stateJson())
    try require(state["screen"] as? String == "today", "init starts on today", "\(state["screen"] ?? "nil")")
    try require(int(state, "waitingCount") == 5, "init has 5 waiting items", "\(int(state, "waitingCount"))")
    print("PASS init -> screen=today waitingCount=5")

    // 2. tab inbox.
    state = try stateObject(try handle.dispatch(eventJson: #"{"type":"tab","tab":"inbox"}"#))
    try require(state["screen"] as? String == "inbox" && state["tab"] as? String == "inbox", "tab inbox", "\(state["screen"] ?? "nil")/\(state["tab"] ?? "nil")")
    try require(int(state, "waitingCount") == 5, "inbox keeps 5 waiting items", "\(int(state, "waitingCount"))")
    print("PASS tab inbox -> screen=inbox waitingCount=5")

    // 3. openItem chioggia.
    state = try stateObject(try handle.dispatch(eventJson: #"{"type":"openItem","id":"chioggia"}"#))
    let item = state["item"] as? [String: Any]
    try require(state["screen"] as? String == "item", "openItem shows item", "\(state["screen"] ?? "nil")")
    try require(item?["id"] as? String == "chioggia", "openItem opens chioggia", "\(item?["id"] ?? "nil")")
    print("PASS openItem chioggia -> screen=item item.id=chioggia")

    // 4. approve chioggia: the state transition under test.
    let approvedState = try stateObject(try handle.dispatch(eventJson: #"{"type":"approve","id":"chioggia"}"#))
    state = approvedState
    try require(state["screen"] as? String == "inbox", "approve returns to inbox", "\(state["screen"] ?? "nil")")
    try require(int(state, "waitingCount") == 4, "approve leaves 4 waiting items", "\(int(state, "waitingCount"))")
    let saved = state["savedStory"] as? [String: Any]
    let stats = state["stats"] as? [String: Any]
    try require((saved?["approved"] as? Int) == 1, "savedStory.approved is 1", "\(saved?["approved"] ?? "nil")")
    try require((stats?["approved"] as? Int) == 1, "stats.approved is 1", "\(stats?["approved"] ?? "nil")")
    print("PASS approve chioggia -> screen=inbox waitingCount=4 approved=1")

    // 5. stateJson() agrees with the last dispatch result.
    let reread = try stateObject(try handle.stateJson())
    try require(int(reread, "waitingCount") == 4 && (reread["savedStory"] as? [String: Any])?["approved"] as? Int == 1, "stateJson reread agrees")
    print("PASS stateJson -> waitingCount=4 approved=1")

    // 6. A malformed event is a typed FkError, and the state does not change.
    do {
        _ = try handle.dispatch(eventJson: "not json")
        throw SmokeFailure(description: "malformed event was accepted")
    } catch let error as FkError {
        guard case let .InvalidInput(detail) = error else {
            throw SmokeFailure(description: "malformed event gave the wrong FkError: \(error)")
        }
        try require(detail.contains("event is not valid"), "malformed event error explains itself", detail)
        print("PASS malformed event -> FkError.InvalidInput(\(detail.prefix(48))...)")
    }
    let unchanged = try stateObject(try handle.stateJson())
    try require(int(unchanged, "waitingCount") == 4 && (unchanged["savedStory"] as? [String: Any])?["approved"] as? Int == 1, "malformed event changed nothing")
    print("PASS malformed event -> state unchanged")

    // 7. The standalone Today pass-through also works through the bindings.
    let todayView = try stateObject(todayViewJson(inputJson: today))
    try require((todayView["selectedDayIndex"] as? Int) == 1, "todayViewJson derives selectedDayIndex 1", "\(todayView["selectedDayIndex"] ?? "nil")")
    let counts = todayView["counts"] as? [String: Any]
    try require((counts?["days"] as? Int) == 8 && (counts?["sections"] as? Int) == 3, "todayViewJson counts 8 days / 3 sections")
    print("PASS todayViewJson -> selectedDayIndex=1 days=8 sections=3")

    print("SWIFT UNIFFI SMOKE: ALL CHECKS PASSED")
}

do {
    try run()
} catch {
    FileHandle.standardError.write(Data("SWIFT UNIFFI SMOKE FAILED: \(error)\n".utf8))
    exit(1)
}
