import SwiftUI
import AppKit

// Live-mode surfaces (mobile/live). Everything here reads the optional `connection`
// object that only live state carries; a fixture store has connection == nil and
// none of these views appear. No URL literals: the address always comes from state.

/// Blocking live surfaces. Signed out shows no workspace data at all; a failed first
/// load has nothing to show but the server's message and Retry.
enum FKLiveBlock: Equatable {
    case signedOut
    case firstLoadError
}

extension FKAppState {
    var liveBlock: FKLiveBlock? {
        guard let connection else { return nil }
        if connection.status == "signedOut" { return .signedOut }
        if connection.status != "ready", connection.lastSync == nil { return .firstLoadError }
        return nil
    }

    /// A non-ready connection after at least one successful load: keep the data,
    /// show the server's message and a Retry action instead of an empty screen.
    var showsLiveErrorBanner: Bool {
        guard let connection else { return false }
        return connection.status != "ready" && connection.status != "signedOut" && connection.lastSync != nil
    }
}

func fkLiveStatusLabel(_ status: String) -> String {
    switch status {
    case "loading": return "Connecting"
    case "ready": return "Connected"
    case "signedOut": return "Signed out"
    case "offline": return "Offline"
    case "forbidden": return "Not allowed"
    case "invalid": return "Refused by the server"
    case "version": return "Version mismatch"
    case "busy": return "Server busy"
    case "network": return "Network problem"
    case "notFound": return "Not found"
    case "server": return "Server problem"
    default: return status.isEmpty ? "Unknown" : status.prefix(1).uppercased() + status.dropFirst()
    }
}

func fkLiveErrorTitle(_ status: String) -> String {
    switch status {
    case "loading": return "Connecting to the server…"
    case "offline", "network": return "The server didn’t answer"
    case "forbidden": return "This key can’t see this workspace"
    case "version": return "The app and server don’t match"
    case "busy": return "The server is busy"
    case "notFound": return "The workspace wasn’t found"
    case "invalid": return "The server refused the request"
    case "server": return "The server had a problem"
    case "signedOut": return "You’re signed out"
    default: return "Can’t reach the server"
    }
}

func fkLiveErrorFallback(_ status: String) -> String {
    switch status {
    case "loading": return "The workspace is still loading."
    case "busy": return "It is busy right now. Try again in a moment."
    case "forbidden": return "This key is not allowed to read this workspace."
    case "version": return "Update the app or the server so both use the same version."
    case "notFound": return "Check the server address and the workspace name."
    case "invalid": return "The server did not accept this request."
    case "server": return "The server stopped while answering. Try again."
    default: return "Check the address, and whether the server is running, then try again."
    }
}

/// Error banner for a failed refresh when earlier data is still on screen.
struct FKConnectionBanner: View {
    @ObservedObject var store: AppStore
    let p: FKP

    var body: some View {
        if let connection = store.state.connection, store.state.showsLiveErrorBanner {
            let message = connection.error?.message ?? fkLiveErrorFallback(connection.status)
            VStack(alignment: .leading, spacing: 6) {
                HStack(alignment: .top, spacing: 8) {
                    FKIcon(name: .info, size: 15, color: p.ink, lineWidth: 1.9).padding(.top, 1)
                    Text(message)
                        .font(FKType.helper.font)
                        .foregroundColor(p.ink)
                        .lineSpacing(3)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                }
                HStack(spacing: 8) {
                    Text("Live · \(fkLiveStatusLabel(connection.status)) · showing the last loaded workspace")
                        .font(.system(size: 12))
                        .foregroundColor(p.ink.opacity(0.78))
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                    Spacer(minLength: 4)
                    FKButton(
                        title: connection.pending ? "Retrying…" : "Retry",
                        icon: .reset,
                        kind: .secondary,
                        height: 44,
                        isEnabled: !connection.pending,
                        a11yHint: "Asks the server again",
                        p: p
                    ) {
                        store.retryConnection()
                    }
                }
            }
            .padding(.horizontal, 14)
            .padding(.vertical, 10)
            .background(RoundedRectangle(cornerRadius: 12, style: .continuous).fill(p.yellow))
            .padding(.horizontal, 18)
            .padding(.top, 2)
            .padding(.bottom, 8)
            .accessibilityElement(children: .contain)
        }
    }
}

/// Blocking signed-out screen: no workspace data, no tab bar. The key is no longer
/// accepted; the only recovery is restarting the app with a valid key.
struct FKLiveSignedOutScreen: View {
    @ObservedObject var store: AppStore
    let p: FKP

