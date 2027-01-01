import SwiftUI

/// Status copy for the Search screen (the same text is shown and announced): empty query →
/// "Type a word."; words with no hits → "No page has these words. Try fewer, or another
/// one."; hits → "N page(s)" for the results shown, or "The best N of M pages" when the
/// server’s total is larger than the results it returned.
func fkSearchStatusText(_ search: FKSearch?) -> String {
    guard let search, !search.query.isEmpty else { return "Type a word." }
    if search.results.isEmpty { return "No page has these words. Try fewer, or another one." }
    if search.total > search.results.count {
        return "The best \(search.results.count) of \(search.total) pages"
    }
    let count = search.results.count
    return "\(count) \(count == 1 ? "page" : "pages")"
}

/// Live only: the Search screen pushed from Today. The core owns the query, the results
/// and Back-to-results; this view only renders state and dispatches find/openPage/back.
/// Fixture mode has no Search entry and never reaches this screen.
struct FKSearchScreen: View {
    @ObservedObject var store: AppStore
    let p: FKP

    private var state: FKAppState { store.state }
    private var search: FKSearch? { state.search }

    var body: some View {
        VStack(spacing: 0) {
            FKTopBar(p: p, title: "Search", leading: {
                FKIconButton(icon: .back, label: "Back", p: p) { store.goBack() }
            })
            FKConnectionBanner(store: store, p: p)
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    // Round 18: the search form sits in one card, like Capture and Edit (§1, §3).
                    FKCard(p: p) {
                        VStack(alignment: .leading, spacing: 0) {
                            fieldLabel("Search pages")
                            searchField
                            searchButton.padding(.top, 10)
                        }
                        .padding(14)
                    }
                    .padding(.horizontal, 18)
                    .padding(.top, 8)
                    status
                        .padding(.horizontal, 18)
                        .padding(.top, 16)
                    resultsList
                }
                .padding(.bottom, 26)
            }
            .scrollIndicators(.never)
        }
        .background(p.bg)
        // Opening Search or coming Back from a result mirrors the core’s query in the field.
        .onAppear { store.syncSearchFieldFromState() }
    }

    private func fieldLabel(_ text: String) -> some View {
        Text(text)
            .font(FKType.chip.font)
            .foregroundColor(p.soft)
            .padding(.bottom, 6)
    }

    private var searchField: some View {
        TextField("Words to find", text: $store.searchText, prompt: Text("Words to find").foregroundColor(p.soft))
            .textFieldStyle(.plain)
            .font(FKType.body.font)
            .foregroundColor(p.ink)
            .padding(.horizontal, 14)
            .frame(minHeight: 48)
            .background(RoundedRectangle(cornerRadius: 10, style: .continuous).fill(p.bg))
            .overlay(
                RoundedRectangle(cornerRadius: 10, style: .continuous)
                    .strokeBorder(p.soft, lineWidth: 1)
            )
            .accessibilityLabel("Search pages")
            .onSubmit { store.submitSearch() }
    }

    private var searchButton: some View {
        FKButton(
            title: "Search",
            icon: .search,
            kind: .primary,
            fullWidth: true,
            height: 48,
            isEnabled: store.canSubmitSearch,
            a11yHint: store.trimmedSearchText.isEmpty ? "Type a word to search." : "Searches pages for the words in the field",
            p: p
        ) {
            store.submitSearch()
        }
    }

    // The status line (role=status in the web): empty, none, N pages or best N of M.
    private var status: some View {
        Text(fkSearchStatusText(search))
            .font(FKType.date.font)
            .foregroundColor(p.soft)
            .multilineTextAlignment(.leading)
            .fixedSize(horizontal: false, vertical: true)
    }

    // Server order. The matching line is hidden when empty or equal to the title; empty
    // by/when parts drop. Round 18: the result rows sit in one card with inset hairlines.
    private var resultsList: some View {
        Group {
            if let search, !search.results.isEmpty {
                FKCard(p: p) {
                    VStack(spacing: 0) {
                        ForEach(Array(search.results.enumerated()), id: \.element.id) { index, result in
                            if index > 0 { FKHairline(p: p, leading: 14, trailing: 14) }
                            resultRow(result)
                        }
                    }
                }
                .padding(.horizontal, 18)
                .padding(.top, 10)
            }
        }
    }

    private func metaLine(_ result: FKSearchResult) -> String {
        var parts: [String] = []
        if !result.by.isEmpty { parts.append("by \(result.by)") }
        if !result.when.isEmpty { parts.append(result.when) }
        return parts.joined(separator: " · ")
    }

    private func rowHint(_ result: FKSearchResult) -> String {
        var parts: [String] = []
        let meta = metaLine(result)
        if !result.line.isEmpty && result.line != result.title { parts.append(result.line) }
        if !meta.isEmpty { parts.append(meta) }
        parts.append("Opens the page")
        return parts.joined(separator: ". ")
    }

    private func resultRow(_ result: FKSearchResult) -> some View {
        let meta = metaLine(result)
        let showLine = !result.line.isEmpty && result.line != result.title
        return Button {
            store.openPage(result.key)
        } label: {
            VStack(alignment: .leading, spacing: 4) {
                Text(result.title)
                    .font(FKType.rowTitle.font)
                    .foregroundColor(p.ink)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
                if showLine {
                    Text(result.line)
                        .font(FKType.summary.font)
                        .foregroundColor(p.soft)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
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
            .contentShape(Rectangle())
        }
        .buttonStyle(FKPressStyle(wash: p.hover, radius: 0))
        .accessibilityLabel("Open \(result.title)")
        .accessibilityHint(rowHint(result))
    }
}
