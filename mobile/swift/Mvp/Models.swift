import Foundation

// State decoded from the Rust core's AppState JSON (mobile/mvp/CONTRACT.md).
// The core owns every fact and rule; these types only carry it to the views.

struct FKDemo: Codable, Equatable {
    let workspace: String
    let person: String
    let server: String
    let note: String
}

struct FKDay: Codable, Equatable, Identifiable {
    let weekday: String
    let day: String
    let label: String
    let selected: Bool
    var id: String { label }
}

struct FKProperty: Codable, Equatable, Identifiable {
    let name: String
    let value: String
    var id: String { name }
}

struct FKItem: Codable, Equatable, Identifiable {
    let id: String
    let kind: String
    let icon: String
    let title: String
    let summary: String
    let by: String
    let when: String
    let status: String
    let body: [String]
    let properties: [FKProperty]
}

struct FKTask: Codable, Equatable, Identifiable {
    let id: String
    let title: String
    let detail: String
    let when: String
    let icon: String
    let pageId: String?
}

struct FKNews: Codable, Equatable, Identifiable {
    let id: String
    let title: String
    let summary: String
    let when: String
    let icon: String
    let pageId: String?
}

struct FKComment: Codable, Equatable {
    let by: String
    let when: String
    let text: String
}

/// A comment thread on a page (live). Fixture pages carry no threads (or an empty list);
/// threads is optional so both shapes decode. Open threads come before resolved ones.
struct FKThread: Codable, Equatable, Identifiable {
    let id: String
    let when: String
    let resolved: Bool
    let mayResolve: Bool
    let said: [FKComment]
}

/// One line of a live page's history (newest first): the newest `version` in the line,
/// the first `from` version (equal unless the server merged a same-author burst), who
/// saved it (`by`, "" when unknown), the relative `when`, whether it is the page's
/// current version, and the raw `folder` key when it came in from a folder ("" otherwise).
struct FKPageVersion: Codable, Equatable {
    let version: Int
    let from: Int
    let by: String
    let when: String
    let current: Bool
    let folder: String
}

struct FKPage: Codable, Equatable, Identifiable {
    let id: String
    let title: String
    let kind: String
    let summary: String
    let author: String
    let updated: String
    let approved: String
    let properties: [FKProperty]
    let body: [String]
    let comments: [FKComment]
    /// Live comment threads; absent in fixture state (tolerated as empty).
    let threads: [FKThread]?
    /// Live page history, newest first (fixture pages carry an empty list). Read-only.
    let history: [FKPageVersion]
}

extension FKPage {
    /// Live threads in the order the core gives them (open first, then resolved).
    var threadList: [FKThread] { threads ?? [] }
}

/// One page the live Search screen lists: the page key to open, its title, the matching
/// line (may be empty) and where it lies. `by` and `when` may be empty; the server's
/// order is kept. A line equal to the title is not repeated in the UI.
struct FKSearchResult: Codable, Equatable, Identifiable {
    let key: String
    let title: String
    let line: String
    let by: String
    let when: String
    var id: String { key }
}

/// What the live Search screen shows: the last words searched and the pages found.
/// `total` is the server's total and may exceed `results.count`; `complete` says the
/// server returned every result it had. Absent/null outside the Search screen and in
/// fixture mode.
struct FKSearch: Codable, Equatable {
    let query: String
    let results: [FKSearchResult]
    let total: Int
    let complete: Bool
}

/// One row of the live Journal: what happened, in one line, with the page to open. `day`
/// is the row's group label (Today/Yesterday/a date); `pageKey` is "" when there is no
/// page; `act` is did|learned|not_sure; `by` may be empty.
struct FKJournalEntry: Codable, Equatable, Identifiable {
    let id: String
    let when: String
    let day: String
    let sentence: String
    let act: String
    let by: String
    let title: String
    let pageKey: String
}

/// The live Journal (the activity feed): rows in server order (newest first) and whether
/// the server returned every row it had. Null/absent outside the Journal screen and in
/// fixture mode.
struct FKJournal: Codable, Equatable {
    let entries: [FKJournalEntry]
    let complete: Bool
}