    var body: some View {
        VStack(spacing: 0) {
            Spacer(minLength: 0)
            VStack(spacing: 12) {
                ZStack {
                    RoundedRectangle(cornerRadius: 16, style: .continuous).fill(p.grey)
                    FKIcon(name: .lock, size: 30, color: p.soft, lineWidth: 1.7)
                }
                .frame(width: 64, height: 64)
                .accessibilityHidden(true)
                Text("You’re signed out")
                    .font(FKType.detailTitle.font)
                    .foregroundColor(p.ink)
                    .multilineTextAlignment(.center)
                    .accessibilityAddTraits(.isHeader)
                Text("This key isn’t accepted. Restart the app with a valid key to keep reviewing.")
                    .font(FKType.body.font)
                    .foregroundColor(p.soft)
                    .multilineTextAlignment(.center)
                    .lineSpacing(4)
                    .fixedSize(horizontal: false, vertical: true)
                if let address = store.state.connection?.address, !address.isEmpty {
                    Text("Server: \(address)")
                        .font(.system(size: 13, weight: .medium))
                        .foregroundColor(p.soft)
                        .multilineTextAlignment(.center)
                        .padding(.top, 2)
                        .accessibilityLabel("Server address \(address)")
                }
                FKButton(
                    title: "Quit app",
                    kind: .primary,
                    fullWidth: true,
                    height: 48,
                    a11yHint: "Closes the app so it can be started again with a valid key",
                    p: p
                ) {
                    if NSApp != nil { NSApp.terminate(nil) }
                }
                .padding(.top, 12)
            }
            .padding(.horizontal, 30)
            .frame(maxWidth: 420)
            Spacer(minLength: 0)
            Text("No workspace data is shown while signed out.")
                .font(FKType.meta.font)
                .foregroundColor(p.soft)
                .multilineTextAlignment(.center)
                .padding(.horizontal, 24)
                .padding(.bottom, 22)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(p.bg)
    }
}

/// Blocking first-load error: the server's own message plus Retry (dispatch refresh).
struct FKLiveErrorScreen: View {
    @ObservedObject var store: AppStore
    let p: FKP

    private var connection: FKConnection? { store.state.connection }
    private var status: String { connection?.status ?? "server" }
    private var message: String { connection?.error?.message ?? fkLiveErrorFallback(status) }

    /// Do not repeat the address when the server message already names it (L-03).
    private var addressLine: String? {
        guard let address = connection?.address, !address.isEmpty else { return nil }
        return message.contains(address) ? nil : address
    }

    /// Retry only makes sense when the kind is retryable; say so when it cannot help.
    private var note: String {
        if connection?.retryable == false {
            return "Retrying will repeat this answer. To change the address or key, quit and start the app again."
        }
        return "Nothing has been loaded yet, so there is no workspace data to show. To change the address or key, quit and start the app again."
    }

