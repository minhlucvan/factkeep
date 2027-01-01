import Foundation
import SwiftUI

enum FKStoreError: LocalizedError {
    case fixtureUnreadable(path: String, underlying: String)
    case coreRefused(fixture: String, detail: String)
    case stateDecode(String)

    var errorDescription: String? {
        switch self {
        case .fixtureUnreadable(let path, let underlying):
            return "The fixture at \(path) could not be read: \(underlying)"
        case .coreRefused(let fixture, let detail):
            return "The core refused the fixture at \(fixture): \(detail)"
        case .stateDecode(let detail):
            return "The core returned state the app could not read: \(detail)"
        }
    }
}

/// A confirm step for the two consequential demo actions. UI-only (design D4):
/// the fixture core has no undo and no refusal-reason field, so nothing is
/// dispatched until the person confirms. Live mode uses the reason sheet instead.
enum FKDialog: Equatable {
    case refuse(id: String, title: String)
    case reset
    /// Live only: signing out clears the workspace and needs a restart, so it asks once.
    case signOut
    /// Live only: ending another key from the Devices list asks once (the server ends the
    /// key and it stays listed, inactive). Never offered for this device’s own key.
    case endKey(id: String, name: String)

    var title: String {
        switch self {
        case .refuse: return "Refuse this change?"
        case .reset: return "Reset the demo?"
        case .signOut: return "Sign out on this Mac?"
        case .endKey(_, let name): return "End “\(name)”'s key?"
        }
    }

    var message: String {
        switch self {
        case .refuse(_, let title):
            return "“\(title)” will be recorded as refused. This can’t be undone in the demo."
        case .reset:
            return "Approvals, refusals, saved notes and the selected day go back to how the fixture started."
        case .signOut:
            return "The workspace data on screen is cleared. You’ll need a valid key and a restart to review again."
        case .endKey:
            return "That key will stop working."
        }
    }

    var confirmTitle: String {
        switch self {
        case .refuse: return "Refuse"
        case .reset: return "Reset demo"
        case .signOut: return "Sign out"
        case .endKey: return "End key"
        }
    }
}

/// The item a live refusal is about; the live server requires a reason.
struct FKRefuseTarget: Equatable {
    let id: String
    let title: String
}

/// Live page-thread composer: a new comment (starts a thread) or a reply to a thread.
enum FKThreadComposer: Equatable {
    case comment
    case reply(threadID: String, author: String, firstText: String)

    var title: String {
        switch self {
        case .comment: return "Add a comment"
        case .reply: return "Reply"
        }
    }

    var primaryTitle: String {
        switch self {
        case .comment: return "Post"
        case .reply: return "Reply"
        }
    }
}

/// Round 20: the UiListener bridge. uniffi can call onUiChanged on any thread; the callback
/// never touches the core or SwiftUI — it only hops to the main queue, where the store pulls
/// the new state + UiTree (no re-entrant dispatch from the callback; revision carried as-is).
final class FKUiListener: UiListener, @unchecked Sendable {
    weak var store: AppStore?

    func onUiChanged(revision: UInt64) {
        DispatchQueue.main.async { [weak self] in
            self?.store?.uiTreeWake(revision: revision)
        }
    }
}

