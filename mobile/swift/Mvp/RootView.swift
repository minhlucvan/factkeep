import SwiftUI
import AppKit

/// Announces a core toast to assistive technology (best effort; static checks only).
func fkAnnounce(_ text: String) {
    guard NSApp != nil else { return }
    NSAccessibility.post(
        element: NSApp as Any,
        notification: .announcementRequested,
        userInfo: [
            .announcement: text,
            .priority: NSAccessibilityPriorityLevel.high.rawValue,
        ]
    )
}

struct FKRootView: View {
    @ObservedObject var store: AppStore
    @Environment(\.colorScheme) private var colorScheme
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    private var p: FKP { FKP(dark: colorScheme == .dark) }
    private var state: FKAppState { store.state }

    // Toast sits above the persistent tab bar, and above Review's action bar
    // or Capture's Save bar when those are on screen.
    private var toastBottomInset: CGFloat {
        var inset: CGFloat = 57 + 12
        if state.screen == .item { inset += 120 }
        if state.screen == .capture { inset += 69 }
        // The editor has a pinned Save page bar like Capture, so a toast sits above it.
        if state.screen == .edit { inset += 69 }
        return inset
    }

    // Design section 7.1: Reduce Motion degrades push/pop and toast to a fade/cut.
    private var screenTransition: AnyTransition {
        if reduceMotion { return .opacity }
        return .asymmetric(
            insertion: .opacity.combined(with: .offset(x: state.screen.isDetail ? 24 : 0, y: 0)),
            removal: .opacity
        )
    }

    private var toastTransition: AnyTransition {
        reduceMotion ? .opacity : .opacity.combined(with: .offset(y: 8))
    }

    private var changeAnimation: Animation? { reduceMotion ? nil : FKMotion.change }
    private var toastAnimation: Animation? { reduceMotion ? nil : FKMotion.toast }

    @ViewBuilder
    private var shell: some View {
        if let block = state.liveBlock {
            // Live blocking surfaces replace the whole shell (no tabs, no workspace data).
            Group {
                switch block {
                case .signedOut: FKLiveSignedOutScreen(store: store, p: p)
                case .firstLoadError: FKLiveErrorScreen(store: store, p: p)
                }
            }
            .transition(.opacity)
        } else {
            // Round 20: when UiTree mode is on and the core has a tree for the current
            // screen (Today or Devices), FKUiTreeScreen renders the whole screen including
            // its own tab bar from tree.tabbar; every other screen stays legacy. Off = the
            // legacy screen + FKTabBar exactly as before.
            VStack(spacing: 0) {
                ZStack {
                    if let tree = uiTreeForCurrentScreen {
                        FKUiTreeScreen(store: store, p: p, tree: tree) { action in
                            store.handleUiAction(action)
                        }
                    } else {
                        screenContent
                    }
                }
                .id(state.screenKey)
                .transition(screenTransition)
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
                .clipped()
                if uiTreeForCurrentScreen == nil {
                    FKTabBar(state: state, p: p) { tab in store.selectTab(tab) }
                }
            }
            .transition(.opacity)
        }
    }