/// One thing on the live Graph: a page, measured value, task, agent, person or mandate.
/// `kind`/`place`/`standing` are raw server values; `pageKey` is the page to open (only
/// for pages) and `value` is set for measured values. Things are in server order.
struct FKGraphThing: Codable, Equatable, Identifiable {
    let key: String
    let title: String
    let kind: String
    let place: String
    let standing: String
    let value: String
    let pageKey: String
    var id: String { key }
}

/// One line on the live Graph: what connects two things, as a ready one-liner.
struct FKGraphLine: Codable, Equatable, Identifiable {
    let id: String
    let sentence: String
    let kind: String
    let fromKey: String
    let fromTitle: String
    let toKey: String
    let toTitle: String
    let behind: Bool
}

/// The live Graph (a reading list of things and connections): server order, the server's
/// total and whether it returned everything. Null/absent outside the Graph and in fixture
/// mode.
struct FKGraph: Codable, Equatable {
    let things: [FKGraphThing]
    let lines: [FKGraphLine]
    let total: Int
    let complete: Bool
}

/// One person or agent in the live Members list: what they may do and what they do now.
/// Read-only rows (there is no page/link key). `kind` is person|agent; `may` is web
/// wording (sees / writes / says yes / looks after it); `you` marks the signed-in person;
/// agents also carry a raw `stands`, a seat `place`, `quiet`/`byHand` flags and a relative
/// `heard` label.
struct FKMember: Codable, Equatable, Identifiable {
    let key: String
    let name: String
    let kind: String
    let role: String
    let may: String
    let you: Bool
    let stands: String
    let place: String
    let quiet: Bool
    let byHand: Bool
    let heard: String
    var id: String { key }
}

/// The live Members list: people first then agents (server order), and whether the server
/// returned every row. Null/absent outside the Members screen and in fixture mode.
struct FKMembers: Codable, Equatable {
    let members: [FKMember]
    let complete: Bool
}

/// One approved policy on the live Trust page.
struct FKTrustPolicy: Codable, Equatable, Identifiable {
    let key: String
    let title: String
    let stands: String
    let standsLabel: String
    let approvedBy: String
    let when: String
    let onlyFor: [String]
    var id: String { key }
}

/// One policy waiting for a yes on the live Trust page.
struct FKTrustWaiting: Codable, Equatable, Identifiable {
    let key: String
    let title: String
    let sentence: String
    let when: String
    let newer: Bool
    let trashed: Bool
    var id: String { key }
}

/// One fixed rule that always needs a person on the live Trust page.
struct FKTrustRule: Codable, Equatable {
    let about: String
    let aboutName: String
    let aboutSays: String
    let words: String
    let needs: String
    let sentence: String
}

/// The live Trust page: approvers, approved policies, policies waiting for a yes and the
/// fixed rules that always need a person (server order). `more` counts further policies
/// not listed. Null/absent outside the Trust screen and in fixture mode.
struct FKTrust: Codable, Equatable {
    let approvers: [String]
    let policies: [FKTrustPolicy]
    let waiting: [FKTrustWaiting]
    let rules: [FKTrustRule]
    let more: Int
    let complete: Bool
}

/// One device key on the live Devices screen: who holds it, what it may do, and when it
/// was made / ends / ended. `you` is the key this session uses; `active` is false once it
/// has ended or is past `ends`.
struct FKDeviceKey: Codable, Equatable, Identifiable {
    let id: String
    /// Display name of the holder (people/ana → Ana, agents/writer → writer).
    let name: String
    /// Raw role: manage, work, approve, read.
    let role: String
    /// Raw kind: hand, ...
    let kind: String
    /// Relative label of when it was made.
    let made: String
    /// Relative label of when it ends, or "".
    let ends: String
    /// Relative label of when it ended, or "".
    let ended: String
    /// True when this is the key the session uses.
    let you: Bool
    /// True when the key has not ended and is not past its ends.
    let active: Bool
}

/// What the live Devices screen reads: the workspace’s keys, yours first.
struct FKDevices: Codable, Equatable {
    let keys: [FKDeviceKey]
    /// The id of the key this session uses.
    let yours: String
    let complete: Bool
}