/// The single store between the Rust core and the SwiftUI views. Every screen
/// change goes through the core's event list; the only local state is view state
/// the core does not model yet (Capture draft, appearance, confirm dialog, lock,
/// the live refusal/thread text being typed, and the Search field's draft text).
final class AppStore: ObservableObject {
    @Published private(set) var state: FKAppState
    @Published private(set) var lastError: String?
    /// Round 20: UiTree mode (--ui-tree; default off). When on, Today and Devices render from
    /// the Rust core's UiTree; every other screen stays legacy. Off = legacy everywhere.
    @Published private(set) var uiTreeEnabled: Bool = false
    /// The latest tree from AppHandle.uiJson / LiveApp.uiJson (nil until enabled or on error).
    @Published private(set) var uiTree: UiTree?
    /// The core revision the last state/tree pull saw (the listener carries the latest one).
    @Published private(set) var uiRevision: UInt64 = 0
    private var uiListener: FKUiListener?
    @Published var appearance: FKAppearance = .system
    @Published var captureTitle: String = ""
    @Published var captureBody: String = ""
    /// Live page-editor draft (title + whole Markdown). The core’s `edit` is the loaded
    /// baseline and never changes on a failed save; this draft is host view state keyed by
    /// `edit.key@edit.version` — a conflict/failure toast on the same edit keeps it, a newer
    /// baseline or leaving the editor resets it. (SwiftUI state macros are unavailable in
    /// this host build, so the draft lives here like Capture’s.)
    @Published var editTitle: String = ""
    @Published var editBody: String = ""
    private var editDraftIdentity: String?
    /// Live Search field text. The core's `search.query` is the truth for results; this
    /// draft is synced from state when Search appears or is returned to.
    @Published var searchText: String = ""
    @Published var dialog: FKDialog?
    @Published private(set) var actionLocked: Bool = false
    /// Live refusal sheet: the reason is required and never sent empty.
    @Published var refusalReason: String = ""
    @Published private(set) var liveRefuseTarget: FKRefuseTarget?
    /// Live page-thread composer: a new comment or a reply, with required non-empty text.
    @Published var threadDraft: String = ""
    @Published private(set) var threadComposer: FKThreadComposer?

    /// True while any live sheet is open (refusal reason or thread composer). Used by
    /// RootView and the key handler to keep the shell behind a true modal.
    var isModalOpen: Bool { liveRefuseTarget != nil || threadComposer != nil }

    /// Set by the AppKit host so the Settings appearance picker can update the window.
    var onAppearanceChange: ((FKAppearance) -> Void)?
    /// RootView sets this from accessibilityReduceMotion; when false every change is a cut.
    var animationsEnabled: Bool = true

    let fixturePath: String
    /// True when this store is backed by the live transport (LiveApp via UniFFI).
    let isLive: Bool
    private let autoDismissToasts: Bool
    /// Fixture handle (generated UniFFI AppHandle); nil in live mode.
    private var appHandle: AppHandle?
    /// Live handle (generated UniFFI LiveApp); nil when the first load failed, in
    /// which case Retry attempts LiveApp(...) again using liveConfig.
    private var liveBackend: FKLiveBackend?
    private var liveConfig: FKLiveConfig?
    private var toastWorkItem: DispatchWorkItem?

    init(fixturePath: String, autoDismissToasts: Bool = true) throws {
        self.fixturePath = fixturePath
        self.autoDismissToasts = autoDismissToasts
        self.isLive = false
        let fixture: String
        do {
            fixture = try String(contentsOfFile: fixturePath, encoding: .utf8)
        } catch {
            throw FKStoreError.fixtureUnreadable(path: fixturePath, underlying: error.localizedDescription)
        }
        let handle: AppHandle
        do {
            // Generated UniFFI binding (mobile/uniffi); no hand-written C ABI.
            handle = try AppHandle(fixtureJson: fixture)
        } catch {
            throw FKStoreError.coreRefused(fixture: fixturePath, detail: "\(error)")
        }
        self.appHandle = handle
        do {
            state = try AppStore.decode(try handle.stateJson())
        } catch {
            throw FKStoreError.stateDecode("initial state: \(error.localizedDescription)")
        }
        scheduleToastIfNeeded()
    }

    /// Live init: the generated LiveApp(...) loads the workspace once. It THROWS
    /// FkError.Live when the first load cannot reach ready (wrong key -> signedOut, bad
    /// address, offline). We catch that and synthesize the same connection-error state
    /// the blocking signed-out / first-load-error screens already render. Retry
    /// (dispatch refresh) re-attempts the constructor while no handle exists.
    init(liveAddress: String, key: String, autoDismissToasts: Bool = true) throws {
        self.fixturePath = ""
        self.autoDismissToasts = autoDismissToasts
        self.isLive = true
        self.liveConfig = FKLiveConfig(address: liveAddress, key: key)
        do {
            let backend = try FKLiveBackendUniffi(address: liveAddress, key: key)
            self.liveBackend = backend
            state = try AppStore.decode(try backend.stateJSON())
        } catch let error as FkError {
            self.liveBackend = nil
            state = AppStore.syntheticLiveErrorState(address: liveAddress, error: error)
        } catch {
            throw FKStoreError.stateDecode("live state: \(error.localizedDescription)")
        }
        scheduleToastIfNeeded()
    }

