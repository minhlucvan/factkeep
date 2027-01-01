import SwiftUI

extension FKAppearance {
    var iconName: FKIconName {
        switch self {
        case .system: return .monitor
        case .light: return .sun
        case .dark: return .moon
        }
    }
}

struct FKSettingsScreen: View {
    @ObservedObject var store: AppStore
    let p: FKP

    private var state: FKAppState { store.state }
    private var isLive: Bool { store.isLive }
    private var conn: FKConnection? { state.connection }

    private var serverTag: String {
        guard isLive, let conn else { return "Not connected" }
        return conn.status == "ready" ? "Connected" : fkLiveStatusLabel(conn.status)
    }

    private var serverTagTone: FKTone {
        guard isLive, let conn else { return .grey }
        if conn.status == "ready" { return .green }
        return (conn.status == "loading" || conn.status == "busy") ? .yellow : .red
    }

    private var roleLabel: String {
        guard let role = conn?.role, !role.isEmpty else { return "—" }
        return role.prefix(1).uppercased() + role.dropFirst()
    }

    var body: some View {
        VStack(spacing: 0) {
            FKTopBar(p: p, title: "Settings", isHeading: true)
            FKConnectionBanner(store: store, p: p)
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    workspaceSection
                    activitySection
                    demoSection
                    appearanceSection
                    caveatCard
                    footer
                }
                .padding(.horizontal, 18)
                .padding(.top, 8)
                .padding(.bottom, 26)
            }
            .scrollIndicators(.never)
        }
        .background(p.bg)
    }

    private var workspaceSection: some View {
        VStack(alignment: .leading, spacing: 10) {
            FKSectionHeader(title: isLive ? "Live workspace" : "Demo workspace", p: p)
            FKCard(p: p) {
                VStack(spacing: 0) {
                    infoRow(icon: .leaf, label: "Workspace", value: conn?.workspace ?? state.demo.workspace)
                    FKHairline(p: p, leading: 14)
                    infoRow(icon: .person, label: isLive ? "User" : "Person", value: conn?.user ?? state.demo.person)
                    FKHairline(p: p, leading: 14)
                    infoRow(icon: .server, label: "Server", value: conn?.address ?? state.demo.server, tag: serverTag, tagTone: serverTagTone)
                    if isLive {
                        FKHairline(p: p, leading: 14)
                        infoRow(icon: .agents, label: "Role", value: roleLabel)
                        FKHairline(p: p, leading: 14)
                        infoRow(icon: .clock, label: "Last sync", value: conn?.lastSync ?? "Not yet")
                    }
                    FKHairline(p: p, leading: 14)
                    HStack(alignment: .top, spacing: 8) {
                        FKIcon(name: .info, size: 15, color: p.soft, lineWidth: 1.8).padding(.top, 2)
                        Text(state.demo.note.isEmpty ? (isLive ? "Live server workspace." : "Demo fixture.") : state.demo.note)
                            .font(FKType.helper.font)
                            .foregroundColor(p.soft)
                            .lineSpacing(3)
                            .multilineTextAlignment(.leading)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding(.horizontal, 14)
                    .padding(.vertical, 11)
                }
            }
        }
    }

    private func infoRow(icon: FKIconName, label: String, value: String, tag: String? = nil, tagTone: FKTone = .grey) -> some View {
        HStack(alignment: .top, spacing: 10) {
            FKIcon(name: icon, size: 17, color: p.soft, lineWidth: 1.8).padding(.top, 2)
            Text(label)
                .font(FKType.summary.font)
                .foregroundColor(p.soft)
                .frame(minWidth: 82, alignment: .leading)
            VStack(alignment: .leading, spacing: 4) {
                Text(value)
                    .font(FKType.value.font)
                    .foregroundColor(p.ink)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
                if let tag {
                    FKTag(text: tag, tone: tagTone, p: p)
                }
            }
            Spacer(minLength: 0)
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 10)
        .accessibilityElement(children: .combine)
        .accessibilityLabel("\(label): \(value)" + (tag.map { ", \($0)" } ?? ""))
    }

    private var activitySection: some View {
        VStack(alignment: .leading, spacing: 10) {
            FKSectionHeader(title: "Activity", p: p)
            FKCard(p: p) {
                VStack(alignment: .leading, spacing: 0) {
                    HStack(alignment: .top, spacing: 0) {
                        VStack(spacing: 0) {
                            statCell("Waiting", state.stats.waiting)
                            FKHairline(p: p, leading: 14)
                            statCell("Tasks", state.stats.tasks)
                            FKHairline(p: p, leading: 14)
                            statCell("News", state.stats.news)
                            FKHairline(p: p, leading: 14)
                            statCell("Pages", state.stats.pages)
                        }
                        Rectangle().fill(p.line).frame(width: 1)
                        VStack(spacing: 0) {
                            statCell("Approved", state.stats.approved)
                            FKHairline(p: p, leading: 14)
                            statCell("Refused", state.stats.refused)
                            FKHairline(p: p, leading: 14)
                            statCell("Added", state.stats.added)
                            Spacer(minLength: 0)
                        }
                    }
                    .padding(.vertical, 4)
                    if isLive {
                        FKHairline(p: p, leading: 14)
                        Text("Approved, Refused and Added count this session on this Mac only.")
                            .font(FKType.helper.font)
                            .foregroundColor(p.soft)
                            .lineSpacing(3)
                            .multilineTextAlignment(.leading)
                            .fixedSize(horizontal: false, vertical: true)
                            .padding(.horizontal, 14)
                            .padding(.top, 10)
                            .padding(.bottom, 12)
                    }
                    if !state.savedStory.note.isEmpty {
                        FKHairline(p: p, leading: 14)
                        Text(state.savedStory.note)
                            .font(FKType.helper.font)
                            .foregroundColor(p.soft)
                            .lineSpacing(3)
                            .multilineTextAlignment(.leading)
                            .fixedSize(horizontal: false, vertical: true)
                            .padding(.horizontal, 14)
                            .padding(.top, 10)
                            .padding(.bottom, 12)
                    }
                }
            }
        }
        .padding(.top, 28)
    }

    private func statCell(_ label: String, _ value: Int) -> some View {
        HStack(alignment: .firstTextBaseline, spacing: 6) {
            Text(label)
                .font(FKType.helper.font)
                .foregroundColor(p.soft)
            Spacer(minLength: 4)
            Text("\(value)")
                .font(FKType.deviceName.font)
                .monospacedDigit()
                .foregroundColor(p.ink)
        }
        .padding(.horizontal, 14)
        .frame(minHeight: 40)
        .accessibilityElement(children: .combine)
        .accessibilityLabel("\(label): \(value)")
    }

    private var demoSection: some View {
        VStack(alignment: .leading, spacing: 10) {
            FKSectionHeader(title: isLive ? "Live session" : "Demo", p: p)
            FKCard(p: p) {
                VStack(spacing: 0) {
                    if isLive {
                        // Live session card (polish §4): Reload from server, Devices & keys,
                        // Sign out as grouped rows with inset hairlines.
                        FKListButton(
                            icon: .reset,
                            title: "Reload from server",
                            subline: "Fetches the workspace again.",
                            tone: .grey,
                            p: p
                        ) { store.reloadFromServer() }
                        FKHairline(p: p, leading: 14, trailing: 14)
                        FKListButton(
                            icon: .lock,
                            title: "Devices & keys",
                            subline: "This device and the other keys in this space.",
                            a11yHint: "Opens devices",
                            p: p
                        ) { store.openDevices() }
                        FKHairline(p: p, leading: 14, trailing: 14)
                        // Sign out clears the session to the signed-out screen and forgets
                        // this device’s saved Keychain key.
                        FKListButton(
                            icon: .signOut,
                            title: "Sign out",
                            subline: "Ends this session on this Mac and forgets its saved key.",
                            tone: .grey,
                            p: p
                        ) { store.requestSignOut() }
                    } else {
                        FKListButton(
                            icon: .reset,
                            title: "Reset demo",
                            subline: "Back to the fixture and Today.",
                            tone: .red,
                            p: p
                        ) { store.requestReset() }
                        FKHairline(p: p, leading: 14, trailing: 14)
                        FKListButton(
                            icon: .signOut,
                            title: "Sign out",
                            subline: "Demo mode only.",
                            tone: .grey,
                            p: p
                        ) { store.signOut() }
                    }
                }
            }
        }
        .padding(.top, 28)
    }

    private var appearanceSection: some View {
        VStack(alignment: .leading, spacing: 10) {
            FKSectionHeader(title: "Appearance", p: p)
            FKCard(p: p) {
                HStack(spacing: 8) {
                    ForEach(FKAppearance.allCases) { option in
                        appearanceButton(option)
                    }
                }
                .padding(.horizontal, 14)
                .padding(.vertical, 14)
            }
            Text("Host demo only: switches this Mac window between light and dark. Devices follow the system.")
                .font(FKType.meta.font)
                .foregroundColor(p.soft)
                .fixedSize(horizontal: false, vertical: true)
                .padding(.top, 2)
        }
        .padding(.top, 28)
    }

    private func appearanceButton(_ option: FKAppearance) -> some View {
        let selected = store.appearance == option
        return Button {
            store.setAppearance(option)
        } label: {
            HStack(spacing: 6) {
                FKIcon(name: option.iconName, size: 15, color: selected ? p.on : p.ink, lineWidth: 1.8)
                Text(option.label)
                    .font(.system(size: 14, weight: .semibold))
                    .foregroundColor(selected ? p.on : p.ink)
                    .lineLimit(1)
            }
            .frame(maxWidth: .infinity)
            .frame(height: 44)
            .background(RoundedRectangle(cornerRadius: 10, style: .continuous).fill(selected ? p.act : p.side))
            .overlay(
                RoundedRectangle(cornerRadius: 10, style: .continuous)
                    .strokeBorder(selected ? Color.clear : p.line, lineWidth: 1)
            )
            .contentShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
        }
        .buttonStyle(FKPressStyle())
        .accessibilityLabel("\(option.label) appearance")
        .accessibilityAddTraits(selected ? [.isSelected, .isButton] : .isButton)
    }

    private var caveatCard: some View {
        FKCard(p: p) {
            HStack(alignment: .top, spacing: 9) {
                FKIcon(name: .info, size: 16, color: p.soft, lineWidth: 1.8).padding(.top, 1)
                VStack(alignment: .leading, spacing: 3) {
                    Text(isLive ? "Host-native SwiftUI MVP · live" : "Host-native SwiftUI MVP")
                        .font(.system(size: 14, weight: .semibold))
                        .foregroundColor(p.ink)
                    Text(isLive
                        ? "Live macOS host app reading the lab server at \(conn?.address ?? state.demo.server). No iOS or Android build in this run: device builds are NOT RUN / NOT BUILT. Human review pending."
                        : "Fixture-backed macOS host app. No server connection, and no iOS or Android build in this run: live transport and device builds are NOT RUN / NOT BUILT. Human review pending.")
                        .font(.system(size: 13))
                        .foregroundColor(p.soft)
                        .lineSpacing(3)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                }
            }
            .padding(12)
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .padding(.top, 28)
    }

    private var footer: some View {
        Text(isLive ? "Factkeep live · macOS host · ⌘1–4 tabs · Esc back" : "Factkeep MVP · host demo · ⌘1–4 tabs · Esc back")
            .font(.system(size: 12))
            .foregroundColor(p.soft)
            .frame(maxWidth: .infinity, alignment: .center)
            .padding(.top, 18)
    }
}
