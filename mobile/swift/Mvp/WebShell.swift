import AppKit
import SwiftUI
import WebKit

// Round 21 — the web-app shell (owner direction: the mobile app presents the current web app,
// already phone-aware, inside the native shell; native stays native for platform APIs).
// WKWebView on a 390×844 phone canvas; native sign-in (URLSession POST {origin}/sign-in, no
// redirect following) puts the server's session cookie into WKHTTPCookieStore and loads the
// Location; with no key the server's sign-in page is loaded in the WebView. The key is only
// read from the key file or the Keychain and is never logged, shown or injected into JS.

// MARK: - origin + key

/// Normalised origin (scheme://host[:port]) from the --web URL; trailing path/query ignored.
func fkWebOrigin(_ raw: String) -> String? {
    let trimmed = raw.trimmingCharacters(in: .whitespacesAndNewlines)
    guard let parts = URLComponents(string: trimmed), let scheme = parts.scheme?.lowercased(), scheme == "http" || scheme == "https", let host = parts.host, !host.isEmpty else {
        return nil
    }
    if let port = parts.port {
        return "\(scheme)://\(host):\(port)"
    }
    return "\(scheme)://\(host)"
}

struct FKWebKey {
    let key: String
    let fromKeychain: Bool
}

/// Reads the key the way --live does: --key-file always wins; otherwise a Keychain entry saved
/// for this origin by --remember. No key (or a saved one for another origin) → nil → the web
/// sign-in page is shown. A given-but-unreadable key file is an explicit error message.
func fkLoadWebKey(_ options: FKRuntimeOptions, origin: String) -> (key: FKWebKey?, error: String?) {
    if let path = options.keyFile, !path.isEmpty {
        do {
            let raw = try String(contentsOfFile: path, encoding: .utf8)
            let key = raw.trimmingCharacters(in: .whitespacesAndNewlines)
            if key.isEmpty { return (nil, "The key file \(path) is empty.") }
            return (FKWebKey(key: key, fromKeychain: false), nil)
        } catch {
            return (nil, "The key file \(path) could not be read: \(error.localizedDescription)")
        }
    }
    if let saved = FKKeychain.load(), saved.address == origin {
        return (FKWebKey(key: saved.key, fromKeychain: true), nil)
    }
    return (nil, nil)
}

// MARK: - native sign-in (URLSession; no redirect following; key never logged)

enum FKWebSignInOutcome {
    case ok(cookie: HTTPCookie, location: String)
    case failed(message: String, authFailure: Bool)
}

/// Drops the 303 so the response headers (Location + Set-Cookie) can be read directly.
private final class FKWebNoRedirect: NSObject, URLSessionTaskDelegate {
    func urlSession(_ session: URLSession, task: URLSessionTask, willPerformHTTPRedirection response: HTTPURLResponse, newRequest request: URLRequest, completionHandler: @escaping (URLRequest?) -> Void) {
        completionHandler(nil)
    }
}

/// Round 26 (M-05): the session cookie is `factkeep-<port>` on a loopback HTTP lab and
/// `__Host-factkeep` behind a TLS proxy (`--behind-tls-proxy`). Accept either and never an
/// unrelated cookie. SameSite=Strict still cannot be represented in HTTPCookie; the server's
/// Origin check covers the CSRF direction (recorded limit).
func fkPickSessionCookie(from cookies: [HTTPCookie]) -> HTTPCookie? {
    cookies.first(where: { $0.name.hasPrefix("factkeep-") || $0.name == "__Host-factkeep" })
}

/// Round 26: pure check of the cookie picker (no network, no WKWebView). Prints one JSON line.
func fkRunWebCookieSmoke() -> Int32 {
    let loopbackURL = URL(string: "http://127.0.0.1:4940")!
    let tlsURL = URL(string: "https://127.0.0.1:4940")!
    func parsed(_ header: String, _ base: URL) -> [HTTPCookie] {
        HTTPCookie.cookies(withResponseHeaderFields: ["Set-Cookie": header], for: base)
    }
    let loopback = parsed("factkeep-4940=abc; Path=/; HttpOnly; SameSite=Strict; Max-Age=604800", loopbackURL)
    let tls = parsed("__Host-factkeep=abc; Path=/; HttpOnly; SameSite=Strict; Max-Age=604800; Secure", tlsURL)
    let other = parsed("unrelated=1; Path=/", tlsURL)
    let pickLoop = fkPickSessionCookie(from: loopback)
    let pickTls = fkPickSessionCookie(from: tls)
    let pickMixed = fkPickSessionCookie(from: other + tls + loopback)
    let pickNone = fkPickSessionCookie(from: other)
    let ok = pickLoop?.name == "factkeep-4940" && pickTls?.name == "__Host-factkeep"
        && pickMixed?.name == "__Host-factkeep" && pickNone == nil
    let said = "{\"ok\":\(ok),\"loopback\":\"\(pickLoop?.name ?? "")\",\"tls\":\"\(pickTls?.name ?? "")\",\"mixed\":\"\(pickMixed?.name ?? "")\",\"none\":\(pickNone == nil)}"
    print(said)
    return ok ? 0 : 1
}

