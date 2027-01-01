import SwiftUI

// Round 19 — design-system gallery. CLI only: factkeep-mvp --gallery DIR (run.sh gallery DIR).
// It is never reachable from the app navigation and is not rendered by --snapshot or
// --live-snapshot. Every block is built from the real kit (FKCard, FKTopBar, FKToolPill,
// FKTabBar, FKButton, FKIconButton, FKIconTile, FKTag, FKAvatar, FKWaitingRow, FKTaskRow,
// FKNewsRow, FKListButton, FKPropertyList, FKEmptyState, FKToastView, FKHairline,
// FKSectionHeader) and the typed theme (FKP / FKType / FKMetrics / FKGenerated).

enum FKGalleryPage: String, CaseIterable {
    case tokens, controls, patterns

    var title: String {
        switch self {
        case .tokens: return "Tokens"
        case .controls: return "Controls"
        case .patterns: return "Patterns"
        }
    }

    var parts: Int {
        switch self {
        case .tokens: return 5
        case .controls: return 3
        case .patterns: return 5
        }
    }
}

private func fkGalleryNum(_ v: CGFloat) -> String { String(format: "%g", Double(v)) }

private struct FKGalleryTypeSpec {
    let font: FKFont
    let sample: String
}

private let fkGalleryTypeSpecs: [FKGalleryTypeSpec] = [
    .init(font: FKType.greeting, sample: "Good evening, Ana"),
    .init(font: FKType.detailTitle, sample: "Chioggia"),
    .init(font: FKType.reviewTitle, sample: "How we work here"),
    .init(font: FKType.section, sample: "Waiting for you"),
    .init(font: FKType.caption, sample: "2 keys"),
    .init(font: FKType.dialogTitle, sample: "Sign out on this Mac?"),
    .init(font: FKType.body, sample: "The price of a kilo of Chioggia is 50."),
    .init(font: FKType.rowTitle, sample: "Say what is sown in March"),
    .init(font: FKType.deviceName, sample: "Ana"),
    .init(font: FKType.date, sample: "Thursday 31 December"),
    .init(font: FKType.summary, sample: "stock asks you something"),
    .init(font: FKType.value, sample: "larkmoor"),
    .init(font: FKType.action, sample: "Keep for later"),
    .init(font: FKType.quiet, sample: "All tasks"),
    .init(font: FKType.meta, sample: "by writer · just now"),
    .init(font: FKType.helper, sample: "Each non-empty line becomes a paragraph."),
    .init(font: FKType.label, sample: "Search pages"),
    .init(font: FKType.chip, sample: "Approved"),
    .init(font: FKType.tool, sample: "Journal"),
    .init(font: FKType.keyMono, sample: "Key be0ec804"),
    .init(font: FKType.weekday, sample: "Thu"),
    .init(font: FKType.dayNumber, sample: "31"),
    .init(font: FKType.tab, sample: "Today"),
    .init(font: FKType.tabSelected, sample: "Today"),
    .init(font: FKType.topbar, sample: "Today"),
    .init(font: FKType.topbarPushed, sample: "Review"),
    .init(font: FKType.button, sample: "Approve"),
    .init(font: FKType.buttonSmall, sample: "Keep for later"),
    .init(font: FKType.smallButton, sample: "End"),
    .init(font: FKType.statNumber, sample: "12"),
    .init(font: FKType.statLabel, sample: "Waiting"),
    .init(font: FKType.badge, sample: "5"),
]

private let fkGalleryPaletteKeys: [(String, KeyPath<FKP, Color>)] = [
    ("bg", \FKP.bg), ("side", \FKP.side), ("ink", \FKP.ink), ("soft", \FKP.soft),
    ("line", \FKP.line), ("hover", \FKP.hover), ("act", \FKP.act), ("on", \FKP.on),
    ("sel", \FKP.sel), ("yellow", \FKP.yellow), ("green", \FKP.green), ("teal", \FKP.teal),
    ("red", \FKP.red), ("orange", \FKP.orange), ("grey", \FKP.grey), ("blue", \FKP.blue),
]

private let fkGallerySpacingKeys = ["xxs", "xs", "sm", "md", "screen", "lg", "section", "card", "header", "xl"]

private let fkGalleryRadiusKeys: [(String, String)] = [
    ("chip", "radius.chip"), ("pill", "radius.pill"), ("input", "radius.input"),
    ("button", "radius.button"), ("card", "radius.card"), ("tile", "radius.tile"),
    ("hero", "radius.hero"), ("deviceTile", "radius.deviceTile"), ("keyPill", "radius.keyPill"),
    ("smallButton", "radius.smallButton"), ("sheet", "radius.sheet"),
]

