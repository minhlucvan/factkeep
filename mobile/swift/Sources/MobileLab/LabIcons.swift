import SwiftUI

enum LabIconName: String {
    case menu, back, forward, sun, plus
}

/// Vector icons drawn by the native shell: full control, no icon font or remote asset.
struct LabIcon: View {
    let name: LabIconName
    let size: CGFloat
    let color: Color

    var body: some View {
        Canvas { context, canvas in
            let scale = min(canvas.width, canvas.height) / 24
            var path = Path()
            switch name {
            case .menu:
                path.move(to: CGPoint(x: 4, y: 5)); path.addLine(to: CGPoint(x: 20, y: 5))
                path.addLine(to: CGPoint(x: 20, y: 19)); path.addLine(to: CGPoint(x: 4, y: 19)); path.closeSubpath()
                path.move(to: CGPoint(x: 9, y: 5)); path.addLine(to: CGPoint(x: 9, y: 19))
            case .back:
                path.move(to: CGPoint(x: 15, y: 5)); path.addLine(to: CGPoint(x: 8, y: 12)); path.addLine(to: CGPoint(x: 15, y: 19))
            case .forward:
                path.move(to: CGPoint(x: 9, y: 5)); path.addLine(to: CGPoint(x: 16, y: 12)); path.addLine(to: CGPoint(x: 9, y: 19))
            case .sun:
                path.addEllipse(in: CGRect(x: 8, y: 8, width: 8, height: 8))
                path.move(to: CGPoint(x: 12, y: 3)); path.addLine(to: CGPoint(x: 12, y: 5))
                path.move(to: CGPoint(x: 12, y: 19)); path.addLine(to: CGPoint(x: 12, y: 21))
                path.move(to: CGPoint(x: 3, y: 12)); path.addLine(to: CGPoint(x: 5, y: 12))
                path.move(to: CGPoint(x: 19, y: 12)); path.addLine(to: CGPoint(x: 21, y: 12))
                path.move(to: CGPoint(x: 5.6, y: 5.6)); path.addLine(to: CGPoint(x: 7.1, y: 7.1))
                path.move(to: CGPoint(x: 16.9, y: 16.9)); path.addLine(to: CGPoint(x: 18.4, y: 18.4))
                path.move(to: CGPoint(x: 5.6, y: 18.4)); path.addLine(to: CGPoint(x: 7.1, y: 16.9))
                path.move(to: CGPoint(x: 16.9, y: 7.1)); path.addLine(to: CGPoint(x: 18.4, y: 5.6))
            case .plus:
                path.move(to: CGPoint(x: 12, y: 5)); path.addLine(to: CGPoint(x: 12, y: 19))
                path.move(to: CGPoint(x: 5, y: 12)); path.addLine(to: CGPoint(x: 19, y: 12))
            }
            context.stroke(path.applying(CGAffineTransform(scaleX: scale, y: scale)), with: .color(color), style: StrokeStyle(lineWidth: 1.6 * scale, lineCap: .round, lineJoin: .round))
        }
        .frame(width: size, height: size)
        .accessibilityHidden(true)
    }
}
