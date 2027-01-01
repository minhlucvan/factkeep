import SwiftUI

// Shared Factkeep components (mobile/design/mvp.md section 6). No fact text and no
// raw colours live here: every colour comes from FKP, every fact string from state.

enum FKTone {
    case grey, yellow, green, teal, red, orange, blue

    func bg(_ p: FKP) -> Color {
        switch self {
        case .grey: return p.grey
        case .yellow: return p.yellow
        case .green: return p.green
        case .teal: return p.teal
        case .red: return p.red
        case .orange: return p.orange
        case .blue: return p.blue
        }
    }
}

/// Icon tile tone mapping from the design contract: agent = teal, approved = green,
/// refused = red; everything else neutral grey.
func fkNewsTone(_ icon: String) -> FKTone {
    switch icon {
    case "agents": return .teal
    case "check": return .green
    case "x": return .red
    default: return .grey
    }
}

func fkKindTone(_ kind: String) -> FKTone {
    return kind.lowercased() == "agent" ? .teal : .grey
}

/// Kind label mapping: price -> Price, agent -> Agent, ...; unknown kinds are capitalised.
func fkKindLabel(_ kind: String) -> String {
    switch kind.lowercased() {
    case "price": return "Price"
    case "agent": return "Agent"
    case "note": return "Note"
    case "page": return "Page"
    case "variety": return "Variety"
    case "report": return "Report"
    default: return kind.prefix(1).uppercased() + kind.dropFirst()
    }
}

// MARK: - Press feedback

struct FKPressStyle: ButtonStyle {
    var pressedScale: CGFloat = 0.97
    var wash: Color? = nil
    var radius: CGFloat = 10
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .background(
                RoundedRectangle(cornerRadius: radius, style: .continuous)
                    .fill(configuration.isPressed ? (wash ?? Color.clear) : Color.clear)
            )
            .scaleEffect(configuration.isPressed && !reduceMotion ? pressedScale : 1)
            .opacity(configuration.isPressed ? 0.9 : 1)
            .animation(reduceMotion ? nil : FKMotion.press, value: configuration.isPressed)
    }
}

// MARK: - Primitive pieces

struct FKCard<Content: View>: View {
    let p: FKP
    let content: Content

    init(p: FKP, @ViewBuilder content: () -> Content) {
        self.p = p
        self.content = content()
    }

    // Round 18 surface: `side` fill, 1px `line` border, radius 16, no shadow. Inner padding
    // is the rows’ 14–16 horizontal padding (so rows keep their hairline insets).
    var body: some View {
        content
            .background(RoundedRectangle(cornerRadius: FKMetrics.cardRadius, style: .continuous).fill(p.side))
            .overlay(RoundedRectangle(cornerRadius: FKMetrics.cardRadius, style: .continuous).strokeBorder(p.line, lineWidth: 1))
    }
}

struct FKHairline: View {
    let p: FKP
    var leading: CGFloat = 0
    /// Round 18: card-row hairlines are inset on both sides (never full-bleed).
    var trailing: CGFloat = 0

    var body: some View {
        Rectangle().fill(p.line).frame(height: 1).padding(.leading, leading).padding(.trailing, trailing)
    }
}

struct FKIconTile: View {
    let icon: FKIconName
    let tone: FKTone
    let p: FKP
    var size: CGFloat = 38

    var body: some View {
        ZStack {
            RoundedRectangle(cornerRadius: size >= 40 ? 12 : 10, style: .continuous).fill(tone.bg(p))
            FKIcon(name: icon, size: min(20, size * 0.54), color: p.ink, lineWidth: 1.8)
        }
        .frame(width: size, height: size)
        .accessibilityHidden(true)
    }
}

struct FKTag: View {
    let text: String
    var tone: FKTone = .grey
    let p: FKP
    var icon: FKIconName? = nil
    /// Optional fill override (e.g. the `sel` tint on the Devices “This device” chip).
    var fill: Color? = nil

    var body: some View {
        HStack(spacing: 4) {
            if let icon {
                FKIcon(name: icon, size: 12, color: p.ink, lineWidth: 2.0)
            }
            Text(text).font(FKType.chip.font).foregroundColor(p.ink).lineLimit(1)
        }
        .padding(.horizontal, 9)
        .padding(.vertical, 4)
        .background(Capsule().fill(fill ?? tone.bg(p)))
        .accessibilityElement(children: .combine)
    }
}