struct FKDesignGallery: View {
    let p: FKP
    let page: FKGalleryPage
    let part: Int
    let state: FKAppState

    var body: some View {
        VStack(spacing: 0) {
            FKTopBar(p: p, title: "Design kit", isHeading: true, trailing: {
                Text("\(page.title) \(part + 1)/\(page.parts)")
                    .font(FKType.meta.font)
                    .foregroundColor(p.soft)
            })
            VStack(alignment: .leading, spacing: 10) {
                switch page {
                case .tokens: tokensBody
                case .controls: controlsBody
                case .patterns: patternsBody
                }
                Spacer(minLength: 0)
            }
            .padding(.top, 8)
            .padding(.bottom, 14)
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        }
        .background(p.bg)
    }

    // MARK: shared bits

    private func heading(_ text: String) -> some View {
        FKSectionHeader(title: text, p: p).padding(.horizontal, 18)
    }

    private func note(_ text: String) -> some View {
        Text(text)
            .font(FKType.meta.font)
            .foregroundColor(p.soft)
            .multilineTextAlignment(.leading)
            .fixedSize(horizontal: false, vertical: true)
            .padding(.horizontal, 18)
    }

    private func boldMeta(_ text: String) -> some View {
        Text(text)
            .font(FKType.meta.font)
            .foregroundColor(p.ink)
            .lineLimit(1)
    }

    // MARK: tokens

    @ViewBuilder
    private var tokensBody: some View {
        switch part {
        case 0: palettePart
        case 1: typePart(0..<11)
        case 2: typePart(11..<22)
        case 3: typePart(22..<32)
        default: metricsPart
        }
    }

    private var palettePart: some View {
        VStack(alignment: .leading, spacing: 8) {
            heading("Palette · 16 tokens")
            LazyVGrid(columns: [GridItem(.flexible(), spacing: 10), GridItem(.flexible(), spacing: 10)], spacing: 8) {
                ForEach(Array(fkGalleryPaletteKeys.enumerated()), id: \.offset) { _, entry in
                    HStack(spacing: 8) {
                        RoundedRectangle(cornerRadius: 6, style: .continuous).fill(p[keyPath: entry.1])
                            .frame(width: 26, height: 26)
                            .overlay(RoundedRectangle(cornerRadius: 6, style: .continuous).strokeBorder(p.line, lineWidth: 1))
                        VStack(alignment: .leading, spacing: 0) {
                            Text(entry.0).font(FKType.label.font).foregroundColor(p.ink)
                            Text(p[keyPath: entry.1].fkHex).font(FKType.meta.font).foregroundColor(p.soft)
                        }
                        Spacer(minLength: 0)
                    }
                }
            }
            .padding(.horizontal, 18)
            note("FKP reads FKGenerated.palette\(p.isDark ? "Dark" : "Light") (mobile/design/tokens.json); no raw hex in views.")
            note("Alpha: scrim \(fkGalleryNum(CGFloat(FKGenerated.scrimAlpha["light"] ?? 0))) light / \(fkGalleryNum(CGFloat(FKGenerated.scrimAlpha["dark"] ?? 0))) dark · shadow \(fkGalleryNum(CGFloat(FKGenerated.shadowAlpha["light"] ?? 0))) light / \(fkGalleryNum(CGFloat(FKGenerated.shadowAlpha["dark"] ?? 0))) dark.")
        }
    }

