import SwiftUI

// Round 20 — UiTree renderer (architecture §10 P2a walking skeleton). Renders the Rust core's
// golden-shaped UiTree for Today and Devices with the real design-system kit so it matches the
// legacy screens. Overlay dialog/toast are ignored (dialogs/toasts stay shell-native for P2a;
// the shell's alerts/sheets/toasts still fire); a tree banner is rendered here. The shell
// blocking screens (signed-out / first-load error) still own those states.

func fkUiTone(_ raw: String?) -> FKTone {
    switch (raw ?? "").lowercased() {
    case "yellow": return .yellow
    case "green": return .green
    case "teal": return .teal
    case "red": return .red
    case "orange": return .orange
    case "blue": return .blue
    default: return .grey
    }
}

func fkUiIcon(_ raw: String?) -> FKIconName { FKIconName.from(raw ?? "page") }

/// One page stub so the kit task/news rows can show the "Opens <title>." suffix the tree's
/// a11y label carries (the tree does not ship page models; the label is the only source).
private func fkUiPageTarget(title: String?, id: String) -> FKPage? {
    guard let title, !title.isEmpty else { return nil }
    return FKPage(id: id, title: title, kind: "", summary: "", author: "", updated: "", approved: "", properties: [], body: [], comments: [], threads: nil, history: [])
}

/// "Title. summary. when. Opens Spring catalogue." -> "Spring catalogue"
private func fkUiOpensTitle(from label: String?) -> String? {
    guard let label, let r = label.range(of: " Opens ") else { return nil }
    var t = String(label[r.upperBound...])
    if t.hasSuffix(".") { t.removeLast() }
    return t.isEmpty ? nil : t
}

private enum FKUiCardItem {
    case node(UiNode)
    case device(UiNode, pill: UiNode?, meta: String?)
    case key(UiNode, pill: UiNode?, meta: String?)
}

struct FKUiTreeScreen: View {
    @ObservedObject var store: AppStore
    let p: FKP
    let tree: UiTree
    let onAction: (UiAction) -> Void

    private var screen: String { tree.screen ?? "" }
    private var title: String { tree.topbar?.title ?? tree.title ?? "" }
    private var bodyNodes: [UiNode] { tree.body ?? [] }
    private var tools: [UiTool] { tree.tools ?? [] }