/// POST {origin}/sign-in with Origin: {origin}, Accept: text/html, form key=… (the server's
/// own sign-in contract). Returns the factkeep-<port> session cookie + Location, or a clear
/// failure (never the key). Runs synchronously on a background queue; call from a worker.
func fkWebSignIn(origin: String, key: String) -> FKWebSignInOutcome {
    guard let base = URL(string: origin), let url = URL(string: origin + "/sign-in") else {
        return .failed(message: "The web address is not valid.", authFailure: false)
    }
    let config = URLSessionConfiguration.ephemeral
    config.httpShouldSetCookies = false
    config.httpCookieStorage = nil
    config.httpCookieAcceptPolicy = .never
    config.timeoutIntervalForRequest = 12
    config.timeoutIntervalForResource = 20
    let session = URLSession(configuration: config, delegate: FKWebNoRedirect(), delegateQueue: nil)
    var request = URLRequest(url: url)
    request.httpMethod = "POST"
    request.setValue(origin, forHTTPHeaderField: "Origin")
    request.setValue("text/html", forHTTPHeaderField: "Accept")
    request.setValue("application/x-www-form-urlencoded", forHTTPHeaderField: "Content-Type")
    let allowed = CharacterSet(charactersIn: "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~")
    let encoded = key.addingPercentEncoding(withAllowedCharacters: allowed) ?? key
    request.httpBody = Data(("key=" + encoded).utf8)
    let sem = DispatchSemaphore(value: 0)
    var outcome: FKWebSignInOutcome = .failed(message: "The server didn’t answer.", authFailure: false)
    session.dataTask(with: request) { _, response, error in
        defer { sem.signal() }
        if let error {
            outcome = .failed(message: "The server didn’t answer: \(error.localizedDescription)", authFailure: false)
            return
        }
        guard let http = response as? HTTPURLResponse else {
            outcome = .failed(message: "The server’s answer was not understood.", authFailure: false)
            return
        }
        let headers = http.allHeaderFields
        func header(_ name: String) -> String? {
            if let direct = headers[name] as? String { return direct }
            return headers.first { ($0.key as? String)?.lowercased() == name.lowercased() }?.value as? String
        }
        let setCookie = header("Set-Cookie")
        let location = header("Location")
        if http.statusCode == 303, let setCookie, let location {
            let cookies = HTTPCookie.cookies(withResponseHeaderFields: ["Set-Cookie": setCookie], for: base)
            if let cookie = fkPickSessionCookie(from: cookies) {
                outcome = .ok(cookie: cookie, location: location)
            } else {
                outcome = .failed(message: "The server’s sign-in answer carried no session cookie.", authFailure: false)
            }
        } else if http.statusCode == 401 || http.statusCode == 403 {
            outcome = .failed(message: "The key wasn’t accepted. Check the key file or sign in with another key.", authFailure: true)
        } else if http.statusCode == 400 || http.statusCode == 422 {
            outcome = .failed(message: "The server refused the sign-in (HTTP \(http.statusCode)).", authFailure: true)
        } else {
            outcome = .failed(message: "Sign-in failed (HTTP \(http.statusCode)).", authFailure: false)
        }
    }.resume()
    _ = sem.wait(timeout: .now() + 25)
    session.invalidateAndCancel()
    return outcome
}

// MARK: - palette helpers + native overlay views

func fkWebPalette(_ appearance: FKAppearance) -> FKP {
    switch appearance {
    case .dark: return FKP(dark: true)
    case .light: return FKP(dark: false)
    case .system:
        let dark = NSApp?.effectiveAppearance.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua
        return FKP(dark: dark)
    }
}

/// Plain loading state — shown on the first load only.
struct FKWebLoadingView: View {
    let p: FKP
    let origin: String

    var body: some View {
        VStack(spacing: 12) {
            ProgressView().controlSize(.small)
            Text("Loading…")
                .font(FKType.summary.font)
                .foregroundColor(p.soft)
            Text(origin)
                .font(FKType.meta.font)
                .foregroundColor(p.soft)
                .lineLimit(1)
                .minimumScaleFactor(0.7)
        }
        .padding(.horizontal, 24)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(p.bg)
        .accessibilityElement(children: .combine)
        .accessibilityLabel("Loading the web app")
    }
}