struct FKAvatar: View {
    let name: String
    let p: FKP
    var size: CGFloat = 30

    var body: some View {
        ZStack {
            Circle().fill(p.teal)
            Text(String(name.prefix(1))).font(.system(size: size * 0.44, weight: .bold)).foregroundColor(p.ink)
        }
        .frame(width: size, height: size)
        .accessibilityHidden(true)
    }
}

// MARK: - Buttons

enum FKButtonKind { case primary, danger, secondary, quiet }

struct FKButton: View {
    let title: String
    var icon: FKIconName? = nil
    var kind: FKButtonKind = .primary
    var fullWidth: Bool = false
    var height: CGFloat = 48
    /// Optional corner override (small danger 38 high uses 10; primary/secondary 12).
    var radius: CGFloat? = nil
    /// Optional label size override (the small danger End button is 13.5/600).
    var fontSize: CGFloat? = nil
    var isEnabled: Bool = true
    var a11yHint: String? = nil
    /// Overrides the visible title for VoiceOver when several buttons share a label.
    var a11yLabel: String? = nil
    let p: FKP
    let action: () -> Void

    private var fg: Color {
        switch kind {
        case .primary: return isEnabled ? p.on : p.soft
        case .danger: return isEnabled ? p.ink : p.soft
        case .secondary: return isEnabled ? p.ink : p.soft
        case .quiet: return isEnabled ? p.ink : p.soft
        }
    }

    private var bg: Color {
        switch kind {
        case .primary: return isEnabled ? p.act : p.grey
        case .danger: return isEnabled ? p.red : p.grey
        case .secondary: return isEnabled ? p.side : p.grey
        case .quiet: return Color.clear
        }
    }

    private var border: Color {
        switch kind {
        case .primary, .danger: return Color.clear
        case .secondary: return p.line
        case .quiet: return Color.clear
        }
    }

    // Round 18: primary 48/r12, secondary 46/r12 with a 1px line border, small danger
    // 38/r10, quiet 44–46. Every button keeps at least a 44 pt touch target.
    // Round 19: button (16/600), buttonSmall (15/600) and smallButton (13.5/600) roles.
    private var labelFont: Font {
        if let fontSize {
            if fontSize <= 14 { return FKType.smallButton.font }
            if fontSize < 16 { return FKType.buttonSmall.font }
            return FKType.button.font
        }
        return kind == .primary ? FKType.button.font : FKType.buttonSmall.font
    }

    private var corner: CGFloat { radius ?? (kind == .quiet ? 8 : FKMetrics.controlRadius) }

    var body: some View {
        Button(action: action) {
            HStack(spacing: 7) {
                if let icon {
                    FKIcon(name: icon, size: 16, color: fg, lineWidth: 1.9)
                }
                Text(title)
                    .font(labelFont)
                    .foregroundColor(fg)
                    .multilineTextAlignment(.center)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .padding(.horizontal, kind == .quiet ? 10 : 16)
            .frame(maxWidth: fullWidth ? .infinity : nil)
            .frame(minHeight: height)
            .background(RoundedRectangle(cornerRadius: corner, style: .continuous).fill(bg))
            .overlay(RoundedRectangle(cornerRadius: corner, style: .continuous).strokeBorder(border, lineWidth: 1))
            .contentShape(RoundedRectangle(cornerRadius: corner, style: .continuous))
            .frame(minHeight: max(height, FKMetrics.minTarget), alignment: .center)
            .contentShape(Rectangle())
        }
        .buttonStyle(FKPressStyle())
        .disabled(!isEnabled)
        .accessibilityLabel(a11yLabel ?? title)
        .accessibilityHint(a11yHint ?? "")
    }
}

struct FKIconButton: View {
    let icon: FKIconName
    let label: String
    let p: FKP
    var size: CGFloat = 44
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            FKIcon(name: icon, size: 19, color: p.ink, lineWidth: 1.9)
                .frame(width: size, height: size)
                .contentShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
        }
        .buttonStyle(FKPressStyle(wash: p.hover, radius: 10))
        .accessibilityLabel(label)
    }
}