    var body: some View {
        ZStack(alignment: .bottom) {
            p.bg.ignoresSafeArea()
            // A live sheet (refusal reason or thread composer) is a true modal: while it
            // is open the shell behind it (Review/Page, action bar, tab bar) is disabled,
            // cannot be hit and is hidden from accessibility. The sheet is a sibling.
            shell
                .disabled(store.isModalOpen)
                .allowsHitTesting(!store.isModalOpen)
                .accessibilityHidden(store.isModalOpen)
            if let toast = state.toast, state.liveBlock == nil, !store.isModalOpen {
                FKToastView(toast: toast, p: p) { store.clearToast() }
                    .padding(.horizontal, 18)
                    .padding(.bottom, toastBottomInset)
                    .transition(toastTransition)
            }
            if let target = store.liveRefuseTarget {
                FKLiveRefuseSheet(store: store, target: target, p: p)
            } else if let composer = store.threadComposer {
                FKThreadComposerSheet(store: store, composer: composer, p: p)
            }
        }
        .background(p.bg)
        .animation(changeAnimation, value: state.screenKey)
        .animation(toastAnimation, value: state.toast?.text)
        .animation(changeAnimation, value: state.liveBlock)
        .animation(toastAnimation, value: store.liveRefuseTarget)
        .animation(toastAnimation, value: store.threadComposer)
        .alert(
            Text(store.dialog?.title ?? ""),
            isPresented: Binding(
                get: { store.dialog != nil },
                set: { if !$0 { store.dismissDialog() } }
            ),
            presenting: store.dialog
        ) { dialog in
            Button("Cancel", role: .cancel) { store.dismissDialog() }
                .keyboardShortcut(.defaultAction)
            Button(dialog.confirmTitle, role: .destructive) { store.confirmDialog() }
        } message: { dialog in
            Text(dialog.message)
        }
        .onChange(of: state.toast?.text) { _, newValue in
            if let newValue, !newValue.isEmpty { fkAnnounce(newValue) }
        }
        .onChange(of: state.liveBlock) { _, _ in announceLiveState() }
        .onChange(of: state.showsLiveErrorBanner) { _, shown in if shown { announceLiveState() } }
        .onChange(of: store.liveRefuseTarget) { _, target in
            if let target {
                fkAnnounce("What is wrong? “\(target.title)” will be recorded as refused. Say what is wrong so an agent can fix it.")
            }
        }
        .onChange(of: store.threadComposer) { _, composer in
            switch composer {
            case .comment:
                fkAnnounce("Add a comment. Starts a new thread on this page.")
            case .reply(_, let author, _):
                fkAnnounce("Reply. Replying to \(author).")
            case .none:
                break
            }
        }
        .onChange(of: state.screen) { _, screen in
            // Entering Search or coming Back from a result: mirror the core's query in the
            // field and announce the screen + the status line it shows.
            if screen == .search {
                store.syncSearchFieldFromState()
                fkAnnounce("Search. \(fkSearchStatusText(store.state.search))")
            }
            // Entering Journal or coming Back from a row: announce the screen + row count.
            if screen == .journal {
                fkAnnounce("Journal. \(fkJournalStatusText(store.state.journal))")
            }
            // Entering Graph or coming Back from a thing: announce the screen + counts.
            if screen == .graph {
                fkAnnounce("Graph. \(fkGraphStatusText(store.state.graph))")
            }
            // Entering Members: announce the screen + the member count.
            if screen == .members {
                fkAnnounce("Members. \(fkMembersStatusText(store.state.members))")
            }
            // Entering Trust: announce the screen + the always-needs-a-person rule count.
            if screen == .trust {
                fkAnnounce("Trust. \(fkTrustStatusText(store.state.trust))")
            }
            // Entering Tasks (or coming Back from a task): announce the screen + task count.
            if screen == .tasks {
                fkAnnounce("Tasks. \(fkTasksStatusText(store.state.taskBoard))")
            }
            // Entering a Task: announce the screen + the task title.
            if screen == .task, let task = store.state.task {
                fkAnnounce("Task. \(task.title).")
            }
            // Entering the editor: announce the screen + the version the draft is based on.
            if screen == .edit {
                fkAnnounce(fkEditAnnouncement(store.state.edit))
            }
            // Entering Devices: announce the screen + the key count.
            if screen == .devices {
                fkAnnounce("Devices. \(fkDevicesStatusText(store.state.devices))")
            }
        }
        .onChange(of: state.search) { _, search in
            // A find finished: announce the same status the screen now shows. The warn
            // toast on a failed find is announced by the toast handler above.
            guard state.screen == .search, let search, !search.query.isEmpty else { return }
            fkAnnounce(fkSearchStatusText(search))
        }
        .onChange(of: state.journal) { old, new in
            // openJournal again on the Journal reloads it in place: announce the new count.
            // (Entering the Journal is announced by the screen handler; oldValue is nil then.)
            guard state.screen == .journal, old != nil else { return }
            fkAnnounce(fkJournalStatusText(new))
        }
        .onChange(of: state.graph) { old, new in
            // openGraph again on the Graph reloads it in place: announce the new counts.
            // (Entering the Graph is announced by the screen handler; oldValue is nil then.)
            guard state.screen == .graph, old != nil else { return }
            fkAnnounce(fkGraphStatusText(new))
        }
        .onChange(of: state.members) { old, new in
            // openMembers again on Members reloads it in place: announce the new count.
            // (Entering Members is announced by the screen handler; oldValue is nil then.)
            guard state.screen == .members, old != nil else { return }
            fkAnnounce(fkMembersStatusText(new))
        }
        .onChange(of: state.trust) { old, new in
            // openTrust again on Trust reloads it in place: announce the new rule count.
            // (Entering Trust is announced by the screen handler; oldValue is nil then.)
            guard state.screen == .trust, old != nil else { return }
            fkAnnounce(fkTrustStatusText(new))
        }
        .onChange(of: state.taskBoard) { old, new in
            // openTasks again on Tasks reloads it in place: announce the new count.
            // (Entering Tasks is announced by the screen handler; oldValue is nil then.)
            guard state.screen == .tasks, old != nil else { return }
            fkAnnounce(fkTasksStatusText(new))
        }
        .onAppear {
            store.animationsEnabled = !reduceMotion
            announceLiveState()
        }
        .onChange(of: reduceMotion) { _, reduced in store.animationsEnabled = !reduced }
    }

