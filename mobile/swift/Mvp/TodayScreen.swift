import SwiftUI

struct FKTodayScreen: View {
    @ObservedObject var store: AppStore
    let p: FKP

    private var state: FKAppState { store.state }
    private var toolsReady: Bool { store.isLive && state.connection?.status == "ready" }

    var body: some View {
        VStack(spacing: 0) {
            // Round 18: title only — the five icon-only top-bar buttons became the labelled
            // tool pills under the top bar (Search, Journal, Graph, Members, Trust).
            FKTopBar(p: p, title: "Today")
            FKConnectionBanner(store: store, p: p)
            if toolsReady { liveToolsRow }
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    headerBlock
                    dayStrip
                    waitingSection
                    tasksSection
                    newsSection
                    footnote
                }
                .padding(.bottom, 26)
            }
            .scrollIndicators(.never)
        }
        .background(p.bg)
    }

    // Live-ready only: one horizontally scrolling row of labelled pills under the top bar.
    // Order Search, Journal, Graph, Members, Trust; 36 high visual (side fill, 1px line,
    // radius 999, icon 15 + label 13.5/600 ink), 44 pt hit target, next pill peeks. Fixture
    // Today has no tool row; a not-ready live state hides it (the core ignores the opens).
    private var liveToolsRow: some View {
        ScrollView(.horizontal) {
            HStack(spacing: 8) {
                FKToolPill(icon: .search, label: "Search", p: p) { store.openSearch() }
                FKToolPill(icon: .journal, label: "Journal", p: p) { store.openJournal() }
                FKToolPill(icon: .graph, label: "Graph", p: p) { store.openGraph() }
                FKToolPill(icon: .members, label: "Members", p: p) { store.openMembers() }
                FKToolPill(icon: .trust, label: "Trust", p: p) { store.openTrust() }
            }
            .padding(.horizontal, 18)
            .frame(height: 44)
        }
        .scrollIndicators(.never)
        .padding(.top, 4)
    }

    // Compact header lockup: sun tile 44/r12; 16 gap; greeting 28/700 tracking −0.56;
    // date 15/400 soft 4 below; 24 gap to the day strip (mobile/design/polish-r18.md §2).
    private var headerBlock: some View {
        VStack(alignment: .leading, spacing: 0) {
            ZStack {
                RoundedRectangle(cornerRadius: 12, style: .continuous).fill(p.yellow)
                FKIcon(name: .sun, size: 22, color: p.ink, lineWidth: 1.7)
            }
            .frame(width: 44, height: 44)
            .accessibilityHidden(true)

            Text(state.greeting)
                .font(FKType.greeting.font)
                .tracking(FKType.greeting.tracking)
                .foregroundColor(p.ink)
                .lineSpacing(2)
                .multilineTextAlignment(.leading)
                .fixedSize(horizontal: false, vertical: true)
                .padding(.top, 16)
                .accessibilityAddTraits(.isHeader)

            Text(state.dateLabel)
                .font(FKType.date.font)
                .foregroundColor(p.soft)
                .fixedSize(horizontal: false, vertical: true)
                .padding(.top, 4)
        }
        .padding(.horizontal, 18)
        .padding(.top, 8)
    }

    // Day strip: 44×50 cells, radius 12, weekday 11.5, number 15.5/600; selected `sel` fill
    // + `act` number; 8 gap; scrolls horizontally.
    private var dayStrip: some View {
        ScrollView(.horizontal) {
            HStack(spacing: 8) {
                ForEach(Array(state.days.enumerated()), id: \.offset) { index, day in
                    dayCell(day: day, index: index)
                }
            }
            .padding(.horizontal, 18)
        }
        .scrollIndicators(.never)
        .padding(.top, 24)
        .accessibilityElement(children: .contain)
        .accessibilityLabel("Days")
    }

    private func dayCell(day: FKDay, index: Int) -> some View {
        Button {
            store.selectDay(index)
        } label: {
            VStack(spacing: 1) {
                Text(day.weekday)
                    .font(.system(size: 11.5, weight: .medium))
                    .foregroundColor(day.selected ? p.ink : p.soft)
                    .lineLimit(1)
                Text(day.day)
                    .font(FKType.dayNumber.font)
                    .foregroundColor(day.selected ? p.act : p.ink)
                    .lineLimit(1)
            }
            .frame(width: 44, height: 50)
            .background(RoundedRectangle(cornerRadius: 12, style: .continuous).fill(day.selected ? p.sel : Color.clear))
            .contentShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
        }
        .buttonStyle(FKPressStyle(wash: p.hover, radius: 12))
        .accessibilityLabel(day.label)
        .accessibilityValue(day.selected ? "Selected" : "Not selected")
        .accessibilityAddTraits(day.selected ? [.isSelected, .isButton] : .isButton)
        .accessibilityHint("Shows this day")
    }

    // Sections: 28 gap, 10 from a section header to its card; rows grouped in cards with
    // inset hairlines (mobile/design/polish-r18.md §1–§2).
    @ViewBuilder
    private var waitingSection: some View {
        if state.waiting.isEmpty {
            VStack(alignment: .leading, spacing: 0) {
                FKSectionHeader(title: "Nothing waits for you", p: p)
                    .padding(.horizontal, 18)
                FKCard(p: p) {
                    Text("Your agents ask when they need you.")
                        .font(FKType.summary.font)
                        .foregroundColor(p.soft)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.horizontal, 14)
                        .padding(.vertical, 14)
                }
                .padding(.horizontal, 18)
                .padding(.top, 10)
            }
            .padding(.top, 28)
        } else {
            VStack(alignment: .leading, spacing: 0) {
                FKSectionHeader(title: "Waiting for you", count: state.waiting.count, p: p)
                    .padding(.horizontal, 18)
                FKCard(p: p) {
                    VStack(spacing: 0) {
                        ForEach(Array(state.waiting.enumerated()), id: \.element.id) { index, item in
                            FKWaitingRow(item: item, p: p) { store.openItem(item.id) }
                            if index < state.waiting.count - 1 { FKHairline(p: p, leading: 14, trailing: 14) }
                        }
                    }
                }
                .padding(.horizontal, 18)
                .padding(.top, 10)
            }
            .padding(.top, 28)
        }
    }

    @ViewBuilder
    private var tasksSection: some View {
        VStack(alignment: .leading, spacing: 0) {
            FKSectionHeader(title: "Your day", p: p)
                .padding(.horizontal, 18)
            FKCard(p: p) {
                VStack(spacing: 0) {
                    if state.tasks.isEmpty {
                        Text("Nothing planned for this week.")
                            .font(FKType.summary.font)
                            .foregroundColor(p.soft)
                            .multilineTextAlignment(.leading)
                            .fixedSize(horizontal: false, vertical: true)
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .padding(.horizontal, 14)
                            .padding(.vertical, 14)
                    } else {
                        ForEach(Array(state.tasks.enumerated()), id: \.element.id) { index, task in
                            let target = state.page(withID: task.pageId)
                            let open: (() -> Void)? = target.map { page in { store.openPage(page.id) } }
                            FKTaskRow(task: task, target: target, p: p, onOpen: open)
                            if index < state.tasks.count - 1 { FKHairline(p: p, leading: 14, trailing: 14) }
                        }
                    }
                    // Live-ready only: "All tasks" row in the same card, after the tasks or
                    // the empty copy, with a hairline between; fixture Today has no row.
                    if toolsReady {
                        FKHairline(p: p, leading: 14, trailing: 14)
                        allTasksRow
                    }
                }
            }
            .padding(.horizontal, 18)
            .padding(.top, 10)
        }
        .padding(.top, 28)
    }

    // One 46 pt quiet row inside the Your day card: "All tasks" with a soft chevron.
    private var allTasksRow: some View {
        Button {
            store.openTasks()
        } label: {
            HStack(spacing: 8) {
                Text("All tasks")
                    .font(.system(size: 15.5, weight: .semibold))
                    .foregroundColor(p.ink)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
                Spacer(minLength: 6)
                FKIcon(name: .chevronRight, size: 14, color: p.soft, lineWidth: 2)
            }
            .padding(.horizontal, 14)
            .frame(maxWidth: .infinity, minHeight: 46, alignment: .leading)
            .contentShape(Rectangle())
        }
        .buttonStyle(FKPressStyle(wash: p.hover, radius: 0))
        .accessibilityLabel("All tasks")
        .accessibilityHint("Opens all tasks")
    }

    @ViewBuilder
    private var newsSection: some View {
        VStack(alignment: .leading, spacing: 0) {
            FKSectionHeader(title: "Went without you", p: p)
                .padding(.horizontal, 18)
            FKCard(p: p) {
                VStack(spacing: 0) {
                    if state.news.isEmpty {
                        Text("Nothing new.")
                            .font(FKType.summary.font)
                            .foregroundColor(p.soft)
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .padding(.horizontal, 14)
                            .padding(.vertical, 14)
                    } else {
                        ForEach(Array(state.news.enumerated()), id: \.element.id) { index, news in
                            let target = state.page(withID: news.pageId)
                            let open: (() -> Void)? = target.map { page in { store.openPage(page.id) } }
                            FKNewsRow(news: news, target: target, p: p, onOpen: open)
                            if index < state.news.count - 1 { FKHairline(p: p, leading: 14, trailing: 14) }
                        }
                    }
                }
            }
            .padding(.horizontal, 18)
            .padding(.top, 10)
        }
        .padding(.top, 28)
    }

    private var footnote: some View {
        HStack(spacing: 6) {
            FKIcon(name: .info, size: 13, color: p.soft, lineWidth: 1.8)
            // Live and fixture each carry their own truthful note in demo.note.
            Text(state.demo.note)
                .font(FKType.meta.font)
                .foregroundColor(p.soft)
                .multilineTextAlignment(.leading)
                .fixedSize(horizontal: false, vertical: true)
        }
        .padding(.horizontal, 18)
        .padding(.top, 26)
        .accessibilityElement(children: .combine)
    }
}
