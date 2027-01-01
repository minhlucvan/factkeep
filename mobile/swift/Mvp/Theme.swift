import SwiftUI
import AppKit

// Factkeep MVP theme — round 19: the single source of truth is mobile/design/tokens.json;
// GeneratedTokens.swift (node mobile/harness/design-tokens.mjs) carries the palette,
// metrics, motion and the 32 type roles. FKP / FKMetrics / FKMotion / FKType below are the
// typed Swift face of those tokens; views read the theme, never raw hexes or sizes.
// The generated values are identical to the round-18 table, so this is a zero-visual-change
// adoption.

enum FKAppearance: String, CaseIterable, Identifiable {
    case system, light, dark
    var id: String { rawValue }
    var label: String {
        switch self {
        case .system: return "System"
        case .light: return "Light"
        case .dark: return "Dark"
        }
    }
    var colorScheme: ColorScheme? {
        switch self {
        case .system: return nil
        case .light: return .light
        case .dark: return .dark
        }
    }
    var nsAppearance: NSAppearance? {
        switch self {
        case .system: return nil
        case .light: return NSAppearance(named: .aqua)
        case .dark: return NSAppearance(named: .darkAqua)
        }
    }
}

// MARK: - Palette (FKGenerated.paletteLight / paletteDark + scrim/shadow alpha)

struct FKP {
    let isDark: Bool
    let bg: Color
    let side: Color
    let ink: Color
    let soft: Color
    let line: Color
    let hover: Color
    let act: Color
    let on: Color
    let sel: Color
    let yellow: Color
    let green: Color
    let teal: Color
    let red: Color
    let orange: Color
    let grey: Color
    let blue: Color
    let scrim: Color
    let shadow: Color

    init(dark: Bool) {
        isDark = dark
        let palette = dark ? FKGenerated.paletteDark : FKGenerated.paletteLight
        func token(_ name: String) -> Color {
            // Missing keys fall back to the light/dark contract values (the gate checks
            // tokens.json and the generated file are in sync).
            guard let hex = palette[name] else {
                return Color(hex: dark ? 0x191919 : 0xFFFFFF)
            }
            return Color(hex: hex)
        }
        bg = token("bg")
        side = token("side")
        ink = token("ink")
        soft = token("soft")
        line = token("line")
        hover = token("hover")
        act = token("act")
        on = token("on")
        sel = token("sel")
        yellow = token("yellow")
        green = token("green")
        teal = token("teal")
        red = token("red")
        orange = token("orange")
        grey = token("grey")
        blue = token("blue")
        let scrimValue = FKGenerated.scrimAlpha[dark ? "dark" : "light"] ?? (dark ? 0.55 : 0.40)
        let shadowValue = FKGenerated.shadowAlpha[dark ? "dark" : "light"] ?? (dark ? 0.45 : 0.08)
        scrim = Color.black.opacity(scrimValue)
        shadow = Color.black.opacity(shadowValue)
    }
}

extension Color {
    init(hex: UInt32) {
        self.init(
            .sRGB,
            red: Double((hex >> 16) & 0xFF) / 255.0,
            green: Double((hex >> 8) & 0xFF) / 255.0,
            blue: Double(hex & 0xFF) / 255.0,
            opacity: 1.0
        )
    }

    /// "#RRGGBB" for the gallery swatches / specimen labels.
    var fkHex: String {
        let ns = NSColor(self).usingColorSpace(.sRGB) ?? NSColor.black
        return String(format: "#%02X%02X%02X", Int(round(ns.redComponent * 255)), Int(round(ns.greenComponent * 255)), Int(round(ns.blueComponent * 255)))
    }
}

// MARK: - Motion (FKGenerated.motion)

enum FKMotion {
    static let press = Animation.easeOut(duration: FKGenerated.motion["press"] ?? 0.12)
    static let change = Animation.easeOut(duration: FKGenerated.motion["change"] ?? 0.20)
    static let push = Animation.easeOut(duration: FKGenerated.motion["push"] ?? 0.25)
    static let toast = Animation.easeOut(duration: FKGenerated.motion["toast"] ?? 0.16)
}