    var body: some View {
        VStack(spacing: 0) {
            topBar
            if let banner = tree.banner { bannerView(banner) }
            if !tools.isEmpty { toolsRow }
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    topNodes
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.bottom, 26)
            }
            .scrollIndicators(.never)
            tabBar
        }
        .background(p.bg)
    }

    // MARK: - top bar / tools / tab bar

    @ViewBuilder
    private var topBar: some View {
        let t = title
        let back = tree.topbar?.back
        let actions = tree.topbar?.actions ?? []
        if let back, !actions.isEmpty {
            FKTopBar(p: p, title: t, isHeading: screen == "devices", leading: { backButton(back) }, trailing: { actionsRow(actions) })
        } else if let back {
            FKTopBar(p: p, title: t, isHeading: screen == "devices", leading: { backButton(back) })
        } else if !actions.isEmpty {
            FKTopBar(p: p, title: t, isHeading: screen == "devices", trailing: { actionsRow(actions) })
        } else {
            FKTopBar(p: p, title: t, isHeading: screen == "devices")
        }
    }

    private func backButton(_ back: UiIconButton) -> some View {
        FKIconButton(icon: fkUiIcon(back.icon), label: back.label ?? "Back", p: p) {
            if back.enabled ?? true, let a = back.action { onAction(a) }
        }
        .accessibilityLabel(back.a11y?.label ?? back.label ?? "Back")
        .accessibilityHint(back.a11y?.hint ?? "")
    }

    private func actionsRow(_ actions: [UiIconButton]) -> some View {
        HStack(spacing: 4) {
            ForEach(Array(actions.enumerated()), id: \.offset) { _, action in
                FKIconButton(icon: fkUiIcon(action.icon), label: action.label ?? "", p: p) {
                    if action.enabled ?? true, let a = action.action { onAction(a) }
                }
                .accessibilityLabel(action.a11y?.label ?? action.label ?? "")
                .accessibilityHint(action.a11y?.hint ?? "")
            }
        }
    }

    private var toolsRow: some View {
        ScrollView(.horizontal) {
            HStack(spacing: 8) {
                ForEach(Array(tools.enumerated()), id: \.offset) { _, tool in
                    FKToolPill(icon: fkUiIcon(tool.icon), label: tool.label ?? "", p: p) {
                        if tool.enabled ?? true, let a = tool.action { onAction(a) }
                    }
                }
            }
            .padding(.horizontal, 18)
            .frame(height: 44)
        }
        .scrollIndicators(.never)
        .padding(.top, 4)
    }

    private var tabBar: some View {
        // The tree's tabbar carries selected + badge; fall back to shell state if absent.
        let selected = tree.tabbar?.selected.flatMap { FKTab(rawValue: $0) }
        let badge = tree.tabbar.map { $0.badge ?? 0 }
        return FKTabBar(state: store.state, p: p, onSelect: { tab in
            onAction(UiAction(id: "tab", params: ["tab": .string(tab.rawValue)]))
        }, selectedOverride: selected, badgeOverride: badge)
    }

    // MARK: - banner (tree-owned for P2a; shell blocking screens still own signed-out/first-load)

    private func bannerView(_ banner: UiBanner) -> some View {
        let kind = (banner.kind ?? "info").lowercased()
        let fill: Color = kind == "warn" ? p.yellow : (kind == "error" ? p.red : p.grey)
        let connection = store.state.connection
        let pending = connection?.pending ?? false
        return VStack(alignment: .leading, spacing: 6) {
            HStack(alignment: .top, spacing: 8) {
                FKIcon(name: .info, size: 15, color: p.ink, lineWidth: 1.9).padding(.top, 1)
                Text(banner.text ?? "")
                    .font(FKType.helper.font)
                    .foregroundColor(p.ink)
                    .lineSpacing(3)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
            }
            if let action = banner.action {
                HStack(spacing: 8) {
                    if kind == "warn", let connection {
                        Text("Live · \(fkLiveStatusLabel(connection.status)) · showing the last loaded workspace")
                            .font(.system(size: 12))
                            .foregroundColor(p.ink.opacity(0.78))
                            .multilineTextAlignment(.leading)
                            .fixedSize(horizontal: false, vertical: true)
                        Spacer(minLength: 4)
                    } else {
                        Spacer(minLength: 0)
                    }
                    FKButton(
                        title: pending ? "Retrying…" : "Retry",
                        icon: .reset,
                        kind: .secondary,
                        height: 44,
                        isEnabled: !pending,
                        a11yHint: "Asks the server again",
                        p: p
                    ) {
                        onAction(action)
                    }
                }
            }
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 10)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(RoundedRectangle(cornerRadius: 12, style: .continuous).fill(fill))
        .padding(.horizontal, 18)
        .padding(.top, 2)
        .padding(.bottom, 8)
        .accessibilityElement(children: .contain)
    }

    // MARK: - top-level body

    @ViewBuilder
    private var topNodes: some View {
        ForEach(Array(bodyNodes.enumerated()), id: \.offset) { index, node in
            let firstSection = node.kind == "section" && !bodyNodes.prefix(index).contains(where: { $0.kind == "section" })
            topNode(node, firstSection: firstSection)
        }
    }

    @ViewBuilder
    private func topNode(_ node: UiNode, firstSection: Bool) -> some View {
        switch node.kind {
        case "heading":
            headingView(node)
        case "text":
            topText(node)
        case "dayStrip":
            dayStripView(node)
        case "section":
            sectionView(node, firstSection: firstSection)
        case "row":
            if node.rowKind == "info" {
                footnoteView(node)
            } else if node.rowKind == "settings" || node.rowKind == "info" {
                quietRow(node).padding(.horizontal, 18).padding(.top, 10)
            } else {
                cardNode(node)
            }
        case "card":
            topCard(node)
        case "divider":
            FKHairline(p: p).padding(.horizontal, 18)
        case "button":
            if let b = node.button { uiButton(b).padding(.horizontal, 18).padding(.top, 10) }
        case "iconButton":
            if let ib = node.iconButton { iconButtonView(ib).padding(.horizontal, 18).padding(.top, 10) }
        case "emptyState":
            emptyStateView(node).padding(.horizontal, 18).padding(.top, 12)
        case "keyPill":
            if let t = node.text { FKKeyPill(text: t, p: p).padding(.horizontal, 18).padding(.top, 8) }
        case "chip":
            chipView(node).padding(.horizontal, 18).padding(.top, 8)
        case "propertyList":
            FKCard(p: p) { propertyListView(node) }.padding(.horizontal, 18).padding(.top, 10)
        case "statGrid":
            FKCard(p: p) { statGridView(node) }.padding(.horizontal, 18).padding(.top, 10)
        default:
            EmptyView()
        }
    }

    private func headingView(_ node: UiNode) -> some View {
        let role = node.role ?? ""
        if role == "greeting" {
            return AnyView(
                VStack(alignment: .leading, spacing: 0) {
                    ZStack {
                        RoundedRectangle(cornerRadius: 12, style: .continuous).fill(p.yellow)
                        FKIcon(name: fkUiIcon(node.icon ?? "sun"), size: 22, color: p.ink, lineWidth: 1.7)
                    }
                    .frame(width: 44, height: 44)
                    .accessibilityHidden(true)
                    Text(node.text ?? "")
                        .font(FKType.greeting.font)
                        .tracking(FKType.greeting.tracking)
                        .foregroundColor(p.ink)
                        .lineSpacing(2)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                        .padding(.top, 16)
                        .accessibilityAddTraits(.isHeader)
                }
                .padding(.horizontal, 18)
                .padding(.top, 8)
            )
        }
        let titleRole = role == "title"
        return AnyView(
            Text(node.text ?? "")
                .font(titleRole ? FKType.detailTitle.font : FKType.section.font)
                .tracking(titleRole ? FKType.detailTitle.tracking : FKType.section.tracking)
                .foregroundColor(p.ink)
                .multilineTextAlignment(.leading)
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityAddTraits(.isHeader)
                .padding(.horizontal, 18)
                .padding(.top, 16)
        )
    }

    private func topText(_ node: UiNode) -> some View {
        let t = node.text ?? ""
        let role = node.role ?? ""
        switch role {
        case "date":
            return AnyView(
                Text(t).font(FKType.date.font).foregroundColor(p.soft)
                    .multilineTextAlignment(.leading).fixedSize(horizontal: false, vertical: true)
                    .padding(.horizontal, 18).padding(.top, 4)
            )
        case "caption":
            return AnyView(
                Text(t).font(FKType.caption.font).foregroundColor(p.soft)
                    .multilineTextAlignment(.leading).fixedSize(horizontal: false, vertical: true)
                    .padding(.horizontal, 18).padding(.top, 8)
            )
        default:
            return AnyView(
                Text(t).font(FKType.helper.font).foregroundColor(p.soft)
                    .multilineTextAlignment(.leading).fixedSize(horizontal: false, vertical: true)
                    .padding(.horizontal, 18).padding(.top, 4)
            )
        }
    }

    private func dayStripView(_ node: UiNode) -> some View {
        ScrollView(.horizontal) {
            HStack(spacing: 8) {
                ForEach(Array((node.days ?? []).enumerated()), id: \.offset) { _, day in
                    dayCell(day)
                }
            }
            .padding(.horizontal, 18)
        }
        .scrollIndicators(.never)
        .padding(.top, 24)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(node.label ?? "Days")
    }

    private func dayCell(_ day: UiDay) -> some View {
        let selected = day.selected ?? false
        return Button {
            if let a = day.action { onAction(a) }
        } label: {
            VStack(spacing: 1) {
                Text(day.weekday ?? "")
                    .font(.system(size: 11.5, weight: .medium))
                    .foregroundColor(selected ? p.ink : p.soft)
                    .lineLimit(1)
                Text(day.day ?? "")
                    .font(FKType.dayNumber.font)
                    .foregroundColor(selected ? p.act : p.ink)
                    .lineLimit(1)
            }
            .frame(width: 44, height: 50)
            .background(RoundedRectangle(cornerRadius: 12, style: .continuous).fill(selected ? p.sel : Color.clear))
            .contentShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
        }
        .buttonStyle(FKPressStyle(wash: p.hover, radius: 12))
        .accessibilityLabel(day.a11y?.label ?? day.label ?? "")
        .accessibilityValue(day.a11y?.value ?? (selected ? "Selected" : "Not selected"))
        .accessibilityAddTraits(selected ? [.isSelected, .isButton] : .isButton)
        .accessibilityHint(day.a11y?.hint ?? "Shows this day")
    }

    // MARK: - sections and cards

    private func sectionView(_ node: UiNode, firstSection: Bool) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            FKSectionHeader(title: node.title ?? "", count: node.count, p: p)
                .padding(.horizontal, 18)
            sectionBody(node)
        }
        .padding(.top, screen == "devices" ? (firstSection ? 16 : 28) : 28)
    }

    @ViewBuilder
    private func sectionBody(_ node: UiNode) -> some View {
        let children = node.body ?? []
        let cards = children.filter { $0.kind == "card" }
        if !cards.isEmpty && cards.count == children.count {
            VStack(spacing: cards.count > 1 ? 12 : 0) {
                ForEach(Array(cards.enumerated()), id: \.offset) { _, card in
                    cardView(card)
                }
            }
            .padding(.horizontal, 18)
            .padding(.top, 10)
        } else {
            VStack(alignment: .leading, spacing: 0) {
                ForEach(Array(children.enumerated()), id: \.offset) { _, child in
                    cardNode(child)
                }
            }
            .padding(.horizontal, 18)
            .padding(.top, 10)
        }
    }

    @ViewBuilder
    private func topCard(_ node: UiNode) -> some View {
        let children = node.body ?? []
        if children.count == 1 && children[0].kind == "emptyState" {
            FKCard(p: p) { cardNode(children[0]) }
                .padding(.horizontal, 18)
                .padding(.top, 12)
        } else {
            FKCard(p: p) { cardChildren(children) }
                .padding(.horizontal, 18)
                .padding(.top, 10)
        }
    }

    private func cardView(_ node: UiNode) -> some View {
        FKCard(p: p) { cardChildren(node.body ?? []) }
    }

    private func cardItems(_ nodes: [UiNode]) -> [FKUiCardItem] {
        var out: [FKUiCardItem] = []
        var i = 0
        while i < nodes.count {
            let n = nodes[i]
            if n.kind == "row" && (n.rowKind == "device" || n.rowKind == "key") {
                var pill: UiNode? = nil
                var meta: String? = nil
                var j = i + 1
                if j < nodes.count && nodes[j].kind == "keyPill" { pill = nodes[j]; j += 1 }
                if j < nodes.count && nodes[j].kind == "text" && nodes[j].role == "meta" { meta = nodes[j].text; j += 1 }
                out.append(n.rowKind == "device" ? .device(n, pill: pill, meta: meta) : .key(n, pill: pill, meta: meta))
                i = j
            } else {
                out.append(.node(n))
                i += 1
            }
        }
        return out
    }

    @ViewBuilder
    private func cardChildren(_ nodes: [UiNode]) -> some View {
        let items = cardItems(nodes)
        // Leading alignment (legacy Devices cards): a centered VStack shifts a full-width
        // helper row by 0.5 pt when the content width is fractional.
        VStack(alignment: .leading, spacing: 0) {
            ForEach(Array(items.enumerated()), id: \.offset) { _, item in
                switch item {
                case .device(let row, let pill, let meta):
                    deviceHeader(row, pill: pill, meta: meta)
                case .key(let row, let pill, let meta):
                    keyRow(row, pill: pill, meta: meta)
                case .node(let n):
                    cardNode(n)
                }
            }
        }
    }

    @ViewBuilder
    private func cardNode(_ node: UiNode) -> some View {
        switch node.kind {
        case "row":
            switch node.rowKind {
            case "waiting":
                waitingRow(node)
            case "task":
                taskRow(node)
            case "news":
                newsRow(node)
            case "settings", "info":
                quietRow(node)
            case "device":
                deviceHeader(node, pill: nil, meta: node.meta)
            case "key":
                keyRow(node, pill: nil, meta: node.meta)
            default:
                quietRow(node)
            }
        case "divider":
            FKHairline(p: p, leading: 14, trailing: 14)
        case "text":
            cardText(node)
        case "keyPill":
            if let t = node.text {
                FKKeyPill(text: t, p: p)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding(.horizontal, 14)
                    .padding(.bottom, 8)
            }
        case "chip":
            chipView(node).padding(.horizontal, 14).padding(.vertical, 6)
        case "emptyState":
            emptyStateView(node)
        case "button":
            if let b = node.button { uiButton(b).padding(.horizontal, 14).padding(.vertical, 10) }
        case "iconButton":
            if let ib = node.iconButton { iconButtonView(ib).padding(.horizontal, 14).padding(.vertical, 6) }
        case "propertyList":
            propertyListView(node)
        case "statGrid":
            statGridView(node)
        default:
            EmptyView()
        }
    }

    @ViewBuilder
    private func cardText(_ node: UiNode) -> some View {
        let t = node.text ?? ""
        let role = node.role ?? ""
        if role == "helper" && screen == "devices" {
            HStack(alignment: .top, spacing: 6) {
                FKIcon(name: .lock, size: 13, color: p.soft, lineWidth: 1.8).padding(.top, 2)
                Text(t)
                    .font(FKType.helper.font)
                    .foregroundColor(p.soft)
                    .lineSpacing(2.5)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .padding(.horizontal, 14)
            .padding(.bottom, 12)
        } else if role == "helper" {
            Text(t).font(FKType.helper.font).foregroundColor(p.soft)
                .multilineTextAlignment(.leading).fixedSize(horizontal: false, vertical: true)
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.horizontal, 14).padding(.vertical, 12)
        } else if role == "meta" {
            Text(t).font(FKType.meta.font).foregroundColor(p.soft)
                .multilineTextAlignment(.leading).fixedSize(horizontal: false, vertical: true)
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.horizontal, 14).padding(.bottom, 10)
        } else if role == "caption" {
            Text(t).font(FKType.caption.font).foregroundColor(p.soft)
                .padding(.horizontal, 14).padding(.top, 8)
        } else if role == "summary" {
            // Empty copy inside a card: legacy Today uses 14 pt vertical padding.
            Text(t).font(FKType.summary.font).foregroundColor(p.soft)
                .multilineTextAlignment(.leading).fixedSize(horizontal: false, vertical: true)
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.horizontal, 14).padding(.vertical, 14)
        } else {
            Text(t).font(FKType.body.font).foregroundColor(p.ink)
                .multilineTextAlignment(.leading).fixedSize(horizontal: false, vertical: true)
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.horizontal, 14).padding(.vertical, 10)
        }
    }

    // MARK: - device / key cards (composed from the real kit, same as legacy Devices)

    private func deviceHeader(_ row: UiNode, pill: UiNode?, meta: String?) -> some View {
        HStack(alignment: .top, spacing: 12) {
            FKIconTile(icon: fkUiIcon(row.icon ?? "lock"), tone: fkUiTone(row.tone), p: p, size: 40)
            VStack(alignment: .leading, spacing: 4) {
                HStack(spacing: 6) {
                    Text(row.title ?? "")
                        .font(FKType.deviceName.font)
                        .foregroundColor(p.ink)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                    ForEach(Array((row.chips ?? []).enumerated()), id: \.offset) { _, chip in
                        let tone = fkUiTone(chip.tone)
                        FKTag(text: chip.text ?? "", tone: tone, p: p, icon: chip.icon.map(fkUiIcon), fill: tone == .teal ? p.sel : nil)
                    }
                    if let summary = row.summary, !summary.isEmpty {
                        Text(summary)
                            .font(FKType.helper.font)
                            .foregroundColor(p.soft)
                            .multilineTextAlignment(.leading)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                    Spacer(minLength: 0)
                }
                HStack(spacing: 8) {
                    if let pill, let text = pill.text { FKKeyPill(text: text, p: p) }
                    if let meta, !meta.isEmpty {
                        Text(meta)
                            .font(FKType.meta.font)
                            .foregroundColor(p.soft)
                            .multilineTextAlignment(.leading)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                    Spacer(minLength: 0)
                }
            }
        }
        .padding(.horizontal, 14)
        .padding(.top, 14)
        .padding(.bottom, 12)
        .accessibilityElement(children: .combine)
        .accessibilityLabel(row.a11y?.label ?? row.title ?? "")
    }

    private func keyRow(_ row: UiNode, pill: UiNode?, meta: String?) -> some View {
        let active = row.enabled ?? true
        let nameColor = active ? p.ink : p.soft
        return HStack(alignment: .top, spacing: 12) {
            FKIconTile(icon: fkUiIcon(row.icon ?? "key"), tone: fkUiTone(row.tone), p: p, size: 36)
            VStack(alignment: .leading, spacing: 4) {
                HStack(spacing: 6) {
                    Text(row.title ?? "")
                        .font(FKType.rowTitle.font)
                        .foregroundColor(nameColor)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                    ForEach(Array((row.chips ?? []).enumerated()), id: \.offset) { _, chip in
                        FKTag(text: chip.text ?? "", tone: fkUiTone(chip.tone), p: p, icon: chip.icon.map(fkUiIcon))
                    }
                    if let summary = row.summary, !summary.isEmpty {
                        Text(summary)
                            .font(FKType.helper.font)
                            .foregroundColor(p.soft)
                            .multilineTextAlignment(.leading)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                    Spacer(minLength: 0)
                }
                HStack(spacing: 8) {
                    if let pill, let text = pill.text { FKKeyPill(text: text, p: p) }
                    if let meta, !meta.isEmpty {
                        Text(meta)
                            .font(FKType.meta.font)
                            .foregroundColor(p.soft)
                            .multilineTextAlignment(.leading)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                    Spacer(minLength: 0)
                }
            }
            .accessibilityElement(children: .combine)
            .accessibilityLabel(row.a11y?.label ?? row.title ?? "")
            if let trailing = row.trailing, trailing.kind == "button", let b = trailing.button {
                uiButton(b, smallDanger: true)
            }
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 14)
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    // MARK: - rows via the real kit

    private func waitingRow(_ node: UiNode) -> some View {
        let chips = node.chips ?? []
        let status = chips.first(where: { fkUiTone($0.tone) == .yellow })?.text ?? chips.first?.text ?? "Waits"
        let kindChip = chips.last(where: { $0.text != status })?.text ?? ""
        let kind = kindChip.lowercased()
        var by = ""
        var when = node.meta ?? ""
        if when.hasPrefix("by ") {
            let rest = String(when.dropFirst(3))
            let parts = rest.components(separatedBy: " · ")
            by = parts.first ?? ""
            when = parts.dropFirst().joined(separator: " · ")
        }
        let item = FKItem(
            id: node.id ?? "",
            kind: kind,
            icon: node.icon ?? "page",
            title: node.title ?? "",
            summary: node.summary ?? "",
            by: by,
            when: when,
            status: status,
            body: [],
            properties: []
        )
        return FKWaitingRow(item: item, p: p) {
            if let a = node.action { onAction(a) }
        }
    }

    private func taskRow(_ node: UiNode) -> some View {
        let whenText = (node.chips ?? []).first?.text ?? ""
        let opens = fkUiOpensTitle(from: node.a11y?.label)
        let targetId = node.action?.string("id") ?? ""
        let target = fkUiPageTarget(title: opens, id: targetId)
        let task = FKTask(id: node.id ?? "", title: node.title ?? "", detail: node.summary ?? "", when: whenText, icon: node.icon ?? "page", pageId: opens == nil ? nil : targetId)
        let action = node.action
        return FKTaskRow(task: task, target: target, p: p, onOpen: action.map { a in { onAction(a) } })
    }

    private func newsRow(_ node: UiNode) -> some View {
        let opens = fkUiOpensTitle(from: node.a11y?.label)
        let targetId = node.action?.string("id") ?? ""
        let target = fkUiPageTarget(title: opens, id: targetId)
        let news = FKNews(id: node.id ?? "", title: node.title ?? "", summary: node.summary ?? "", when: node.meta ?? "", icon: node.icon ?? "page", pageId: opens == nil ? nil : targetId)
        let action = node.action
        return FKNewsRow(news: news, target: target, p: p, onOpen: action.map { a in { onAction(a) } })
    }

    private func quietRow(_ node: UiNode) -> some View {
        let allTasks = node.rowKind == "info"
        return Button {
            if node.enabled ?? true, let a = node.action { onAction(a) }
        } label: {
            HStack(spacing: 8) {
                if let icon = node.icon, !icon.isEmpty, node.rowKind == "settings" {
                    FKIcon(name: fkUiIcon(icon), size: 16, color: p.ink, lineWidth: 1.9)
                }
                Text(node.title ?? "")
                    .font(allTasks ? .system(size: 15.5, weight: .semibold) : FKType.quiet.font)
                    .foregroundColor(p.ink)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
                Spacer(minLength: 6)
                if node.trailing?.kind == "chevron" {
                    FKIcon(name: .chevronRight, size: 14, color: p.soft, lineWidth: 2)
                }
            }
            .padding(.horizontal, 14)
            .frame(maxWidth: .infinity, minHeight: 46, alignment: .leading)
            .contentShape(Rectangle())
        }
        .buttonStyle(FKPressStyle(wash: p.hover, radius: 0))
        .disabled(!(node.enabled ?? true))
        .accessibilityLabel(node.a11y?.label ?? node.title ?? "")
        .accessibilityHint(node.a11y?.hint ?? "")
    }

    private func footnoteView(_ node: UiNode) -> some View {
        HStack(spacing: 6) {
            FKIcon(name: .info, size: 13, color: p.soft, lineWidth: 1.8)
            Text(node.title ?? "")
                .font(FKType.meta.font)
                .foregroundColor(p.soft)
                .multilineTextAlignment(.leading)
                .fixedSize(horizontal: false, vertical: true)
        }
        .padding(.horizontal, 18)
        .padding(.top, 26)
        .accessibilityElement(children: .combine)
        .accessibilityLabel(node.a11y?.label ?? node.title ?? "")
    }

    // MARK: - buttons / chips / empty / misc nodes

    private func uiButton(_ b: UiButton, smallDanger: Bool = false) -> some View {
        let variant = b.variant ?? ""
        let kind: FKButtonKind
        let height: CGFloat
        let radius: CGFloat?
        let fontSize: CGFloat?
        if smallDanger || variant == "smallDanger" {
            kind = .danger; height = 38; radius = 10; fontSize = 13.5
        } else {
            switch variant {
            case "primary": kind = .primary; height = 48
            case "danger": kind = .danger; height = 46
            case "secondary": kind = .secondary; height = 46
            default: kind = .quiet; height = 44
            }
            radius = nil
            fontSize = nil
        }
        return FKButton(
            title: b.title ?? "",
            icon: b.icon.map(fkUiIcon),
            kind: kind,
            fullWidth: false,
            height: height,
            radius: radius,
            fontSize: fontSize,
            isEnabled: (b.enabled ?? true) && !(b.busy ?? false),
            a11yHint: b.a11y?.hint,
            a11yLabel: b.a11y?.label,
            p: p
        ) {
            if let a = b.action { onAction(a) }
        }
    }

    private func iconButtonView(_ ib: UiIconButton) -> some View {
        FKIconButton(icon: fkUiIcon(ib.icon), label: ib.label ?? "", p: p) {
            if ib.enabled ?? true, let a = ib.action { onAction(a) }
        }
        .accessibilityLabel(ib.a11y?.label ?? ib.label ?? "")
        .accessibilityHint(ib.a11y?.hint ?? "")
    }

    private func chipView(_ node: UiNode) -> some View {
        FKTag(text: node.text ?? "", tone: fkUiTone(node.tone), p: p, icon: node.icon.map(fkUiIcon))
    }

    @ViewBuilder
    private func emptyStateView(_ node: UiNode) -> some View {
        let btn = node.actionButton ?? node.button
        let title = node.title ?? ""
        let message = node.message ?? ""
        FKEmptyState(
            icon: fkUiIcon(node.icon ?? "check"),
            title: title,
            message: message,
            p: p,
            primaryTitle: btn?.title,
            primaryIcon: btn?.icon.map(fkUiIcon),
            primaryAction: btn?.action.map { a in { onAction(a) } }
        )
    }

    @ViewBuilder
    private func propertyListView(_ node: UiNode) -> some View {
        let rows = (node.rows ?? []).map { FKProperty(name: $0.label ?? "", value: $0.value ?? "") }
        FKPropertyList(properties: rows, p: p)
    }

    @ViewBuilder
    private func statGridView(_ node: UiNode) -> some View {
        let items = node.items ?? []
        let cols = max(1, node.columns ?? 2)
        let rows = stride(from: 0, to: items.count, by: cols).map { Array(items[$0..<min($0 + cols, items.count)]) }
        VStack(spacing: 10) {
            ForEach(Array(rows.enumerated()), id: \.offset) { _, row in
                HStack(spacing: 10) {
                    ForEach(Array(row.enumerated()), id: \.offset) { _, item in
                        VStack(alignment: .leading, spacing: 2) {
                            Text(item.value ?? "").font(FKType.statNumber.font).foregroundColor(p.ink)
                            Text(item.label ?? "").font(FKType.statLabel.font).foregroundColor(p.soft)
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                    }
                }
            }
        }
        .padding(14)
    }
}
