// Safari's engine for the walks of the web app. It speaks as much of Chrome's protocol for tests as
// `crates/cli/tests/server/walk/browser.rs` uses, so the walks stay as they are. What it cannot do, it refuses by name.
// See README.md. It never takes the keyboard of the person at the computer: its windows only believe that they have it.
import Cocoa
import JavaScriptCore
import Network
import WebKit

func say(_ words: String) { FileHandle.standardError.write(Data((words + "\n").utf8)) }

/// WebKit asks its window whether it has the keyboard. The engine's own tests do the same.
final class Held: NSWindow {
  override var isKeyWindow: Bool { true }
  override var isMainWindow: Bool { true }
  override var canBecomeKey: Bool { true }
}

struct Refused: Error { let why: String }
typealias Give = (Result<[String: Any], Refused>) -> Void

final class Page: NSObject, WKNavigationDelegate, WKUIDelegate {
  static let store = WKWebsiteDataStore.nonPersistent()
  static let pool = WKProcessPool()
  static let reader = JSContext()!
  let window: Held
  let view: WKWebView
  var arrive: Give?
  var dialog: ((Bool) -> Void)?
  var tell: (([String: Any]) -> Void)?
  var held: NSEvent.ModifierFlags = []

  override init() {
    let settings = WKWebViewConfiguration()
    settings.websiteDataStore = Page.store
    settings.processPool = Page.pool
    // As Tauri has it.
    settings.preferences.tabFocusesLinks = true
    // This engine refuses the 101st change of the history within 10 seconds, and walks go faster than people. With
    // WEBKIT_HISTORY=slow each change waits its turn, to see what else differs. Without it, a walk shows what the app does then.
    if ProcessInfo.processInfo.environment["WEBKIT_HISTORY"] == "slow" {
      let slow = "for (const name of ['replaceState', 'pushState']) { const was = history[name]; history[name] = function (...given) { let all = window; try { top.location.href; all = top; } catch {} while (Date.now() < (all.nextChange ?? 0)); all.nextChange = Date.now() + 105; return was.apply(this, given); }; }"
      settings.userContentController.addUserScript(WKUserScript(source: slow, injectionTime: .atDocumentStart, forMainFrameOnly: false))
    }
    let box = NSRect(x: 0, y: 0, width: 1200, height: 900)
    window = Held(contentRect: box, styleMask: [.borderless], backing: .buffered, defer: false)
    window.isReleasedWhenClosed = false
    view = WKWebView(frame: box, configuration: settings)
    super.init()
    view.navigationDelegate = self
    view.uiDelegate = self
    window.contentView = view
    // Otherwise a page behind another window draws nothing.
    let seen = NSSelectorFromString("_setWindowOcclusionDetectionEnabled:")
    if view.responds(to: seen) {
      typealias Set = @convention(c) (NSObject, Selector, Bool) -> Void
      unsafeBitCast(view.method(for: seen), to: Set.self)(view, seen, false)
    }
    window.orderBack(nil)
    window.makeFirstResponder(view)
    NotificationCenter.default.post(name: NSWindow.didBecomeKeyNotification, object: window)
  }

  func webView(_ view: WKWebView, didCommit navigation: WKNavigation!) { arrived(.success([:])) }
  func webView(_ view: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: Error) { arrived(.success(["errorText": "\(error)"])) }
  func arrived(_ how: Result<[String: Any], Refused>) { let to = arrive; arrive = nil; to?(how) }

  func ask(_ kind: String, _ words: String, _ answer: @escaping (Bool) -> Void) {
    dialog = answer
    tell?(["method": "Page.javascriptDialogOpening", "params": ["type": kind, "message": words]])
  }
  func webView(_ view: WKWebView, runJavaScriptAlertPanelWithMessage words: String, initiatedByFrame frame: WKFrameInfo, completionHandler done: @escaping () -> Void) { ask("alert", words) { _ in done() } }
  func webView(_ view: WKWebView, runJavaScriptConfirmPanelWithMessage words: String, initiatedByFrame frame: WKFrameInfo, completionHandler done: @escaping (Bool) -> Void) { ask("confirm", words, done) }
  @objc(_webView:runBeforeUnloadConfirmPanelWithMessage:initiatedByFrame:completionHandler:)
  func leave(_ view: WKWebView, words: String, frame: WKFrameInfo, done: @escaping (Bool) -> Void) { ask("beforeunload", words, done) }

