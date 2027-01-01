import SwiftUI

struct FKReviewScreen: View {
    @ObservedObject var store: AppStore
    let p: FKP

    private var state: FKAppState { store.state }

    var body: some View {
        VStack(spacing: 0) {
            topBar
            FKConnectionBanner(store: store, p: p)
            if let item = state.item {
                ScrollView {
                    reviewContent(item)
                        .padding(.horizontal, 18)
                        .padding(.top, 8)
                        .padding(.bottom, 26)
                }
                .scrollIndicators(.never)
                actionBar(item)
            } else {
                FKEmptyState(
                    icon: .check,
                    title: "Nothing to review",
                    message: "This review is no longer open. Go back to see what still waits.",
                    p: p,
                    primaryTitle: "Go back",
                    primaryIcon: .back,
                    primaryAction: { store.goBack() }
                )
                Spacer(minLength: 0)
            }
        }
        .background(p.bg)
    }

    private var topBar: some View {
        FKTopBar(p: p, title: "Review", leading: {
            FKIconButton(icon: .back, label: "Back", p: p) { store.goBack() }
        }, trailing: {
            if let item = state.item, let position = state.waitingPosition(of: item.id) {
                Text("\(position) of \(state.waitingCount)")
                    .font(FKType.chip.font)
                    .foregroundColor(p.soft)
                    .padding(.trailing, 6)
                    .accessibilityLabel("Waiting item \(position) of \(state.waitingCount)")
            }
        })
    }

    private func statusLabel(_ status: String) -> String {
        status.prefix(1).uppercased() + status.dropFirst()
    }

    // The whole item: kind, title, meta, summary, every body paragraph, every property.
    private func reviewContent(_ item: FKItem) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(alignment: .center, spacing: 12) {
                FKIconTile(icon: FKIconName.from(item.icon), tone: fkNewsTone(item.icon), p: p, size: 36)
                VStack(alignment: .leading, spacing: 6) {
                    HStack(spacing: 6) {
                        FKTag(text: fkKindLabel(item.kind), tone: fkKindTone(item.kind), p: p)
                        FKTag(text: statusLabel(item.status), tone: .yellow, p: p, icon: .clock)
                    }
                    Text("by \(item.by) · \(item.when)")
                        .font(FKType.meta.font)
                        .foregroundColor(p.soft)
                }
                Spacer(minLength: 0)
            }

            Text(item.title)
                .font(FKType.reviewTitle.font)
                .tracking(-0.22)
                .foregroundColor(p.ink)
                .lineSpacing(3)
                .multilineTextAlignment(.leading)
                .fixedSize(horizontal: false, vertical: true)
                .padding(.top, 14)
                .accessibilityAddTraits(.isHeader)

            Text(item.summary)
                .font(.system(size: 15.5))
                .foregroundColor(p.soft)
                .lineSpacing(4)
                .multilineTextAlignment(.leading)
                .fixedSize(horizontal: false, vertical: true)
                .padding(.top, 8)

            if !item.body.isEmpty {
                VStack(alignment: .leading, spacing: 12) {
                    ForEach(Array(item.body.enumerated()), id: \.offset) { _, paragraph in
                        Text(paragraph)
                            .font(FKType.body.font)
                            .foregroundColor(p.ink)
                            .lineSpacing(5)
                            .multilineTextAlignment(.leading)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }
                .padding(.top, 16)
            }

            if !item.properties.isEmpty {
                FKCard(p: p) {
                    FKPropertyList(properties: item.properties, p: p)
                }
                .padding(.top, 16)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    // Approve is the only one-tap consequential action; Refuse asks first (design 4.5).
    private func actionBar(_ item: FKItem) -> some View {
        VStack(spacing: 0) {
            FKHairline(p: p)
            VStack(spacing: 8) {
                FKButton(
                    title: "Approve",
                    icon: .check,
                    kind: .primary,
                    fullWidth: true,
                    height: 48,
                    isEnabled: !store.actionLocked,
                    a11yHint: "Records this change as approved",
                    p: p
                ) {
                    store.approveActive()
                }
                HStack(spacing: 8) {
                    FKButton(
                        title: "Refuse",
                        icon: .x,
                        kind: .danger,
                        fullWidth: true,
                        height: 46,
                        isEnabled: !store.actionLocked,
                        a11yHint: "Asks you to confirm before refusing",
                        p: p
                    ) {
                        store.requestRefuse()
                    }
                    FKButton(
                        title: "Keep for later",
                        icon: .clock,
                        kind: .quiet,
                        fullWidth: true,
                        height: 44,
                        isEnabled: !store.actionLocked,
                        a11yHint: "Moves this item to the end of the waiting list",
                        p: p
                    ) {
                        store.keepForLater()
                    }
                }
            }
            .padding(.horizontal, 18)
            .padding(.top, 10)
            .padding(.bottom, 10)
        }
        .background(p.bg)
    }
}