    private func typePart(_ range: Range<Int>) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            heading("Type · roles \(range.lowerBound + 1)–\(range.upperBound) of 32")
            ForEach(Array(range), id: \.self) { index in
                let spec = fkGalleryTypeSpecs[index]
                VStack(alignment: .leading, spacing: 1) {
                    Text(fkGalleryTypeMeta(spec.font)).font(FKType.meta.font).foregroundColor(p.soft).lineLimit(1)
                    Text(spec.sample)
                        .font(spec.font.font)
                        .tracking(spec.font.tracking)
                        .foregroundColor(p.ink)
                        .lineLimit(1)
                        .fixedSize(horizontal: false, vertical: true)
                }
                .padding(.horizontal, 18)
            }
        }
    }

    private func fkGalleryTypeMeta(_ f: FKFont) -> String {
        let raw = FKGenerated.type.first { $0.name == f.name }
        let weight = raw?.weight ?? 400
        var parts = ["\(f.name)", "\(fkGalleryNum(f.size))/\(weight)", "lh \(fkGalleryNum(f.lineHeight))"]
        if f.tracking != 0 { parts.append("track \(fkGalleryNum(f.tracking))") }
        if f.family == "mono" { parts.append("mono") }
        if f.tnum { parts.append("tnum") }
        return parts.joined(separator: " · ")
    }

    private var metricsPart: some View {
        VStack(alignment: .leading, spacing: 8) {
            heading("Spacing")
            HStack(alignment: .bottom, spacing: 8) {
                ForEach(fkGallerySpacingKeys, id: \.self) { key in
                    let value = FKGenerated.metrics["spacing.\(key)"] ?? 0
                    VStack(spacing: 2) {
                        RoundedRectangle(cornerRadius: 2, style: .continuous).fill(p.act).frame(width: max(2, value), height: 8)
                        Text(key).font(FKType.badge.font).foregroundColor(p.soft).lineLimit(1).minimumScaleFactor(0.55)
                        Text(fkGalleryNum(value)).font(FKType.meta.font).foregroundColor(p.ink)
                    }
                    .frame(maxWidth: .infinity)
                }
            }
            .padding(.horizontal, 18)
            heading("Radius")
            LazyVGrid(columns: [GridItem(.flexible(), spacing: 8), GridItem(.flexible(), spacing: 8), GridItem(.flexible(), spacing: 8)], spacing: 6) {
                ForEach(fkGalleryRadiusKeys, id: \.0) { entry in
                    let value = FKGenerated.metrics[entry.1] ?? 0
                    HStack(spacing: 6) {
                        RoundedRectangle(cornerRadius: min(value, 12), style: .continuous).fill(p.side)
                            .frame(width: 22, height: 22)
                            .overlay(RoundedRectangle(cornerRadius: min(value, 12), style: .continuous).strokeBorder(p.line, lineWidth: 1))
                        VStack(alignment: .leading, spacing: 0) {
                            Text(entry.0).font(FKType.badge.font).foregroundColor(p.ink).lineLimit(1)
                            Text(fkGalleryNum(value)).font(FKType.meta.font).foregroundColor(p.soft)
                        }
                        Spacer(minLength: 0)
                    }
                }
            }
            .padding(.horizontal, 18)
            heading("Sizes · heights")
            VStack(alignment: .leading, spacing: 8) {
                HStack(alignment: .bottom, spacing: 8) {
                    sizeSample("primary", "size.primaryButton")
                    sizeSample("secondary", "size.secondaryButton")
                    sizeSample("quiet", "size.quietButton")
                    sizeSample("smallDanger", "size.smallDanger")
                    sizeSample("toolPill", "size.toolPill")
                }
                HStack(alignment: .bottom, spacing: 8) {
                    sizeSample("iconTile", "size.iconTile")
                    sizeSample("tileSmall", "size.iconTileSmall")
                    sizeSample("heroTile", "size.heroTile")
                    sizeSample("deviceTile", "size.deviceTile")
                    sizeSample("dayW×H", "size.dayCellHeight")
                }
            }
            .padding(.horizontal, 18)
            note("Targets: minTarget \(fkGalleryNum(FKMetrics.minTarget)) · icon buttons 44×44 · fields 48 · top bar \(fkGalleryNum(FKMetrics.topBarHeight)) · tab bar \(fkGalleryNum(FKMetrics.tabBarHeight)) · screen \(fkGalleryNum(FKMetrics.screenWidth))×\(fkGalleryNum(FKMetrics.screenHeight)).")
            note("Motion: press \(fkGalleryNum(CGFloat(FKGenerated.motion["press"] ?? 0)))s · change \(fkGalleryNum(CGFloat(FKGenerated.motion["change"] ?? 0)))s · push \(fkGalleryNum(CGFloat(FKGenerated.motion["push"] ?? 0)))s · toast \(fkGalleryNum(CGFloat(FKGenerated.motion["toast"] ?? 0)))s.")
        }
    }

    private func sizeSample(_ name: String, _ key: String) -> some View {
        let value = FKGenerated.metrics[key] ?? 0
        return VStack(spacing: 2) {
            RoundedRectangle(cornerRadius: 6, style: .continuous).fill(p.side)
                .frame(width: 34, height: max(8, value))
                .overlay(RoundedRectangle(cornerRadius: 6, style: .continuous).strokeBorder(p.line, lineWidth: 1))
            Text(name).font(FKType.badge.font).foregroundColor(p.soft).lineLimit(1).minimumScaleFactor(0.7)
            Text(fkGalleryNum(value)).font(FKType.meta.font).foregroundColor(p.ink)
        }
        .frame(maxWidth: .infinity)
    }

    // MARK: controls

    @ViewBuilder
    private var controlsBody: some View {
        switch part {
        case 0: buttonsPart
        case 1: atomsPart
        default: fieldsPart
        }
    }

    private var buttonsPart: some View {
        VStack(alignment: .leading, spacing: 8) {
            heading("Buttons")
            VStack(spacing: 10) {
                FKButton(title: "Approve", icon: .check, kind: .primary, fullWidth: true, height: 48, p: p) {}
                FKButton(title: "Refuse", icon: .x, kind: .danger, fullWidth: true, height: 46, p: p) {}
                FKButton(title: "Edit page", icon: .pencil, kind: .secondary, fullWidth: true, height: 46, p: p) {}
                HStack(spacing: 10) {
                    FKButton(title: "End", kind: .danger, height: 38, radius: 10, fontSize: 13.5, a11yLabel: "End writer's key", p: p) {}
                    FKButton(title: "Keep for later", icon: .clock, kind: .quiet, height: 44, p: p) {}
                }
                FKButton(title: "Save page", icon: .check, kind: .primary, fullWidth: true, height: 48, isEnabled: false, p: p) {}
                HStack(spacing: 10) {
                    FKButton(title: "Edit page", icon: .pencil, kind: .secondary, height: 44, isEnabled: false, p: p) {}
                    FKButton(title: "Cancel", kind: .quiet, height: 44, p: p) {}
                }
            }
            .padding(.horizontal, 18)
            note("FKButton: primary 48/r12 · secondary 46/r12 + line · compact secondary 44 · quiet 44 · small danger 38/r10 (13.5/600); every button keeps a 44 pt target. Disabled = grey fill / soft ink.")
            heading("Icon buttons · 44×44")
            HStack(spacing: 4) {
                FKIconButton(icon: .back, label: "Back", p: p) {}
                FKIconButton(icon: .plus, label: "Add", p: p) {}
                FKIconButton(icon: .search, label: "Search", p: p) {}
                FKIconButton(icon: .signOut, label: "Sign out", p: p) {}
                FKIconButton(icon: .settings, label: "Settings", p: p) {}
                FKIconButton(icon: .chevronRight, label: "More", p: p) {}
            }
            .padding(.horizontal, 18)
            note("FKIconButton: 19 pt stroke icon, 44 pt target, hover wash r10, accessibility label.")
        }
    }

    private var atomsPart: some View {
        VStack(alignment: .leading, spacing: 8) {
            heading("Chips · every tone")
            VStack(alignment: .leading, spacing: 6) {
                HStack(spacing: 6) {
                    FKTag(text: "Waits", tone: .yellow, p: p, icon: .clock)
                    FKTag(text: "Approved", tone: .green, p: p, icon: .check)
                    FKTag(text: "Current", tone: .green, p: p, icon: .check)
                }
                HStack(spacing: 6) {
                    FKTag(text: "Agent", tone: .teal, p: p)
                    FKTag(text: "Refused", tone: .red, p: p, icon: .x)
                    FKTag(text: "In work", tone: .blue, p: p)
                    FKTag(text: "Orange", tone: .orange, p: p)
                }
                HStack(spacing: 6) {
                    FKTag(text: "Rule", tone: .grey, p: p)
                    FKTag(text: "5", tone: .grey, p: p)
                    FKTag(text: "This device", tone: .grey, p: p, fill: p.sel)
                }
                note("FKTag: chip 13/600, 9×4 padding, capsule; tones yellow/green/teal/red/blue/orange/grey; optional icon and fill override (This device uses sel).")
            }
            .padding(.horizontal, 18)
            heading("Icon tiles · avatars")
            HStack(spacing: 8) {
                FKIconTile(icon: .document, tone: .grey, p: p, size: 36)
                FKIconTile(icon: .lock, tone: .teal, p: p, size: 40)
                FKIconTile(icon: .key, tone: .grey, p: p, size: 36)
                FKIconTile(icon: .check, tone: .green, p: p, size: 36)
                FKIconTile(icon: .x, tone: .red, p: p, size: 36)
                FKAvatar(name: "Ana", p: p, size: 30)
                FKAvatar(name: "writer", p: p, size: 30)
                FKAvatar(name: "Ines", p: p, size: 40)
                Spacer(minLength: 0)
            }
            .padding(.horizontal, 18)
            heading("Icons · \(FKIconName.allCases.count) glyphs")
            LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 4), count: 6), spacing: 6) {
                ForEach(FKIconName.allCases, id: \.self) { name in
                    VStack(spacing: 2) {
                        FKIcon(name: name, size: 20, color: p.ink, lineWidth: 1.8)
                        Text(name.rawValue).font(FKType.badge.font).foregroundColor(p.soft).lineLimit(1).minimumScaleFactor(0.6)
                    }
                    .frame(maxWidth: .infinity)
                }
            }
            .padding(.horizontal, 18)
        }
    }

    private var fieldsPart: some View {
        VStack(alignment: .leading, spacing: 8) {
            heading("Fields")
            VStack(alignment: .leading, spacing: 12) {
                VStack(alignment: .leading, spacing: 6) {
                    Text("Search pages").font(FKType.label.font).foregroundColor(p.soft)
                    HStack {
                        Text("chioggia").font(FKType.body.font).foregroundColor(p.ink)
                        Spacer(minLength: 0)
                    }
                    .padding(.horizontal, 14)
                    .frame(minHeight: 48)
                    .background(RoundedRectangle(cornerRadius: 12, style: .continuous).fill(p.bg))
                    .overlay(RoundedRectangle(cornerRadius: 12, style: .continuous).strokeBorder(p.soft, lineWidth: 1))
                    note("Text field: label 13.5/600; 48 high, r12, bg fill, 1 pt soft border, body 16/400.")
                }
                VStack(alignment: .leading, spacing: 6) {
                    Text("Note").font(FKType.label.font).foregroundColor(p.soft)
                    Text("Write the note. Each non-empty line becomes a paragraph.")
                        .font(FKType.body.font)
                        .foregroundColor(p.soft)
                        .frame(maxWidth: .infinity, minHeight: 92, alignment: .topLeading)
                        .padding(.horizontal, 14)
                        .padding(.vertical, 10)
                        .background(RoundedRectangle(cornerRadius: 12, style: .continuous).fill(p.bg))
                        .overlay(RoundedRectangle(cornerRadius: 12, style: .continuous).strokeBorder(p.soft, lineWidth: 1))
                    note("Textarea (Capture / Edit): same field treatment; helper 13.5/400 soft.")
                }
                VStack(alignment: .leading, spacing: 6) {
                    Text("Appearance").font(FKType.label.font).foregroundColor(p.soft)
                    HStack(spacing: 8) {
                        appearanceCell("System", .monitor, selected: true)
                        appearanceCell("Light", .sun, selected: false)
                        appearanceCell("Dark", .moon, selected: false)
                    }
                    note("Appearance control (Settings): 44 high, r10, act fill + on ink when selected, line border otherwise.")
                }
            }
            .padding(.horizontal, 18)
            heading("Feedback")
            VStack(spacing: 8) {
                FKToastView(toast: FKToast(text: "Saved “Chioggia”", kind: "ok"), p: p) {}
                FKToastView(toast: FKToast(text: "Couldn’t save the page: conflict.", kind: "warn"), p: p) {}
            }
            .padding(.horizontal, 18)
            note("FKToastView: ink fill, bg text, ok/warn/info icon, shadow, max width 354. Confirm alerts are native NSAlert (sign-out / end key) and the Refuse reason sheet; the live refresh banner (FKConnectionBanner) is store-driven and live-only, so it is not shown in the gallery.")
        }
    }

    private func appearanceCell(_ label: String, _ icon: FKIconName, selected: Bool) -> some View {
        HStack(spacing: 6) {
            FKIcon(name: icon, size: 15, color: selected ? p.on : p.ink, lineWidth: 1.8)
            Text(label).font(.system(size: 14, weight: .semibold)).foregroundColor(selected ? p.on : p.ink).lineLimit(1)
        }
        .frame(maxWidth: .infinity)
        .frame(height: 44)
        .background(RoundedRectangle(cornerRadius: 10, style: .continuous).fill(selected ? p.act : p.side))
        .overlay(RoundedRectangle(cornerRadius: 10, style: .continuous).strokeBorder(selected ? Color.clear : p.line, lineWidth: 1))
    }

    // MARK: patterns

    @ViewBuilder
    private var patternsBody: some View {
        switch part {
        case 0: barsPart
        case 1: rowsPart
        case 2: listPart
        case 3: deviceCardsPart
        default: statesPart
        }
    }

    private func frameBox<Content: View>(@ViewBuilder _ content: () -> Content) -> some View {
        content()
            .background(p.bg)
            .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
            .overlay(RoundedRectangle(cornerRadius: 12, style: .continuous).strokeBorder(p.line, lineWidth: 1))
            .padding(.horizontal, 18)
    }

    private var barsPart: some View {
        VStack(alignment: .leading, spacing: 8) {
            heading("Top bars · root and pushed")
            VStack(spacing: 8) {
                frameBox { FKTopBar(p: p, title: "Today", isHeading: true) }
                frameBox {
                    FKTopBar(p: p, title: "Review", isHeading: true, leading: {
                        FKIconButton(icon: .back, label: "Back", p: p) {}
                    }, trailing: {
                        Text("1 of 5").font(FKType.meta.font).foregroundColor(p.soft)
                    })
                }
            }
            note("Root title at the 18 pt margin (topbar 17/600). Pushed: 44 pt Back slot reaches 12, title x 60, trailing meta ends at 18.")
            heading("Today tool pills")
            ScrollView(.horizontal) {
                HStack(spacing: 8) {
                    FKToolPill(icon: .search, label: "Search", p: p) {}
                    FKToolPill(icon: .journal, label: "Journal", p: p) {}
                    FKToolPill(icon: .graph, label: "Graph", p: p) {}
                    FKToolPill(icon: .members, label: "Members", p: p) {}
                    FKToolPill(icon: .trust, label: "Trust", p: p) {}
                }
                .padding(.horizontal, 18)
            }
            .scrollIndicators(.never)
            .frame(height: 44)
            note("FKToolPill: 36 high, side fill + 1px line, r999, icon 15 + tool 13.5/600, 44 pt hit; order Search, Journal, Graph, Members, Trust (next pill peeks).")
            heading("Tab bar")
            FKTabBar(state: state, p: p) { _ in }
            note("FKTabBar: 62 high, 4 tabs, Inbox badge from waitingCount, selected uses act/tabSelected; persistent on every screen.")
        }
    }

    private var rowsPart: some View {
        VStack(alignment: .leading, spacing: 8) {
            heading("Section header · card · waiting rows")
            FKCard(p: p) {
                VStack(spacing: 0) {
                    FKWaitingRow(item: state.waiting[0], p: p) {}
                    FKHairline(p: p, leading: 14, trailing: 14)
                    FKWaitingRow(item: state.waiting[1], p: p) {}
                }
            }
            .padding(.horizontal, 18)
            note("FKSectionHeader (title 17.5/700 −0.2; count chip trailing) + FKCard (side + line, r16) + FKWaitingRow (tile 36, title full width, Waits chip + chevron in the summary band, meta full width; 14/14 hairline inset).")
            heading("Task row · news row")
            FKCard(p: p) {
                VStack(spacing: 0) {
                    if let task = state.tasks.first {
                        FKTaskRow(task: task, target: nil, p: p, onOpen: {})
                        FKHairline(p: p, leading: 14, trailing: 14)
                    }
                    if let news = state.news.first {
                        FKNewsRow(news: news, target: nil, p: p, onOpen: {})
                    }
                }
            }
            .padding(.horizontal, 18)
            note("FKTaskRow / FKNewsRow: tile 36, rowTitle 16/600, summary 14.5, meta 12.5, trailing chip + 14 pt chevron where present.")
            Spacer(minLength: 0)
        }
    }

    private var listPart: some View {
        VStack(alignment: .leading, spacing: 8) {
            heading("Info / settings rows")
            FKCard(p: p) {
                VStack(spacing: 0) {
                    FKListButton(icon: .server, title: "Reload from server", subline: "Fetches the workspace again.", p: p) {}
                    FKHairline(p: p, leading: 14, trailing: 14)
                    FKListButton(icon: .lock, title: "Devices & keys", subline: "This device and the other keys in this space.", p: p) {}
                }
            }
            .padding(.horizontal, 18)
            note("FKListButton: tile 36, rowTitle 16/600, summary 14.5 soft, chevron 14, 14/14 padding, min 56.")
            heading("Property list")
            FKCard(p: p) {
                FKPropertyList(properties: Array((state.pages.first?.properties ?? []).prefix(3)), p: p)
            }
            .padding(.horizontal, 18)
            note("FKPropertyList: label 13.5 soft over value 15.5/500 ink, 11 padding, inset hairlines.")
            heading("Stat grid · statNumber / statLabel")
            FKCard(p: p) {
                VStack(spacing: 10) {
                    HStack(spacing: 10) {
                        statCell("Waiting", "\(state.stats.waiting)")
                        statCell("Approved", "\(state.stats.approved)")
                    }
                    HStack(spacing: 10) {
                        statCell("Tasks", "\(state.stats.tasks)")
                        statCell("Refused", "\(state.stats.refused)")
                    }
                }
                .padding(14)
            }
            .padding(.horizontal, 18)
            note("Pattern uses FKType.statNumber (16.5/600, tabular digits) + statLabel (14.5/400). Note: SettingsScreen today renders its numbers at a custom 14/600 and labels 13/400 — see NOTES.md gap.")
            Spacer(minLength: 0)
        }
    }

    private func statCell(_ label: String, _ value: String) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(value).font(FKType.statNumber.font).foregroundColor(p.ink)
            Text(label).font(FKType.statLabel.font).foregroundColor(p.soft)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private var deviceCardsPart: some View {
        VStack(alignment: .leading, spacing: 8) {
            heading("This device card")
            FKCard(p: p) {
                VStack(alignment: .leading, spacing: 10) {
                    HStack(spacing: 12) {
                        FKIconTile(icon: .lock, tone: .teal, p: p, size: 40)
                        VStack(alignment: .leading, spacing: 2) {
                            HStack(spacing: 8) {
                                Text("Ana").font(FKType.deviceName.font).foregroundColor(p.ink).lineLimit(1)
                                FKTag(text: "This device", tone: .grey, p: p, fill: p.sel)
                                Text("manage").font(FKType.caption.font).foregroundColor(p.soft)
                            }
                            HStack(spacing: 8) {
                                keyPill("be0ec804")
                                Text("made just now").font(FKType.meta.font).foregroundColor(p.soft)
                            }
                        }
                        Spacer(minLength: 0)
                    }
                    HStack(alignment: .top, spacing: 8) {
                        FKIcon(name: .lock, size: 13, color: p.soft, lineWidth: 1.8).padding(.top, 2)
                        Text("Signing out forgets this key on this device. The server does not end the key you are signed in with — end it from another key that may manage.")
                            .font(FKType.helper.font)
                            .foregroundColor(p.soft)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                    FKHairline(p: p, leading: 0, trailing: 0)
                    HStack(spacing: 8) {
                        FKIcon(name: .signOut, size: 16, color: p.ink, lineWidth: 1.9)
                        Text("Sign out on this device").font(FKType.quiet.font).foregroundColor(p.ink)
                        Spacer(minLength: 0)
                        FKIcon(name: .chevronRight, size: 14, color: p.soft, lineWidth: 2)
                    }
                    .frame(minHeight: 30)
                }
                .padding(14)
            }
            .padding(.horizontal, 18)
            heading("Other keys · active and ended")
            FKCard(p: p) {
                HStack(spacing: 10) {
                    FKIconTile(icon: .key, tone: .grey, p: p, size: 36)
                    VStack(alignment: .leading, spacing: 2) {
                        HStack(spacing: 6) {
                            Text("writer").font(FKType.rowTitle.font).foregroundColor(p.ink).lineLimit(1)
                            Text("work").font(FKType.caption.font).foregroundColor(p.soft).lineLimit(1)
                        }
                        HStack(spacing: 8) {
                            keyPill("9c2e41b0")
                            Text("made just now").font(FKType.meta.font).foregroundColor(p.soft)
                        }
                    }
                    Spacer(minLength: 0)
                    FKButton(title: "End", kind: .danger, height: 38, radius: 10, fontSize: 13.5, a11yLabel: "End writer's key", p: p) {}
                }
                .padding(14)
            }
            .padding(.horizontal, 18)
            FKCard(p: p) {
                HStack(spacing: 10) {
                    FKIconTile(icon: .key, tone: .grey, p: p, size: 36)
                    VStack(alignment: .leading, spacing: 2) {
                        HStack(spacing: 6) {
                            Text("writer").font(FKType.rowTitle.font).foregroundColor(p.soft).lineLimit(1)
                            FKTag(text: "Ended", tone: .grey, p: p)
                            Text("work").font(FKType.caption.font).foregroundColor(p.soft).lineLimit(1)
                        }
                        HStack(spacing: 8) {
                            keyPill("9c2e41b0")
                            Text("made just now · ended just now").font(FKType.meta.font).foregroundColor(p.soft)
                        }
                    }
                    Spacer(minLength: 0)
                }
                .padding(14)
            }
            .padding(.horizontal, 18)
            note("Device patterns composed from the real kit exactly as DevicesScreen: FKCard, FKIconTile (lock 40 for This device, key 36 for Other keys), FKTag (sel fill / grey Ended), FKButton small danger End (38/r10, label End {name}'s key), key pill in keyMono 12.5/500 monospaced. The device-row builders are screen-private (no FKDeviceCard component yet).")
            Spacer(minLength: 0)
        }
    }

    private func keyPill(_ id: String) -> some View {
        Text("Key \(id)")
            .font(FKType.keyMono.font)
            .foregroundColor(p.ink)
            .lineLimit(1)
            .padding(.horizontal, 6)
            .padding(.vertical, 2)
            .background(RoundedRectangle(cornerRadius: 6, style: .continuous).fill(p.grey))
    }

    private var statesPart: some View {
        VStack(alignment: .leading, spacing: 8) {
            heading("History row · Current")
            FKCard(p: p) {
                VStack(alignment: .leading, spacing: 3) {
                    HStack(spacing: 8) {
                        Text("Version 2").font(.system(size: 15.5, weight: .semibold)).foregroundColor(p.ink)
                        FKTag(text: "Current", tone: .green, p: p, icon: .check)
                    }
                    Text("by Ana · just now").font(FKType.meta.font).foregroundColor(p.soft)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.horizontal, 14)
                .padding(.vertical, 11)
            }
            .padding(.horizontal, 18)
            note("History row (Page): title is a custom 15.5/600 today (no exact token role; dayNumber is 15.5/600 but is the day-strip role — see NOTES gap); meta 12.5, Current chip green + check.")
            heading("Empty state")
            FKCard(p: p) {
                FKEmptyState(icon: .check, title: "Nothing waits for you", message: "Your agents ask when they need you.", p: p)
            }
            .padding(.horizontal, 18)
            heading("Confirm dialog · static")
            FKCard(p: p) {
                VStack(alignment: .leading, spacing: 8) {
                    Text("Sign out on this Mac?").font(FKType.dialogTitle.font).foregroundColor(p.ink)
                    Text("The workspace data on screen is cleared. You’ll need a valid key and a restart to review again.")
                        .font(FKType.body.font)
                        .foregroundColor(p.soft)
                        .fixedSize(horizontal: false, vertical: true)
                    HStack(spacing: 8) {
                        Spacer(minLength: 0)
                        FKButton(title: "Cancel", kind: .quiet, height: 44, p: p) {}
                        FKButton(title: "Sign out", kind: .danger, height: 44, p: p) {}
                    }
                }
                .padding(14)
            }
            .padding(.horizontal, 18)
            FKToastView(toast: FKToast(text: "Ended “writer”", kind: "ok"), p: p) {}
                .padding(.horizontal, 18)
            note("Static dialog illustration with FKType.dialogTitle (19/700) + FKType.body + FKButton. In the app, sign-out and end-key confirmations are native NSAlert alerts and the Refuse reason sheet is a custom AppKit sheet.")
            Spacer(minLength: 0)
        }
    }
}

