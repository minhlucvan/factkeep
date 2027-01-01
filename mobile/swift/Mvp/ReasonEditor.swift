import SwiftUI
import AppKit

/// AppKit-backed multiline reason editor for the live refusal sheet (2–4 lines, wraps).
///
/// The host avoids SwiftUI state/focus property-wrapper macros, so the modal
/// ergonomics are done with AppKit: the editor takes first responder when the sheet
/// opens, draws a 2 pt `act` focus ring while editing, and restores the previous
/// responder on dismiss.
struct FKReasonEditor: NSViewRepresentable {
    @Binding var text: String
    let p: FKP
    /// Accessibility label/help; defaults are the live refusal reason field so the
    /// existing refusal sheet keeps exactly its old semantics.
    var label: String = "What is wrong"
    var hint: String = "Required before a refusal is sent. Press Command-Return to send the refusal, or Escape to cancel."

    final class Coordinator: NSObject, NSTextViewDelegate {
        var parent: FKReasonEditor
        weak var textView: NSTextView?
        weak var scrollView: NSScrollView?
        weak var previousResponder: NSResponder?
        var didFocus = false
        var focusColor: NSColor = .controlAccentColor

        init(_ parent: FKReasonEditor) {
            self.parent = parent
        }

        func textDidChange(_ notification: Notification) {
            guard let textView = notification.object as? NSTextView else { return }
            if parent.text != textView.string { parent.text = textView.string }
        }

        func textDidBeginEditing(_ notification: Notification) { setFocusRing(true) }
        func textDidEndEditing(_ notification: Notification) { setFocusRing(false) }

        func setFocusRing(_ focused: Bool) {
            guard let layer = scrollView?.layer else { return }
            layer.borderWidth = focused ? 2 : 0
            layer.borderColor = focused ? focusColor.cgColor : NSColor.clear.cgColor
        }
    }

    func makeCoordinator() -> Coordinator { Coordinator(self) }

    func makeNSView(context: Context) -> NSScrollView {
        let scroll = NSScrollView()
        scroll.drawsBackground = false
        scroll.hasVerticalScroller = true
        scroll.autohidesScrollers = true
        scroll.scrollerStyle = .overlay
        scroll.borderType = .noBorder
        scroll.wantsLayer = true
        scroll.layer?.cornerRadius = 10
        scroll.layer?.masksToBounds = true

        let textView = NSTextView()
        textView.isRichText = false
        textView.allowsUndo = true
        textView.drawsBackground = false
        textView.isEditable = true
        textView.isSelectable = true
        textView.isVerticallyResizable = true
        textView.isHorizontallyResizable = false
        textView.autoresizingMask = [.width]
        textView.minSize = NSSize(width: 0, height: 0)
        textView.maxSize = NSSize(width: CGFloat.greatestFiniteMagnitude, height: CGFloat.greatestFiniteMagnitude)
        textView.frame = NSRect(x: 0, y: 0, width: 320, height: 76)
        textView.textContainerInset = NSSize(width: 8, height: 10)
        textView.textContainer?.widthTracksTextView = true
        textView.textContainer?.lineFragmentPadding = 4
        textView.font = .systemFont(ofSize: 16)
        textView.delegate = context.coordinator
        textView.setAccessibilityLabel(label)
        textView.setAccessibilityHelp(hint)
        scroll.documentView = textView
        context.coordinator.textView = textView
        context.coordinator.scrollView = scroll
        context.coordinator.focusColor = NSColor(p.act)
        return scroll
    }

    func updateNSView(_ scroll: NSScrollView, context: Context) {
        let coordinator = context.coordinator
        coordinator.parent = self
        coordinator.focusColor = NSColor(p.act)
        guard let textView = coordinator.textView else { return }
        if textView.string != text { textView.string = text }
        textView.setAccessibilityLabel(label)
        textView.setAccessibilityHelp(hint)
        textView.font = .systemFont(ofSize: 16)
        textView.textColor = NSColor(p.ink)
        textView.insertionPointColor = NSColor(p.ink)
        // Take first responder once the editor is in a window. While focused, the
        // window's first responder is the field editor (an NSTextView), so leave it.
        DispatchQueue.main.async { [weak textView] in
            guard let textView, let window = textView.window else { return }
            if coordinator.didFocus, window.firstResponder is NSTextView { return }
            if let previous = window.firstResponder, !(previous is NSTextView) {
                coordinator.previousResponder = previous
            }
            coordinator.didFocus = true
            window.makeFirstResponder(textView)
        }
    }

    static func dismantleNSView(_ scroll: NSScrollView, coordinator: Coordinator) {
        coordinator.setFocusRing(false)
        if let window = scroll.window, let previous = coordinator.previousResponder {
            window.makeFirstResponder(previous)
        }
        coordinator.previousResponder = nil
        coordinator.didFocus = false
    }
}
