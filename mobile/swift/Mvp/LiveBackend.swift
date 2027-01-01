import Foundation

/// The live transport behind UniFFI generated LiveApp (mobile/uniffi).
/// LiveApp(...) loads the workspace once and throws FkError.Live when the first
/// load cannot reach ready; failures after construction arrive as connection data in
/// the returned state JSON. The key stays inside the Rust core and is never in state.
protocol FKLiveBackend: AnyObject {
    func stateJSON() throws -> String
    func dispatchJSON(_ eventJSON: String) throws -> String
    func refreshJSON() throws -> String
    func refuseJSON(id: String, reason: String) throws -> String
    // Round 20 (architecture §10): additive UiTree FFI on LiveApp.
    func uiJSON() throws -> String
    func setListener(_ listener: UiListener?)
    func refreshAsync()
    func revision() -> UInt64
}

/// The only live transport: generated UniFFI bindings (no hand-written C ABI).
/// The generated class frees its Rust handle in deinit; there is no close().
final class FKLiveBackendUniffi: FKLiveBackend {
    private let app: LiveApp

    init(address: String, key: String) throws {
        // The same clock offset the live core uses for the day and the greeting.
        let offset = Int32(TimeZone.current.secondsFromGMT() / 60)
        app = try LiveApp(address: address, key: key, offsetMinutes: offset)
    }

    func stateJSON() throws -> String { try app.stateJson() }
    func dispatchJSON(_ eventJSON: String) throws -> String { try app.dispatch(eventJson: eventJSON) }
    func refreshJSON() throws -> String { try app.refresh() }
    func refuseJSON(id: String, reason: String) throws -> String { try app.refuseWithReason(id: id, reason: reason) }

    // Round 20: additive UiTree FFI. uiJson takes the shell context JSON (always "{}" for
    // P2a); refreshAsync runs the refresh on the core worker and wakes the listener; revision
    // is the core's monotonic counter.
    func uiJSON() throws -> String { try app.uiJson(contextJson: "{}") }
    func setListener(_ listener: UiListener?) { app.setListener(listener: listener) }
    func refreshAsync() { app.refreshAsync() }
    func revision() -> UInt64 { app.revision() }
}

/// Live connection settings kept in memory only, so Retry can attempt the first load
/// again after LiveApp(...) threw (bad address / wrong key / offline). The key is
/// never put in AppState, printed or written anywhere.
struct FKLiveConfig {
    let address: String
    let key: String
}