    deinit {
        toastWorkItem?.cancel()
        // Round 20: drop the FFI listener before the generated handle frees its Rust side.
        appHandle?.setListener(listener: nil)
        liveBackend?.setListener(nil)
        uiListener = nil
        // UniFFI handles free their Rust side in the generated deinit; no close() call.
        appHandle = nil
        liveBackend = nil
    }

    // MARK: - Round 20: UiTree mode (architecture §10 P2a)

    /// Turns UiTree mode on: wire the FFI listener (if a handle exists), read the revision and
    /// pull the first tree. Default off; legacy views are untouched when off.
    func enableUiTree() {
        guard !uiTreeEnabled else { return }
        uiTreeEnabled = true
        let listener = FKUiListener()
        listener.store = self
        uiListener = listener
        if isLive {
            if let liveBackend {
                liveBackend.setListener(listener)
                uiRevision = liveBackend.revision()
            }
        } else if let appHandle {
            appHandle.setListener(listener: listener)
            uiRevision = appHandle.revision()
        }
        syncUiTree()
    }

    /// Pulls the current tree from the core (context "{}"). Tolerant: a tree that fails to
    /// decode, or a screen the core reports as legacy, leaves uiTree nil → the legacy view.
    func syncUiTree() {
        guard uiTreeEnabled else { return }
        var json: String?
        if isLive {
            guard let liveBackend else { uiTree = nil; return }
            json = try? liveBackend.uiJSON()
            uiRevision = liveBackend.revision()
        } else if let appHandle {
            json = try? appHandle.uiJson(contextJson: "{}")
            uiRevision = appHandle.revision()
        }
        if let json, let decoded = try? fkDecodeUiTree(json) {
            uiTree = decoded
        } else {
            uiTree = nil
        }
    }

    /// Listener wake (main queue): re-read the state, then the tree, and publish. If the
    /// state read throws, keep the last state and surface lastError. A worker refresh error
    /// arrives as the core's connection-error state/tree (same shape as the legacy path).
    func uiTreeWake(revision: UInt64) {
        guard uiTreeEnabled else { return }
        var json: String?
        if isLive {
            if let liveBackend { json = try? liveBackend.stateJSON() }
        } else if let appHandle {
            json = try? appHandle.stateJson()
        }
        if let json, let next = try? AppStore.decode(json) {
            applyState(next, animate: false)
            lastError = nil
        } else if json == nil {
            lastError = "The core did not return state."
        }
        uiRevision = revision
        syncUiTree()
        scheduleToastIfNeeded()
    }

    /// The tree path's refresh: live with a handle uses the worker (refreshAsync + listener);
    /// fixture and the first-load-failure retry keep the synchronous legacy path.
    func refreshFromUiTree() {
        if isLive, let liveBackend {
            liveBackend.refreshAsync()
            return
        }
        retryConnection()
    }

    /// Maps a tree action id to the existing store method. Unknown ids are ignored + logged.
    func handleUiAction(_ action: UiAction) {
        switch action.id {
        case "tab":
            if let raw = action.string("tab"), let tab = FKTab(rawValue: raw) { selectTab(tab) }
        case "selectDay":
            if let index = action.int("index") { selectDay(index) }
        case "openItem":
            if let id = action.string("id") { openItem(id) }
        case "openPage":
            if let id = action.string("id") { openPage(id) }
        case "back":
            goBack()
        case "openDevices":
            openDevices()
        case "openSearch":
            openSearch()
        case "openJournal":
            openJournal()
        case "openGraph":
            openGraph()
        case "openMembers":
            openMembers()
        case "openTrust":
            openTrust()
        case "openTasks":
            openTasks()
        case "openTask":
            if let key = action.string("task") ?? action.string("key") ?? action.string("id") { openTask(key) }
        case "requestEndKey":
            if let id = action.string("id"), let name = action.string("name") { requestEndKey(id, name: name) }
        case "requestSignOut":
            requestSignOut()
        case "requestReset":
            requestReset()
        case "endKey":
            if let id = action.string("id") { endKey(id) }
        case "signOut":
            signOut()
        case "refresh":
            refreshFromUiTree()
        case "clearToast":
            clearToast()
        case "reset":
            send(.reset)
        case "confirmDialog":
            confirmDialog()
        case "cancelDialog":
            dismissDialog()
        case "approve":
            if let id = action.string("id") { perform(.approve(id)) }
        case "refuse":
            if let id = action.string("id") { perform(.refuse(id)) }
        case "later":
            if let id = action.string("id") { perform(.later(id)) }
        case "savePage":
            if let title = action.string("title"), let body = action.string("body") { perform(.savePage(title: title, body: body)) }
        default:
            FileHandle.standardError.write(Data("ui-tree: unknown action id \(action.id) ignored\n".utf8))
        }
    }

