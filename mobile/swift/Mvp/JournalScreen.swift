import SwiftUI

/// Spoken status for the Journal: the number of rows, or the empty copy.
func fkJournalStatusText(_ journal: FKJournal?) -> String {
    let count = journal?.entries.count ?? 0
    if count == 0 { return "Nobody did anything yet." }
    return "\(count) \(count == 1 ? "act" : "acts")"
}

/// Consecutive Journal rows sharing a `day` label. The core sends the day label per row;
/// the screen starts a new header whenever it changes and keeps server order.
struct FKJournalDayGroup: Identifiable {
    let id: String
    let day: String
    let entries: [FKJournalEntry]
}

/// Groups rows under consecutive `day` headers: a new group starts whenever `day` changes
/// (so the same label can appear again later and gets its own header). Order is preserved.
func fkJournalDayGroups(_ entries: [FKJournalEntry]) -> [FKJournalDayGroup] {
    var groups: [FKJournalDayGroup] = []
    for entry in entries {
        if let last = groups.last, last.day == entry.day {
            groups[groups.count - 1] = FKJournalDayGroup(id: last.id, day: last.day, entries: last.entries + [entry])
        } else {
            groups.append(FKJournalDayGroup(id: "\(entry.day)|\(entry.id)", day: entry.day, entries: [entry]))
        }
    }
    return groups
}

/// Live only: the Journal (activity feed) pushed from Today. The core owns the rows, their
/// order, the day labels and Back-to-journal; this view only renders `state.journal` and
/// dispatches openPage/back. Fixture mode has no Journal entry and never reaches it.
struct FKJournalScreen: View {
    @ObservedObject var store: AppStore
    let p: FKP

    private var state: FKAppState { store.state }
    private var journal: FKJournal? { state.journal }

    var body: some View {
        VStack(spacing: 0) {
            FKTopBar(p: p, title: "Journal", leading: {
                FKIconButton(icon: .back, label: "Back", p: p) { store.goBack() }
            })
            FKConnectionBanner(store: store, p: p)
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    Text("Everything that happened, the newest first")
                        .font(FKType.summary.font)
                        .foregroundColor(p.soft)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                        .padding(.horizontal, 18)
                        .padding(.top, 8)
                    if let journal, !journal.entries.isEmpty {
                        ForEach(fkJournalDayGroups(journal.entries)) { group in
                            daySection(group)
                        }
                    } else {
                        FKCard(p: p) {
                            Text("Nobody did anything yet.")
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

    // Round 18: each day group is a small heading + one card of rows with inset hairlines.
    private func daySection(_ group: FKJournalDayGroup) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(group.day)
                .font(FKType.label.font)
                .foregroundColor(p.soft)
                .accessibilityAddTraits(.isHeader)
                .padding(.horizontal, 18)
                .padding(.top, 28)
                .padding(.bottom, 10)
            FKCard(p: p) {
                VStack(spacing: 0) {
                    ForEach(Array(group.entries.enumerated()), id: \.element.id) { index, entry in
                        if index > 0 { FKHairline(p: p, leading: 14, trailing: 14) }
                        journalRow(entry)
                    }
                }
            }
            .padding(.horizontal, 18)
        }
    }

    private func rowBody(_ entry: FKJournalEntry) -> some View {
        VStack(alignment: .leading, spacing: 3) {
            Text(entry.sentence)
                .font(FKType.value.font)
                .foregroundColor(p.ink)
                .multilineTextAlignment(.leading)
                .fixedSize(horizontal: false, vertical: true)
            if !entry.when.isEmpty {
                Text(entry.when)
                    .font(FKType.meta.font)
                    .foregroundColor(p.soft)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
    }

    @ViewBuilder
    private func journalRow(_ entry: FKJournalEntry) -> some View {
        if entry.pageKey.isEmpty {
            // No page to open: a plain, non-interactive row (one labelled element).
            rowBody(entry)
                .padding(.horizontal, 14)
                .padding(.vertical, 14)
                .frame(maxWidth: .infinity, minHeight: 56, alignment: .leading)
                .accessibilityElement(children: .combine)
                .accessibilityLabel(entry.sentence)
        } else {
            Button {
                store.openPage(entry.pageKey)
            } label: {
                rowBody(entry)
                    .padding(.horizontal, 14)
                    .padding(.vertical, 14)
                    .frame(maxWidth: .infinity, minHeight: 56, alignment: .leading)
                    .contentShape(Rectangle())
            }
            .buttonStyle(FKPressStyle(wash: p.hover, radius: 0))
            .accessibilityLabel(entry.sentence)
            .accessibilityHint("Opens the page")
        }
    }
}