/// An open live page edit: the raw stored Markdown and title the editor started from.
/// `body` may start with a Markdown heading and may be empty; `version` is the page
/// version read when the editor opened (the `saw` of the save). Null/absent outside the
/// editor and in fixture mode.
struct FKPageEdit: Codable, Equatable {
    let key: String
    let title: String
    let body: String
    let version: Int
}

/// One line on the live Tasks board: a task, who does it, who asked, where it stands.
struct FKTaskLine: Codable, Equatable, Identifiable {
    let key: String
    /// Trimmed title (fallback: the key’s last path segment).
    let title: String
    /// Raw stage: to_do | in_work | waits | done | dropped.
    let whereRaw: String
    /// To do | In work | Waits for a yes | Done | Dropped.
    let whereLabel: String
    /// Display name of who does it (You / Ana / writer / Nobody yet).
    let forName: String
    /// Display name of who asked (You / Ana / writer); may be empty.
    let askedBy: String
    /// Page title, or "" when the task is on no page.
    let pageTitle: String
    /// Up to two made-page titles.
    let made: [String]
    /// How many more made pages than the two shown.
    let madeMore: Int
    /// Raw last day from the server, or "".
    let until: String
    var id: String { key }
    enum CodingKeys: String, CodingKey {
        case key, title, whereRaw = "where", whereLabel, forName, askedBy, pageTitle, made, madeMore, until
    }
}

/// One group of the live Tasks board: You first, then others by name, Nobody yet last.
struct FKTaskGroup: Codable, Equatable, Identifiable {
    let name: String
    /// Lines in server order.
    let lines: [FKTaskLine]
    var id: String { name }
}

/// What the live Tasks list reads (server order for lines, fixed group order).
struct FKTaskBoard: Codable, Equatable {
    let groups: [FKTaskGroup]
    let total: Int
    let complete: Bool
    /// True when the server has more than this first part.
    let more: Bool
}

/// One key and the name of a thing a task refers to.
struct FKTaskRef: Codable, Equatable, Identifiable {
    let key: String
    let title: String
    var id: String { key }
}

/// One version of a task, as "What happened" tells it (oldest first).
struct FKTaskStep: Codable, Equatable {
    let version: Int
    let when: String
    let byName: String
    /// started it | took it | asked | answered | finished it | said yes | gave it back | opened it again | dropped it.
    let action: String
    /// The changed note or answer words; "" when none.
    let words: String
}

/// One task with its goal, what it made, what blocks it and what happened.
struct FKTaskDetail: Codable, Equatable {
    let key: String
    let title: String
    let whereRaw: String
    let whereLabel: String
    /// The goal with a leading title line removed; may hold blank-line paragraphs.
    let goal: String
    let forName: String
    let askedBy: String
    let askedWhen: String
    let pageKey: String
    let pageTitle: String
    let until: String
    let note: String
    let made: [FKTaskRef]
    let blockedBy: [FKTaskRef]
    let needsYes: [FKTaskRef]
    let missing: [FKTaskRef]
    let steps: [FKTaskStep]
    enum CodingKeys: String, CodingKey {
        case key, title, whereRaw = "where", whereLabel, goal, forName, askedBy, askedWhen, pageKey, pageTitle, until, note, made, blockedBy, needsYes, missing, steps
    }
}

struct FKSavedStory: Codable, Equatable {
    let approved: Int
    let refused: Int
    let added: Int
    let note: String
}

struct FKToast: Codable, Equatable {
    let text: String
    let kind: String
}

struct FKStats: Codable, Equatable {
    let waiting: Int
    let tasks: Int
    let news: Int
    let pages: Int
    let approved: Int
    let refused: Int
    let added: Int
}