/// Round 19: the Today tool pill is a real kit building block (it was a private helper in
/// TodayScreen; moved here, unchanged, so the gallery shows the actual component).
struct FKToolPill: View {
    let icon: FKIconName
    let label: String
    let p: FKP
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            HStack(spacing: 6) {
                FKIcon(name: icon, size: 15, color: p.ink, lineWidth: 1.9)
                Text(label)
                    .font(FKType.tool.font)
                    .foregroundColor(p.ink)
                    .lineLimit(1)
            }
            .padding(.horizontal, 12)
            .frame(height: 36)
            .background(Capsule().fill(p.side))
            .overlay(Capsule().strokeBorder(p.line, lineWidth: 1))
            .frame(height: 44)
            .contentShape(Rectangle())
        }
        .buttonStyle(FKPressStyle(wash: p.hover, radius: 999))
        .accessibilityLabel(label)
    }
}

// MARK: - Topbar and tab bar

struct FKTopBar<Leading: View, Trailing: View>: View {
    let p: FKP
    let title: String
    let isHeading: Bool
    let hasLeading: Bool
    let leading: Leading
    let trailing: Trailing

    init(p: FKP, title: String, isHeading: Bool = false, hasLeading: Bool = true, @ViewBuilder leading: () -> Leading, @ViewBuilder trailing: () -> Trailing) {
        self.p = p
        self.title = title
        self.isHeading = isHeading
        self.hasLeading = hasLeading
        self.leading = leading()
        self.trailing = trailing()
    }

    var body: some View {
        HStack(spacing: 4) {
            // Round 18 follow-up: the bar keeps the 18 pt content margin, so a root title
            // (no leading slot) lines up with the cards below. A pushed Back slot (44 pt)
            // reaches 6 pt into that margin: Back stays at 12 with a 44 pt target and the
            // pushed title keeps its old x; a root title starts at 18.
            leading
                .padding(.leading, hasLeading ? -6 : 0)
            Text(title)
                .font(FKType.topbar.font)
                .foregroundColor(p.ink)
                .lineLimit(1)
                .accessibilityAddTraits(isHeading ? .isHeader : [])
            Spacer(minLength: 4)
            trailing
        }
        .padding(.horizontal, 18)
        .frame(height: 46)
        .background(p.bg)
    }
}

extension FKTopBar where Leading == EmptyView, Trailing == EmptyView {
    init(p: FKP, title: String, isHeading: Bool = false) {
        self.init(p: p, title: title, isHeading: isHeading, hasLeading: false, leading: { EmptyView() }, trailing: { EmptyView() })
    }
}

extension FKTopBar where Trailing == EmptyView {
    init(p: FKP, title: String, isHeading: Bool = false, @ViewBuilder leading: () -> Leading) {
        self.init(p: p, title: title, isHeading: isHeading, hasLeading: true, leading: leading, trailing: { EmptyView() })
    }
}

extension FKTopBar where Leading == EmptyView {
    init(p: FKP, title: String, isHeading: Bool = false, @ViewBuilder trailing: () -> Trailing) {
        self.init(p: p, title: title, isHeading: isHeading, hasLeading: false, leading: { EmptyView() }, trailing: trailing)
    }
}

struct FKTabBar: View {
    let state: FKAppState
    let p: FKP
    let onSelect: (FKTab) -> Void
    // Round 20: a UiTree tabbar carries its own selected tab + badge; legacy screens omit
    // these and fall back to the shell state (zero visual change).
    var selectedOverride: FKTab? = nil
    var badgeOverride: Int? = nil

    var body: some View {
        VStack(spacing: 0) {
            FKHairline(p: p)
            HStack(spacing: 0) {
                ForEach(FKTab.allCases) { tab in
                    tabButton(tab)
                }
            }
            .padding(.horizontal, 6)
            .frame(height: 56)
        }
        .background(p.bg)
    }