  func run(_ script: String, _ give: @escaping Give) {
    let good = { (value: Any?) in
      let plain = value is NSNull ? nil : value
      if let plain, !JSONSerialization.isValidJSONObject([plain]) { return give(.success(["result": ["type": "object"]])) }
      give(.success(["result": plain.map { ["type": "any", "value": $0] } ?? ["type": "undefined"]]))
    }
    let bad = { (error: Error) in
      let all = (error as NSError).userInfo
      give(.success(["result": ["type": "undefined"], "exceptionDetails": ["text": "\(all["WKJavaScriptExceptionMessage"] ?? error)", "line": "\(all["WKJavaScriptExceptionLineNumber"] ?? "")"]]))
    }
    // As one expression it may wait. Anything else runs as a script. The page must not see us try, because the walks
    // count its errors, so another engine reads the words first.
    let whole = "(async () => { return await (\(script)\n) })"
    let words = JSStringCreateWithUTF8CString(whole)
    defer { JSStringRelease(words) }
    guard JSCheckScriptSyntax(Page.reader.jsGlobalContextRef, words, nil, 1, nil) else {
      return view.evaluateJavaScript(script) { value, error in
        if let error, (error as NSError).code != WKError.javaScriptResultTypeIsUnsupported.rawValue { bad(error) } else { good(value) }
      }
    }
    view.callAsyncJavaScript("return await (\(script)\n)", arguments: [:], in: nil, in: .page) { said in
      switch said {
      case .success(let value): good(value)
      case .failure(let error): bad(error)
      }
    }
  }

  static let codes: [Int: (UInt16, String)] = [
    8: (51, "\u{7f}"), 9: (48, "\t"), 13: (36, "\r"), 27: (53, "\u{1b}"), 32: (49, " "), 33: (116, "\u{F72C}"), 34: (121, "\u{F72D}"), 35: (119, "\u{F72B}"), 36: (115, "\u{F729}"),
    37: (123, "\u{F702}"), 38: (126, "\u{F700}"), 39: (124, "\u{F703}"), 40: (125, "\u{F701}"), 46: (117, "\u{F728}"), 190: (47, "."),
  ]
  static let letters: [Character: UInt16] = [
    "a": 0, "s": 1, "d": 2, "f": 3, "h": 4, "g": 5, "z": 6, "x": 7, "c": 8, "v": 9, "b": 11, "q": 12, "w": 13, "e": 14, "r": 15, "y": 16, "t": 17, "1": 18, "2": 19, "3": 20, "4": 21, "6": 22,
    "5": 23, "=": 24, "9": 25, "7": 26, "-": 27, "8": 28, "0": 29, "]": 30, "o": 31, "u": 32, "[": 33, "i": 34, "p": 35, "l": 37, "j": 38, "'": 39, "k": 40, ";": 41, "\\": 42, ",": 43, "/": 44, "n": 45, "m": 46, ".": 47,
  ]
  func key(_ given: [String: Any]) throws {
    let name = given["key"] as? String ?? "", number = given["windowsVirtualKeyCode"] as? Int ?? 0, more = given["modifiers"] as? Int ?? 0
    var flags: NSEvent.ModifierFlags = []
    for (bit, flag) in [(1, NSEvent.ModifierFlags.option), (2, .control), (4, .command), (8, .shift)] where more & bit != 0 { flags.insert(flag) }
    let code: UInt16, letters: String
    if name.count > 1 || name == " " {
      guard let known = Page.codes[number] else { throw Refused(why: "the key \(name) is not known here") }
      (code, letters) = known
      if (33...40).contains(number) || number == 46 { flags.insert([.function]) }
      if (37...40).contains(number) { flags.insert([.numericPad]) }
    } else {
      letters = flags.contains(.shift) ? name.uppercased() : name
      code = Page.letters[Character(name.lowercased())] ?? 0
    }
    let kind: NSEvent.EventType = (given["type"] as? String) == "keyUp" ? .keyUp : .keyDown
    let tab = flags.contains(.shift) && number == 9 ? "\u{19}" : letters
    guard let event = NSEvent.keyEvent(with: kind, location: .zero, modifierFlags: flags, timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber, context: nil, characters: tab, charactersIgnoringModifiers: tab, isARepeat: false, keyCode: code) else { throw Refused(why: "no such key: \(name)") }
    if window.firstResponder !== view { window.makeFirstResponder(view) }
    if kind == .keyUp { return view.keyUp(with: event) }
    // In an app, the menu "Edit" gives this order.
    if flags == .command, let order = ["a": "selectAll:", "c": "copy:", "x": "cut:", "v": "paste:", "z": "undo:"][name], !view.performKeyEquivalent(with: event) { view.perform(NSSelectorFromString(order), with: nil); return }
    if flags.contains(.command) { if !view.performKeyEquivalent(with: event) { view.keyDown(with: event) }; return }
    view.keyDown(with: event)
  }