    var body: some View {
        VStack(spacing: 0) {
            Spacer(minLength: 0)
            VStack(spacing: 12) {
                ZStack {
                    RoundedRectangle(cornerRadius: 16, style: .continuous).fill(p.red)
                    FKIcon(name: .x, size: 28, color: p.ink, lineWidth: 1.9)
                }
                .frame(width: 64, height: 64)
                .accessibilityHidden(true)
                Text(fkLiveErrorTitle(status))
                    .font(.system(size: 23, weight: .bold))
                    .foregroundColor(p.ink)
                    .multilineTextAlignment(.center)
                    .fixedSize(horizontal: false, vertical: true)
                    .accessibilityAddTraits(.isHeader)
                Text(message)
                    .font(.system(size: 15.5))
                    .foregroundColor(p.soft)
                    .multilineTextAlignment(.center)
                    .lineSpacing(4)
                    .fixedSize(horizontal: false, vertical: true)
                HStack(spacing: 6) {
                    FKTag(text: "Live · \(fkLiveStatusLabel(status))", tone: .grey, p: p)
                    if connection?.pending == true {
                        FKTag(text: "Retrying", tone: .yellow, p: p)
                    }
                }
                .padding(.top, 2)
                if let address = addressLine {
                    Text(address)
                        .font(.system(size: 13, weight: .medium))
                        .foregroundColor(p.soft)
                        .multilineTextAlignment(.center)
                        .accessibilityLabel("Server address \(address)")
                }
                FKButton(
                    title: connection?.pending == true ? "Retrying…" : "Retry",
                    icon: .reset,
                    kind: .primary,
                    fullWidth: true,
                    height: 48,
                    isEnabled: connection?.pending != true,
                    a11yHint: "Asks the server again",
                    p: p
                ) {
                    store.retryConnection()
                }
                .padding(.top, 10)
                Text(note)
                    .font(FKType.meta.font)
                    .foregroundColor(p.soft)
                    .multilineTextAlignment(.center)
                    .lineSpacing(3)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .padding(.horizontal, 28)
            .frame(maxWidth: 420)
            Spacer(minLength: 0)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(p.bg)
    }
}

/// Live refusal sheet. The real server requires a no to say what is wrong, so this
/// replaces the fixture confirm alert in live mode: Refuse stays disabled until a
/// non-empty reason is typed and only then dispatches {type:refuse,id,reason}.
struct FKLiveRefuseSheet: View {
    @ObservedObject var store: AppStore
    let target: FKRefuseTarget
    let p: FKP

    private var reasonOK: Bool { !store.trimmedRefusalReason.isEmpty }

    var body: some View {
        ZStack(alignment: .bottom) {
            p.scrim
                .ignoresSafeArea()
                .contentShape(Rectangle())
                .onTapGesture { store.dismissLiveRefuse() }
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 11) {
                HStack(alignment: .center, spacing: 8) {
                    Text("What is wrong?")
                        .font(.system(size: 20, weight: .bold))
                        .foregroundColor(p.ink)
                        .accessibilityAddTraits(.isHeader)
                    Spacer(minLength: 4)
                    FKIconButton(icon: .x, label: "Cancel refusal", p: p) { store.dismissLiveRefuse() }
                }
                Text("“\(target.title)” will be recorded as refused. Say what is wrong so an agent can fix it.")
                    .font(FKType.summary.font)
                    .foregroundColor(p.soft)
                    .lineSpacing(3)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
                VStack(alignment: .leading, spacing: 6) {
                    // Persistent visible label; the placeholder is a hint, not the label.
                    Text("What is wrong")
                        .font(FKType.label.font)
                        .foregroundColor(p.soft)
                    ZStack(alignment: .topLeading) {
                        FKReasonEditor(text: $store.refusalReason, p: p)
                            .frame(height: 96)
                            .background(RoundedRectangle(cornerRadius: 10, style: .continuous).fill(p.side))
                            .overlay(RoundedRectangle(cornerRadius: 10, style: .continuous).strokeBorder(p.soft, lineWidth: 1))
                            .accessibilityLabel("What is wrong")
                            .accessibilityHint("Required before a refusal is sent. Press Command-Return to send the refusal, or Escape to cancel.")
                        if store.refusalReason.isEmpty {
                            Text("Say what is wrong")
                                .font(FKType.body.font)
                                .foregroundColor(p.soft)
                                .padding(.horizontal, 15)
                                .padding(.vertical, 13)
                                .allowsHitTesting(false)
                                .accessibilityHidden(true)
                        }
                    }
                }
                HStack(spacing: 5) {
                    FKIcon(name: reasonOK ? .check : .info, size: 13, color: reasonOK ? p.soft : p.ink, lineWidth: 1.9)
                    Text(reasonOK ? "The reason is sent with your refusal." : "A reason is required before the refusal is sent.")
                        .font(.system(size: 13.5, weight: reasonOK ? .regular : .semibold))
                        .foregroundColor(reasonOK ? p.soft : p.ink)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                }
                .accessibilityElement(children: .combine)
                HStack(spacing: 10) {
                    FKButton(title: "Cancel", kind: .secondary, height: 44, p: p) { store.dismissLiveRefuse() }
                    FKButton(
                        title: "Refuse",
                        icon: .x,
                        kind: .danger,
                        fullWidth: true,
                        height: 44,
                        isEnabled: store.canConfirmLiveRefuse,
                        a11yHint: "Sends the refusal and your reason to the server",
                        p: p
                    ) {
                        store.confirmLiveRefuse()
                    }
                    .keyboardShortcut(.return, modifiers: .command)
                }
                .padding(.top, 2)
            }
            .padding(.horizontal, 18)
            .padding(.top, 14)
            .padding(.bottom, 18)
            .background(RoundedRectangle(cornerRadius: 18, style: .continuous).fill(p.bg))
            .overlay(RoundedRectangle(cornerRadius: 18, style: .continuous).strokeBorder(p.line, lineWidth: 1))
            .shadow(color: p.shadow, radius: 24, x: 0, y: 10)
            .padding(.horizontal, 8)
            .padding(.bottom, 14)
            .accessibilityElement(children: .contain)
            .accessibilityAddTraits(.isModal)
        }
        .transition(.opacity)
    }
}

/// Live page-thread composer for Add a comment and Reply. Same modal discipline as the
/// refusal sheet: scrim + bottom card, AppKit editor (auto-focus, 2 pt act ring), Cancel
/// plus a primary button disabled while the trimmed text is empty, Escape/Cancel close
/// without sending, Cmd+Return posts. RootView disables and hides the shell behind it.
struct FKThreadComposerSheet: View {
    @ObservedObject var store: AppStore
    let composer: FKThreadComposer
    let p: FKP