/// Native error state: clear message, Retry, and Open sign-in page. Never shows a key.
struct FKWebErrorView: View {
    let p: FKP
    let message: String
    let origin: String
    let onRetry: () -> Void
    let onOpenSignIn: () -> Void

    var body: some View {
        VStack(spacing: 16) {
            Spacer(minLength: 0)
            ZStack {
                RoundedRectangle(cornerRadius: 16, style: .continuous).fill(p.grey)
                FKIcon(name: .info, size: 30, color: p.soft, lineWidth: 1.7)
            }
            .frame(width: 64, height: 64)
            .accessibilityHidden(true)
            Text("Couldn’t open the web app")
                .font(FKType.dialogTitle.font)
                .foregroundColor(p.ink)
                .multilineTextAlignment(.center)
                .accessibilityAddTraits(.isHeader)
            Text(message)
                .font(FKType.body.font)
                .foregroundColor(p.soft)
                .multilineTextAlignment(.center)
                .fixedSize(horizontal: false, vertical: true)
            Text(origin)
                .font(FKType.meta.font)
                .foregroundColor(p.soft)
                .lineLimit(1)
                .minimumScaleFactor(0.7)
            VStack(spacing: 10) {
                FKButton(title: "Retry", icon: .reset, kind: .primary, fullWidth: true, height: 48, a11yHint: "Tries the server again", p: p, action: onRetry)
                FKButton(title: "Open sign-in page", kind: .secondary, fullWidth: true, height: 46, a11yHint: "Shows the web sign-in page", p: p, action: onOpenSignIn)
            }
            .padding(.top, 4)
            Spacer(minLength: 0)
        }
        .padding(.horizontal, 24)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(p.bg)
    }
}

// MARK: - WKWebView shell controller

enum FKWebShellState: Equatable {
    case loading
    case ready
    case error(String)
}

/// Owns one WKWebView + its navigation policy, native sign-in, cookie and error state.
@MainActor
final class FKWebController: NSObject, WKNavigationDelegate, WKUIDelegate {
    let origin: String
    let appearance: FKAppearance
    let webView: WKWebView
    let key: FKWebKey?
    let remember: Bool
    var state: FKWebShellState = .loading {
        didSet { if state != oldValue { onStateChange?(state) } }
    }
    var onStateChange: ((FKWebShellState) -> Void)?
    /// Called after a successful sign-in (used by smoke/snapshot to read the outcome).
    var onSignedIn: ((_ cookieName: String, _ location: String) -> Void)?
    private var started = false
    private var hasLoadedOnce = false
    private var autoSignIn: Bool

    init(origin: String, key: FKWebKey?, remember: Bool, appearance: FKAppearance, dataStore: WKWebsiteDataStore = .default(), autoSignIn: Bool = true) {
        self.origin = origin
        self.key = key
        self.remember = remember
        self.appearance = appearance
        self.autoSignIn = autoSignIn
        let config = WKWebViewConfiguration()
        config.websiteDataStore = dataStore
        config.defaultWebpagePreferences.allowsContentJavaScript = true
        config.preferences.javaScriptCanOpenWindowsAutomatically = false
        self.webView = WKWebView(frame: NSRect(x: 0, y: 0, width: 390, height: 844), configuration: config)
        super.init()
        webView.navigationDelegate = self
        webView.uiDelegate = self
        webView.appearance = appearance.nsAppearance
        let dark = appearance == .dark || (appearance == .system && NSApp?.effectiveAppearance.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua)
        webView.underPageBackgroundColor = NSColor(dark ? FKP(dark: true).bg : FKP(dark: false).bg)
      }

    /// Starts: native sign-in when a key is available, else the server's sign-in page.
    func start() {
        guard !started else { return }
        started = true
        state = .loading
        if let key, autoSignIn {
            let origin = self.origin
            let fromKeychain = key.fromKeychain
            DispatchQueue.global(qos: .userInitiated).async { [weak self] in
                let outcome = fkWebSignIn(origin: origin, key: key.key)
                DispatchQueue.main.async {
                    guard let self else { return }
                    switch outcome {
                    case .ok(let cookie, let location):
                        if self.remember && !fromKeychain {
                            do { try FKKeychain.save(address: origin, key: key.key) } catch {
                                FileHandle.standardError.write(Data("factkeep-web: the saved sign-in was not kept in the Keychain: \(error.localizedDescription)\n".utf8))
                            }
                        }
                        self.onSignedIn?(cookie.name, location)
                        // Put the session cookie in the shared WebKit cookie store, then load
                        // the server's Location (e.g. /today). Path/HttpOnly/Max-Age are in the
                        // HTTPCookie; SameSite=Strict is not representable in HTTPCookie (same-
                        // origin SPA requests are unaffected; writes still check Origin).
                        self.webView.configuration.websiteDataStore.httpCookieStore.setCookie(cookie) {
                            DispatchQueue.main.async { [weak self] in
                                self?.loadPath(location)
                            }
                        }
                    case .failed(let message, let authFailure):
                        if authFailure && fromKeychain { FKKeychain.clear() }
                        self.state = .error(message)
                    }
                }
            }
        } else {
            loadPath("/")
        }
    }