  func mouse(_ given: [String: Any]) throws {
    let x = (given["x"] as? NSNumber)?.doubleValue ?? 0, y = (given["y"] as? NSNumber)?.doubleValue ?? 0
    let down = ((given["buttons"] as? Int) ?? 0) != 0 || (given["button"] as? String ?? "none") != "none"
    let kinds: [String: NSEvent.EventType] = ["mousePressed": .leftMouseDown, "mouseReleased": .leftMouseUp, "mouseMoved": down ? .leftMouseDragged : .mouseMoved]
    guard let kind = kinds[given["type"] as? String ?? ""], ["left", "none"].contains(given["button"] as? String ?? "none") else { throw Refused(why: "this turn of the mouse is not known here: \(given)") }
    let at = NSPoint(x: x, y: view.bounds.height - y)
    guard let event = NSEvent.mouseEvent(with: kind, location: at, modifierFlags: [], timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber, context: nil, eventNumber: 0, clickCount: kind == .mouseMoved ? 0 : (given["clickCount"] as? Int ?? 1), pressure: 1) else { throw Refused(why: "no mouse") }
    switch kind {
    case .leftMouseDown: view.mouseDown(with: event)
    case .leftMouseUp: view.mouseUp(with: event)
    case .leftMouseDragged: view.mouseDragged(with: event)
    default: view.mouseMoved(with: event)
    }
  }