    // MARK: - Core bridge

    static func decode(_ json: String) throws -> FKAppState {
        do {
            return try JSONDecoder().decode(FKAppState.self, from: Data(json.utf8))
        } catch {
            throw FKStoreError.stateDecode(error.localizedDescription)
        }
    }

    /// The state the core currently holds: AppHandle.stateJson() for fixture,
    /// LiveApp.stateJson() for live. When the first live load failed there is no
    /// handle; the synthesized error state is the store state (blocking screens only).
    func coreState() -> FKAppState? {
        if isLive {
            if let liveBackend {
                guard let json = try? liveBackend.stateJSON() else { return nil }
                return try? AppStore.decode(json)
            }
            return state
        }
        guard let appHandle, let json = try? appHandle.stateJson() else { return nil }
        return try? AppStore.decode(json)
    }

    /// Dispatch one event through UniFFI (AppHandle.dispatch(eventJson:) or
    /// LiveApp.dispatch(eventJson:) / refresh / refuseWithReason) and adopt the
    /// returned state immediately. A first-load failure has no handle: Retry
    /// (refresh) re-attempts LiveApp(...) and synthesizes any new FkError.
    func send(_ event: FKAppEvent, animate: Bool = true) {
        // A live sheet (refusal reason or thread composer) is a true modal: nothing
        // reaches the core while it is open. Cancelling closes the sheet without sending;
        // confirming clears the target/composer first, so its event is allowed through.
        if isModalOpen { return }
        dialog = nil
        liveRefuseTarget = nil
        refusalReason = ""
        threadComposer = nil
        threadDraft = ""
        let payload = event.jsonString
        var json: String?
        if isLive {
            if let liveBackend {
                do {
                    switch event {
                    case .refresh:
                        json = try liveBackend.refreshJSON()
                    case .refuseWithReason(let id, let reason):
                        json = try liveBackend.refuseJSON(id: id, reason: reason)
                    default:
                        json = try liveBackend.dispatchJSON(payload)
                    }
                } catch {
                    lastError = "The live core refused the event: \(error.localizedDescription)"
                    return
                }
            } else if case .refresh = event, let config = liveConfig {
                // First load failed at construction; Retry tries LiveApp(...) again.
                do {
                    let backend = try FKLiveBackendUniffi(address: config.address, key: config.key)
                    liveBackend = backend
                    json = try backend.stateJSON()
                } catch let error as FkError {
                    applyState(AppStore.syntheticLiveErrorState(address: config.address, error: error), animate: animate)
                    lastError = nil
                    scheduleToastIfNeeded()
                    return
                } catch {
                    lastError = "The live core could not start: \(error.localizedDescription)"
                    return
                }
            } else {
                // No handle (the first load failed) and not a Retry: the blocking
                // surfaces have no dispatchable controls, so ignore stray events.
                return
            }
        } else {
            guard let appHandle else {
                lastError = "The fixture core is not available."
                return
            }
            do {
                json = try appHandle.dispatch(eventJson: payload)
            } catch {
                lastError = "The core refused the event: \(error.localizedDescription)"
                return
            }
        }
        guard let json else {
            lastError = "The core did not return state."
            return
        }
        do {
            let next = try AppStore.decode(json)
            applyState(next, animate: animate)
            lastError = nil
            if case .reset = event, !isLive {
                captureTitle = ""
                captureBody = ""
            }
            if case .savePage = event, next.screen == .page {
                // A valid save clears the form so Capture starts fresh next time.
                captureTitle = ""
                captureBody = ""
            }
        } catch {
            lastError = "State could not be read: \(error.localizedDescription)"
        }
        scheduleToastIfNeeded()
    }