    private func tabButton(_ tab: FKTab) -> some View {
        // Default badge: Inbox from state.waitingCount, hidden at 0 (round 11 gate). A
        // UiTree tabbar may override the selected tab and badge; legacy screens omit both.
        let autoBadge = tab == .inbox ? state.waitingCount : 0
        let selected = (selectedOverride ?? state.tab) == tab
        let badge = tab == .inbox ? (badgeOverride ?? autoBadge) : 0
        return Button {
            onSelect(tab)
        } label: {
            VStack(spacing: 3) {
                ZStack(alignment: .topTrailing) {
                    FKIcon(name: tab.iconName, size: 24, color: selected ? p.act : p.soft, lineWidth: 1.7)
                        .frame(width: 44, height: 27)
                    if badge > 0 {
                        Text("\(badge)")
                            .font(FKType.badge.font)
                            .foregroundColor(p.on)
                            .padding(.horizontal, 4.5)
                            .padding(.vertical, 1.5)
                            .background(Capsule().fill(p.act))
                            .offset(x: 8, y: -3)
                            .accessibilityHidden(true)
                    }
                }
                Text(tab.title)
                    .font((selected ? FKType.tabSelected : FKType.tab).font)
                    .foregroundColor(selected ? p.act : p.soft)
                    .lineLimit(1)
            }
            .frame(maxWidth: .infinity)
            .frame(height: 56)
            .contentShape(Rectangle())
        }
        .buttonStyle(FKPressStyle(wash: p.hover, radius: 10))
        .accessibilityLabel(badge > 0 ? "\(tab.title), \(badge) waiting" : tab.title)
        .accessibilityAddTraits(selected ? [.isSelected, .isButton] : .isButton)
    }
}

extension FKTab {
    var iconName: FKIconName {
        switch self {
        case .today: return .today
        case .inbox: return .inbox
        case .capture: return .capture
        case .settings: return .settings
        }
    }
}

// MARK: - Section header and lists

struct FKSectionHeader: View {
    let title: String
    var count: Int? = nil
    var countTone: FKTone = .grey
    let p: FKP

    // Round 18: title 17.5/700 tracking −0.2 ink, trailing count chip (13/600, `grey` tint);
    // callers leave 10 between this header and the card below.
    var body: some View {
        // Round 18 follow-up: the optional count chip sits in the trailing slot (Spacer
        // before it), matching Android's FkSectionHeading; a longer title wraps instead of
        // squeezing the chip, and the chip stays vertically centred on a 2-line header.
        HStack(alignment: .center, spacing: 8) {
            Text(title)
                .font(FKType.section.font)
                .tracking(FKType.section.tracking)
                .foregroundColor(p.ink)
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityAddTraits(.isHeader)
            Spacer(minLength: 8)
            if let count {
                FKTag(text: "\(count)", tone: countTone, p: p)
                    .fixedSize()
            }
        }
        .frame(minHeight: 26)
    }
}

struct FKWaitingRow: View {
    let item: FKItem
    let p: FKP
    let onOpen: () -> Void

    private var status: String { item.status.prefix(1).uppercased() + item.status.dropFirst() }

