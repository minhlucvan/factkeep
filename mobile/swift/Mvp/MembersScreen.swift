import SwiftUI

/// Kind label for a member (raw: person|agent).
func fkMemberKindLabel(_ raw: String) -> String {
    switch raw {
    case "person": return "Person"
    case "agent": return "Agent"
    default: return raw.isEmpty ? "Member" : String(raw.prefix(1)).uppercased() + String(raw.dropFirst())
    }
}

/// Agent standing text: "out" → Let go; quiet → Away since {heard} (or Away when heard is
/// empty); otherwise Here, nothing to do. People carry no standing ("").
func fkMemberStandingText(_ member: FKMember) -> String {
    guard member.kind == "agent" else { return "" }
    if member.stands == "out" { return "Let go" }
    if member.quiet { return member.heard.isEmpty ? "Away" : "Away since \(member.heard)" }
    return "Here, nothing to do"
}

/// The meta line under a member: kind label · may word (as-is) · agent standing (agents
/// only). Empty parts drop out; people never carry a standing.
func fkMemberMeta(_ member: FKMember) -> String {
    var parts: [String] = [fkMemberKindLabel(member.kind)]
    if !member.may.isEmpty { parts.append(member.may) }
    let standing = fkMemberStandingText(member)
    if !standing.isEmpty { parts.append(standing) }
    return parts.joined(separator: " · ")
}

/// One accessible label for a member row: name (+ ", you") then the meta when present.
func fkMemberRowLabel(_ member: FKMember) -> String {
    let who = member.you ? "\(member.name), you" : member.name
    let meta = fkMemberMeta(member)
    return meta.isEmpty ? who : "\(who). \(meta)"
}

/// Spoken status for Members: the member count, or the empty copy.
func fkMembersStatusText(_ members: FKMembers?) -> String {
    let count = members?.members.count ?? 0
    if count == 0 { return "Nobody is here yet." }
    return "\(count) \(count == 1 ? "member" : "members")"
}

/// Live only: the Members screen pushed from Today. The core owns the rows, their order
/// (people first, then agents) and the words; this view reads them as a READ-ONLY list —
/// no row is a button and nothing dispatches openPage. Fixture mode has no Members entry.
struct FKMembersScreen: View {
    @ObservedObject var store: AppStore
    let p: FKP

    private var state: FKAppState { store.state }
    private var members: FKMembers? { state.members }

    var body: some View {
        VStack(spacing: 0) {
            FKTopBar(p: p, title: "Members", leading: {
                FKIconButton(icon: .back, label: "Back", p: p) { store.goBack() }
            })
            FKConnectionBanner(store: store, p: p)
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    Text("Everyone in the space, what they may do here, and what they do now.")
                        .font(FKType.summary.font)
                        .foregroundColor(p.soft)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                        .padding(.horizontal, 18)
                        .padding(.top, 8)
                    // Round 18: the people + agents list is one card with inset hairlines.
                    if let members, !members.members.isEmpty {
                        FKCard(p: p) {
                            VStack(spacing: 0) {
                                ForEach(Array(members.members.enumerated()), id: \.element.key) { index, member in
                                    if index > 0 { FKHairline(p: p, leading: 14, trailing: 14) }
                                    memberRow(member)
                                }
                            }
                        }
                        .padding(.horizontal, 18)
                        .padding(.top, 12)
                    } else {
                        FKCard(p: p) {
                            Text("Nobody is here yet.")
                                .font(FKType.summary.font)
                                .foregroundColor(p.soft)
                                .frame(maxWidth: .infinity, alignment: .leading)
                                .padding(.horizontal, 14)
                                .padding(.vertical, 14)
                        }
                        .padding(.horizontal, 18)
                        .padding(.top, 12)
                    }
                }
                .padding(.bottom, 26)
            }
            .scrollIndicators(.never)
        }
        .background(p.bg)
    }

    // Read-only: each member is one labelled static node (no button trait, no openPage).
    private func memberRow(_ member: FKMember) -> some View {
        let meta = fkMemberMeta(member)
        return VStack(alignment: .leading, spacing: 3) {
            HStack(spacing: 6) {
                Text(member.name)
                    .font(FKType.rowTitle.font)
                    .foregroundColor(p.ink)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
                if member.you {
                    FKTag(text: "you", tone: .teal, p: p)
                }
            }
            if !meta.isEmpty {
                Text(meta)
                    .font(FKType.meta.font)
                    .foregroundColor(p.soft)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 14)
        .frame(maxWidth: .infinity, minHeight: 56, alignment: .leading)
        .accessibilityElement(children: .combine)
        .accessibilityLabel(fkMemberRowLabel(member))
    }
}