    private func applyState(_ next: FKAppState, animate: Bool) {
        if animate && animationsEnabled {
            withAnimation(FKMotion.change) { state = next }
        } else {
            state = next
        }
        syncEditDraft()
        // A live session that ends (confirmed sign-out, an ended/revoked key) forgets its
        // saved Keychain sign-in on this device.
        if isLive && state.connection?.status == "signedOut" { FKKeychain.clear() }
        // Round 20: in UiTree mode every state change re-fetches the current tree.
        if uiTreeEnabled { syncUiTree() }
    }

    /// Keeps the editor draft in step with the core’s edit baseline: the draft is reset only
    /// when `edit.key@edit.version` changes (entering the editor, a newer version, or
    /// leaving it); a conflict/failure toast on the same edit leaves the draft untouched.
    private func syncEditDraft() {
        let identity = state.edit.map { "\($0.key)@\($0.version)" }
        if identity != editDraftIdentity {
            editDraftIdentity = identity
            editTitle = state.edit?.title ?? ""
            editBody = state.edit?.body ?? ""
        }
    }

    /// LiveApp(...) throws when the first load cannot reach ready. The blocking screens
    /// need the same shape they had when the C ABI returned a state with connection.error,
    /// so synthesize that connection state here. After a successful Retry the real
    /// LiveApp.stateJson() replaces it.
    static func syntheticLiveErrorState(address: String, error: FkError) -> FKAppState {
        let kind: String
        let code: String?
        let detail: String
        let retryable: Bool
        switch error {
        case let .Live(errorKind, errorCode, errorDetail, errorRetryable):
            kind = errorKind
            code = errorCode
            detail = errorDetail
            retryable = errorRetryable
        case let .InvalidInput(errorDetail):
            kind = "invalid"
            code = "invalid_input"
            detail = errorDetail
            retryable = false
        }
        let connection = FKConnection(
            mode: "live",
            status: kind,
            address: address,
            user: nil,
            workspace: nil,
            role: nil,
            pending: false,
            error: FKConnectionError(kind: kind, code: code, message: detail, retryable: retryable),
            retryable: retryable,
            upto: 0,
            lastSync: nil
        )
        return FKAppState(
            screen: .today,
            tab: .today,
            demo: FKDemo(workspace: "", person: "", server: address, note: "Live server"),
            greeting: "",
            dateLabel: "",
            selectedDayIndex: 0,
            days: [],
            waiting: [],
            waitingCount: 0,
            tasks: [],
            news: [],
            pages: [],
            item: nil,
            page: nil,
            search: nil,
            journal: nil,
            graph: nil,
            members: nil,
            trust: nil,
            taskBoard: nil,
            task: nil,
            edit: nil,
            devices: nil,
            toast: nil,
            savedStory: FKSavedStory(approved: 0, refused: 0, added: 0, note: ""),
            stats: FKStats(waiting: 0, tasks: 0, news: 0, pages: 0, approved: 0, refused: 0, added: 0),
            connection: connection
        )
    }

    private func scheduleToastIfNeeded() {
        toastWorkItem?.cancel()
        toastWorkItem = nil
        guard autoDismissToasts, let toast = state.toast else { return }
        let item = DispatchWorkItem { [weak self] in
            guard let self, self.state.toast?.text == toast.text else { return }
            self.send(.clearToast, animate: true)
        }
        toastWorkItem = item
        // Design section 6.8: auto-dismiss after 4 s; warn toasts stay 5 s.
        let delay: TimeInterval = toast.kind == "warn" ? 5.0 : 4.0
        DispatchQueue.main.asyncAfter(deadline: .now() + delay, execute: item)
    }

    // MARK: - Navigation and tab actions

    func selectTab(_ tab: FKTab) { send(.tab(tab)) }
    func selectDay(_ index: Int) { send(.selectDay(index)) }
    func openItem(_ id: String) { send(.openItem(id)) }
    func openPage(_ id: String) { send(.openPage(id)) }
    func goBack() { send(.back) }
    func clearToast() { send(.clearToast, animate: true) }
    func signOut() { send(.signOut) }
    /// Live: sign-out clears the workspace and needs a restart, so it asks once through
    /// the same alert as the other consequential actions. Fixture sign-out is info-only
    /// (it stays on Settings and toasts), so it remains direct.
    func requestSignOut() {
        if isLive {
            dialog = .signOut
        } else {
            signOut()
        }
    }
    /// Live only: asks the server again; also the Retry action on error surfaces.
    func retryConnection() { send(.refresh) }
    /// Live only: the Settings 'Reload from server' action dispatches reset.
    func reloadFromServer() { send(.reset) }