  func call(_ method: String, _ given: [String: Any], _ give: @escaping Give) {
    let done = { give(.success([:])) }
    let input = view as Any as? NSTextInputClient
    let none = NSRange(location: NSNotFound, length: 0)
    do {
      switch method {
      case "Emulation.setFocusEmulationEnabled", "Emulation.setScrollbarsHidden", "Page.enable", "Network.enable": done()
      case "Page.navigate":
        guard let url = URL(string: given["url"] as? String ?? "") else { throw Refused(why: "no address") }
        // A place in the same page loads nothing, so nothing says that it arrived.
        let bare = { (it: URL?) in it?.absoluteString.split(separator: "#", omittingEmptySubsequences: false).first }
        let stays = url.fragment != nil && bare(url) == bare(view.url)
        if !stays { arrive = give }
        view.load(URLRequest(url: url))
        if stays { DispatchQueue.main.asyncAfter(deadline: .now() + 0.05, execute: done) }
      case "Network.setCookie":
        guard let host = URL(string: given["url"] as? String ?? "")?.host, let one = HTTPCookie(properties: [.domain: host, .path: "/", .name: given["name"] ?? "", .value: given["value"] ?? ""]) else { throw Refused(why: "no such cookie") }
        Page.store.httpCookieStore.setCookie(one) { done() }
      case "Runtime.evaluate": run(given["expression"] as? String ?? "", give)
      case "Page.getNavigationHistory": give(.success(["currentIndex": 0, "entries": [["url": view.url?.absoluteString ?? "about:blank"]]]))
      case "Page.addScriptToEvaluateOnNewDocument":
        view.configuration.userContentController.addUserScript(WKUserScript(source: given["source"] as? String ?? "", injectionTime: .atDocumentStart, forMainFrameOnly: false))
        done()
      case "Page.handleJavaScriptDialog":
        let to = dialog; dialog = nil
        to?(given["accept"] as? Bool ?? false); done()
      case "Page.captureScreenshot":
        view.takeSnapshot(with: nil) { image, _ in
          let png = image?.tiffRepresentation.flatMap(NSBitmapImageRep.init(data:))?.representation(using: .png, properties: [:])
          give(png.map { .success(["data": $0.base64EncodedString()]) } ?? .failure(Refused(why: "no picture")))
        }
      case "Input.dispatchKeyEvent": try key(given); done()
      case "Input.dispatchMouseEvent":
        try mouse(given)
        // Chrome answers when the page has heard it. This engine hears it in another program, and draws after that.
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.05, execute: done)
      case "Input.insertText": input?.insertText(given["text"] as? String ?? "", replacementRange: none); done()
      case "Input.imeSetComposition":
        input?.setMarkedText(given["text"] as? String ?? "", selectedRange: NSRange(location: given["selectionStart"] as? Int ?? 0, length: 0), replacementRange: none); done()
      case "Emulation.setDeviceMetricsOverride":
        let width = given["width"] as? Int ?? 1200, height = given["height"] as? Int ?? 900
        window.setContentSize(NSSize(width: width == 0 ? 1200 : width, height: height == 0 ? 900 : height)); done()
      case "Emulation.setEmulatedMedia":
        for one in given["features"] as? [[String: String]] ?? [] {
          guard one["name"] == "prefers-color-scheme" else { throw Refused(why: "this engine cannot be told \(one["name"] ?? "that")") }
          view.appearance = one["value"] == "dark" ? NSAppearance(named: .darkAqua) : one["value"] == "light" ? NSAppearance(named: .aqua) : nil
        }
        if let media = given["media"] as? String { view.mediaType = media.isEmpty ? nil : media }
        done()
      case "Network.setBlockedURLs":
        let rules = (given["urls"] as? [String] ?? []).map { ["trigger": ["url-filter": NSRegularExpression.escapedPattern(for: $0).replacingOccurrences(of: "\\*", with: ".*")], "action": ["type": "block"]] }
        view.configuration.userContentController.removeAllContentRuleLists()
        if rules.isEmpty { return done() }
        let text = String(data: try JSONSerialization.data(withJSONObject: rules), encoding: .utf8)
        WKContentRuleListStore.default().compileContentRuleList(forIdentifier: "blocked-\(getpid())", encodedContentRuleList: text) { [view] list, error in
          guard let list else { return give(.failure(Refused(why: "\(error!)"))) }
          view.configuration.userContentController.add(list); done()
        }
      default: throw Refused(why: "`\(method)` is not known here")
      }
    } catch { give(.failure(error as? Refused ?? Refused(why: "\(error)"))) }
  }
}

/// One connection: a small request, or the line to one page.
final class Line {
  static var pages: [Page] = []
  static var all: [ObjectIdentifier: Line] = [:]
  static var port: UInt16 = 0
  let to: NWConnection
  var came = Data(), page: Page?
  init(_ to: NWConnection) { self.to = to; Line.all[ObjectIdentifier(self)] = self; to.start(queue: .main); more() }

  func more() {
    to.receive(minimumIncompleteLength: 1, maximumLength: 1 << 20) { [self] data, _, over, error in
      if let data { came.append(data); page == nil ? request() : frames() }
      if over || error != nil { to.cancel(); Line.all[ObjectIdentifier(self)] = nil } else { more() }
    }
  }