    var body: some View {
        Button(action: onOpen) {
            // Round 18 row: tile 36/r10, title 16/600, summary 14.5 soft, meta 12.5 soft;
            // trailing status chip then a 14 pt chevron, 8 gap.
            // Round 18 follow-up (M2): the title spans the full row (tile to trailing edge)
            // and the Waits chip + chevron sit in the summary band, so a long title/meta
            // keeps one line as on Android instead of losing the chip/chevron width. The
            // meta line spans the full column too. The chip stays in the row (a11y label).
            HStack(alignment: .center, spacing: 10) {
                FKIconTile(icon: FKIconName.from(item.icon), tone: fkNewsTone(item.icon), p: p, size: 36)
                VStack(alignment: .leading, spacing: 3) {
                    Text(item.title)
                        .font(FKType.rowTitle.font)
                        .foregroundColor(p.ink)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                        .frame(maxWidth: .infinity, alignment: .leading)
                    HStack(alignment: .center, spacing: 8) {
                        Text(item.summary)
                            .font(FKType.summary.font)
                            .foregroundColor(p.soft)
                            .multilineTextAlignment(.leading)
                            .fixedSize(horizontal: false, vertical: true)
                            .frame(maxWidth: .infinity, alignment: .leading)
                        HStack(spacing: 8) {
                            FKTag(text: status, tone: .yellow, p: p)
                            FKIcon(name: .chevronRight, size: 14, color: p.soft, lineWidth: 2)
                        }
                        .fixedSize(horizontal: true, vertical: false)
                    }
                    HStack(spacing: 6) {
                        FKTag(text: fkKindLabel(item.kind), tone: fkKindTone(item.kind), p: p)
                        Text("by \(item.by) · \(item.when)")
                            .font(FKType.meta.font)
                            .foregroundColor(p.soft)
                            .multilineTextAlignment(.leading)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                    .padding(.top, 2)
                    .frame(maxWidth: .infinity, alignment: .leading)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .padding(.horizontal, 14)
            .padding(.vertical, 14)
            .frame(maxWidth: .infinity, minHeight: 56, alignment: .leading)
            .contentShape(Rectangle())
        }
        .buttonStyle(FKPressStyle(wash: p.hover, radius: 0))
        .accessibilityLabel("\(item.title). \(item.by), \(item.when). \(item.summary). \(status).")
        .accessibilityHint("Opens review")
    }
}

struct FKTaskRow: View {
    let task: FKTask
    let target: FKPage?
    let p: FKP
    let onOpen: (() -> Void)?

    var body: some View {
        if let onOpen {
            Button(action: onOpen) {
                content
            }
            .buttonStyle(FKPressStyle(wash: p.hover, radius: 0))
            .accessibilityLabel("\(task.title). \(task.detail). \(task.when)." + (target.map { " Opens \($0.title)." } ?? ""))
            .accessibilityHint("Opens page")
        } else {
            content.accessibilityElement(children: .combine)
        }
    }

    private var content: some View {
        HStack(alignment: .center, spacing: 12) {
            FKIconTile(icon: FKIconName.from(task.icon), tone: fkNewsTone(task.icon), p: p, size: 36)
            VStack(alignment: .leading, spacing: 3) {
                Text(task.title)
                    .font(FKType.rowTitle.font)
                    .foregroundColor(p.ink)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
                Text(task.detail)
                    .font(FKType.summary.font)
                    .foregroundColor(p.soft)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            HStack(spacing: 8) {
                Text(task.when)
                    .font(FKType.chip.font)
                    .foregroundColor(p.ink)
                    .padding(.horizontal, 9)
                    .padding(.vertical, 4)
                    .background(Capsule().fill(p.grey))
                if onOpen != nil {
                    FKIcon(name: .chevronRight, size: 14, color: p.soft, lineWidth: 2)
                }
            }
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 14)
        .frame(maxWidth: .infinity, minHeight: 56, alignment: .leading)
        .contentShape(Rectangle())
    }
}

struct FKNewsRow: View {
    let news: FKNews
    let target: FKPage?
    let p: FKP
    let onOpen: (() -> Void)?

    var body: some View {
        if let onOpen {
            Button(action: onOpen) {
                content
            }
            .buttonStyle(FKPressStyle(wash: p.hover, radius: 0))
            .accessibilityLabel("\(news.title). \(news.summary). \(news.when)." + (target.map { " Opens \($0.title)." } ?? ""))
            .accessibilityHint("Opens page")
        } else {
            content.accessibilityElement(children: .combine)
        }
    }

    private var content: some View {
        HStack(alignment: .center, spacing: 10) {
            FKIconTile(icon: FKIconName.from(news.icon), tone: fkNewsTone(news.icon), p: p, size: 36)
            VStack(alignment: .leading, spacing: 3) {
                Text(news.title)
                    .font(FKType.rowTitle.font)
                    .foregroundColor(p.ink)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
                Text(news.summary)
                    .font(FKType.summary.font)
                    .foregroundColor(p.soft)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
                Text(news.when)
                    .font(FKType.meta.font)
                    .foregroundColor(p.soft)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            if onOpen != nil {
                FKIcon(name: .chevronRight, size: 14, color: p.soft, lineWidth: 2)
            }
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 14)
        .frame(maxWidth: .infinity, minHeight: 56, alignment: .leading)
        .contentShape(Rectangle())
    }
}

/// Round 20: monospaced key pill ("Key be0ec804"), shared by Devices and the UiTree renderer.
struct FKKeyPill: View {
    let text: String
    let p: FKP

    var body: some View {
        Text(text)
            .font(FKType.keyMono.font)
            .foregroundColor(p.ink)
            .lineLimit(1)
            .padding(.horizontal, 6)
            .padding(.vertical, 2)
            .background(RoundedRectangle(cornerRadius: 6, style: .continuous).fill(p.grey))
    }
}

// MARK: - Properties, empty state, toast, settings rows

struct FKPropertyList: View {
    let properties: [FKProperty]
    let p: FKP

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            ForEach(Array(properties.enumerated()), id: \.offset) { index, prop in
                VStack(alignment: .leading, spacing: 3) {
                    Text(prop.name)
                        .font(FKType.helper.font)
                        .foregroundColor(p.soft)
                    Text(prop.value)
                        .font(FKType.value.font)
                        .foregroundColor(p.ink)
                        .lineSpacing(3)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.vertical, 11)
                if index < properties.count - 1 {
                    Rectangle().fill(p.line).frame(height: 1)
                }
            }
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 4)
    }
}

struct FKEmptyState: View {
    let icon: FKIconName
    let title: String
    let message: String
    let p: FKP
    var primaryTitle: String? = nil
    var primaryIcon: FKIconName? = nil
    var primaryAction: (() -> Void)? = nil

    var body: some View {
        VStack(spacing: 10) {
            ZStack {
                RoundedRectangle(cornerRadius: 14, style: .continuous).fill(p.grey)
                FKIcon(name: icon, size: 26, color: p.soft, lineWidth: 1.7)
            }
            .frame(width: 58, height: 58)
            .padding(.bottom, 4)
            .accessibilityHidden(true)
            Text(title)
                .font(FKType.dialogTitle.font)
                .foregroundColor(p.ink)
                .multilineTextAlignment(.center)
                .accessibilityAddTraits(.isHeader)
            Text(message)
                .font(FKType.body.font)
                .foregroundColor(p.soft)
                .multilineTextAlignment(.center)
                .lineSpacing(3)
                .fixedSize(horizontal: false, vertical: true)
            if let primaryTitle, let primaryAction {
                FKButton(title: primaryTitle, icon: primaryIcon, kind: .primary, p: p, action: primaryAction)
                    .padding(.top, 8)
            }
        }
        .frame(maxWidth: .infinity)
        .padding(.horizontal, 24)
        .padding(.top, 40)
        .padding(.bottom, 28)
    }
}

struct FKToastView: View {
    let toast: FKToast
    let p: FKP
    let onDismiss: () -> Void

    private var icon: FKIconName {
        switch toast.kind {
        case "ok": return .check
        case "warn": return .x
        default: return .info
        }
    }

    var body: some View {
        Button(action: onDismiss) {
            HStack(alignment: .top, spacing: 9) {
                FKIcon(name: icon, size: 17, color: p.bg, lineWidth: 2.1).padding(.top, 1)
                Text(toast.text)
                    .font(.system(size: 14.5, weight: .semibold))
                    .foregroundColor(p.bg)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
                Spacer(minLength: 0)
            }
            .padding(.horizontal, 14)
            .padding(.vertical, 10)
            .frame(maxWidth: 354, alignment: .leading)
            .background(RoundedRectangle(cornerRadius: 10, style: .continuous).fill(p.ink))
            .shadow(color: p.shadow, radius: 10, x: 0, y: 4)
            .contentShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
        }
        .buttonStyle(FKPressStyle())
        .accessibilityLabel("\(toast.text). Dismiss")
        .accessibilityHint("Dismisses the message")
    }
}

struct FKListButton: View {
    let icon: FKIconName
    let title: String
    var subline: String? = nil
    var tone: FKTone = .grey
    var a11yHint: String? = nil
    let p: FKP
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            // Round 18 grouped-row: tile 36/r10, title 16/600, subline 14.5 soft, 14 pt
            // chevron; 14 padding and at least 56 high inside a card.
            HStack(spacing: 12) {
                FKIconTile(icon: icon, tone: tone, p: p, size: 36)
                VStack(alignment: .leading, spacing: 3) {
                    Text(title)
                        .font(FKType.rowTitle.font)
                        .foregroundColor(p.ink)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                    if let subline {
                        Text(subline)
                            .font(FKType.summary.font)
                            .foregroundColor(p.soft)
                            .multilineTextAlignment(.leading)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }
                Spacer(minLength: 4)
                FKIcon(name: .chevronRight, size: 14, color: p.soft, lineWidth: 2)
            }
            .padding(.horizontal, 14)
            .padding(.vertical, 14)
            .frame(maxWidth: .infinity, minHeight: 56, alignment: .leading)
            .contentShape(Rectangle())
        }
        .buttonStyle(FKPressStyle(wash: p.hover, radius: 12))
        .accessibilityLabel(subline.map { "\(title). \($0)" } ?? title)
        .accessibilityHint(a11yHint ?? "")
    }
}