    // MARK: - Live devices (live only; no Devices entry in fixture mode)

    /// Live only: opens the Devices list from live Settings (calling it again on Devices
    /// reloads it). The core fetches /v1/keys; on failure it keeps the screen and any
    /// previous list and sets a warn toast. The returned state is the truth — no
    /// optimistic rows. The core ignores openDevices unless ready on Settings/Devices.
    func openDevices() {
        guard isLive, state.connection?.status == "ready", state.screen == .settings || state.screen == .devices else { return }
        send(.openDevices)
    }

    /// Live only: asks once before ending another key (the server ends it and it stays
    /// listed, inactive). Never offered for this device’s own key.
    func requestEndKey(_ id: String, name: String) {
        guard isLive, state.connection?.status == "ready", state.screen == .devices, !id.isEmpty else { return }
        dialog = .endKey(id: id, name: name)
    }

    /// Live only: ends one key by id from the Devices list; the core keeps the list on a
    /// failure and sets a warn toast. Ending this session’s own key signs out (the server
    /// refuses that while you are signed in with it, so the UI never offers it).
    func endKey(_ id: String) {
        guard isLive, state.connection?.status == "ready", state.screen == .devices, !id.isEmpty, !actionLocked else { return }
        send(.endKey(id))
    }

    // MARK: - Review decisions

    func approveActive() {
        guard let item = state.item else { return }
        perform(.approve(item.id))
    }

    func keepForLater() {
        guard let item = state.item else { return }
        perform(.later(item.id))
    }

    /// Fixture: a confirm alert asks once. Live: the server requires a reason, so
    /// the reason sheet opens and nothing is dispatched until a non-empty reason is in.
    func requestRefuse() {
        guard let item = state.item else { return }
        if isLive {
            refusalReason = ""
            liveRefuseTarget = FKRefuseTarget(id: item.id, title: item.title)
        } else {
            dialog = .refuse(id: item.id, title: item.title)
        }
    }

    var trimmedRefusalReason: String { refusalReason.trimmingCharacters(in: .whitespacesAndNewlines) }
    var canConfirmLiveRefuse: Bool { !trimmedRefusalReason.isEmpty && !actionLocked }

    func dismissLiveRefuse() {
        liveRefuseTarget = nil
        refusalReason = ""
    }

    /// Sends {"type":"refuse","id":...,"reason":...} only with real words.
    func confirmLiveRefuse() {
        guard let target = liveRefuseTarget else { return }
        let reason = trimmedRefusalReason
        guard !reason.isEmpty else { return }
        liveRefuseTarget = nil
        refusalReason = ""
        perform(.refuseWithReason(target.id, reason))
    }

    // MARK: - Live page threads (live only; hidden in fixture mode)

    var trimmedThreadDraft: String { threadDraft.trimmingCharacters(in: .whitespacesAndNewlines) }
    var canSubmitThread: Bool { !trimmedThreadDraft.isEmpty && !actionLocked }

    /// Add a comment: opens the composer that starts a new thread on the open page.
    func beginPageComment() {
        guard isLive, state.screen == .page, state.page != nil else { return }
        threadDraft = ""
        threadComposer = .comment
    }

    /// Reply: opens the composer for one thread, naming its first author for context.
    func beginReply(thread: FKThread) {
        guard isLive, state.screen == .page, state.page != nil else { return }
        let author = thread.said.first?.by ?? "the thread"
        let firstText = thread.said.first?.text ?? ""
        threadDraft = ""
        threadComposer = .reply(threadID: thread.id, author: author, firstText: firstText)
    }

    func dismissThreadComposer() {
        threadComposer = nil
        threadDraft = ""
    }

    /// Sends pageComment or threadReply only with real words. The core rejects a blank
    /// text too (warn toast "Write something first."), so this is defence in depth.
    func submitThreadComposer() {
        guard isLive, let composer = threadComposer else { return }
        let text = trimmedThreadDraft
        guard !text.isEmpty else { return }
        threadComposer = nil
        threadDraft = ""
        switch composer {
        case .comment:
            perform(.pageComment(text))
        case .reply(let threadID, _, _):
            perform(.threadReply(thread: threadID, text: text))
        }
    }