enum FKScreen: String, Codable {
    case today, inbox, capture, settings, item, page, search, journal, graph, members, trust, tasks, task, edit, devices
    var isRoot: Bool { self == .today || self == .inbox || self == .capture || self == .settings }
    /// Pushed screens slide in like details. Search, Journal, Graph, Members, Trust, Tasks,
    /// Task, Edit and Devices are pushed (Edit from Page, Devices from Settings) and keep
    /// the tab bar visible, with Back in their topbar — the same full-screen live-route
    /// behaviour.
    var isDetail: Bool { self == .item || self == .page || self == .search || self == .journal || self == .graph || self == .members || self == .trust || self == .tasks || self == .task || self == .edit || self == .devices }
}

enum FKTab: String, Codable, CaseIterable, Identifiable {
    case today, inbox, capture, settings
    var id: String { rawValue }
    var title: String {
        switch self {
        case .today: return "Today"
        case .inbox: return "Inbox"
        case .capture: return "Capture"
        case .settings: return "Settings"
        }
    }
}

/// The failure the live transport last saw (absent in fixture state).
struct FKConnectionError: Codable, Equatable {
    let kind: String
    let code: String?
    let message: String
    let retryable: Bool
}

/// The live half of the state. `connection` is present only in live mode; fixture
/// state has no such key and decodes it as nil. The key is never in this struct.
struct FKConnection: Codable, Equatable {
    let mode: String
    let status: String
    let address: String
    let user: String?
    let workspace: String?
    let role: String?
    let pending: Bool
    let error: FKConnectionError?
    let retryable: Bool
    let upto: Int
    let lastSync: String?
}

struct FKAppState: Codable, Equatable {
    let screen: FKScreen
    let tab: FKTab
    let demo: FKDemo
    let greeting: String
    let dateLabel: String
    let selectedDayIndex: Int
    let days: [FKDay]
    let waiting: [FKItem]
    let waitingCount: Int
    let tasks: [FKTask]
    let news: [FKNews]
    let pages: [FKPage]
    let item: FKItem?
    let page: FKPage?
    /// Live Search state; null in fixture mode and outside the Search screen.
    let search: FKSearch?
    /// Live Journal state; null in fixture mode and outside the Journal screen.
    let journal: FKJournal?
    /// Live Graph state; null in fixture mode and outside the Graph screen.
    let graph: FKGraph?
    /// Live Members state; null in fixture mode and outside the Members screen.
    let members: FKMembers?
    /// Live Trust state; null in fixture mode and outside the Trust screen.
    let trust: FKTrust?
    /// Live Tasks board; null in fixture mode and outside the Tasks screen.
    let taskBoard: FKTaskBoard?
    /// Live task detail; null in fixture mode and outside the Task screen.
    let task: FKTaskDetail?
    /// Live page-editor baseline; null in fixture mode and outside the Edit page screen.
    /// The live draft is the shell’s local state — this never changes on a failed save.
    let edit: FKPageEdit?
    /// Live Devices state (the workspace’s keys, yours first); null in fixture mode and
    /// outside the Devices screen.
    let devices: FKDevices?
    let toast: FKToast?
    let savedStory: FKSavedStory
    let stats: FKStats
    /// Present only in live mode (shared AppState shape plus `connection`).
    let connection: FKConnection?
}

extension FKAppState {
    var screenKey: String { screen.rawValue + "-" + tab.rawValue }

    func page(withID id: String?) -> FKPage? {
        guard let id else { return nil }
        return pages.first { $0.id == id }
    }

    var isLive: Bool { connection?.mode == "live" }

    /// Position of the reviewed item in the waiting list, used only for the "2 of 5" marker.
    func waitingPosition(of id: String) -> Int? {
        guard let index = waiting.firstIndex(where: { $0.id == id }) else { return nil }
        return index + 1
    }
}