    private func loadPath(_ path: String) {
        let target = path.hasPrefix("/") ? path : "/" + path
        guard let url = URL(string: origin + target) else {
            state = .error("The web address is not valid.")
            return
        }
        webView.load(URLRequest(url: url))
    }

    /// Retry: sign-in again when a key is configured, else reload the sign-in page.
    func retry() {
        started = false
        hasLoadedOnce = false
        start()
    }

    /// Open the server's sign-in page in the WebView (the user can paste a key there).
    func openSignIn() {
        started = true
        hasLoadedOnce = false
        autoSignIn = false
        state = .loading
        loadPath("/")
    }

    func reload() {
        if webView.url != nil, state != .loading { webView.reload() } else { retry() }
    }

    /// Esc/Back: go back in the web history if possible; false → the shell leaves.
    func goBackIfPossible() -> Bool {
        if webView.canGoBack { webView.goBack(); return true }
        return false
    }

    private func isSameOrigin(_ url: URL) -> Bool {
        guard let parts = URLComponents(url: url, resolvingAgainstBaseURL: false), let scheme = parts.scheme?.lowercased(), scheme == "http" || scheme == "https", let host = parts.host else { return false }
        let port = parts.port.map { ":\($0)" } ?? ""
        return "\(scheme)://\(host)\(port)" == origin
    }

    private func openExternal(_ url: URL) {
        if let scheme = url.scheme?.lowercased(), scheme == "http" || scheme == "https" || scheme == "mailto" {
            NSWorkspace.shared.open(url)
        }
    }

    // MARK: WKNavigationDelegate

    func webView(_ webView: WKWebView, decidePolicyFor navigationAction: WKNavigationAction, decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
        guard let url = navigationAction.request.url else { decisionHandler(.allow); return }
        if url.absoluteString == "about:blank" { decisionHandler(.allow); return }
        // target=_blank / window.open / new-window links → open in the default browser.
        if navigationAction.targetFrame == nil {
            openExternal(url)
            decisionHandler(.cancel)
            return
        }
        if isSameOrigin(url) {
            decisionHandler(.allow)
        } else {
            // External links leave the app shell for the system browser.
            openExternal(url)
            decisionHandler(.cancel)
        }
    }

    func webView(_ webView: WKWebView, didStartProvisionalNavigation navigation: WKNavigation!) {
        // Loading overlay on the first load only (SPA route changes do not re-trigger this).
        if !hasLoadedOnce, state != .loading { state = .loading }
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        hasLoadedOnce = true
        if case .error = state { return }
        state = .ready
    }

    func webView(_ webView: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: Error) {
        if (error as NSError).code == NSURLErrorCancelled { return }
        state = .error("The page didn’t load: \(error.localizedDescription)")
    }

    func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
        if (error as NSError).code == NSURLErrorCancelled { return }
        state = .error("The page didn’t load: \(error.localizedDescription)")
    }

    // MARK: WKUIDelegate

    func webView(_ webView: WKWebView, createWebViewWith configuration: WKWebViewConfiguration, for navigationAction: WKNavigationAction, windowFeatures: WKWindowFeatures) -> WKWebView? {
        if let url = navigationAction.request.url { openExternal(url) }
        return nil
    }
}

// MARK: - host container (webView + native overlay)

@MainActor
final class FKWebHost {
    let container: NSView
    let controller: FKWebController
    private let overlay: NSHostingView<AnyView>
    private let palette: FKP

    init(origin: String, key: FKWebKey?, remember: Bool, appearance: FKAppearance, dataStore: WKWebsiteDataStore = .default(), autoSignIn: Bool = true, onController: ((FKWebController) -> Void)? = nil) {
        self.palette = fkWebPalette(appearance)
        self.controller = FKWebController(origin: origin, key: key, remember: remember, appearance: appearance, dataStore: dataStore, autoSignIn: autoSignIn)
        let container = NSView(frame: NSRect(x: 0, y: 0, width: 390, height: 844))
        container.wantsLayer = true
        container.layer?.backgroundColor = NSColor(palette.bg).cgColor
        let web = controller.webView
        web.frame = container.bounds
        web.autoresizingMask = [.width, .height]
        container.addSubview(web)
        self.overlay = NSHostingView(rootView: AnyView(EmptyView()))
        overlay.frame = container.bounds
        overlay.autoresizingMask = [.width, .height]
        overlay.isHidden = true
        container.addSubview(overlay)
        self.container = container

        controller.onStateChange = { [weak self] state in
            DispatchQueue.main.async { self?.apply(state) }
        }
        onController?(controller)
        controller.start()
    }

