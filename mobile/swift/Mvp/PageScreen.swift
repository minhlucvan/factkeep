import SwiftUI

/// A history row label: "Version N" for one version, or "Versions A–B" when the server
/// merged a same-author burst (`from` < `version`).
func fkVersionLabel(from: Int, version: Int) -> String {
    from == version ? "Version \(version)" : "Versions \(from)–\(version)"
}

/// The soft meta line under a history row: by, when and from-folder (empty parts drop).
func fkHistoryMeta(by: String, when: String, folder: String) -> String {
    var parts: [String] = []
    if !by.isEmpty { parts.append("by \(by)") }
    if !when.isEmpty { parts.append(when) }
    if !folder.isEmpty { parts.append("from \(folder)") }
    return parts.joined(separator: " · ")
}

/// One accessible label for a history row, e.g. "Version 2, current. by Ana, just now."
func fkHistoryRowLabel(version: Int, from: Int, by: String, when: String, current: Bool, folder: String) -> String {
    var head = fkVersionLabel(from: from, version: version)
    if current { head += ", current" }
    var spoken: [String] = []
    if !by.isEmpty { spoken.append("by \(by)") }
    if !when.isEmpty { spoken.append(when) }
    if !folder.isEmpty { spoken.append("from \(folder)") }
    return spoken.isEmpty ? "\(head)." : "\(head). \(spoken.joined(separator: ", "))."
}

struct FKPageScreen: View {
    @ObservedObject var store: AppStore
    let p: FKP

    private var state: FKAppState { store.state }

