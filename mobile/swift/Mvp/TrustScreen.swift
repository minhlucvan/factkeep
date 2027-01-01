import SwiftUI

/// Approvers line: names joined with ", ", or the empty copy.
func fkTrustApproversText(_ approvers: [String]) -> String {
    let names = approvers.filter { !$0.isEmpty }
    return names.isEmpty ? "Nobody may say yes yet." : names.joined(separator: ", ")
}

/// The meta line under an approved policy: standsLabel · by approvedBy · for everyone /
/// for onlyFor · when. Empty parts drop out; an empty onlyFor means everyone.
func fkTrustPolicyMeta(_ policy: FKTrustPolicy) -> String {
    var parts: [String] = []
    if !policy.standsLabel.isEmpty { parts.append(policy.standsLabel) }
    if !policy.approvedBy.isEmpty { parts.append("by \(policy.approvedBy)") }
    let onlyFor = policy.onlyFor.filter { !$0.isEmpty }
    parts.append(onlyFor.isEmpty ? "for everyone" : "for \(onlyFor.joined(separator: ", "))")
    if !policy.when.isEmpty { parts.append(policy.when) }
    return parts.joined(separator: " · ")
}

/// One accessible label for a policy row: title, then the meta.
func fkTrustPolicyRowLabel(_ policy: FKTrustPolicy) -> String {
    let meta = fkTrustPolicyMeta(policy)
    return meta.isEmpty ? policy.title : "\(policy.title). \(meta)"
}

/// One accessible label for a waiting row: title, sentence and when (empty parts drop).
func fkTrustWaitingRowLabel(_ waiting: FKTrustWaiting) -> String {
    var parts: [String] = [waiting.title]
    if !waiting.sentence.isEmpty { parts.append(waiting.sentence) }
    if !waiting.when.isEmpty { parts.append(waiting.when) }
    return parts.joined(separator: ". ")
}

/// Consecutive Trust rules sharing an `about` (server order: rules → agents → rights →
/// decided → waits). A new group starts whenever `about` changes, so the same about can
/// appear again later and gets its own header.
struct FKTrustRuleGroup: Identifiable {
    let id: String
    let about: String
    let aboutName: String
    let aboutSays: String
    let rules: [FKTrustRule]
}

func fkTrustRuleGroups(_ rules: [FKTrustRule]) -> [FKTrustRuleGroup] {
    var groups: [FKTrustRuleGroup] = []
    for (index, rule) in rules.enumerated() {
        if let last = groups.last, last.about == rule.about {
            groups[groups.count - 1] = FKTrustRuleGroup(id: last.id, about: last.about, aboutName: last.aboutName, aboutSays: last.aboutSays, rules: last.rules + [rule])
        } else {
            groups.append(FKTrustRuleGroup(id: "\(rule.about)|\(index)", about: rule.about, aboutName: rule.aboutName, aboutSays: rule.aboutSays, rules: [rule]))
        }
    }
    return groups
}

/// Spoken status for Trust: the number of always-needs-a-person rules, or the empty copy.
func fkTrustStatusText(_ trust: FKTrust?) -> String {
    let count = trust?.rules.count ?? 0
    if count == 0 { return "Nothing always needs a person." }
    return "\(count) \(count == 1 ? "rule" : "rules")"
}

/// Live only: the Trust screen pushed from Today. The core owns the approvers, policies,
/// waiting policies and the fixed rules, their order and the words; this view reads them
/// as static, READ-ONLY sections — nothing dispatches openPage and no row is a button.
/// Fixture mode has no Trust entry and never reaches it.
struct FKTrustScreen: View {
    @ObservedObject var store: AppStore
    let p: FKP

    private var state: FKAppState { store.state }
    private var trust: FKTrust? { state.trust }