    /// Resolve/reopen are live-only direct actions; the core's returned state is the truth.
    func resolveThread(_ id: String) {
        guard isLive else { return }
        perform(.threadResolve(id))
    }

    func reopenThread(_ id: String) {
        guard isLive else { return }
        perform(.threadReopen(id))
    }

    // MARK: - Live search (live only; no Search entry in fixture mode)

    var trimmedSearchText: String { searchText.trimmingCharacters(in: .whitespacesAndNewlines) }
    var canSubmitSearch: Bool { !trimmedSearchText.isEmpty && !actionLocked }

    /// Live only: opens Search with an empty search. The core ignores openSearch unless
    /// the connection is ready; the host does not dispatch it otherwise either.
    func openSearch() {
        guard isLive, state.connection?.status == "ready" else { return }
        searchText = ""
        send(.openSearch)
    }

    /// Live only: dispatches find with the trimmed words; blank never sends. The core's
    /// returned state is the truth (no optimistic results). On success the field mirrors
    /// the trimmed query the core stored.
    func submitSearch() {
        guard isLive, state.screen == .search else { return }
        let query = trimmedSearchText
        guard !query.isEmpty else { return }
        perform(.find(query))
        if state.search?.query == query { searchText = query }
    }

    /// Copies the core's last query into the field when Search appears or is returned to
    /// (SearchScreen.onAppear and RootView.onChange(of: state.screen) both call this).
    func syncSearchFieldFromState() {
        guard isLive, state.screen == .search else { return }
        searchText = state.search?.query ?? ""
    }

    // MARK: - Live journal (live only; no Journal entry in fixture mode)

    /// Live only: opens the Journal (the activity feed); calling it again on the Journal
    /// reloads it. The core fetches /v1/journal?limit=50; on failure it keeps the screen
    /// and any previous journal and sets a warn toast. The returned state is the truth —
    /// no optimistic rows. The core ignores openJournal unless the connection is ready.
    func openJournal() {
        guard isLive, state.connection?.status == "ready" else { return }
        send(.openJournal)
    }

    // MARK: - Live graph (live only; no Graph entry in fixture mode)

    /// Live only: opens the Graph (things and connections); calling it again on the Graph
    /// reloads it. The core fetches /v1/graph; on failure it keeps the screen and any
    /// previous graph and sets a warn toast. The returned state is the truth — no optimistic
    /// rows. The core ignores openGraph unless the connection is ready.
    func openGraph() {
        guard isLive, state.connection?.status == "ready" else { return }
        send(.openGraph)
    }

    // MARK: - Live members (live only; no Members entry in fixture mode)

    /// Live only: opens the Members list (people + agents); calling it again on Members
    /// reloads it. The core fetches /v1/members (and best-effort /v1/agents); on failure it
    /// keeps the screen and any previous members and sets a warn toast. The returned state
    /// is the truth — no optimistic rows. The core ignores openMembers unless the
    /// connection is ready.
    func openMembers() {
        guard isLive, state.connection?.status == "ready" else { return }
        send(.openMembers)
    }

    // MARK: - Live trust (live only; no Trust entry in fixture mode)

    /// Live only: opens the Trust page (approvers, approved policies, waiting policies and
    /// the rules that always need a person); calling it again on Trust reloads it. The
    /// core fetches /v1/trust; on failure it keeps the screen and any previous trust and
    /// sets a warn toast. The returned state is the truth — no optimistic rows. The core
    /// ignores openTrust unless the connection is ready.
    func openTrust() {
        guard isLive, state.connection?.status == "ready" else { return }
        send(.openTrust)
    }

    // MARK: - Live tasks (live only; no Tasks entry in fixture mode)

    /// Live only: opens the Tasks list (the board grouped by who does each task); calling it
    /// again on Tasks reloads it. The core fetches /v1/tasks; on failure it keeps the screen
    /// and any previous board and sets a warn toast. The returned state is the truth — no
    /// optimistic rows. The core ignores openTasks unless the connection is ready.
    func openTasks() {
        guard isLive, state.connection?.status == "ready" else { return }
        send(.openTasks)
    }