    func apply(_ state: FKWebShellState) {
        switch state {
        case .ready:
            overlay.isHidden = true
        case .loading:
            overlay.rootView = AnyView(FKWebLoadingView(p: palette, origin: controller.origin))
            overlay.isHidden = false
        case .error(let message):
            overlay.rootView = AnyView(FKWebErrorView(
                p: palette,
                message: message,
                origin: controller.origin,
                onRetry: { [weak self] in self?.controller.retry() },
                onOpenSignIn: { [weak self] in self?.controller.openSignIn() }
            ))
            overlay.isHidden = false
        }
    }
}

// MARK: - JS helpers for smoke / snapshot QA (read-only; never injects key or cookie)

@MainActor
func fkWebPump(until done: () -> Bool, timeout: TimeInterval) -> Bool {
    let deadline = Date().addingTimeInterval(timeout)
    while Date() < deadline {
        if done() { return true }
        RunLoop.main.run(until: Date().addingTimeInterval(0.05))
    }
    return done()
}

@MainActor
func fkWebEval(_ webView: WKWebView, _ js: String, timeout: TimeInterval = 6) -> Any? {
    var result: Any?
    var done = false
    webView.evaluateJavaScript(js) { value, _ in
        result = value
        done = true
    }
    _ = fkWebPump(until: { done }, timeout: timeout)
    return result
}

@MainActor
func fkWebEvalString(_ webView: WKWebView, _ js: String, timeout: TimeInterval = 6) -> String {
    if let value = fkWebEval(webView, js, timeout: timeout) as? String { return value }
    if let value = fkWebEval(webView, js, timeout: timeout) { return String(describing: value) }
    return ""
}

/// One page probe: URL path, title, whether the server's sign-in form is showing, whether a
/// Tiptap editor is present, dark media match, body text sample (never the cookie or key).
@MainActor
func fkWebProbe(_ webView: WKWebView) -> [String: Any] {
    let js = """
    (function(){
      var q = document.querySelector.bind(document);
      var mq = window.matchMedia ? window.matchMedia('(prefers-color-scheme: dark)').matches : null;
      var bg = getComputedStyle(document.body).backgroundColor;
      var text = document.body ? document.body.innerText : '';
      return JSON.stringify({
        href: location.href,
        path: location.pathname + location.search,
        title: document.title,
        ready: document.readyState,
        nodes: document.querySelectorAll('#app *').length,
        signInForm: !!q('input[name="key"]'),
        editor: !!q('.ProseMirror') || !!q('[contenteditable="true"]'),
        find: !!q('input[name="find"]') || /find/i.test(location.search),
        dark: mq,
        bodyBg: bg,
        text: text.slice(0, 300)
      });
    })()
    """
    let raw = fkWebEvalString(webView, js)
    if let data = raw.data(using: .utf8), let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any] {
        return obj
    }
    return ["error": "probe failed", "raw": raw]
}

@MainActor
private func fkWebWaitReady(_ host: FKWebHost, timeout: TimeInterval) -> Bool {
    _ = fkWebPump(until: {
        if case .error = host.controller.state { return true }
        if host.controller.state == .ready {
            let probe = fkWebProbe(host.controller.webView)
            let nodes = (probe["nodes"] as? Int) ?? 0
            return (probe["ready"] as? String) == "complete" && (nodes > 12 || (probe["signInForm"] as? Bool) == true)
        }
        return false
    }, timeout: timeout)
    return host.controller.state == .ready
}

// MARK: - --web GUI + --web --gui-smoke