  func request() {
    guard let end = came.range(of: Data("\r\n\r\n".utf8)) else { return }
    let head = String(decoding: came[..<end.lowerBound], as: UTF8.self)
    came = Data(came[end.upperBound...])
    let path = head.split(separator: " ").dropFirst().first.map(String.init) ?? "/"
    if path.hasPrefix("/page/"), let number = Int(path.dropFirst(6)), Line.pages.indices.contains(number) {
      let key = head.components(separatedBy: "\r\n").first { $0.lowercased().hasPrefix("sec-websocket-key:") }?.split(separator: ":").last ?? ""
      page = Line.pages[number]
      page?.tell = { [weak self] in self?.send($0) }
      to.send(content: Data("HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nX-Asked:\(key)\r\n\r\n".utf8), completion: .idempotent)
      return frames()
    }
    let known = { (number: Int) in ["type": "page", "webSocketDebuggerUrl": "ws://127.0.0.1:\(Line.port)/page/\(number)"] }
    var answer: Any = Line.pages.indices.map(known)
    if path.hasPrefix("/json/new") { Line.pages.append(Page()); answer = known(Line.pages.count - 1) }
    let body = try! JSONSerialization.data(withJSONObject: answer)
    to.send(content: Data("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: \(body.count)\r\nConnection: close\r\n\r\n".utf8) + body, contentContext: .finalMessage, completion: .idempotent)
  }

  func frames() {
    while came.count >= 2 {
      let bytes = [UInt8](came.prefix(14))
      var length = Int(bytes[1] & 0x7f), at = 2
      if length == 126 { guard bytes.count >= 4 else { return }; length = Int(bytes[2]) << 8 | Int(bytes[3]); at = 4 }
      else if length == 127 { guard bytes.count >= 10 else { return }; length = bytes[2..<10].reduce(0) { $0 << 8 | Int($1) }; at = 10 }
      guard came.count >= at + 4 + length else { return }
      let mask = [UInt8](came.dropFirst(at).prefix(4))
      let text = Data(came.dropFirst(at + 4).prefix(length).enumerated().map { $1 ^ mask[$0 % 4] })
      came = Data(came.dropFirst(at + 4 + length))
      guard bytes[0] & 0x0f == 1, let asked = try? JSONSerialization.jsonObject(with: text) as? [String: Any] else { continue }
      let method = asked["method"] as? String ?? "", id = asked["id"] ?? 0
      page?.call(method, asked["params"] as? [String: Any] ?? [:]) { [weak self] said in
        switch said {
        case .success(let result): self?.send(["id": id, "result": result])
        case .failure(let refused): say("webkit: refused: \(refused.why)"); self?.send(["id": id, "error": ["message": "WEBKIT TOOL: \(refused.why)"]])
        }
      }
    }
  }

  func send(_ what: [String: Any]) {
    let body = try! JSONSerialization.data(withJSONObject: what)
    var all = Data([0x81])
    if body.count < 126 { all.append(UInt8(body.count)) }
    else if body.count < 65536 { all.append(contentsOf: [126, UInt8(body.count >> 8), UInt8(body.count & 255)]) }
    else { all.append(127); all.append(contentsOf: (0..<8).reversed().map { UInt8(body.count >> ($0 * 8) & 255) }) }
    to.send(content: all + body, completion: .idempotent)
  }
}

let profile = CommandLine.arguments.first { $0.hasPrefix("--user-data-dir=") }.map { String($0.dropFirst(16)) } ?? "."
// Only for this program. macOS lets Tab reach buttons only if a person turned that on: WEBKIT_KEYS=system keeps their choice.
var own: [String: Any] = ["AppleShowScrollBars": "WhenScrolling"]
if ProcessInfo.processInfo.environment["WEBKIT_KEYS"] != "system" { own["AppleKeyboardUIMode"] = 2 }
UserDefaults.standard.setVolatileDomain(own, forName: UserDefaults.argumentDomain)
let app = NSApplication.shared
app.setActivationPolicy(.accessory)
Line.pages.append(Page())
let settings = NWParameters.tcp
settings.requiredLocalEndpoint = .hostPort(host: "127.0.0.1", port: .any)
let door = try! NWListener(using: settings)
door.newConnectionHandler = { _ = Line($0) }
door.stateUpdateHandler = {
  if case .ready = $0 {
    Line.port = door.port!.rawValue
    try! "\(Line.port)\n/\n".write(toFile: profile + "/DevToolsActivePort", atomically: true, encoding: .utf8)
  }
}
door.start(queue: .main)
// The test ends it. If that fails, it ends by itself.
DispatchQueue.main.asyncAfter(deadline: .now() + 600) { exit(3) }
app.run()