/// Off-screen bitmap for a gallery page (same AppKit NSHostingView + cacheDisplay path as
/// the QA snapshots; no store or navigation state, so the gallery can never leak into the
/// app screens or the baseline).
@MainActor
func fkGalleryBitmap<Content: View>(_ view: Content, scheme: FKAppearance, size: NSSize) -> NSBitmapImageRep? {
    let styled = view
        .frame(width: size.width, height: size.height)
        .environment(\.colorScheme, scheme == .dark ? ColorScheme.dark : ColorScheme.light)
    let hosting = NSHostingView(rootView: styled)
    hosting.frame = NSRect(origin: .zero, size: size)
    let window = NSWindow(
        contentRect: NSRect(origin: .zero, size: size),
        styleMask: [.borderless],
        backing: .buffered,
        defer: false
    )
    window.isReleasedWhenClosed = false
    window.backgroundColor = .clear
    window.contentView = hosting
    window.setFrameOrigin(NSPoint(x: -20000, y: -20000))
    window.orderFrontRegardless()
    hosting.layoutSubtreeIfNeeded()
    RunLoop.main.run(until: Date().addingTimeInterval(0.30))
    hosting.layoutSubtreeIfNeeded()
    hosting.displayIfNeeded()
    fkHideLegacyScrollers(in: window.contentView)
    hosting.layoutSubtreeIfNeeded()
    RunLoop.main.run(until: Date().addingTimeInterval(0.10))
    fkHideLegacyScrollers(in: window.contentView)
    hosting.layoutSubtreeIfNeeded()
    hosting.displayIfNeeded()
    guard let rep = hosting.bitmapImageRepForCachingDisplay(in: hosting.bounds) else {
        window.orderOut(nil)
        window.contentView = nil
        return nil
    }
    hosting.cacheDisplay(in: hosting.bounds, to: rep)
    window.orderOut(nil)
    window.contentView = nil
    return rep
}