/// Minimal browser-shell menu: Reload ⌘R, Back ⌘[, Quit ⌘Q and standard Edit items (so paste
/// works in the server's sign-in page). Enough for a phone-like shell; no other chrome.
@MainActor
func fkWebInstallMenu(controller: FKWebController) {
    let main = NSMenu()
    let appItem = NSMenuItem()
    main.addItem(appItem)
    let appMenu = NSMenu()
    appMenu.addItem(withTitle: "About Factkeep", action: #selector(NSApplication.orderFrontStandardAboutPanel(_:)), keyEquivalent: "")
    appMenu.addItem(.separator())
    appMenu.addItem(withTitle: "Quit Factkeep", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
    appItem.submenu = appMenu

    let viewItem = NSMenuItem()
    main.addItem(viewItem)
    let viewMenu = NSMenu(title: "View")
    let reload = NSMenuItem(title: "Reload", action: #selector(FKWebMenuTarget.reload(_:)), keyEquivalent: "r")
    reload.target = FKWebMenuTarget.shared
    viewMenu.addItem(reload)
    let back = NSMenuItem(title: "Back", action: #selector(FKWebMenuTarget.goBack(_:)), keyEquivalent: "[")
    back.target = FKWebMenuTarget.shared
    viewMenu.addItem(back)
    viewItem.submenu = viewMenu

    let editItem = NSMenuItem()
    main.addItem(editItem)
    let editMenu = NSMenu(title: "Edit")
    editMenu.addItem(withTitle: "Cut", action: #selector(NSText.cut(_:)), keyEquivalent: "x")
    editMenu.addItem(withTitle: "Copy", action: #selector(NSText.copy(_:)), keyEquivalent: "c")
    editMenu.addItem(withTitle: "Paste", action: #selector(NSText.paste(_:)), keyEquivalent: "v")
    editMenu.addItem(withTitle: "Select All", action: #selector(NSText.selectAll(_:)), keyEquivalent: "a")
    editItem.submenu = editMenu
    NSApp.mainMenu = main
    FKWebMenuTarget.shared.controller = controller
}

/// Target for the few menu items (kept tiny; no native chrome around the web app).
@MainActor
final class FKWebMenuTarget: NSObject {
    static let shared = FKWebMenuTarget()
    weak var controller: FKWebController?
    @objc func reload(_ sender: Any?) { controller?.reload() }
    @objc func goBack(_ sender: Any?) { _ = controller?.goBackIfPossible() }
}

@MainActor
final class FKWebAppDelegate: NSObject, NSApplicationDelegate {
    let options: FKRuntimeOptions
    let origin: String
    var window: NSWindow?
    var host: FKWebHost?
    private var keyMonitor: Any?
    private var smokeWork: DispatchWorkItem?

    init(options: FKRuntimeOptions, origin: String) {
        self.options = options
        self.origin = origin
        super.init()
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        let contentRect = NSRect(x: 0, y: 0, width: 390, height: 844)
        let window = NSWindow(contentRect: contentRect, styleMask: [.titled, .closable, .miniaturizable], backing: .buffered, defer: false)
        window.title = "Factkeep — web"
        window.isReleasedWhenClosed = false
        let loaded = fkLoadWebKey(options, origin: origin)
        let host = FKWebHost(origin: origin, key: loaded.key, remember: options.remember, appearance: options.appearance)
        window.contentView = host.container
        window.setContentSize(NSSize(width: 390, height: 844))
        window.appearance = options.appearance.nsAppearance
        window.center()
        window.makeKeyAndOrderFront(nil)
        self.window = window
        self.host = host
        fkWebInstallMenu(controller: host.controller)
        NSApp.activate(ignoringOtherApps: true)

        if let keyError = loaded.error {
            host.controller.state = .error(keyError)
        }

        // Escape: back in the web history if possible, else close the shell window (leave).
        keyMonitor = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { [weak self] event in
            guard let self, event.keyCode == 53, event.modifierFlags.intersection([.command, .option, .control]).isEmpty else { return event }
            if self.host?.controller.goBackIfPossible() == true { return nil }
            NSApp.terminate(nil)
            return nil
        }

        if options.mode == .guiSmoke {
            let delay = options.guiSmokeSeconds + 2.5
            let work = DispatchWorkItem { [weak self] in
                guard let self, let host = self.host else { return }
                let probe = fkWebProbe(host.controller.webView)
                let state: String
                switch host.controller.state {
                case .ready: state = "ready"
                case .loading: state = "loading"
                case .error(let message): state = "error: \(message)"
                }
                let size = self.window?.contentView?.bounds.size ?? .zero
                let report: [String: Any] = [
                    "ok": state == "ready",
                    "mode": "web-gui-smoke",
                    "webURL": self.origin,
                    "state": state,
                    "windowVisible": self.window?.isVisible ?? false,
                    "contentWidth": Int(size.width.rounded()),
                    "contentHeight": Int(size.height.rounded()),
                    "probe": probe,
                ]
                print(fkJSONLine(report))
                exit(state == "ready" ? 0 : 1)
            }
            smokeWork = work
            DispatchQueue.main.asyncAfter(deadline: .now() + delay, execute: work)
        }
    }
}

@MainActor
func fkRunWebGUI(options: FKRuntimeOptions) -> Int32 {
    guard let raw = options.webURL, let origin = fkWebOrigin(raw) else {
        FileHandle.standardError.write(Data("factkeep-web: --web needs a valid http(s) URL\n".utf8))
        return 2
    }
    let app = NSApplication.shared
    app.setActivationPolicy(.regular)
    let delegate = FKWebAppDelegate(options: options, origin: origin)
    app.delegate = delegate
    app.run()
    return 0
}

// MARK: - --web --snapshot DIR (WKWebView takeSnapshot, light + dark)

@MainActor
private func fkWebSnapshotImage(_ webView: WKWebView, timeout: TimeInterval = 12) -> NSImage? {
    var image: NSImage?
    var done = false
    let config = WKSnapshotConfiguration()
    config.rect = webView.bounds
    config.afterScreenUpdates = true
    webView.takeSnapshot(with: config) { img, _ in
        image = img
        done = true
    }
    _ = fkWebPump(until: { done }, timeout: timeout)
    return image
}

private func fkWebPNGData(_ image: NSImage) -> Data? {
    guard let tiff = image.tiffRepresentation, let rep = NSBitmapImageRep(data: tiff) else { return nil }
    return rep.representation(using: .png, properties: [:])
}

/// One web snapshot run: native sign-in (when a key is available), then the pages below.
/// Scenarios: web-signin (no key, fresh non-persistent store → the server's sign-in page),
/// web-today (Location from sign-in, usually /today), web-page (/pages/notes/chioggia —
/// opens with the Tiptap editor for a manage key), web-search (/pages?find=chioggia). With a
/// bad key the native error view is captured instead (web-error-*).
@MainActor
func fkRunWebSnapshots(options: FKRuntimeOptions) -> Int32 {
    guard let raw = options.webURL, let origin = fkWebOrigin(raw) else {
        print(fkJSONLine(["ok": false, "mode": "web-snapshot", "error": "--web needs a valid http(s) URL"]))
        return 2
    }
    let directory = URL(fileURLWithPath: options.snapshotDir, isDirectory: true)
    do { try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true) } catch {
        print(fkJSONLine(["ok": false, "mode": "web-snapshot", "error": "cannot create \(options.snapshotDir): \(error.localizedDescription)"]))
        return 1
    }
    let app = NSApplication.shared
    app.setActivationPolicy(.prohibited)
    let size = NSSize(width: 390, height: 844)

    var files: [String] = []
    var inkCounts: [String: Int] = [:]
    var report: [String: Any] = ["mode": "web-snapshot", "origin": origin]
    let loaded = fkLoadWebKey(options, origin: origin)
    var signIn: [String: Any] = [:]
    var signedIn = false
    var location = "/today"
    var authFailed: String? = nil

    if let keyError = loaded.error {
        authFailed = keyError
    } else if let key = loaded.key {
        let outcome = fkWebSignIn(origin: origin, key: key.key)
        switch outcome {
        case .ok(let cookie, let loc):
            signedIn = true
            location = loc
            let store = WKWebsiteDataStore.default().httpCookieStore
            var cookieSet = false
            store.setCookie(cookie) {
                DispatchQueue.main.async { cookieSet = true }
            }
            _ = fkWebPump(until: { cookieSet }, timeout: 8)
            signIn = [
                "ok": true,
                "cookieName": cookie.name,
                "cookiePath": cookie.path,
                "cookieHttpOnly": cookie.isHTTPOnly,
                "cookieSecure": cookie.isSecure,
                "cookieExpires": cookie.expiresDate != nil,
                "location": loc,
                "method": "URLSession POST {origin}/sign-in, no redirect following, Set-Cookie → WKHTTPCookieStore",
            ]
            if options.remember && !key.fromKeychain {
                do { try FKKeychain.save(address: origin, key: key.key) } catch {
                    FileHandle.standardError.write(Data("factkeep-web: the saved sign-in was not kept in the Keychain: \(error.localizedDescription)\n".utf8))
                }
            }
        case .failed(let message, let isAuth):
            authFailed = message
            if isAuth && key.fromKeychain { FKKeychain.clear() }
            signIn = ["ok": false, "error": message, "authFailure": isAuth]
        }
    } else {
        signIn = ["ok": false, "note": "no key file / saved sign-in — rendering the server sign-in page"]
    }
    report["signIn"] = signIn

    struct WebScenario {
        let name: String
        let path: String
        let needsSignIn: Bool
    }
    let scenarios: [WebScenario] = [
        WebScenario(name: "web-signin", path: "/", needsSignIn: false),
        WebScenario(name: "web-today", path: location, needsSignIn: true),
        WebScenario(name: "web-page", path: "/pages/notes/chioggia", needsSignIn: true),
        WebScenario(name: "web-search", path: "/pages?find=chioggia", needsSignIn: true),
    ]

    // Bad key / key error: capture the native error view (pure SwiftUI) instead.
    if !signedIn && authFailed != nil {
        for scheme in [FKAppearance.light, FKAppearance.dark] {
            let palette = FKP(dark: scheme == .dark)
            let view = FKWebErrorView(p: palette, message: authFailed ?? "", origin: origin, onRetry: {}, onOpenSignIn: {})
            if let bitmap = fkGalleryBitmap(view, scheme: scheme, size: size), let png = bitmap.representation(using: .png, properties: [:]) {
                let id = "web-error-\(scheme.rawValue)"
                inkCounts[id] = fkContentInkCount(bitmap)
                let file = directory.appendingPathComponent("\(id).png")
                try? png.write(to: file)
                files.append(file.path)
            }
        }
        report["ok"] = !files.isEmpty
        report["count"] = files.count
        report["files"] = files
        report["ink"] = inkCounts
        report["errorView"] = true
        print(fkJSONLine(report))
        return files.isEmpty ? 1 : 0
    }

    var scenarioReports: [[String: Any]] = []
    // Scenario-outer, so light and dark of Today are captured back-to-back before the Page is
    // opened (the web app marks the news "seen" when a page is read); both schemes still
    // render from the same signed-in state. No key: only the server's sign-in page is shown
    // (the signed-in scenarios would all just redirect to it), so web-signin is captured alone.
    for scenario in scenarios where !(scenario.needsSignIn && !signedIn) {
        for scheme in [FKAppearance.light, FKAppearance.dark] {
            let dataStore: WKWebsiteDataStore = scenario.needsSignIn ? .default() : .nonPersistent()
            let key: FKWebKey? = (scenario.needsSignIn && signedIn) ? FKWebKey(key: "", fromKeychain: true) : nil
            // Sign-in is done above; the controller only loads (autoSignIn false, no key).
            _ = key
            let window = NSWindow(contentRect: NSRect(origin: .zero, size: size), styleMask: [.borderless], backing: .buffered, defer: false)
            window.isReleasedWhenClosed = false
            window.appearance = scheme.nsAppearance
            window.backgroundColor = NSColor(FKP(dark: scheme == .dark).bg)
            let host = FKWebHost(origin: origin, key: nil, remember: false, appearance: scheme, dataStore: dataStore, autoSignIn: false)
            window.contentView = host.container
            window.setFrameOrigin(NSPoint(x: -20000, y: -20000))
            window.orderFrontRegardless()
            host.controller.webView.frame = NSRect(origin: .zero, size: size)
            host.controller.webView.underPageBackgroundColor = NSColor(FKP(dark: scheme == .dark).bg)
            // Navigate directly (the sign-in page or a signed-in URL with the cookie store).
            if let url = URL(string: origin + scenario.path) {
                host.controller.webView.load(URLRequest(url: url))
            }
            let ready = fkWebWaitReady(host, timeout: 15)
            // Let the SPA paint and settle (fonts/Tiptap/layout) before the snapshot.
            RunLoop.main.run(until: Date().addingTimeInterval(scenario.name == "web-signin" ? 0.6 : 1.2))
            let probe = fkWebProbe(host.controller.webView)
            let image = fkWebSnapshotImage(host.controller.webView)
            var extra: [String: Any] = ["scenario": scenario.name, "scheme": scheme.rawValue, "ready": ready, "path": scenario.path, "probe": probe]
            if let image, let png = fkWebPNGData(image) {
                let id = "\(scenario.name)-\(scheme.rawValue)"
                let file = directory.appendingPathComponent("\(id).png")
                try? png.write(to: file)
                files.append(file.path)
                inkCounts[id] = png.count
                extra["pixelWidth"] = Int(image.size.width.rounded())
                extra["pixelHeight"] = Int(image.size.height.rounded())
            } else {
                extra["snapshot"] = "failed"
            }
            scenarioReports.append(extra)
            window.orderOut(nil)
            window.contentView = nil
        }
    }
    report["ok"] = signedIn || loaded.key == nil
    report["signedIn"] = signedIn
    report["location"] = location
    report["scenarios"] = scenarioReports
    report["count"] = files.count
    report["files"] = files
    report["ink"] = inkCounts
    report["note"] = (loaded.key == nil)
        ? "No key file and no saved sign-in for this origin: only the server's sign-in page (web-signin) was captured; the shell shows that page in the WebView so a key can be pasted there."
        : "web-signin uses a non-persistent data store and no key (the server's sign-in form); the other scenarios use the default cookie store with the native sign-in cookie."
    print(fkJSONLine(report))
    return (report["ok"] as? Bool) == true ? 0 : 1
}
