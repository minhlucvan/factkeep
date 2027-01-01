import SwiftUI

struct FKInboxScreen: View {
    @ObservedObject var store: AppStore
    let p: FKP

    private var state: FKAppState { store.state }

    var body: some View {
        VStack(spacing: 0) {
            FKTopBar(p: p, title: "Inbox", isHeading: true)
            FKConnectionBanner(store: store, p: p)
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    if state.waitingCount > 0 {
                        Text("\(state.waitingCount) waiting")
                            .font(.system(size: 14.5, weight: .medium))
                            .foregroundColor(p.soft)
                            .padding(.horizontal, 18)
                            .padding(.top, 8)
                    }
                    // Round 18: the waiting rows or the empty state sit in one quiet card;
                    // rows keep their 14 pt inset hairlines (design polish-r18 §1, §3).
                    if state.waiting.isEmpty {
                        FKCard(p: p) {
                            FKEmptyState(
                                icon: .check,
                                title: "Nothing waits for you",
                                message: "Your agents ask when they need you.",
                                p: p
                            )
                        }
                        .padding(.horizontal, 18)
                        .padding(.top, 12)
                    } else {
                        FKCard(p: p) {
                            VStack(spacing: 0) {
                                ForEach(Array(state.waiting.enumerated()), id: \.element.id) { index, item in
                                    FKWaitingRow(item: item, p: p) { store.openItem(item.id) }
                                    if index < state.waiting.count - 1 { FKHairline(p: p, leading: 14, trailing: 14) }
                                }
                            }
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
}