    private var canSubmit: Bool { !store.trimmedThreadDraft.isEmpty && !store.actionLocked }
    private var pageTitle: String { store.state.page?.title ?? "this page" }
    private var isComment: Bool {
        if case .comment = composer { return true }
        return false
    }
    private var fieldLabel: String { isComment ? "Comment" : "Reply" }
    private var placeholder: String { isComment ? "Write a comment" : "Write a reply" }
    private var closeLabel: String { isComment ? "Cancel comment" : "Cancel reply" }
    private var helper: String {
        if !canSubmit { return "Write something first." }
        return isComment ? "Posts as a new thread on this page." : "Adds your reply to this thread."
    }

    var body: some View {
        ZStack(alignment: .bottom) {
            p.scrim
                .ignoresSafeArea()
                .contentShape(Rectangle())
                .onTapGesture { store.dismissThreadComposer() }
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 11) {
                HStack(alignment: .center, spacing: 8) {
                    Text(composer.title)
                        .font(.system(size: 20, weight: .bold))
                        .foregroundColor(p.ink)
                        .accessibilityAddTraits(.isHeader)
                    Spacer(minLength: 4)
                    FKIconButton(icon: .x, label: closeLabel, p: p) { store.dismissThreadComposer() }
                }
                context
                VStack(alignment: .leading, spacing: 6) {
                    Text(fieldLabel)
                        .font(FKType.label.font)
                        .foregroundColor(p.soft)
                    ZStack(alignment: .topLeading) {
                        FKReasonEditor(
                            text: $store.threadDraft,
                            p: p,
                            label: fieldLabel,
                            hint: "Write something first. Press Command-Return to post, or Escape to cancel."
                        )
                        .frame(height: 96)
                        .background(RoundedRectangle(cornerRadius: 10, style: .continuous).fill(p.side))
                        .overlay(RoundedRectangle(cornerRadius: 10, style: .continuous).strokeBorder(p.soft, lineWidth: 1))
                        .accessibilityLabel(fieldLabel)
                        .accessibilityHint("Write something first. Press Command-Return to post, or Escape to cancel.")
                        if store.threadDraft.isEmpty {
                            Text(placeholder)
                                .font(FKType.body.font)
                                .foregroundColor(p.soft)
                                .padding(.horizontal, 15)
                                .padding(.vertical, 13)
                                .allowsHitTesting(false)
                                .accessibilityHidden(true)
                        }
                    }
                }
                HStack(spacing: 5) {
                    FKIcon(name: canSubmit ? .check : .info, size: 13, color: canSubmit ? p.soft : p.ink, lineWidth: 1.9)
                    Text(helper)
                        .font(.system(size: 13.5, weight: canSubmit ? .regular : .semibold))
                        .foregroundColor(canSubmit ? p.soft : p.ink)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                }
                .accessibilityElement(children: .combine)
                HStack(spacing: 10) {
                    FKButton(title: "Cancel", kind: .secondary, height: 44, p: p) { store.dismissThreadComposer() }
                    FKButton(
                        title: composer.primaryTitle,
                        icon: .check,
                        kind: .primary,
                        fullWidth: true,
                        height: 44,
                        isEnabled: canSubmit,
                        a11yHint: isComment ? "Posts the comment as a new thread" : "Posts the reply to this thread",
                        p: p
                    ) {
                        store.submitThreadComposer()
                    }
                    .keyboardShortcut(.return, modifiers: .command)
                }
                .padding(.top, 2)
            }
            .padding(.horizontal, 18)
            .padding(.top, 14)
            .padding(.bottom, 18)
            .background(RoundedRectangle(cornerRadius: 18, style: .continuous).fill(p.bg))
            .overlay(RoundedRectangle(cornerRadius: 18, style: .continuous).strokeBorder(p.line, lineWidth: 1))
            .shadow(color: p.shadow, radius: 24, x: 0, y: 10)
            .padding(.horizontal, 8)
            .padding(.bottom, 14)
            .accessibilityElement(children: .contain)
            .accessibilityAddTraits(.isModal)
        }
        .transition(.opacity)
    }

    @ViewBuilder
    private var context: some View {
        switch composer {
        case .comment:
            Text("Starts a new thread on “\(pageTitle)”.")
                .font(FKType.summary.font)
                .foregroundColor(p.soft)
                .lineSpacing(3)
                .multilineTextAlignment(.leading)
                .fixedSize(horizontal: false, vertical: true)
        case .reply(_, let author, let firstText):
            VStack(alignment: .leading, spacing: 4) {
                Text("Replying to \(author)")
                    .font(.system(size: 14.5, weight: .semibold))
                    .foregroundColor(p.ink)
                    .fixedSize(horizontal: false, vertical: true)
                if !firstText.isEmpty {
                    Text("“\(firstText)”")
                        .font(.system(size: 14))
                        .foregroundColor(p.soft)
                        .lineSpacing(3)
                        .lineLimit(2)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                }
            }
        }
    }
}
