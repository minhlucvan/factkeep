import SwiftUI

// Vector icon family drawn by the native shell: one 24x24 stroke family, round caps.
// Fixture icon strings and core-generated check/x resolve here; unknown values fall back to page.

enum FKIconName: String, CaseIterable {
    case document, pencil, sprout, leaf, agents, page, folder, check, x
    case back, chevronRight, plus, clock, sun, moon, monitor
    case inbox, capture, settings, today, info, server, person, reset, signOut, lock, key, search, journal, graph, members, trust

    static func from(_ raw: String) -> FKIconName {
        FKIconName(rawValue: raw) ?? .page
    }
}

struct FKIcon: View {
    let name: FKIconName
    var size: CGFloat = 20
    let color: Color
    var lineWidth: CGFloat = 1.7

    var body: some View {
        Canvas { context, canvas in
            let scale = min(canvas.width, canvas.height) / 24.0
            let path = FKIcon.path(for: name).applying(CGAffineTransform(scaleX: scale, y: scale))
            context.stroke(
                path,
                with: .color(color),
                style: StrokeStyle(lineWidth: lineWidth * scale, lineCap: .round, lineJoin: .round)
            )
        }
        .frame(width: size, height: size)
        .accessibilityHidden(true)
    }

    static func path(for name: FKIconName) -> Path {
        var p = Path()
        func line(_ x1: CGFloat, _ y1: CGFloat, _ x2: CGFloat, _ y2: CGFloat) {
            p.move(to: CGPoint(x: x1, y: y1))
            p.addLine(to: CGPoint(x: x2, y: y2))
        }
        func circle(_ cx: CGFloat, _ cy: CGFloat, _ r: CGFloat) {
            p.addEllipse(in: CGRect(x: cx - r, y: cy - r, width: r * 2, height: r * 2))
        }
        switch name {
        case .document:
            p.move(to: CGPoint(x: 6, y: 3))
            p.addLine(to: CGPoint(x: 14, y: 3))
            p.addLine(to: CGPoint(x: 19, y: 8))
            p.addLine(to: CGPoint(x: 19, y: 20.5))
            p.addLine(to: CGPoint(x: 5, y: 20.5))
            p.addLine(to: CGPoint(x: 5, y: 3))
            p.closeSubpath()
            p.move(to: CGPoint(x: 14, y: 3))
            p.addLine(to: CGPoint(x: 14, y: 8))
            p.addLine(to: CGPoint(x: 19, y: 8))
            line(9, 13, 15, 13)
            line(9, 16.4, 13, 16.4)
        case .pencil:
            p.move(to: CGPoint(x: 4.2, y: 19.8))
            p.addLine(to: CGPoint(x: 5.3, y: 15.3))
            p.addLine(to: CGPoint(x: 15.6, y: 5))
            p.addLine(to: CGPoint(x: 19, y: 8.4))
            p.addLine(to: CGPoint(x: 8.7, y: 18.7))
            p.closeSubpath()
            line(13.6, 7, 17, 10.4)
        case .sprout:
            line(12, 21, 12, 10.4)
            p.move(to: CGPoint(x: 12, y: 14.6))
            p.addQuadCurve(to: CGPoint(x: 5, y: 8.6), control: CGPoint(x: 5.2, y: 14.8))
            p.addQuadCurve(to: CGPoint(x: 12, y: 14.6), control: CGPoint(x: 10.2, y: 8.2))
            p.closeSubpath()
            p.move(to: CGPoint(x: 12, y: 18.2))
            p.addQuadCurve(to: CGPoint(x: 19, y: 11.8), control: CGPoint(x: 18.8, y: 18.4))
            p.addQuadCurve(to: CGPoint(x: 12, y: 18.2), control: CGPoint(x: 13.8, y: 11.6))
            p.closeSubpath()
        case .leaf:
            p.move(to: CGPoint(x: 5, y: 19.2))
            p.addCurve(to: CGPoint(x: 12.2, y: 4.6), control1: CGPoint(x: 5.2, y: 13.2), control2: CGPoint(x: 8.0, y: 6.4))
            p.addCurve(to: CGPoint(x: 19, y: 11.6), control1: CGPoint(x: 16.2, y: 3.0), control2: CGPoint(x: 19.2, y: 6.8))
            p.addCurve(to: CGPoint(x: 11.4, y: 19.4), control1: CGPoint(x: 18.8, y: 17.6), control2: CGPoint(x: 15.4, y: 19.6))
            p.closeSubpath()
            line(5, 19.2, 14.8, 9.4)
        case .agents:
            circle(12, 7.4, 2.3)
            circle(6.2, 16.4, 2.3)
            circle(17.8, 16.4, 2.3)
            line(10.6, 9.4, 7.4, 14.4)
            line(13.4, 9.4, 16.6, 14.4)
            line(8.5, 16.4, 15.5, 16.4)
        case .page:
            p = Path(roundedRect: CGRect(x: 5, y: 3, width: 14, height: 18), cornerRadius: 2.2)
            line(8.6, 8, 15.4, 8)
            line(8.6, 12, 15.4, 12)
            line(8.6, 16, 12.8, 16)
        case .folder:
            p.move(to: CGPoint(x: 3.5, y: 7.2))
            p.addLine(to: CGPoint(x: 3.5, y: 19))
            p.addLine(to: CGPoint(x: 20.5, y: 19))
            p.addLine(to: CGPoint(x: 20.5, y: 9.4))
            p.addLine(to: CGPoint(x: 12, y: 9.4))
            p.addLine(to: CGPoint(x: 10, y: 6.6))
            p.addLine(to: CGPoint(x: 3.5, y: 6.6))
            p.closeSubpath()
        case .check:
            p.move(to: CGPoint(x: 5, y: 12.6))
            p.addLine(to: CGPoint(x: 9.8, y: 17.4))
            p.addLine(to: CGPoint(x: 19, y: 7.4))
        case .x:
            line(6.4, 6.4, 17.6, 17.6)
            line(17.6, 6.4, 6.4, 17.6)
        case .back:
            p.move(to: CGPoint(x: 14.8, y: 5.2))
            p.addLine(to: CGPoint(x: 8, y: 12))
            p.addLine(to: CGPoint(x: 14.8, y: 18.8))
        case .chevronRight:
            p.move(to: CGPoint(x: 9.2, y: 5.2))
            p.addLine(to: CGPoint(x: 16, y: 12))
            p.addLine(to: CGPoint(x: 9.2, y: 18.8))
        case .plus:
            line(12, 5, 12, 19)
            line(5, 12, 19, 12)
        case .clock:
            circle(12, 12, 8.2)
            line(12, 7.4, 12, 12.2)
            line(12, 12.2, 15.4, 14.2)
        case .sun:
            circle(12, 12, 4.2)
            line(12, 2.8, 12, 5.2)
            line(12, 18.8, 12, 21.2)
            line(2.8, 12, 5.2, 12)
            line(18.8, 12, 21.2, 12)
            line(5.5, 5.5, 7.2, 7.2)
            line(16.8, 16.8, 18.5, 18.5)
            line(5.5, 18.5, 7.2, 16.8)
            line(16.8, 7.2, 18.5, 5.5)
        case .moon:
            p.move(to: CGPoint(x: 19.2, y: 15.2))
            p.addCurve(to: CGPoint(x: 8.6, y: 4.8), control1: CGPoint(x: 19.4, y: 8.2), control2: CGPoint(x: 14.4, y: 4.2))
            p.addCurve(to: CGPoint(x: 19.2, y: 15.2), control1: CGPoint(x: 12.6, y: 8.4), control2: CGPoint(x: 16.4, y: 12.4))
            p.closeSubpath()
        case .monitor:
            p = Path(roundedRect: CGRect(x: 3.4, y: 4.6, width: 17.2, height: 12.2), cornerRadius: 2)
            line(12, 16.8, 12, 20)
            line(8.2, 20, 15.8, 20)
        case .inbox:
            p.move(to: CGPoint(x: 3.6, y: 13.4))
            p.addLine(to: CGPoint(x: 6.6, y: 5))
            p.addLine(to: CGPoint(x: 17.4, y: 5))
            p.addLine(to: CGPoint(x: 20.4, y: 13.4))
            p.addLine(to: CGPoint(x: 20.4, y: 19))
            p.addLine(to: CGPoint(x: 3.6, y: 19))
            p.closeSubpath()
            p.move(to: CGPoint(x: 3.6, y: 13.4))
            p.addLine(to: CGPoint(x: 8.6, y: 13.4))
            p.addLine(to: CGPoint(x: 10.2, y: 16))
            p.addLine(to: CGPoint(x: 13.8, y: 16))
            p.addLine(to: CGPoint(x: 15.4, y: 13.4))
            p.addLine(to: CGPoint(x: 20.4, y: 13.4))
        case .capture:
            p = Path(roundedRect: CGRect(x: 4, y: 4, width: 16, height: 16), cornerRadius: 4)
            line(12, 8.4, 12, 15.6)
            line(8.4, 12, 15.6, 12)
        case .settings:
            line(4, 7, 7, 7)
            line(11, 7, 20, 7)
            circle(9, 7, 2)
            line(4, 12, 13, 12)
            line(17, 12, 20, 12)
            circle(15, 12, 2)
            line(4, 17, 6, 17)
            line(10, 17, 20, 17)
            circle(8, 17, 2)
        case .today:
            line(3.4, 15.4, 20.6, 15.4)
            p.move(to: CGPoint(x: 7, y: 15.4))
            p.addCurve(to: CGPoint(x: 17, y: 15.4), control1: CGPoint(x: 7, y: 9.4), control2: CGPoint(x: 17, y: 9.4))
            line(12, 4.4, 12, 7)
            line(5.4, 7.4, 7.4, 9.4)
            line(18.6, 7.4, 16.6, 9.4)
        case .info:
            circle(12, 12, 8.4)
            line(12, 11.2, 12, 16.4)
            p.addEllipse(in: CGRect(x: 11.2, y: 7.2, width: 1.6, height: 1.6))
        case .server:
            circle(12, 12, 8.4)
            p.addEllipse(in: CGRect(x: 8.6, y: 3.6, width: 6.8, height: 16.8))
            line(3.6, 12, 20.4, 12)
        case .person:
            circle(12, 8, 3.4)
            p.move(to: CGPoint(x: 5, y: 20))
            p.addCurve(to: CGPoint(x: 19, y: 20), control1: CGPoint(x: 5.6, y: 14.2), control2: CGPoint(x: 18.4, y: 14.2))
        case .reset:
            p.addArc(center: CGPoint(x: 12, y: 12), radius: 7.2, startAngle: .degrees(35), endAngle: .degrees(330), clockwise: false)
            p.move(to: CGPoint(x: 18.4, y: 12.7))
            p.addLine(to: CGPoint(x: 17.9, y: 16.4))
            p.addLine(to: CGPoint(x: 14.5, y: 16.3))
        case .lock:
            p = Path(roundedRect: CGRect(x: 5, y: 10.5, width: 14, height: 9.5), cornerRadius: 2.2)
            p.move(to: CGPoint(x: 8, y: 10.5))
            p.addLine(to: CGPoint(x: 8, y: 8))
            p.addCurve(to: CGPoint(x: 16, y: 8), control1: CGPoint(x: 8, y: 3.8), control2: CGPoint(x: 16, y: 3.8))
            p.addLine(to: CGPoint(x: 16, y: 10.5))
            circle(12, 14.8, 1.3)
            line(12, 16, 12, 17.4)
        case .key:
            // A key: round bow on the left, shaft to the right with two teeth (Other keys).
            circle(7.6, 12, 3.6)
            line(11.2, 12, 20.2, 12)
            line(16.2, 12, 16.2, 15.6)
            line(19.2, 12, 19.2, 14.8)
        case .signOut:
            p.move(to: CGPoint(x: 10.2, y: 4.2))
            p.addLine(to: CGPoint(x: 5.4, y: 4.2))
            p.addLine(to: CGPoint(x: 5.4, y: 19.8))
            p.addLine(to: CGPoint(x: 10.2, y: 19.8))
            line(9.6, 12, 20, 12)
            p.move(to: CGPoint(x: 16.2, y: 8.2))
            p.addLine(to: CGPoint(x: 20, y: 12))
            p.addLine(to: CGPoint(x: 16.2, y: 15.8))
        case .search:
            circle(10.6, 10.6, 6.2)
            line(15.2, 15.2, 20.2, 20.2)
        case .journal:
            // A history clock: a near-full circle with an arrowhead at the gap, and hands.
            p.addArc(center: CGPoint(x: 12, y: 12), radius: 7.2, startAngle: .degrees(35), endAngle: .degrees(330), clockwise: false)
            p.move(to: CGPoint(x: 18.4, y: 12.7))
            p.addLine(to: CGPoint(x: 17.9, y: 16.4))
            p.addLine(to: CGPoint(x: 14.5, y: 16.3))
            line(12, 12, 12, 7.8)
            line(12, 12, 15.2, 13.4)
        case .graph:
            // A small tree: one parent node above two children, joined by a bar.
            circle(12, 6.0, 3.0)
            line(12, 9.0, 12, 12.0)
            line(5.2, 12.0, 18.8, 12.0)
            line(5.2, 12.0, 5.2, 15.2)
            line(18.8, 12.0, 18.8, 15.2)
            circle(5.2, 18.0, 2.8)
            circle(18.8, 18.0, 2.8)
        case .members:
            // A group: one person in front, a second behind to the right.
            circle(9.0, 8.4, 3.0)
            p.move(to: CGPoint(x: 3.4, y: 19.6))
            p.addCurve(to: CGPoint(x: 14.6, y: 19.6), control1: CGPoint(x: 3.8, y: 14.6), control2: CGPoint(x: 14.2, y: 14.6))
            circle(17.4, 9.2, 2.4)
            p.move(to: CGPoint(x: 16.4, y: 14.9))
            p.addCurve(to: CGPoint(x: 20.8, y: 18.4), control1: CGPoint(x: 18.6, y: 15.3), control2: CGPoint(x: 19.9, y: 16.7))
        case .trust:
            // A shield with a check: who may say yes and what always needs a person.
            p.move(to: CGPoint(x: 12, y: 3.4))
            p.addLine(to: CGPoint(x: 19.2, y: 6.0))
            p.addLine(to: CGPoint(x: 19.2, y: 11.6))
            p.addCurve(to: CGPoint(x: 12, y: 20.6), control1: CGPoint(x: 19.2, y: 15.4), control2: CGPoint(x: 15.8, y: 18.8))
            p.addCurve(to: CGPoint(x: 4.8, y: 11.6), control1: CGPoint(x: 8.2, y: 18.8), control2: CGPoint(x: 4.8, y: 15.4))
            p.addLine(to: CGPoint(x: 4.8, y: 6.0))
            p.closeSubpath()
            line(9.0, 11.8, 11.2, 14.0)
            line(11.2, 14.0, 15.2, 9.6)
        }
        return p
    }
}