    /// Live only: opens one task by its full `sys/tasks/…` key from the Tasks list. The core
    /// accepts openTask only while the board is on screen (ready workspaces); the host does
    /// not dispatch it from anywhere else. On failure the board and screen stay and a warn
    /// toast shows. The returned state is the truth — nothing is edited (read-only round).
    func openTask(_ key: String) {
        guard isLive, state.connection?.status == "ready", state.screen == .tasks, !key.isEmpty else { return }
        send(.openTask(key))
    }

    // MARK: - Live page editor (live only; no Edit page entry in fixture mode)

    /// Live only: opens the page editor from an open page. The core fetches the newest raw
    /// stored title + Markdown + version into `edit`; on failure it keeps the page and sets
    /// a warn toast. A no-op while already editing (the draft is never refetched).
    func editPage() {
        guard isLive, state.connection?.status == "ready", state.screen == .page else { return }
        send(.editPage)
    }

    /// Live only: saves the editor’s draft (trimmed title + whole Markdown) with the version
    /// read when the editor opened. The core validates the title (blank → warn, no request);
    /// a conflict or other failure keeps the editor open with `edit` unchanged (the draft
    /// stays the screen’s local state); success reloads the page and shows `Saved “…”`.
    func saveEdit(title: String, body: String) {
        guard isLive, state.connection?.status == "ready", state.screen == .edit, !actionLocked else { return }
        let trimmed = title.trimmingCharacters(in: .whitespacesAndNewlines)
        send(.saveEdit(title: trimmed, body: body))
    }

    /// Live only: leaves the editor for the cached page without a request (Back does the
    /// same in the core). The draft is local to the editor screen and is dropped with it.
    func cancelEdit() {
        guard isLive, state.screen == .edit else { return }
        send(.cancelEdit)
    }

    func requestReset() { dialog = .reset }

    func dismissDialog() { dialog = nil }

    func confirmDialog() {
        guard let dialog else { return }
        self.dialog = nil
        switch dialog {
        case .refuse(let id, _):
            perform(.refuse(id))
        case .reset:
            captureTitle = ""
            captureBody = ""
            perform(.reset)
        case .signOut:
            perform(.signOut)
        case .endKey(let id, _):
            perform(.endKey(id))
        }
    }

    /// One decision at a time: the action bar is locked until the next run-loop
    /// turn so a double click cannot dispatch twice. The core also rejects stale ids.
    private func perform(_ event: FKAppEvent) {
        guard !actionLocked else { return }
        actionLocked = true
        send(event, animate: true)
        DispatchQueue.main.async { [weak self] in self?.actionLocked = false }
    }

    // MARK: - Capture draft

    var trimmedCaptureTitle: String { captureTitle.trimmingCharacters(in: .whitespacesAndNewlines) }
    var canSaveCapture: Bool { !trimmedCaptureTitle.isEmpty && !actionLocked }

    /// Dispatches savePage even if the title is blank (e.g. Return in the title field):
    /// the core rejects it with the warn toast and the draft is kept.
    func saveCapture() {
        guard !actionLocked else { return }
        let title = captureTitle
        let body = captureBody
        send(.savePage(title: title, body: body))
    }

    func cancelCapture() {
        captureTitle = ""
        captureBody = ""
        guard state.screen == .capture else { return }
        send(.tab(.today))
    }

    // MARK: - Appearance and keyboard

    func setAppearance(_ option: FKAppearance) {
        appearance = option
        onAppearanceChange?(option)
    }

    /// Returns true when the key was consumed. Escape closes a live sheet (refusal reason
    /// or thread composer), cancels a fixture dialog, then backs out of a detail or Search.
    @discardableResult
    func handleEscape() -> Bool {
        if liveRefuseTarget != nil {
            dismissLiveRefuse()
            return true
        }
        if threadComposer != nil {
            dismissThreadComposer()
            return true
        }
        if dialog != nil {
            dialog = nil
            return true
        }
        switch state.screen {
        case .item, .page:
            send(.back)
            return true
        case .edit:
            // Escape cancels the editor like Back/cancelEdit; the cached page stays.
            send(.cancelEdit)
            return true
        case .search, .journal, .graph, .members, .trust, .tasks, .task, .devices:
            send(.back)
            return true
        default:
            return false
        }
    }
}
