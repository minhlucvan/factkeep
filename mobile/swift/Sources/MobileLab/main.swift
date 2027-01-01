import SwiftUI
import AppKit
import Foundation

// Host render harness for the mobile port lab. It is a macOS SwiftUI ImageRenderer,
// not an iOS build: it validates the Rust-core -> native-view boundary and the gates.

@MainActor
func run() throws {
    let args = CommandLine.arguments
    func value(_ name: String) -> String? {
        guard let at = args.firstIndex(of: name), args.indices.contains(at + 1) else { return nil }
        return args[at + 1]
    }
    let fixturePath = value("--fixture") ?? "mobile/spec/today.json"
    let fixture = try String(contentsOfFile: fixturePath, encoding: .utf8)

    let raw: UnsafeMutablePointer<CChar>? = fixture.withCString { fk_today_view($0) }
    guard let raw else { throw NSError(domain: "factkeep-mobile", code: 1, userInfo: [NSLocalizedDescriptionKey: "factkeep-mobile-core refused the fixture"]) }
    defer { fk_string_free(raw) }
    let json = String(cString: raw)
    let data = try XCTUnwrap(json.data(using: .utf8), "core JSON is not UTF-8")
    let model = try JSONDecoder().decode(TodayModel.self, from: data)

    if args.contains("--emit-model") {
        FileHandle.standardOutput.write(data)
        return
    }

    if args.contains("--check") {
        guard model.days.count == 8, model.selectedDayIndex == 1, model.sections.count == 3, model.counts.actions == 2 else {
            throw NSError(domain: "factkeep-mobile", code: 2, userInfo: [NSLocalizedDescriptionKey: "view model does not match the Today contract"])
        }
        guard model.sections[1].action?.label == "New task", model.sections[2].action?.kind == "link" else {
            throw NSError(domain: "factkeep-mobile", code: 3, userInfo: [NSLocalizedDescriptionKey: "Today actions do not match the spec"])
        }
        let report: [String: Any] = [
            "ok": true,
            "days": model.days.count,
            "selectedDayIndex": model.selectedDayIndex,
            "sections": model.sections.count,
            "actions": model.counts.actions,
        ]
        print(String(data: try JSONSerialization.data(withJSONObject: report, options: [.sortedKeys]), encoding: .utf8)!)
        return
    }

    let out = value("--out") ?? "mobile/out/native.png"
    let started = Date()
    let renderer = ImageRenderer(content: TodayView(model: model).environment(\.colorScheme, .light))
    renderer.scale = 2
    guard let image = renderer.nsImage,
          let tiff = image.tiffRepresentation,
          let bitmap = NSBitmapImageRep(data: tiff),
          let png = bitmap.representation(using: .png, properties: [:]) else {
        throw NSError(domain: "factkeep-mobile", code: 4, userInfo: [NSLocalizedDescriptionKey: "ImageRenderer produced no PNG"])
    }
    let target = URL(fileURLWithPath: out)
    try FileManager.default.createDirectory(at: target.deletingLastPathComponent(), withIntermediateDirectories: true)
    try png.write(to: target)
    let report: [String: Any] = [
        "ok": true,
        "out": out,
        "pixels": [bitmap.pixelsWide, bitmap.pixelsHigh],
        "bytes": png.count,
        "renderMs": Int(Date().timeIntervalSince(started) * 1000),
    ]
    print(String(data: try JSONSerialization.data(withJSONObject: report, options: [.sortedKeys]), encoding: .utf8)!)
}

func XCTUnwrap<T>(_ value: T?, _ message: String) throws -> T {
    guard let value else { throw NSError(domain: "factkeep-mobile", code: 6, userInfo: [NSLocalizedDescriptionKey: message]) }
    return value
}

do {
    try MainActor.assumeIsolated { try run() }
} catch {
    FileHandle.standardError.write(Data("today-native: \(error.localizedDescription)\n".utf8))
    exit(1)
}