/// Events accepted by the core (see mobile/mvp/CONTRACT.md).
enum FKAppEvent {
    case tab(FKTab)
    case selectDay(Int)
    case openItem(String)
    case openPage(String)
    case back
    case approve(String)
    case refuse(String)
    case later(String)
    case savePage(title: String, body: String)
    case clearToast
    case reset
    case signOut
    /// Live only: asks the server again. Ignored by the fixture core.
    case refresh
    /// Live only: a no must say what is wrong, so the server can hand it to an agent.
    case refuseWithReason(String, String)
    /// Live only: page threads. A comment starts a thread on the open page; reply,
    /// resolve and reopen act on one thread by id. Fixture mode never sends these.
    case pageComment(String)
    case threadReply(thread: String, text: String)
    case threadResolve(String)
    case threadReopen(String)
    /// Live only: opens the Search screen with an empty search (ready workspaces only).
    case openSearch
    /// Live only: asks the server for pages with these words (Search screen only).
    case find(String)
    /// Live only: opens the Journal (the activity feed); dispatches again on the Journal
    /// to reload it. Fixture mode never sends this.
    case openJournal
    /// Live only: opens the Graph (things and connections); dispatches again on the Graph
    /// to reload it. Fixture mode never sends this.
    case openGraph
    /// Live only: opens the Members list (people + agents); dispatches again on Members
    /// to reload it. Fixture mode never sends this.
    case openMembers
    /// Live only: opens the Trust page (approvers, policies, waiting, rules); dispatches
    /// again on Trust to reload it. Fixture mode never sends this.
    case openTrust
    /// Live only: opens the Tasks list; dispatches again on Tasks to reload it. Fixture
    /// mode never sends this.
    case openTasks
    /// Live only: opens one task by its full `sys/tasks/…` key, from the Tasks list.
    case openTask(String)
    /// Live only: opens the page editor with the newest raw stored title + Markdown and
    /// version. Only from an open page; a no-op while already editing.
    case editPage
    /// Live only: saves the whole page (trimmed title + whole Markdown) with the version
    /// read when the editor opened (`saw`). A conflict leaves the editor open.
    case saveEdit(title: String, body: String)
    /// Live only: leaves the editor for the cached page without a request.
    case cancelEdit
    /// Live only: opens the Devices list from live Settings; dispatches again on Devices
    /// to reload it. Fixture mode never sends this.
    case openDevices
    /// Live only: ends one key by id from the Devices list (never offered for this
    /// device’s own key; the server refuses ending the key you are signed in with).
    case endKey(String)

    var object: [String: Any] {
        switch self {
        case .tab(let tab): return ["type": "tab", "tab": tab.rawValue]
        case .selectDay(let index): return ["type": "selectDay", "index": index]
        case .openItem(let id): return ["type": "openItem", "id": id]
        case .openPage(let id): return ["type": "openPage", "id": id]
        case .back: return ["type": "back"]
        case .approve(let id): return ["type": "approve", "id": id]
        case .refuse(let id): return ["type": "refuse", "id": id]
        case .later(let id): return ["type": "later", "id": id]
        case .savePage(let title, let body): return ["type": "savePage", "title": title, "body": body]
        case .clearToast: return ["type": "clearToast"]
        case .reset: return ["type": "reset"]
        case .signOut: return ["type": "signOut"]
        case .refresh: return ["type": "refresh"]
        case .refuseWithReason(let id, let reason): return ["type": "refuse", "id": id, "reason": reason]
        case .pageComment(let text): return ["type": "pageComment", "text": text]
        case .threadReply(let thread, let text): return ["type": "threadReply", "thread": thread, "text": text]
        case .threadResolve(let thread): return ["type": "threadResolve", "thread": thread]
        case .threadReopen(let thread): return ["type": "threadReopen", "thread": thread]
        case .openSearch: return ["type": "openSearch"]
        case .find(let query): return ["type": "find", "query": query]
        case .openJournal: return ["type": "openJournal"]
        case .openGraph: return ["type": "openGraph"]
        case .openMembers: return ["type": "openMembers"]
        case .openTrust: return ["type": "openTrust"]
        case .openTasks: return ["type": "openTasks"]
        case .openTask(let key): return ["type": "openTask", "task": key]
        case .editPage: return ["type": "editPage"]
        case .saveEdit(let title, let body): return ["type": "saveEdit", "title": title, "body": body]
        case .cancelEdit: return ["type": "cancelEdit"]
        case .openDevices: return ["type": "openDevices"]
        case .endKey(let id): return ["type": "endKey", "id": id]
        }
    }

    var jsonString: String {
        let data = (try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys])) ?? Data("{}".utf8)
        return String(decoding: data, as: UTF8.self)
    }
}