    /// Announces blocking live states and the refresh banner when they appear (L-04).
    /// Moving focus onto a SwiftUI heading without @FocusState is not available on this
    /// host; the announcement plus the disabled/hidden shell is the best effort here.
    private func announceLiveState() {
        if let block = state.liveBlock {
            switch block {
            case .signedOut:
                fkAnnounce("You’re signed out. This key isn’t accepted. No workspace data is shown while signed out. Restart the app with a valid key to keep reviewing.")
            case .firstLoadError:
                let title = fkLiveErrorTitle(state.connection?.status ?? "server")
                let message = state.connection?.error?.message ?? ""
                fkAnnounce("\(title). \(message) Retry is available.")
            }
            return
        }
        if state.showsLiveErrorBanner, let connection = state.connection {
            let message = connection.error?.message ?? fkLiveErrorFallback(connection.status)
            fkAnnounce("\(message) Showing the last loaded workspace. Retry is available.")
        }
    }

    /// Round 20: the UiTree that replaces the current screen — only Today or Devices, only
    /// when --ui-tree is on and the core's tree is migrated (not the "legacy" marker) and is
    /// for the current screen. nil → legacy view.
    private var uiTreeForCurrentScreen: UiTree? {
        guard store.uiTreeEnabled, let tree = store.uiTree, tree.renderer != "legacy" else { return nil }
        guard state.screen == .today || state.screen == .devices else { return nil }
        guard tree.screen == state.screen.rawValue else { return nil }
        return tree
    }

    @ViewBuilder
    private var screenContent: some View {
        switch state.screen {
        case .today: FKTodayScreen(store: store, p: p)
        case .inbox: FKInboxScreen(store: store, p: p)
        case .capture: FKCaptureScreen(store: store, p: p)
        case .settings: FKSettingsScreen(store: store, p: p)
        case .item: FKReviewScreen(store: store, p: p)
        case .page: FKPageScreen(store: store, p: p)
        case .search: FKSearchScreen(store: store, p: p)
        case .journal: FKJournalScreen(store: store, p: p)
        case .graph: FKGraphScreen(store: store, p: p)
        case .members: FKMembersScreen(store: store, p: p)
        case .trust: FKTrustScreen(store: store, p: p)
        case .tasks: FKTasksScreen(store: store, p: p)
        case .task: FKTaskScreen(store: store, p: p)
        case .edit: FKEditScreen(store: store, p: p)
        case .devices: FKDevicesScreen(store: store, p: p)
        }
    }
}