    var body: some View {
        VStack(spacing: 0) {
            FKTopBar(p: p, title: "Trust", leading: {
                FKIconButton(icon: .back, label: "Back", p: p) { store.goBack() }
            })
            FKConnectionBanner(store: store, p: p)
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    Text("Who may say yes, the policies that hold, and what always needs a person.")
                        .font(FKType.date.font)
                        .foregroundColor(p.soft)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                        .padding(.horizontal, 18)
                        .padding(.top, 10)
                    if let trust {
                        approversSection(trust)
                        policiesSection(trust)
                        waitingSection(trust)
                        rulesSection(trust)
                    }
                }
                .padding(.bottom, 26)
            }
            .scrollIndicators(.never)
        }
        .background(p.bg)
    }

    private func sectionHeading(_ text: String) -> some View {
        FKSectionHeader(title: text, p: p)
            .padding(.horizontal, 18)
            .padding(.top, 28)
            .padding(.bottom, 10)
    }

    // Round 18: empty copy sits in a quiet card, like Inbox/Today (addendum §1, §3).
    private func emptyCopy(_ text: String) -> some View {
        FKCard(p: p) {
            Text(text)
                .font(FKType.summary.font)
                .foregroundColor(p.soft)
                .multilineTextAlignment(.leading)
                .fixedSize(horizontal: false, vertical: true)
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.horizontal, 14)
                .padding(.vertical, 14)
        }
        .padding(.horizontal, 18)
    }

    private func approversSection(_ trust: FKTrust) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            sectionHeading("Who may say yes")
            FKCard(p: p) {
                Text(fkTrustApproversText(trust.approvers))
                    .font(.system(size: 15.5))
                    .foregroundColor(trust.approvers.isEmpty ? p.soft : p.ink)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding(.horizontal, 14)
                    .padding(.vertical, 14)
            }
            .padding(.horizontal, 18)
        }
    }

    private func policiesSection(_ trust: FKTrust) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            sectionHeading("Policies (\(trust.policies.count))")
            if trust.policies.isEmpty {
                emptyCopy("No policy holds now.")
            } else {
                FKCard(p: p) {
                    VStack(spacing: 0) {
                        ForEach(Array(trust.policies.enumerated()), id: \.element.key) { index, policy in
                            if index > 0 { FKHairline(p: p, leading: 14, trailing: 14) }
                            policyRow(policy)
                        }
                    }
                }
                .padding(.horizontal, 18)
                if trust.more > 0 {
                    Text("and \(trust.more) more")
                        .font(FKType.helper.font)
                        .foregroundColor(p.soft)
                        .padding(.horizontal, 18)
                        .padding(.top, 8)
                }
            }
        }
    }

    private func waitingSection(_ trust: FKTrust) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            sectionHeading("Waiting for a yes (\(trust.waiting.count))")
            if trust.waiting.isEmpty {
                emptyCopy("Nothing waits for a yes.")
            } else {
                FKCard(p: p) {
                    VStack(spacing: 0) {
                        ForEach(Array(trust.waiting.enumerated()), id: \.element.key) { index, waiting in
                            if index > 0 { FKHairline(p: p, leading: 14, trailing: 14) }
                            waitingRow(waiting)
                        }
                    }
                }
                .padding(.horizontal, 18)
            }
        }
    }

    private func rulesSection(_ trust: FKTrust) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            sectionHeading("Rules (\(trust.rules.count))")
            if trust.rules.isEmpty {
                emptyCopy("Nothing always needs a person.")
            } else {
                ForEach(fkTrustRuleGroups(trust.rules)) { group in
                    ruleGroup(group)
                }
            }
        }
    }

    private func ruleGroup(_ group: FKTrustRuleGroup) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(group.aboutName)
                .font(.system(size: 15.5, weight: .bold))
                .foregroundColor(p.ink)
                .multilineTextAlignment(.leading)
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityAddTraits(.isHeader)
                .padding(.horizontal, 18)
                .padding(.top, 18)
            if !group.aboutSays.isEmpty {
                Text(group.aboutSays)
                    .font(FKType.helper.font)
                    .foregroundColor(p.soft)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
                    .padding(.horizontal, 18)
                    .padding(.top, 2)
            }
            FKCard(p: p) {
                VStack(spacing: 0) {
                    ForEach(Array(group.rules.enumerated()), id: \.offset) { index, rule in
                        if index > 0 { FKHairline(p: p, leading: 14, trailing: 14) }
                        ruleRow(rule)
                    }
                }
            }
            .padding(.horizontal, 18)
            .padding(.top, 10)
        }
    }

    private func policyRow(_ policy: FKTrustPolicy) -> some View {
        let meta = fkTrustPolicyMeta(policy)
        return VStack(alignment: .leading, spacing: 3) {
            Text(policy.title)
                .font(FKType.rowTitle.font)
                .foregroundColor(p.ink)
                .multilineTextAlignment(.leading)
                .fixedSize(horizontal: false, vertical: true)
            if !meta.isEmpty {
                Text(meta)
                    .font(FKType.helper.font)
                    .foregroundColor(p.soft)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 14)
        .frame(maxWidth: .infinity, minHeight: 56, alignment: .leading)
        .accessibilityElement(children: .combine)
        .accessibilityLabel(fkTrustPolicyRowLabel(policy))
    }

    private func waitingRow(_ waiting: FKTrustWaiting) -> some View {
        VStack(alignment: .leading, spacing: 3) {
            Text(waiting.title)
                .font(FKType.rowTitle.font)
                .foregroundColor(p.ink)
                .multilineTextAlignment(.leading)
                .fixedSize(horizontal: false, vertical: true)
            if !waiting.sentence.isEmpty {
                Text(waiting.sentence)
                    .font(FKType.date.font)
                    .foregroundColor(p.ink)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
            }
            if !waiting.when.isEmpty {
                Text(waiting.when)
                    .font(FKType.helper.font)
                    .foregroundColor(p.soft)
                    .lineLimit(1)
            }
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 14)
        .frame(maxWidth: .infinity, minHeight: 56, alignment: .leading)
        .accessibilityElement(children: .combine)
        .accessibilityLabel(fkTrustWaitingRowLabel(waiting))
    }

    private func ruleRow(_ rule: FKTrustRule) -> some View {
        Text(rule.sentence)
            .font(.system(size: 15.5))
            .foregroundColor(p.ink)
            .multilineTextAlignment(.leading)
            .fixedSize(horizontal: false, vertical: true)
            .padding(.horizontal, 14)
            .padding(.vertical, 14)
            .frame(maxWidth: .infinity, minHeight: 56, alignment: .leading)
            .accessibilityElement(children: .combine)
            .accessibilityLabel(rule.sentence)
    }
}