// MARK: - Metrics (FKGenerated.metrics: spacing.*, radius.*, size.*, platform.swift.*)

enum FKMetrics {
    private static func metric(_ key: String) -> CGFloat { FKGenerated.metrics[key] ?? 0 }

    static let screenWidth: CGFloat = metric("platform.swift.screenWidth")
    static let screenHeight: CGFloat = metric("platform.swift.screenHeight")
    static let sidePadding: CGFloat = metric("platform.swift.sidePadding")
    static let topBarHeight: CGFloat = metric("platform.swift.topBarHeight")
    static let tabBarHeight: CGFloat = metric("platform.swift.tabBarHeight")
    static let sectionGap: CGFloat = metric("spacing.section")
    static let cardRadius: CGFloat = metric("radius.card")
    static let controlRadius: CGFloat = metric("radius.button")
    static let minTarget: CGFloat = metric("platform.swift.minTarget")
    static let cardGap: CGFloat = metric("spacing.card")
    static let headerGap: CGFloat = metric("spacing.header")
    static let cardPadding: CGFloat = metric("platform.swift.cardPadding")
    static let screenStart: CGFloat = metric("platform.swift.screenStart")
    /// Row hairline / inner inset (14 on Swift; tokens: platform.swift.rowInset).
    static let rowInset: CGFloat = metric("platform.swift.rowInset")
}

// MARK: - Typed type scale (FKGenerated.type: 32 roles)

/// One type role from mobile/design/tokens.json: size, weight, tracking, line height,
/// family (system / mono) and tabular figures.
struct FKFont {
    let name: String
    let size: CGFloat
    let weight: Font.Weight
    let tracking: CGFloat
    let lineHeight: CGFloat
    let family: String
    let tnum: Bool

    /// The SwiftUI font: system(size:weight:); mono roles use the monospaced design;
    /// tnum roles add monospaced digits.
    var font: Font {
        let base: Font = family == "mono"
            ? .system(size: size, weight: weight, design: .monospaced)
            : .system(size: size, weight: weight)
        return tnum ? base.monospacedDigit() : base
    }
}

enum FKType {
    private static func mapWeight(_ raw: Int) -> Font.Weight {
        switch raw {
        case 700: return .bold
        case 600: return .semibold
        case 500: return .medium
        default: return .regular
        }
    }

    private static func role(_ name: String) -> FKFont {
        guard let r = FKGenerated.type.first(where: { $0.name == name }) else {
            return FKFont(name: name, size: 16, weight: .regular, tracking: 0, lineHeight: 22, family: "system", tnum: false)
        }
        return FKFont(
            name: r.name,
            size: r.size,
            weight: mapWeight(r.weight),
            tracking: r.tracking,
            lineHeight: r.lineHeight,
            family: r.family,
            tnum: r.tnum
        )
    }

    static let greeting = role("greeting")
    static let detailTitle = role("detailTitle")
    static let reviewTitle = role("reviewTitle")
    static let section = role("section")
    static let caption = role("caption")
    static let dialogTitle = role("dialogTitle")
    static let body = role("body")
    static let rowTitle = role("rowTitle")
    static let deviceName = role("deviceName")
    static let date = role("date")
    static let summary = role("summary")
    static let value = role("value")
    static let action = role("action")
    static let quiet = role("quiet")
    static let meta = role("meta")
    static let helper = role("helper")
    static let label = role("label")
    static let chip = role("chip")
    static let tool = role("tool")
    static let keyMono = role("keyMono")
    static let weekday = role("weekday")
    static let dayNumber = role("dayNumber")
    static let tab = role("tab")
    static let tabSelected = role("tabSelected")
    static let topbar = role("topbar")
    static let topbarPushed = role("topbarPushed")
    static let button = role("button")
    static let buttonSmall = role("buttonSmall")
    static let smallButton = role("smallButton")
    static let statNumber = role("statNumber")
    static let statLabel = role("statLabel")
    static let badge = role("badge")
}