    var body: some View {
        VStack(spacing: 0) {
            FKTopBar(p: p, title: "Page", leading: {
                FKIconButton(icon: .back, label: "Back", p: p) { store.goBack() }
            })
            FKConnectionBanner(store: store, p: p)
            if let page = state.page {
                ScrollView {
                    pageContent(page)
                        .padding(.horizontal, 18)
                        .padding(.top, 8)
                        .padding(.bottom, 26)
                }
                .scrollIndicators(.never)
            } else {
                FKEmptyState(
                    icon: .page,
                    title: "Nothing to read",
                    message: "This page is not open. Go back to see what is here.",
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

    private func pageContent(_ page: FKPage) -> some View {
        let approved = page.approved.lowercased().hasPrefix("approved")
        // MVP debt (same class as the approval prefix): the core sets a page's summary to its
        // first paragraph for saved notes and some fixture pages. Hide an exact duplicate so
        // the same sentence is not read twice; move this rule into the core later.
        let summaryDuplicatesBody = page.summary.trimmingCharacters(in: .whitespacesAndNewlines)
            == (page.body.first ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
        return VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: 6) {
                FKTag(text: fkKindLabel(page.kind), tone: fkKindTone(page.kind), p: p)
                FKTag(
                    text: approved ? "Approved" : page.approved,
                    tone: approved ? .green : .grey,
                    p: p,
                    icon: approved ? .check : nil
                )
                Spacer(minLength: 0)
            }

            Text(page.title)
                .font(FKType.detailTitle.font)
                .tracking(FKType.detailTitle.tracking)
                .foregroundColor(p.ink)
                .lineSpacing(3)
                .multilineTextAlignment(.leading)
                .fixedSize(horizontal: false, vertical: true)
                .padding(.top, 12)
                .accessibilityAddTraits(.isHeader)

            HStack(spacing: 8) {
                FKAvatar(name: page.author, p: p, size: 28)
                Text("\(page.author) · \(page.updated)")
                    .font(FKType.meta.font)
                    .foregroundColor(p.soft)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .padding(.top, 10)

            if approved {
                Text(page.approved)
                    .font(.system(size: 13.5, weight: .medium))
                    .foregroundColor(p.soft)
                    .fixedSize(horizontal: false, vertical: true)
                    .padding(.top, 4)
            }

            // Live only: the way into the raw-Markdown editor (title + whole body, saved
            // with the version the editor opened). Fixture pages keep exactly their old
            // layout — no Edit page button.
            // Live only: compact secondary button (44 high, 1px line, radius 12, icon +
            // label, hugging content, left-aligned) — not a full-width outline (polish §3).
            if store.isLive {
                HStack(spacing: 0) {
                    FKButton(
                        title: "Edit page",
                        icon: .pencil,
                        kind: .secondary,
                        fullWidth: false,
                        height: 44,
                        a11yHint: "Opens the editor",
                        p: p
                    ) {
                        store.editPage()
                    }
                    Spacer(minLength: 0)
                }
                .padding(.top, 12)
            }

            if !page.summary.isEmpty && !summaryDuplicatesBody {
                Text(page.summary)
                    .font(FKType.body.font)
                    .foregroundColor(p.ink)
                    .lineSpacing(4)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
                    .padding(.top, 14)
            }

            if !page.properties.isEmpty {
                FKCard(p: p) {
                    FKPropertyList(properties: page.properties, p: p)
                }
                .padding(.top, 16)
            }

            if !page.body.isEmpty {
                VStack(alignment: .leading, spacing: 12) {
                    ForEach(Array(page.body.enumerated()), id: \.offset) { _, paragraph in
                        Text(paragraph)
                            .font(FKType.body.font)
                            .foregroundColor(p.ink)
                            .lineSpacing(5)
                            .multilineTextAlignment(.leading)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }
                .padding(.top, 18)
            }

            commentsSection(page)

            // Live only: the page's versions, newest first. Fixture pages have no history
            // (and are not live), so their layout is exactly as before.
            if store.isLive && !page.history.isEmpty {
                historySection(page)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    // Round 18: Comments header + ONE card (threads or the flat list or “No comments yet.”),
    // with “Add a comment” as a quiet row in the card; thread blocks are separated by
    // inset hairlines (no card nested inside a card). Strings and a11y unchanged.
    private func commentsSection(_ page: FKPage) -> some View {
        let threads = page.threadList
        return VStack(alignment: .leading, spacing: 0) {
            FKSectionHeader(
                title: page.comments.isEmpty ? "Comments" : "Comments (\(page.comments.count))",
                p: p
            )
            .padding(.top, 28)
            FKCard(p: p) {
                VStack(alignment: .leading, spacing: 0) {
                    if !threads.isEmpty {
                        ForEach(Array(threads.enumerated()), id: \.element.id) { index, thread in
                            if index > 0 { FKHairline(p: p, leading: 14, trailing: 14) }
                            threadBlock(thread)
                        }
                    } else if page.comments.isEmpty {
                        Text("No comments yet.")
                            .font(FKType.summary.font)
                            .foregroundColor(p.soft)
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .padding(.horizontal, 14)
                            .padding(.vertical, 14)
                    } else {
                        // Fixture (and any live page without thread data): the flat list.
                        ForEach(Array(page.comments.enumerated()), id: \.offset) { index, comment in
                            commentRow(comment)
                                .padding(.horizontal, 14)
                                .padding(.vertical, 12)
                            if index < page.comments.count - 1 { FKHairline(p: p, leading: 14, trailing: 14) }
                        }
                    }
                    // Live only: start a new thread (also when there are no comments yet).
                    if store.isLive {
                        FKHairline(p: p, leading: 14, trailing: 14)
                        addCommentRow
                    }
                }
            }
            .padding(.top, 10)
        }
    }

    // A quiet 46 pt row in the Comments card: pencil + “Add a comment” + soft chevron.
    private var addCommentRow: some View {
        Button {
            store.beginPageComment()
        } label: {
            HStack(spacing: 8) {
                FKIcon(name: .pencil, size: 16, color: p.ink, lineWidth: 1.9)
                Text("Add a comment")
                    .font(FKType.quiet.font)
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
        .accessibilityLabel("Add a comment")
        .accessibilityHint("Starts a new thread on this page")
    }

    // MARK: - Live page history (read-only; live only, hidden when there is no history)

    // Round 18: History (N) header + card of version rows (Current chip, by/when meta).
    private func historySection(_ page: FKPage) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            FKSectionHeader(title: "History (\(page.history.count))", p: p)
                .padding(.top, 28)
            FKCard(p: p) {
                VStack(spacing: 0) {
                    ForEach(Array(page.history.enumerated()), id: \.offset) { index, entry in
                        if index > 0 { FKHairline(p: p, leading: 14, trailing: 14) }
                        historyRow(entry)
                    }
                }
            }
            .padding(.top, 10)
        }
    }

    // Read-only: one static labelled node per version (no button trait, no action, no link).
    private func historyRow(_ entry: FKPageVersion) -> some View {
        let meta = fkHistoryMeta(by: entry.by, when: entry.when, folder: entry.folder)
        return VStack(alignment: .leading, spacing: 3) {
            HStack(spacing: 6) {
                Text(fkVersionLabel(from: entry.from, version: entry.version))
                    .font(.system(size: 15.5, weight: .semibold))
                    .foregroundColor(p.ink)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
                if entry.current {
                    FKTag(text: "Current", tone: .green, p: p, icon: .check)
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
        .padding(.vertical, 12)
        .frame(maxWidth: .infinity, minHeight: 44, alignment: .leading)
        .accessibilityElement(children: .combine)
        .accessibilityLabel(fkHistoryRowLabel(version: entry.version, from: entry.from, by: entry.by, when: entry.when, current: entry.current, folder: entry.folder))
    }

    /// One said line: the same avatar/name/when/text layout as the original flat list.
    private func commentRow(_ comment: FKComment) -> some View {
        HStack(alignment: .top, spacing: 10) {
            FKAvatar(name: comment.by, p: p, size: 30)
            VStack(alignment: .leading, spacing: 3) {
                HStack(alignment: .firstTextBaseline, spacing: 8) {
                    Text(comment.by)
                        .font(.system(size: 14.5, weight: .semibold))
                        .foregroundColor(p.ink)
                    Spacer(minLength: 4)
                    Text(comment.when)
                        .font(FKType.meta.font)
                        .foregroundColor(p.soft)
                }
                Text(comment.text)
                    .font(.system(size: 15.5))
                    .foregroundColor(p.ink)
                    .lineSpacing(4)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
    }

    /// One thread block inside the Comments card: its said lines, a resolved marker when
    /// resolved, and thread actions (Reply/Resolve for open threads; Open again for
    /// resolved ones). Actions are live-only: fixture pages never reach this block.
    private func threadBlock(_ thread: FKThread) -> some View {
        let author = thread.said.first?.by ?? "the thread"
        return VStack(alignment: .leading, spacing: 0) {
                if thread.resolved {
                    HStack(spacing: 6) {
                        FKTag(text: "Resolved", tone: .green, p: p, icon: .check)
                        Spacer(minLength: 4)
                        Text(thread.when)
                            .font(FKType.meta.font)
                            .foregroundColor(p.soft)
                    }
                    .padding(.bottom, 2)
                }
                ForEach(Array(thread.said.enumerated()), id: \.offset) { index, comment in
                    commentRow(comment)
                        .padding(.vertical, 8)
                    if index < thread.said.count - 1 { FKHairline(p: p, leading: 14, trailing: 14) }
                }
                if !thread.resolved || thread.mayResolve {
                    FKHairline(p: p, leading: 14, trailing: 14)
                    HStack(spacing: 8) {
                        if thread.resolved {
                            if thread.mayResolve {
                                FKButton(
                                    title: "Open again",
                                    icon: .reset,
                                    kind: .quiet,
                                    height: 44,
                                    isEnabled: !store.actionLocked,
                                    a11yHint: "Reopens this thread",
                                    a11yLabel: "Open thread started by \(author) again",
                                    p: p
                                ) {
                                    store.reopenThread(thread.id)
                                }
                            }
                        } else {
                            FKButton(
                                title: "Reply",
                                icon: .pencil,
                                kind: .quiet,
                                height: 44,
                                isEnabled: !store.actionLocked,
                                a11yHint: "Replies to this thread",
                                a11yLabel: "Reply to \(author)",
                                p: p
                            ) {
                                store.beginReply(thread: thread)
                            }
                            if thread.mayResolve {
                                FKButton(
                                    title: "Resolve",
                                    icon: .check,
                                    kind: .quiet,
                                    height: 44,
                                    isEnabled: !store.actionLocked,
                                    a11yHint: "Marks this thread resolved",
                                    a11yLabel: "Resolve thread started by \(author)",
                                    p: p
                                ) {
                                    store.resolveThread(thread.id)
                                }
                            }
                        }
                        Spacer(minLength: 0)
                    }
                    .padding(.top, 1)
                }
            }
            .padding(.horizontal, 14)
            .padding(.vertical, 10)
    }
}
