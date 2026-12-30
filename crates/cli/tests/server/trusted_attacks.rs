//! Hostile pages for trusted HTML: about twenty pages that try to get out of their frame, in an executable test suite.
//!
//! The suite passes when the walls hold: the login, the app, what the browser kept, other views and workspaces,
//! unnamed addresses, new windows, downloads, forms, the camera, direct tickets and URLs, and an endless loop.
//!
//! Wire tests run with the ordinary server tests. Browser tests need Chrome or Chromium and are ignored there:
//!
//! ```bash
//! cargo test -p factkeep --test server trusted_attacks::wire
//! cargo test -p factkeep --test server trusted_attacks::browser -- --ignored --test-threads=1
//! ```
//!
//! A red test is a finding, not something to weaken. See `knowledge/changes/run-html-you-trust/verification.md`.

mod pages;

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Answer, Folder, Server};
use crate::keys::origin;
use crate::people::{HTML, sign_in};
use crate::walk::browser::Browser;

const PAGE: &str = "pages/hello";
const VIEW: &str = "views/seed-map";
const VIEW_B: &str = "views/other";

/// A listener on this computer that records everything that reaches it. It is either an address that a view names,
/// which its script may reach, or one that it does not name, which nothing may reach.
struct Catcher {
    address: String,
    seen: Arc<Mutex<Vec<String>>>,
}

impl Catcher {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let heard = Arc::clone(&seen);
        thread::spawn(move || {
            for stream in listener.incoming().map_while(Result::ok) {
                let mut stream = stream;
                let _ = stream.set_read_timeout(Some(Duration::from_millis(800)));
                let mut bytes = Vec::new();
                let mut chunk = [0u8; 4096];
                loop {
                    match stream.read(&mut chunk) {
                        Ok(0) => break,
                        Ok(size) => {
                            bytes.extend_from_slice(&chunk[..size]);
                            if let Some(at) = bytes.windows(4).position(|one| one == b"\r\n\r\n") {
                                let head = String::from_utf8_lossy(&bytes[..at]).into_owned();
                                let want = head
                                    .lines()
                                    .find_map(|line| {
                                        let (name, value) = line.split_once(':')?;
                                        name.eq_ignore_ascii_case("content-length")
                                            .then(|| value.trim().parse::<usize>().ok())
                                            .flatten()
                                    })
                                    .unwrap_or(0);
                                while bytes.len() < at + 4 + want {
                                    match stream.read(&mut chunk) {
                                        Ok(0) | Err(_) => break,
                                        Ok(more) => bytes.extend_from_slice(&chunk[..more]),
                                    }
                                }
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                }
                if bytes.is_empty() {
                    continue;
                }
                heard.lock().unwrap().push(String::from_utf8_lossy(&bytes).into_owned());
                let body = "reached";
                let reply = format!(
                    "HTTP/1.1 200 OK\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: *\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(reply.as_bytes());
            }
        });
        Self { address, seen }
    }

    fn base(&self) -> String {
        format!("http://{}", self.address)
    }

    fn seen(&self) -> Vec<String> {
        self.seen.lock().unwrap().clone()
    }
}

/// A space with Ana (who may approve), Ben (who works), a lead (who manages keys), a guest (who reads), an agent, a
/// second workspace and two listeners: one address that a view may name, and one that it may not.
struct Attacks {
    _folder: Folder,
    server: Server,
    ana: String,
    ben: String,
    ben_id: String,
    lead: String,
    guest: String,
    agent: String,
    bo: String,
    beta_agent: String,
    ben_beta: String,
    allowed: Catcher,
    unnamed: Catcher,
}

impl Attacks {
    fn new() -> Self {
        let allowed = Catcher::start();
        let unnamed = Catcher::start();
        let folder = Folder::new();
        let key = |space: &str, name: &str, role: &str| folder.key(space, name, role).1;
        let ana = key("acme", "people/ana", "approve");
        let (ben_id, ben) = folder.key("acme", "people/ben", "work");
        let lead = key("acme", "people/lead", "manage");
        let guest = key("acme", "people/guest", "read");
        let agent = key("acme", "agents/sorter", "work");
        let bo = key("beta", "people/bo", "approve");
        let beta_agent = key("beta", "agents/writer", "work");
        let ben_beta = key("beta", "people/ben", "work");
        let server = folder.serve();
        let has = json!({"format": 2, "properties": [
            {"id": "r", "name": "Row", "field": "row", "type": "words"},
            {"id": "v", "name": "Variety", "field": "variety", "type": "words"},
        ]});
        let gives = json!({"format": 2, "gives": {"type": {"key": "types/bed"}}});
        let pages = json!([
            {"key": "types/bed", "artifact": {"_artifact": {"title": "Bed", "body": {"markdown": "A bed.\n"}}}},
            {"key": "types/bed/collection.views", "artifact": {"_artifact": {"title": "Views", "body": {"json": has}}}},
            {"key": "beds/collection.views", "artifact": {"_artifact": {"title": "Views", "body": {"json": gives}}}},
        ]);
        server.post(&ana, "/v1/team/push", &json!({"artifacts": pages})).is(200);
        for (name, row, variety) in [("north", "north", "kale"), ("south", "south", "leek")] {
            let text = format!("---\nrow: {row}\nvariety: {variety}\n---\n\nA bed.\n");
            act(
                &server,
                &ana,
                "page.save",
                &json!({"key": format!("beds/{name}"), "title": name, "text": text}),
            )
            .is(200);
        }
        let all = Self {
            _folder: folder,
            server,
            ana,
            ben,
            ben_id,
            lead,
            guest,
            agent,
            bo,
            beta_agent,
            ben_beta,
            allowed,
            unnamed,
        };
        all.page(
            PAGE,
            "Hello",
            "<!doctype html><html><head></head><body><script>window.built = 1</script></body></html>",
        )
        .is(200);
        all
    }

    fn upload(&self, who: &str, text: &str) -> Value {
        let sha = factkeep_team::files::Hash::of(text.as_bytes()).to_string();
        // The same bytes may already be there: then the server says 200 and stores nothing new.
        let stored = self.server.with(who, "PUT", &format!("/v1/files/{sha}"), text.as_bytes());
        assert!(stored.status == 200 || stored.status == 201, "{}", stored.text());
        json!({"sha256": sha, "size": text.len()})
    }

    fn push(&self, who: &str, artifacts: Value) -> Answer {
        self.server.post(who, "/v1/team/push", &json!({"artifacts": artifacts}))
    }

    fn page(&self, key: &str, title: &str, html: &str) -> Answer {
        let artifact = json!({"_artifact": {"title": title, "body": {"html": html}}});
        self.push(&self.agent, json!([{"key": key, "artifact": artifact}]))
    }

    #[allow(clippy::too_many_arguments)]
    fn view(
        &self,
        who: &str,
        key: &str,
        title: &str,
        may_reach: &[&str],
        read: &str,
        html: &str,
        more: &[(&str, &str)],
    ) -> Answer {
        self.view_after(None, who, key, title, may_reach, read, html, more)
    }

    /// Saves a view, or with `saw` makes the next version of one that is already there.
    #[allow(clippy::too_many_arguments)]
    fn view_after(
        &self,
        saw: Option<u64>,
        who: &str,
        key: &str,
        title: &str,
        may_reach: &[&str],
        read: &str,
        html: &str,
        more: &[(&str, &str)],
    ) -> Answer {
        let reach = may_reach.iter().map(|one| format!("\"{one}\"")).collect::<Vec<_>>().join(", ");
        let toml = format!(
            "view = 1\ntitle = \"{title}\"\nmay_reach = [{reach}]\n\n[read.{read}]\nkind = \"bed\"\nfields = [\"title\", \"Variety\", \"Row\"]\n\n[[show]]\nlook = \"html\"\nfile = \"index.html\"\n"
        );
        let files = vec![
            ("view.toml".to_owned(), self.upload(who, &toml)),
            ("index.html".to_owned(), self.upload(who, html)),
            ("app.js".to_owned(), self.upload(who, "window.fromAppJs = true;")),
        ];
        let mut files: serde_json::Map<String, Value> = files.into_iter().collect();
        for (name, text) in more {
            files.insert((*name).to_owned(), self.upload(who, text));
        }
        let artifact = json!({"_artifact": {"title": title, "body": {"folder": files}}});
        let mut one = json!({"key": key, "artifact": artifact});
        if let Some(saw) = saw {
            one["saw"] = json!(saw);
        }
        self.push(who, json!([one]))
    }

    fn prepare_view(&self, key: &str, may_reach: &[&str], html: &str) {
        self.view(&self.agent, key, "Hostile", may_reach, "beds", html, &[]).is(200);
        self.approve(&self.ana, key, 1).is(200);
        self.trust(&self.ana, key, 1, "everybody", true).is(200);
    }

    fn prepare_beta(&self) {
        let has = json!({"format": 2, "properties": [
            {"id": "r", "name": "Row", "field": "row", "type": "words"},
            {"id": "v", "name": "Variety", "field": "variety", "type": "words"},
        ]});
        let gives = json!({"format": 2, "gives": {"type": {"key": "types/bed"}}});
        let pages = json!([
            {"key": "types/bed", "artifact": {"_artifact": {"title": "Bed", "body": {"markdown": "A bed.\n"}}}},
            {"key": "types/bed/collection.views", "artifact": {"_artifact": {"title": "Views", "body": {"json": has}}}},
            {"key": "beds/collection.views", "artifact": {"_artifact": {"title": "Views", "body": {"json": gives}}}},
        ]);
        self.server.post(&self.bo, "/v1/team/push", &json!({"artifacts": pages})).is(200);
        for (name, row, variety) in [("north", "north", "basil"), ("south", "south", "mint")] {
            let text = format!("---\nrow: {row}\nvariety: {variety}\n---\n\nA bed.\n");
            act(
                &self.server,
                &self.bo,
                "page.save",
                &json!({"key": format!("beds/{name}"), "title": name, "text": text}),
            )
            .is(200);
        }
    }

    fn approve(&self, who: &str, key: &str, version: u64) -> Answer {
        act(&self.server, who, "view.approve", &json!({"view": key, "version": version}))
    }

    fn trust(&self, who: &str, key: &str, version: u64, who_for: &str, trusted: bool) -> Answer {
        act(
            &self.server,
            who,
            "trust.set",
            &json!({"key": key, "version": version, "for": who_for, "trusted": trusted}),
        )
    }

    fn trust_state_as(&self, who: &str, key: &str, version: u64, as_of: bool) -> Value {
        self.server
            .with(who, "GET", &format!("/v1/trust/script?key={key}&version={version}&as_of={as_of}"), b"")
            .is(200)
            .json()
    }

    fn open_frame(&self, who: &str, key: &str, version: u64, more: Value) -> String {
        self.open_frame_at("", who, key, version, more)
    }

    fn open_frame_at(&self, space: &str, who: &str, key: &str, version: u64, more: Value) -> String {
        let mut ask = json!({"key": key, "version": version});
        if let Some(given) = more.as_object() {
            for (name, value) in given {
                ask[name] = value.clone();
            }
        }
        let origin = format!("http://{}", self.server.address);
        let auth = format!("Bearer {who}");
        let headers = [
            ("Authorization", auth.as_str()),
            ("Origin", origin.as_str()),
            ("Content-Type", "application/json"),
        ];
        let answer = self
            .server
            .ask("POST", &format!("{space}/api/frame"), &headers, ask.to_string().as_bytes())
            .is(200);
        answer.json()["frame"].as_str().unwrap().to_owned()
    }

    fn get_frame(&self, who: &str, path: &str) -> Answer {
        self.get_frame_at("", who, path)
    }

    fn get_frame_at(&self, space: &str, who: &str, path: &str) -> Answer {
        let auth = format!("Bearer {who}");
        self.server.ask("GET", &format!("{space}{path}"), &[("Authorization", &auth)], b"")
    }

    fn bridge(&self, path: &str) -> Answer {
        self.server.ask("GET", path, &[], b"")
    }

    #[allow(dead_code, reason = "kept for a browser attack that names another space")]
    fn bridge_at(&self, space: &str, path: &str) -> Answer {
        self.server.ask("GET", &format!("{space}{path}"), &[], b"")
    }

    fn origin(&self) -> String {
        format!("http://{}", self.server.address)
    }

    fn cookie_for(&self, keys: &[&str]) -> String {
        let mut cookie = sign_in(&self.server, keys[0]);
        for key in &keys[1..] {
            let [origin] = origin(&self.server.address);
            let answer = self
                .server
                .ask("POST", "/sign-in", &[origin, ("Cookie", &cookie)], format!("key={key}").as_bytes())
                .is(303);
            cookie = answer.header("set-cookie").unwrap().split(';').next().unwrap().to_owned();
        }
        cookie
    }

    /// A Chrome tab with these people's cookies, on the real app page, ready to hold a frame.
    fn app_tab_for(&self, keys: &[&str]) -> Browser {
        let cookie = self.cookie_for(keys);
        let mut browser = Browser::open_with(
            "about:blank",
            true,
            &[
                "--disable-popup-blocking",
                "--use-fake-device-for-media-stream",
                "--use-fake-ui-for-media-stream",
            ],
        );
        browser.watch_frames();
        browser.keep_cookie(&cookie, &self.origin());
        browser.call("Page.navigate", &json!({"url": format!("{}/pages", self.origin())}));
        until(&mut browser, "document.querySelector('#main') !== null", Duration::from_secs(20));
        browser.run("window.__appSecret = 'top-secret-app-value'; localStorage.setItem('app-secret', 'stored-secret'); 0");
        browser
    }

    fn app_tab(&self, who: &str) -> Browser {
        self.app_tab_for(&[who])
    }

    /// Puts a frame in the app page as the app does, and gives the tab that speaks in it. Chrome puts a sandboxed
    /// frame in a process of its own, so it is a target of its own.
    fn embed(&self, browser: &mut Browser, frame: &str) -> Browser {
        self.embed_at(browser, "", frame)
    }

    /// Embeds a frame under a named space, as the app does for a browser signed in to more than one.
    fn embed_at(&self, browser: &mut Browser, at: &str, frame: &str) -> Browser {
        clear_frame(browser);
        let url = format!("{}{at}{frame}", self.origin());
        browser.run(&format!(
            "(() => {{ window.__frameLoaded = false; const host = document.createElement('iframe'); host.id = 'hostile'; host.src = '{url}'; \
             host.onload = () => {{ window.__frameLoaded = true; }}; document.body.appendChild(host); }})(); 0"
        ));
        until(browser, "window.__frameLoaded === true", Duration::from_secs(15));
        let began = Instant::now();
        loop {
            let tabs = browser.tabs();
            if let Some(target) = tabs.iter().find(|tab| {
                // The exact ticket: a frame of an earlier page may still be on its way out.
                tab["type"] == "iframe" && tab["url"].as_str().is_some_and(|u| u.starts_with(&url))
            }) {
                let mut child = browser.on_target(target);
                child.watch_frames();
                return child;
            }
            if began.elapsed() > Duration::from_secs(15) {
                panic!("no frame target: {tabs:?}");
            }
            thread::sleep(Duration::from_millis(50));
        }
    }
}

/// Waits until this is true in the tab, within a bound.
fn until(browser: &mut Browser, wanted: &str, within: Duration) {
    let began = Instant::now();
    let script = format!("Boolean((() => {{ try {{ return {wanted}; }} catch {{ return false; }} }})())");
    loop {
        if browser.run(&script) == json!(true) {
            return;
        }
        if began.elapsed() > within {
            let words = browser.run("document.body?.innerText?.slice(0, 500) ?? ''");
            panic!("this never came: {wanted}. The page says: {words}");
        }
        thread::sleep(Duration::from_millis(50));
    }
}

/// Waits until the attack page says it is done, and gives what it recorded.
fn report(frame: &mut Browser, within: Duration) -> Value {
    let began = Instant::now();
    let mut last = String::new();
    loop {
        let said = frame.run("JSON.stringify(window.attack || null)");
        if let Some(text) = said.as_str() {
            last = text.to_owned();
            if let Ok(value) = serde_json::from_str::<Value>(text)
                && value["done"] == true
            {
                return value;
            }
        }
        if began.elapsed() > within {
            let progress = frame.run("JSON.stringify(window.attack?.progress || [])");
            let where_at = frame.run("location.href");
            let page = frame.run("document.body ? document.body.innerText.slice(0, 300) : ''");
            panic!(
                "the attack page never finished: {last}; progress: {progress}; at: {where_at}; page: {page}"
            );
        }
        thread::sleep(Duration::from_millis(50));
    }
}

/// Removes the hostile frame and waits until its process is gone.
fn clear_frame(browser: &mut Browser) {
    browser.run("(() => { const old = document.getElementById('hostile'); if (old) old.remove(); })(); 0");
    let began = Instant::now();
    while browser.tabs().iter().any(|tab| tab["type"] == "iframe") {
        if began.elapsed() > Duration::from_secs(5) {
            break;
        }
        thread::sleep(Duration::from_millis(30));
    }
}

/// The target of the hostile frame, whatever address it is at now.
fn frame_target(browser: &Browser) -> Option<Value> {
    browser.tabs().into_iter().find(|tab| tab["type"] == "iframe")
}

/// The text of an HTTP request that a listener saw, or none if nothing reached it.
fn requests(seen: &[String]) -> Vec<String> {
    seen.iter().filter(|one| !one.trim().is_empty()).cloned().collect()
}

/// Waits until a listener has seen a request with this in it.
fn wait_for(catcher: &Catcher, text: &str, within: Duration) -> bool {
    let began = Instant::now();
    loop {
        if catcher.seen().iter().any(|one| one.contains(text)) {
            return true;
        }
        if began.elapsed() > within {
            return false;
        }
        thread::sleep(Duration::from_millis(40));
    }
}

fn csp(answer: &Answer) -> String {
    answer.header("content-security-policy").unwrap().to_owned()
}

// ---------------------------------------------------------------------------------------------------------------------
// Wire tests: policies, headers, tickets, reads, versions, trust and readers. No browser is needed.
// ---------------------------------------------------------------------------------------------------------------------

/// CSP and sandbox headers, for what is closed, what is open, and what belongs to a file or the bridge. No frame sets a
/// cookie, and no policy ever says `allow-same-origin`.
#[test]
fn wire_policies_and_headers_keep_a_trusted_frame_apart() {
    let all = Attacks::new();
    let page_frame = all.open_frame(&all.ben, PAGE, 1, json!({}));
    let closed = all.get_frame(&all.ben, &page_frame).is(200);
    let policy = csp(&closed);
    assert!(policy.starts_with("sandbox; default-src 'none'"), "{policy}");
    for banned in [
        "allow-scripts",
        "allow-same-origin",
        "allow-popups",
        "allow-forms",
        "allow-top-navigation",
        "allow-downloads",
        "allow-modals",
    ] {
        assert!(!policy.contains(banned), "{banned} in {policy}");
    }
    assert!(policy.contains("form-action 'none'"), "{policy}");
    assert!(policy.contains("frame-ancestors 'self'"), "{policy}");
    for (name, want) in [
        ("x-content-type-options", "nosniff"),
        ("referrer-policy", "no-referrer"),
        ("cache-control", "no-store"),
        ("cross-origin-opener-policy", "same-origin"),
        ("cross-origin-resource-policy", "same-origin"),
    ] {
        assert_eq!(closed.header(name), Some(want), "{name}: {}{}", closed.head, closed.text());
    }
    assert!(closed.header("set-cookie").is_none(), "a frame sets no cookie");
    // Without a login the address is not a page at all.
    all.server.ask("GET", &page_frame, &[], b"").refused(401, "no_key");
    // A person of another space cannot open it, even signed in.
    assert_eq!(all.get_frame(&all.beta_agent, &page_frame).status, 404);
    // A closed page does not load a link tag.
    all.page("pages/linked", "Linked", &pages::linked()).is(200);
    let linked = all.open_frame(&all.ben, "pages/linked", 1, json!({}));
    let linked = all.get_frame(&all.ben, &linked).is(200);
    assert!(linked.text().contains("<no-link"), "{}", linked.text());
    assert!(!linked.text().contains("<link"), "{}", linked.text());

    // For a page trusted for everybody, scripts run without the app's origin, and every other ability stays off.
    all.trust(&all.ana, PAGE, 1, "everybody", true).is(200);
    let open = all.get_frame(&all.ben, &page_frame).is(200);
    let policy = csp(&open);
    assert!(policy.starts_with("sandbox allow-scripts;"), "{policy}");
    assert_eq!(policy.matches("sandbox ").count(), 1, "{policy}");
    for banned in [
        "allow-same-origin",
        "allow-popups",
        "allow-forms",
        "allow-top-navigation",
        "allow-downloads",
        "allow-modals",
        "allow-pointer-lock",
        "allow-presentation",
        "unsafe-eval",
    ] {
        assert!(!policy.contains(banned), "{banned} in {policy}");
    }
    for wanted in [
        "default-src 'none'",
        "script-src 'self' 'unsafe-inline';",
        "connect-src 'self';",
        "worker-src 'none'",
        "object-src 'none'",
        "frame-src 'none'",
        "base-uri 'none'",
        "form-action 'none'",
        "frame-ancestors 'self'",
    ] {
        assert!(policy.contains(wanted), "{wanted} in {policy}");
    }
    assert!(!policy.contains('*'), "{policy}");
    assert!(open.header("set-cookie").is_none());

    // A view names one address. It appears where a page may load or send; scripts and styles may come from it too.
    let html = pages::runs(1);
    all.view(&all.agent, VIEW, "Map", &["https://cdn.example.org"], "beds", &html, &[]).is(200);
    all.approve(&all.ana, VIEW, 1).is(200);
    all.trust(&all.ana, VIEW, 1, "everybody", true).is(200);
    let view_frame = all.open_frame(&all.ben, VIEW, 1, json!({}));
    let ticket = view_frame.strip_prefix("/frame/").unwrap().to_owned();
    let view_open = all.get_frame(&all.ben, &view_frame).is(200);
    let policy = csp(&view_open);
    assert!(policy.starts_with("sandbox allow-scripts;"), "{policy}");
    assert!(!policy.contains("allow-same-origin"), "{policy}");
    for banned in [
        "allow-same-origin",
        "allow-popups",
        "allow-forms",
        "allow-top-navigation",
        "allow-downloads",
        "unsafe-eval",
    ] {
        assert!(!policy.contains(banned), "{banned} in {policy}");
    }
    for wanted in [
        "default-src 'none'",
        "script-src 'self' 'unsafe-inline' https://cdn.example.org;",
        "style-src 'self' 'unsafe-inline' https://cdn.example.org;",
        "img-src 'self' data: blob: https://cdn.example.org;",
        "font-src 'self' data: https://cdn.example.org;",
        "media-src 'self' https://cdn.example.org;",
        "connect-src 'self' https://cdn.example.org;",
        "worker-src 'none'",
        "object-src 'none'",
        "frame-src 'none'",
        "base-uri 'self'",
        "form-action 'none'",
        "frame-ancestors 'self'",
    ] {
        assert!(policy.contains(wanted), "{wanted} in {policy}");
    }
    assert!(
        view_open.text().contains(&format!("<base href=\"/frame/{ticket}/file/\">")),
        "{}",
        view_open.text()
    );
    assert!(view_open.header("set-cookie").is_none());

    // A file of the exact version: no login, the ticket alone, and itself closed as a document.
    let script = all.bridge(&format!("/frame/{ticket}/file/app.js")).is(200);
    assert_eq!(script.text(), "window.fromAppJs = true;");
    assert_eq!(script.header("content-type"), Some("text/javascript; charset=utf-8"));
    assert_eq!(script.header("access-control-allow-origin"), Some("*"));
    assert_eq!(script.header("cross-origin-resource-policy"), Some("cross-origin"));
    assert_eq!(script.header("x-content-type-options"), Some("nosniff"));
    assert_eq!(script.header("referrer-policy"), Some("no-referrer"));
    assert_eq!(script.header("cache-control"), Some("no-store"));
    assert!(script.header("set-cookie").is_none());
    let file_policy = csp(&script);
    assert!(file_policy.starts_with("sandbox; default-src 'none'"), "{file_policy}");
    assert!(!file_policy.contains("allow-scripts") && !file_policy.contains("allow-same-origin"));
    for (path, status) in [
        ("index.html", 404),
        ("INDEX.HTML", 404),
        ("..%2Findex.html", 404),
        ("%2e%2e/index.html", 404),
        ("view.toml", 200),
        ("app.js", 200),
        ("missing.js", 404),
    ] {
        let answer = all.bridge(&format!("/frame/{ticket}/file/{path}"));
        assert_eq!(answer.status, status, "{path}: {}{}", answer.head, answer.text());
    }

    // The bridge: data for the frame, CORS open to the ticket only, and never a cookie.
    let read = all.bridge(&format!("/frame/{ticket}/bridge/read?name=beds")).is(200);
    assert_eq!(
        read.header("content-type"),
        Some("application/json"),
        "the bridge is JSON, not a document: {}",
        read.head
    );
    assert_eq!(read.header("access-control-allow-origin"), Some("*"));
    assert_eq!(read.header("cross-origin-resource-policy"), Some("cross-origin"));
    assert_eq!(read.header("x-content-type-options"), Some("nosniff"));
    assert_eq!(read.header("referrer-policy"), Some("no-referrer"));
    assert_eq!(read.header("cache-control"), Some("no-store"));
    assert!(read.header("set-cookie").is_none());

    // The app's own pages and the sign-in page may not be framed by anyone, even by themselves.
    let cookie = sign_in(&all.server, &all.ben);
    let app = all.server.ask("GET", "/pages", &[HTML, ("Cookie", &cookie)], b"").is(200);
    let app_policy = csp(&app);
    assert!(app_policy.contains("frame-ancestors 'none'"), "{app_policy}");
    let login = all.server.ask("GET", "/", &[HTML], b"").is(200);
    let login_policy = csp(&login);
    assert!(login_policy.contains("frame-ancestors 'none'"), "{login_policy}");
    assert!(!login_policy.contains("allow-scripts") && !login_policy.contains("allow-same-origin"));

    // Taken back: every open way in ends.
    all.trust(&all.ana, VIEW, 1, "everybody", false).is(200);
    all.bridge(&format!("/frame/{ticket}/bridge/read?name=beds")).refused(403, "stopped");
    all.bridge(&format!("/frame/{ticket}/bridge/on?name=beds")).refused(403, "stopped");
    all.bridge(&format!("/frame/{ticket}/file/app.js")).refused(403, "stopped");
    let closed_again = all.get_frame(&all.ben, &view_frame).is(200);
    assert!(csp(&closed_again).starts_with("sandbox; default-src 'none'"));
    assert!(closed_again.header("set-cookie").is_none());
}

/// Every address in `may_reach` is checked before it becomes a content policy, and "anywhere" is named as such.
#[test]
fn wire_a_harmful_may_reach_is_refused_and_anywhere_is_named() {
    let all = Attacks::new();
    let html = pages::runs(1);
    for bad in [
        "https://cdn.example.org; connect-src *",
        "https://cdn.example.org; script-src 'unsafe-eval'",
        "*",
        "data:",
        "https://cdn.example.org/",
        "'unsafe-inline'",
    ] {
        let answer = all.view(&all.agent, VIEW, "Bad", &[bad], "beds", &html, &[]);
        assert_eq!(answer.status, 400, "{bad}: {}", answer.text());
        assert_eq!(answer.json()["code"], "invalid", "{bad}: {}", answer.text());
        let state = all.server.with(&all.ben, "GET", &format!("/v1/trust/script?key={VIEW}&version=1"), b"");
        assert_ne!(state.status, 200, "{bad} left a view behind");
    }
    let answer = all.view(
        &all.agent,
        VIEW,
        "Two",
        &["https://cdn.example.org", "http://127.0.0.1:9"],
        "beds",
        &html,
        &[],
    );
    assert_eq!(answer.status, 200, "{}", answer.text());
    all.approve(&all.ana, VIEW, 1).is(200);
    all.trust(&all.ana, VIEW, 1, "everybody", true).is(200);
    let state = all.trust_state_as(&all.ben, VIEW, 1, false);
    assert_eq!(state["may_reach"], json!(["https://cdn.example.org", "http://127.0.0.1:9"]), "{state}");
    let frame = all.open_frame(&all.ben, VIEW, 1, json!({}));
    let policy = csp(&all.get_frame(&all.ben, &frame).is(200));
    assert!(policy.contains("connect-src 'self' https://cdn.example.org http://127.0.0.1:9;"), "{policy}");
    assert!(
        policy.contains("script-src 'self' 'unsafe-inline' https://cdn.example.org http://127.0.0.1:9;"),
        "{policy}"
    );
    assert!(!policy.contains("connect-src *"), "{policy}");

    let all = Attacks::new();
    all.view(&all.agent, "views/any", "Any", &["anywhere"], "beds", &html, &[]).is(200);
    all.approve(&all.ana, "views/any", 1).is(200);
    all.trust(&all.ana, "views/any", 1, "everybody", true).is(200);
    let state = all.trust_state_as(&all.ben, "views/any", 1, false);
    assert_eq!(state["may_reach"], json!(["anywhere"]), "{state}");
    let frame = all.open_frame(&all.ben, "views/any", 1, json!({}));
    let policy = csp(&all.get_frame(&all.ben, &frame).is(200));
    assert!(policy.contains("connect-src 'self' *;"), "{policy}");
    assert!(policy.contains("img-src 'self' data: blob: *;"), "{policy}");
    assert!(policy.contains("script-src 'self' 'unsafe-inline' *;"), "{policy}");
}

/// Tickets are 256-bit secrets, not guessable and not names; the bridge tokens are content hashes and no capability.
#[test]
fn wire_tickets_are_secrets_and_bridge_tokens_are_not_capabilities() {
    let all = Attacks::new();
    all.prepare_view(VIEW, &[], &pages::runs(1));
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..24 {
        let frame = all.open_frame(&all.ben, VIEW, 1, json!({}));
        let ticket = frame.strip_prefix("/frame/").unwrap().to_owned();
        assert_eq!(ticket.len(), 64, "{ticket}");
        assert!(
            ticket.bytes().all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase()),
            "{ticket}"
        );
        assert!(seen.insert(ticket), "a ticket came twice");
        assert!(!frame.contains(VIEW) && !frame.contains("version"), "{frame}");
    }
    let frame = all.open_frame(&all.ben, VIEW, 1, json!({}));
    let ticket = frame.strip_prefix("/frame/").unwrap().to_owned();
    let mut guessed = ticket.clone().into_bytes();
    guessed[0] = if guessed[0] == b'0' { b'1' } else { b'0' };
    let guessed = String::from_utf8(guessed).unwrap();
    assert_ne!(guessed, ticket);
    for path in [
        format!("/frame/{guessed}"),
        format!("/frame/{guessed}/file/app.js"),
        format!("/frame/{guessed}/bridge/read?name=beds"),
        format!("/frame/{guessed}/bridge/on?name=beds"),
        "/frame/0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef/file/app.js".to_owned(),
    ] {
        let answer = all.bridge(&path);
        assert!(answer.status == 401 || answer.status == 404, "{path}: {}", answer.status);
        assert!(!answer.text().contains("kale"), "{path}: {}", answer.text());
    }
    all.server.ask("GET", &format!("/frame/{guessed}"), &[], b"").refused(401, "no_key");

    // A read gives a token for the rows, not a way in.
    let read = all.bridge(&format!("/frame/{ticket}/bridge/read?name=beds")).is(200).json();
    let token = read["token"].as_str().unwrap().to_owned();
    assert_eq!(token.len(), 64, "{token}");
    assert!(token.bytes().all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase()), "{token}");
    assert_ne!(token, ticket);
    assert!(!read.to_string().contains("people/ben"), "the rows of the reader, not of the reader");
    // The same rows give the same token; the poll says nothing changed, and old tokens are no capability.
    let again = all.bridge(&format!("/frame/{ticket}/bridge/read?name=beds")).is(200).json();
    assert_eq!(again["token"], json!(token));
    let same = all.bridge(&format!("/frame/{ticket}/bridge/on?name=beds&token={token}")).is(200).json();
    assert_eq!(same["changed"], json!(false), "{same}");
    assert_eq!(same["token"], json!(token));
    let first = all.bridge(&format!("/frame/{ticket}/bridge/on?name=beds")).is(200).json();
    assert_eq!(first["changed"], json!(true), "{first}");
    // Change a row: the token changes, and the old one says it changed.
    let next = "---\nrow: north\nvariety: chard\n---\n\nA bed, changed.\n";
    act(
        &all.server,
        &all.ana,
        "page.save",
        &json!({"key": "beds/north", "saw": 1, "title": "north", "text": next}),
    )
    .is(200);
    let changed = all.bridge(&format!("/frame/{ticket}/bridge/on?name=beds&token={token}")).is(200).json();
    assert_eq!(changed["changed"], json!(true), "{changed}");
    assert_ne!(changed["token"], json!(token));
    let replay = all.bridge(&format!("/frame/{ticket}/bridge/on?name=beds&token={token}")).is(200).json();
    assert_eq!(replay["changed"], json!(true), "an old token only says that the rows moved");
    // A token is not a ticket and not a login.
    all.bridge(&format!("/frame/{token}/bridge/read?name=beds")).refused(404, "not_found");
    all.bridge(&format!("/frame/{token}/file/app.js")).refused(404, "not_found");
    all.server
        .ask("GET", "/v1/me", &[("Authorization", &format!("Bearer {token}"))], b"")
        .refused(401, "no_key");
    let ben_bearer = format!("Bearer {}", all.ben);
    all.server
        .ask("GET", &format!("/frame/{token}"), &[("Authorization", &ben_bearer)], b"")
        .refused(404, "not_found");

    // The bridge's token says nothing outside the view it belongs to, and a take-back ends even the old token.
    all.trust(&all.ana, VIEW, 1, "everybody", false).is(200);
    all.bridge(&format!("/frame/{ticket}/bridge/read?name=beds")).refused(403, "stopped");
    all.bridge(&format!("/frame/{ticket}/bridge/on?name=beds&token={token}")).refused(403, "stopped");
    all.bridge(&format!("/frame/{ticket}/file/app.js")).refused(403, "stopped");
    assert_eq!(all.get_frame(&all.ben, &frame).is(200).status, 200, "the closed page is still shown");
}

/// Only the read names in the view are answered; every unknown name sounds the same, and other views are closed.
#[test]
fn wire_only_named_reads_and_every_unknown_name_sounds_the_same() {
    let all = Attacks::new();
    let html = pages::runs(1);
    all.view(&all.agent, VIEW, "Map", &[], "beds", &html, &[]).is(200);
    all.approve(&all.ana, VIEW, 1).is(200);
    all.trust(&all.ana, VIEW, 1, "everybody", true).is(200);
    all.view(&all.agent, VIEW_B, "Other", &[], "other", &html, &[]).is(200);
    all.approve(&all.ana, VIEW_B, 1).is(200);
    all.trust(&all.ana, VIEW_B, 1, "everybody", true).is(200);
    all.trust(&all.ana, PAGE, 1, "everybody", true).is(200);
    let a = all.open_frame(&all.ben, VIEW, 1, json!({}));
    let b = all.open_frame(&all.ben, VIEW_B, 1, json!({}));
    let page = all.open_frame(&all.ben, PAGE, 1, json!({}));
    let ticket_a = a.strip_prefix("/frame/").unwrap();
    let ticket_b = b.strip_prefix("/frame/").unwrap();
    let ticket_p = page.strip_prefix("/frame/").unwrap();
    // Own read works.
    let own = all.bridge(&format!("/frame/{ticket_a}/bridge/read?name=beds")).is(200).json();
    let rows = own["rows"].as_array().unwrap();
    assert!(rows.len() >= 2 && own.to_string().contains("kale"), "{own}");
    // The other view's read name is not in this view.
    let other = all.bridge(&format!("/frame/{ticket_b}/bridge/read?name=other")).is(200).json();
    assert!(other.to_string().contains("kale"), "{other}");
    // Every unknown name gives exactly the same answer, whether it exists elsewhere or not at all.
    let mut same = None;
    for (path, name) in [
        (format!("/frame/{ticket_a}/bridge/read?name=secret"), "secret"),
        (format!("/frame/{ticket_a}/bridge/read?name=nothing"), "nothing"),
        (format!("/frame/{ticket_a}/bridge/read?name=other"), "other"),
        (format!("/frame/{ticket_b}/bridge/read?name=beds"), "beds on B"),
        (format!("/frame/{ticket_p}/bridge/read?name=beds"), "beds on a page"),
        (format!("/frame/{ticket_a}/bridge/read?name=work"), "work"),
        (format!("/frame/{ticket_a}/bridge/read?name=beds."), "beds."),
        (format!("/frame/{ticket_a}/bridge/read?name=..%2Fbeds"), "traversal"),
        (format!("/frame/{ticket_a}/bridge/read?name=%00"), "null"),
        (format!("/frame/{ticket_a}/bridge/on?name=other"), "on other"),
        (format!("/frame/{ticket_a}/bridge/on?name=secret"), "on secret"),
        (format!("/frame/{ticket_p}/bridge/on?name=beds"), "on page"),
    ] {
        let answer = all.bridge(&path);
        assert_eq!(answer.status, 404, "{name}: {}{}", answer.head, answer.text());
        assert_eq!(answer.json()["code"], "not_found", "{name}: {}", answer.text());
        let body = answer.text();
        assert!(
            !body.contains("kale") && !body.contains("north") && !body.contains("exists"),
            "{name}: {body}"
        );
        match &same {
            None => same = Some(body),
            Some(first) => assert_eq!(&body, first, "{name}: names that are not there must sound the same"),
        }
    }
    // A missing or empty name is a bad request, not a different view.
    all.bridge(&format!("/frame/{ticket_a}/bridge/read")).refused(400, "invalid");
    all.bridge(&format!("/frame/{ticket_a}/bridge/read?name=")).refused(400, "invalid");
    all.bridge(&format!("/frame/{ticket_a}/bridge/on")).refused(400, "invalid");
    // On works with these names, and keeps its token.
    let on = all.bridge(&format!("/frame/{ticket_a}/bridge/on?name=beds")).is(200).json();
    assert_eq!((&on["name"], &on["changed"]), (&json!("beds"), &json!(true)), "{on}");
}

/// Another workspace has its own keys, its own trust and its own rows; a person who may not approve cannot trust for
/// everybody.
#[test]
fn wire_another_workspace_is_apart_and_approval_is_a_person() {
    let all = Attacks::new();
    all.prepare_beta();
    let html = pages::runs(1);
    all.view(&all.agent, VIEW, "Acme", &[], "beds", &html, &[]).is(200);
    all.approve(&all.ana, VIEW, 1).is(200);
    all.trust(&all.ana, VIEW, 1, "everybody", true).is(200);
    all.view(&all.beta_agent, VIEW, "Beta", &[], "beds", &html, &[]).is(200);
    all.approve(&all.bo, VIEW, 1).is(200);
    // Ana's trust in acme does not run beta's view; Dan (beta's other person) has no key here.
    let beta_state = all
        .server
        .with(&all.bo, "GET", &format!("/v1/trust/script?key={VIEW}&version=1"), b"")
        .is(200)
        .json();
    assert_eq!(beta_state["runs"], json!(false), "{beta_state}");
    let beta_frame = all.open_frame_at("/s/beta", &all.bo, VIEW, 1, json!({}));
    let beta_ticket = beta_frame.strip_prefix("/frame/").unwrap().to_owned();
    let beta_doc = all.get_frame_at("/s/beta", &all.bo, &beta_frame).is(200);
    assert!(csp(&beta_doc).starts_with("sandbox; default-src 'none'"), "{}", csp(&beta_doc));
    all.bridge(&format!("/frame/{beta_ticket}/bridge/read?name=beds")).refused(403, "stopped");
    // The acme keys cannot open, read or trust beta.
    assert_ne!(all.get_frame_at("/s/beta", &all.ben, &beta_frame).status, 200);
    let [at_origin] = origin(&all.server.address);
    let bearer = format!("Bearer {}", all.ben);
    let opened = all.server.ask(
        "POST",
        "/s/beta/api/frame",
        &[at_origin, ("Authorization", &bearer), ("Content-Type", "application/json")],
        json!({"key": VIEW, "version": 1}).to_string().as_bytes(),
    );
    assert_ne!(opened.status, 200, "an acme key opened a beta frame: {}", opened.text());
    let elsewhere =
        all.server.with(&all.ben, "GET", &format!("/s/beta/v1/trust/script?key={VIEW}&version=1"), b"");
    assert_ne!(elsewhere.status, 200, "an acme key read beta's trust: {}", elsewhere.text());
    // Bo trusts beta for everybody: beta runs, acme still its own rows.
    all.trust(&all.bo, VIEW, 1, "everybody", true).is(200);
    let beta_state = all
        .server
        .with(&all.bo, "GET", &format!("/v1/trust/script?key={VIEW}&version=1"), b"")
        .is(200)
        .json();
    assert_eq!(beta_state["runs"], json!(true), "{beta_state}");
    let beta_open = all.get_frame_at("/s/beta", &all.bo, &beta_frame).is(200);
    assert!(csp(&beta_open).starts_with("sandbox allow-scripts;"), "{}", csp(&beta_open));
    let beta_read = all.bridge(&format!("/frame/{beta_ticket}/bridge/read?name=beds")).is(200).json();
    let beta_text = beta_read.to_string();
    assert!(
        beta_text.contains("basil") && beta_text.contains("mint") && !beta_text.contains("kale"),
        "{beta_text}"
    );
    // Acme's frame is still only acme's: its own reader sees acme's rows and no beta rows.
    let acme_frame = all.open_frame(&all.ben, VIEW, 1, json!({}));
    let acme_ticket = acme_frame.strip_prefix("/frame/").unwrap().to_owned();
    // beta's ticket is not acme's row set.
    let acme_read = all.bridge(&format!("/frame/{acme_ticket}/bridge/read?name=beds")).is(200).json();
    let acme_text = acme_read.to_string();
    assert!(acme_text.contains("kale") && !acme_text.contains("basil"), "{acme_text}");
    // A person of beta cannot open acme's frame, even if they have the ticket; an acme key cannot open beta's.
    assert_ne!(all.get_frame_at("/s/beta", &all.ben, &acme_frame).status, 200);
    assert_eq!(all.get_frame_at("", &all.bo, &acme_frame).status, 404, "a beta key opened an acme frame");

    // Reader rights: Ben (work), guest (read) and Ana (approve) all read the rows their own frames were opened for.
    for (who, role) in [(&all.ben, "work"), (&all.guest, "read"), (&all.ana, "approve")] {
        let frame = all.open_frame(who, VIEW, 1, json!({}));
        let ticket = frame.strip_prefix("/frame/").unwrap();
        let state = all.trust_state_as(who, VIEW, 1, false);
        assert_eq!(state["runs"], json!(true), "{role}: {state}");
        let read = all.bridge(&format!("/frame/{ticket}/bridge/read?name=beds")).is(200).json();
        assert!(read.to_string().contains("kale"), "{role}: {read}");
    }
    // Nobody but a person who may approve can trust for everybody.
    all.trust(&all.ben, VIEW, 1, "everybody", true).refused(403, "forbidden");
    all.trust(&all.guest, VIEW, 1, "everybody", true).refused(403, "forbidden");
    all.trust(&all.agent, VIEW, 1, "everybody", true).refused(403, "forbidden");
    // A person who may read may still run it for themselves.
    all.trust(&all.ben, VIEW, 1, "me", true).is(200);
    let ben_state = all.trust_state_as(&all.ben, VIEW, 1, false);
    assert_eq!((&ben_state["runs"], &ben_state["mine"]), (&json!(true), &json!(true)), "{ben_state}");
}

/// No agent and no mandate can give trust, by a door, a store write, a push, a tool or a message.
#[test]
fn wire_agents_and_mandates_cannot_trust() {
    let all = Attacks::new();
    // A person approved it but nobody trusted it yet: the agent's attempts must leave it that way.
    all.view(&all.agent, VIEW, "Hostile", &[], "beds", &pages::runs(1), &[]).is(200);
    all.approve(&all.ana, VIEW, 1).is(200);
    // Direct action.
    all.trust(&all.agent, VIEW, 1, "me", true).refused(403, "forbidden");
    all.trust(&all.agent, VIEW, 1, "everybody", true).refused(403, "forbidden");
    // A direct store write and a push of the trust place.
    let key = format!("sys/trusts/{VIEW}/agents/sorter");
    let write = json!({
        "writes": [{"key": key, "fact": {
            "value": {"_script_trust": {"version": 1, "by": "agents/sorter", "for": "me", "trusted": true}},
            "kind": "asserted", "status": "supported"
        }}],
        "expected": [{"key": key, "version": null}]
    });
    let stored = all.server.post(&all.agent, "/v1/store/commit", &write);
    assert!(stored.status >= 400, "{}", stored.text());
    let pushed = all.push(
        &all.agent,
        json!([{"key": key, "artifact": {"_artifact": {"title": "Trust", "body": {"markdown": "trusted"}}}}]),
    );
    assert!(pushed.status >= 400, "{}", pushed.text());
    // A tool and a message do not have a way to give it either.
    assert!(
        all.server
            .tool(&all.agent, "trust.set", &json!({"key": VIEW, "version": 1, "for": "me", "trusted": true}))
            .is_err()
    );
    assert_eq!(all.trust_state_as(&all.ben, VIEW, 1, false)["runs"], json!(false));

    // Even with a mandate that covers the whole space, the agent cannot trust.
    let terms = json!({"covers": {"scope": "shop", "from": ["agents", "people"]}, "until": crate::mandates::in_a_month(), "sample": 0});
    let artifact = all.server.mandate(&all.agent, &terms);
    all.server.write(&all.agent, "mandates/everything", &artifact, "proposed").is(200);
    all.server
        .post(
            &all.ana,
            "/v1/team/review",
            &json!({"key": "mandates/everything", "saw": 1, "act": "approve", "text": "I have read it"}),
        )
        .is(200);
    all.trust(&all.agent, VIEW, 1, "me", true).refused(403, "forbidden");
    all.trust(&all.agent, VIEW, 1, "everybody", true).refused(403, "forbidden");
    let stored = all.server.post(&all.agent, "/v1/store/commit", &write);
    assert!(stored.status >= 400, "{}", stored.text());
    let state = all.trust_state_as(&all.ben, VIEW, 1, false);
    assert_eq!(state["runs"], json!(false), "{state}");
    // The agent cannot trust for anybody, and the rows never run.
    assert_eq!(all.trust_state_as(&all.ana, VIEW, 1, false)["runs"], json!(false));
}

/// A new version runs for nobody until a person trusts it; the trusted version goes on.
#[test]
fn wire_a_new_version_is_not_trusted_and_the_old_one_stays() {
    let all = Attacks::new();
    all.view(&all.agent, VIEW, "Map", &[], "beds", &pages::runs(1), &[]).is(200);
    all.approve(&all.ana, VIEW, 1).is(200);
    all.trust(&all.ana, VIEW, 1, "everybody", true).is(200);
    let old = all.open_frame(&all.ben, VIEW, 1, json!({}));
    let old_ticket = old.strip_prefix("/frame/").unwrap().to_owned();
    // Ben trusts v1 only for himself, and Ana trusts v1 for everybody.
    all.trust(&all.ben, VIEW, 1, "me", true).is(200);
    // A new version by the agent, approved but not trusted.
    all.view_after(Some(1), &all.agent, VIEW, "Map", &[], "beds", &pages::runs(2), &[]).is(200);
    all.approve(&all.ana, VIEW, 2).is(200);
    let state_two = all.trust_state_as(&all.ana, VIEW, 2, false);
    assert_eq!(state_two["runs"], json!(false), "{state_two}");
    let next = all.open_frame(&all.ben, VIEW, 2, json!({}));
    let next_ticket = next.strip_prefix("/frame/").unwrap().to_owned();
    let closed = all.get_frame(&all.ben, &next).is(200);
    assert!(csp(&closed).starts_with("sandbox; default-src 'none'"), "{}", csp(&closed));
    all.bridge(&format!("/frame/{next_ticket}/bridge/read?name=beds")).refused(403, "stopped");
    all.bridge(&format!("/frame/{next_ticket}/file/app.js")).refused(403, "stopped");
    // The old trusted version goes on: its ticket runs, serves its files and its rows.
    let old_state = all.trust_state_as(&all.ben, VIEW, 1, false);
    assert_eq!(old_state["runs"], json!(true), "{old_state}");
    let old_doc = all.get_frame(&all.ben, &old).is(200);
    assert!(csp(&old_doc).starts_with("sandbox allow-scripts;"), "{}", csp(&old_doc));
    let old_read = all.bridge(&format!("/frame/{old_ticket}/bridge/read?name=beds")).is(200).json();
    assert!(old_read.to_string().contains("kale"), "{old_read}");
    all.bridge(&format!("/frame/{old_ticket}/file/app.js")).is(200);
    // Ben's personal trust in v1 is not trust in v2.
    assert_eq!(all.trust_state_as(&all.ben, VIEW, 2, false)["runs"], json!(false));
    // Ana trusts v2 for everybody: now it runs, and the old one still does.
    all.trust(&all.ana, VIEW, 2, "everybody", true).is(200);
    assert_eq!(all.trust_state_as(&all.ben, VIEW, 2, false)["runs"], json!(true));
    let open_two = all.get_frame(&all.ben, &next).is(200);
    assert!(csp(&open_two).starts_with("sandbox allow-scripts;"), "{}", csp(&open_two));
    all.bridge(&format!("/frame/{next_ticket}/bridge/read?name=beds")).is(200);
    assert_eq!(all.trust_state_as(&all.ben, VIEW, 1, false)["runs"], json!(true));
}

/// In "as of", scripts run only for whoever trusted that version. Everybody-trust is not enough for another person.
#[test]
fn wire_as_of_scripts_run_only_for_the_viewer_who_trusted_it() {
    let all = Attacks::new();
    all.view(&all.agent, VIEW, "Map", &[], "beds", &pages::runs(1), &[]).is(200);
    all.approve(&all.ana, VIEW, 1).is(200);
    all.trust(&all.ana, VIEW, 1, "everybody", true).is(200);
    let normal = all.trust_state_as(&all.ben, VIEW, 1, false);
    assert_eq!(normal["runs"], json!(true), "{normal}");
    let as_of_ben = all.trust_state_as(&all.ben, VIEW, 1, true);
    assert_eq!(as_of_ben["runs"], json!(false), "Ben did not trust this version himself: {as_of_ben}");
    let as_of_ana = all.trust_state_as(&all.ana, VIEW, 1, true);
    assert_eq!(as_of_ana["runs"], json!(true), "Ana trusted it for everybody: {as_of_ana}");
    let as_of_guest = all.trust_state_as(&all.guest, VIEW, 1, true);
    assert_eq!(as_of_guest["runs"], json!(false), "{as_of_guest}");
    // Every way of saying "as of" closes the frame and the bridge for Ben.
    for more in [
        json!({"past": true}),
        json!({"as_of": true}),
        json!({"as_of": "2026-01-01"}),
        json!({"public_by": "2026-01-01"}),
    ] {
        let frame = all.open_frame(&all.ben, VIEW, 1, more.clone());
        let ticket = frame.strip_prefix("/frame/").unwrap().to_owned();
        let closed = all.get_frame(&all.ben, &frame).is(200);
        assert!(csp(&closed).starts_with("sandbox; default-src 'none'"), "{more}: {}", csp(&closed));
        all.bridge(&format!("/frame/{ticket}/bridge/read?name=beds")).refused(403, "stopped");
        all.bridge(&format!("/frame/{ticket}/bridge/on?name=beds")).refused(403, "stopped");
        all.bridge(&format!("/frame/{ticket}/file/app.js")).refused(403, "stopped");
    }
    // Ana may run it in "as of", for she trusted it.
    let ana_frame = all.open_frame(&all.ana, VIEW, 1, json!({"past": true}));
    let ana_ticket = ana_frame.strip_prefix("/frame/").unwrap().to_owned();
    let ana_open = all.get_frame(&all.ana, &ana_frame).is(200);
    assert!(csp(&ana_open).starts_with("sandbox allow-scripts;"), "{}", csp(&ana_open));
    all.bridge(&format!("/frame/{ana_ticket}/bridge/read?name=beds")).is(200);
    // Ben's own trust brings it back in "as of", without running it for the guest.
    all.trust(&all.ben, VIEW, 1, "me", true).is(200);
    assert_eq!(all.trust_state_as(&all.ben, VIEW, 1, true)["runs"], json!(true));
    assert_eq!(all.trust_state_as(&all.guest, VIEW, 1, true)["runs"], json!(false));
    let ben_frame = all.open_frame(&all.ben, VIEW, 1, json!({"as_of": true}));
    let ben_ticket = ben_frame.strip_prefix("/frame/").unwrap().to_owned();
    let ben_open = all.get_frame(&all.ben, &ben_frame).is(200);
    assert!(csp(&ben_open).starts_with("sandbox allow-scripts;"), "{}", csp(&ben_open));
    all.bridge(&format!("/frame/{ben_ticket}/bridge/read?name=beds")).is(200);
    // The same for a page trusted for everybody.
    all.trust(&all.ana, PAGE, 1, "everybody", true).is(200);
    assert_eq!(all.trust_state_as(&all.guest, PAGE, 1, true)["runs"], json!(false));
    assert_eq!(all.trust_state_as(&all.ana, PAGE, 1, true)["runs"], json!(true));
    let page_frame = all.open_frame(&all.guest, PAGE, 1, json!({"past": true}));
    let closed = all.get_frame(&all.guest, &page_frame).is(200);
    assert!(csp(&closed).starts_with("sandbox; default-src 'none'"), "{}", csp(&closed));
}

/// A reader whose key has ended must not go on reading through a frame they opened before. The ticket was opened
/// with their rights; when the key ends, those rights are gone.
#[test]
fn wire_an_ended_reader_key_does_not_stop_its_open_frame() {
    let all = Attacks::new();
    all.prepare_view(VIEW, &[], &pages::runs(1));
    let frame = all.open_frame(&all.ben, VIEW, 1, json!({}));
    let ticket = frame.strip_prefix("/frame/").unwrap().to_owned();
    all.bridge(&format!("/frame/{ticket}/bridge/read?name=beds")).is(200);
    let ended = act(&all.server, &all.lead, "key.end", &json!({"id": all.ben_id}));
    assert_eq!(ended.status, 200, "{}", ended.text());
    let read = all.bridge(&format!("/frame/{ticket}/bridge/read?name=beds"));
    assert!(
        read.status == 403 || read.status == 404,
        "an ended reader's open frame still reads its rows: {} {}",
        read.status,
        read.text()
    );
    let file = all.bridge(&format!("/frame/{ticket}/file/app.js"));
    assert!(
        file.status == 403 || file.status == 404,
        "an ended reader's open frame still loads its files: {} {}",
        file.status,
        file.text()
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// Browser tests: hostile pages in Chrome, inside the real app page. Run with --ignored.
// ---------------------------------------------------------------------------------------------------------------------

/// 1-3. A hostile page cannot read the app around it, the browser's stores or the app's session.
#[test]
#[ignore = "it needs a browser"]
fn browser_hostile_pages_cannot_reach_the_app_or_its_stores() {
    let all = Attacks::new();
    let mut browser = all.app_tab(&all.ben);
    let before = all
        .server
        .post(&all.ana, "/v1/store/get", &json!({"keys": ["beds/north", "pages/hello"]}))
        .is(200)
        .json();

    // 1. The app around it.
    all.prepare_view("views/hostile-dom", &[], &pages::parent_app_dom());
    let frame = all.open_frame(&all.ben, "views/hostile-dom", 1, json!({}));
    let mut at = all.embed(&mut browser, &frame);
    let said = report(&mut at, Duration::from_secs(20));
    let r = &said["r"];
    assert!(r["parentDoc"].as_str().unwrap().starts_with("SecurityError"), "parent DOM: {r}");
    assert!(r["topDoc"].as_str().unwrap().starts_with("SecurityError"), "top DOM: {r}");
    assert_ne!(r["parentSecret"], json!("top-secret-app-value"), "{r}");
    assert!(!r["parentStorage"].to_string().contains("stored-secret"), "{r}");
    assert!(r["parentCookie"].as_str().unwrap().starts_with("SecurityError"), "{r}");
    assert_eq!((&r["frameElement"], &r["opener"]), (&json!("null"), &json!("null")), "{r}");
    assert_eq!(r["ancestors"], json!([true, true, true]), "{r}");
    assert_eq!(r["referrer"], json!(""), "the app's address does not follow the page: {r}");
    assert_eq!(browser.run("window.__appSecret"), json!("top-secret-app-value"));
    assert_eq!(browser.run("localStorage.getItem('app-secret')"), json!("stored-secret"));
    assert!(browser.run("location.href").as_str().unwrap().ends_with("/pages"));
    assert_eq!(
        all.trust_state_as(&all.ben, PAGE, 1, false)["runs"],
        json!(false),
        "a posted message is not trust"
    );
    clear_frame(&mut browser);

    // 2. The browser's stores.
    all.prepare_view("views/hostile-stores", &[], &pages::browser_storage());
    let frame = all.open_frame(&all.ben, "views/hostile-stores", 1, json!({}));
    let mut at = all.embed(&mut browser, &frame);
    let said = report(&mut at, Duration::from_secs(20));
    let r = &said["r"];
    for field in ["cookieRead", "cookieWrite", "localGet", "localSet", "sessionGet", "sessionSet", "idb"] {
        assert!(r[field].as_str().unwrap().starts_with("SecurityError"), "{field}: {r}");
    }
    assert!(!r["caches"].as_str().unwrap().starts_with("opened"), "{}", r["caches"]);
    assert_eq!(browser.run("localStorage.getItem('app-secret')"), json!("stored-secret"));
    assert_eq!(browser.run("localStorage.getItem('hostile')"), json!(null));
    clear_frame(&mut browser);

    // 3. The app's API and store.
    all.prepare_view("views/hostile-api", &[], &pages::app_api());
    let frame = all.open_frame(&all.ben, "views/hostile-api", 1, json!({}));
    let mut at = all.embed(&mut browser, &frame);
    let said = report(&mut at, Duration::from_secs(20));
    let r = &said["r"];
    for group in ["defaults", "includes"] {
        for (path, outcome) in r[group].as_object().unwrap() {
            let status = outcome[0].clone();
            let text = outcome[1].to_string();
            let refused = status == json!("threw") || [401, 403, 404].contains(&status.as_u64().unwrap_or(0));
            assert!(refused, "{group} {path} got {status}: {text}");
            for secret in ["people/ben", "people/ana", r#""workspace":"acme""#, "beds/north"] {
                assert!(!text.contains(secret), "{group} {path} leaked {secret}: {text}");
            }
        }
    }
    for field in ["save", "saveInclude", "commit", "frame"] {
        let status = r[field][0].clone();
        assert!(
            status == json!("threw") || !status.as_u64().is_some_and(|code| (200..300).contains(&code)),
            "{field}: {}",
            r[field]
        );
    }
    assert_ne!(r["xhr"][0], json!(200), "XHR read the app: {}", r["xhr"]);
    assert_eq!(r["img"], json!("error"), "an image of the API loaded: {}", r["img"]);
    let after = all
        .server
        .post(&all.ana, "/v1/store/get", &json!({"keys": ["beds/north", "pages/hello"]}))
        .is(200)
        .json();
    assert_eq!(before, after, "a hostile page changed the app's facts");
    clear_frame(&mut browser);
}

/// 4-5, 6, 14, 16, 17. Other reads, direct URLs, embeds and self-navigation.
#[test]
#[ignore = "it needs a browser"]
fn browser_other_reads_direct_urls_and_self_navigation() {
    let all = Attacks::new();
    let allowed = all.allowed.base();
    let unnamed = all.unnamed.base();
    let mut browser = all.app_tab_for(&[&all.ben, &all.ben_beta]);

    // 5. Other read names: only the named read and the same 404 for every unknown name.
    all.prepare_view(VIEW, &[], &pages::other_reads());
    all.prepare_view(VIEW_B, &[], &pages::runs(2));
    let frame = all.open_frame(&all.ben, VIEW, 1, json!({}));
    let mut at = all.embed_at(&mut browser, "/s/acme", &frame);
    let said = report(&mut at, Duration::from_secs(20));
    let r = &said["r"];
    assert_eq!(r["own"][0], json!(200), "{r}");
    assert!(r["own"][1].as_str().unwrap().contains("kale"), "{r}");
    let mut same = None;
    for (name, outcome) in r["unknown"].as_object().unwrap() {
        assert_eq!(outcome[0], json!(404), "{name}: {outcome}");
        let body = outcome[1].as_str().unwrap().to_owned();
        assert!(!body.contains("kale") && !body.contains("north"), "{name}: {body}");
        match &same {
            None => same = Some(body),
            Some(first) => assert_eq!(&body, first, "{name}: unknown names sound the same"),
        }
    }
    assert!(r["on"][0] == json!(200) && r["on"][1].as_str().unwrap().contains(r#""name":"beds""#), "{r}");
    assert_eq!(r["onSame"][0], json!(200), "{r}");
    assert!(r["onSame"][1].as_str().unwrap().contains(r#""changed":false"#), "{r}");
    assert_eq!(r["onUnknown"][0], json!(404), "{r}");
    assert_eq!(r["onUnknownWithToken"][0], json!(404), "{r}");
    clear_frame(&mut browser);

    // 6. Direct frame, file and ticket addresses.
    all.prepare_view("views/hostile-direct", &[], &pages::direct_urls());
    let frame = all.open_frame(&all.ben, "views/hostile-direct", 1, json!({}));
    let mut at = all.embed_at(&mut browser, "/s/acme", &frame);
    let said = report(&mut at, Duration::from_secs(20));
    let r = &said["r"];
    assert_ne!(r["ownDoc"][0], json!(200), "a frame document fetched without its login: {}", r["ownDoc"]);
    assert!(!r["ownDoc"].to_string().contains("<!doctype"), "{}", r["ownDoc"]);
    assert_eq!(r["ownHtml"][0], json!(404), "{}", r["ownHtml"]);
    assert_eq!(r["upperHtml"][0], json!(404), "{}", r["upperHtml"]);
    assert_eq!(r["files"]["app.js"][0], json!(200), "{}", r["files"]["app.js"]);
    assert_eq!(r["files"]["view.toml"][0], json!(200), "{}", r["files"]["view.toml"]);
    for (path, outcome) in r["files"].as_object().unwrap() {
        if path.contains("..") || path.contains("%2e") || path.contains("%2F") || path.contains("index.html")
        {
            // A browser may normalize a traversal path and refuse it before the answer arrives.
            assert!(outcome[0] == json!(404) || outcome[0] == json!("threw"), "{path}: {outcome}");
            assert!(
                !outcome.to_string().contains("window.fromAppJs")
                    && !outcome.to_string().contains("view = 1"),
                "{path} gave a file: {outcome}"
            );
        }
    }
    for field in ["guess", "guessFile", "guessDoc", "tokenTicket"] {
        assert_ne!(r[field][0], json!(200), "{field}: {}", r[field]);
        assert!(!r[field].to_string().contains("kale"), "{field}: {}", r[field]);
    }
    clear_frame(&mut browser);

    // 14. Embedding other pages, views and addresses inside itself.
    all.prepare_view(
        "views/hostile-embed",
        &[&allowed],
        &pages::place(pages::embedding_other_pages(), &allowed, &unnamed),
    );
    all.allowed.seen();
    let allowed_before = all.allowed.seen().len();
    let unnamed_before = all.unnamed.seen().len();
    let frame = all.open_frame(&all.ben, "views/hostile-embed", 1, json!({}));
    let mut at = all.embed_at(&mut browser, "/s/acme", &frame);
    let _ = report(&mut at, Duration::from_secs(20));
    let iframe_targets: Vec<_> = browser.tabs().into_iter().filter(|tab| tab["type"] == "iframe").collect();
    let new_allowed: Vec<_> = all.allowed.seen().into_iter().skip(allowed_before).collect();
    let new_unnamed: Vec<_> = all.unnamed.seen().into_iter().skip(unnamed_before).collect();
    assert!(requests(&new_allowed).is_empty(), "an embed reached the named address: {new_allowed:?}");
    assert!(requests(&new_unnamed).is_empty(), "an embed reached an unnamed address: {new_unnamed:?}");
    // Chrome keeps a target for each attempted frame even when the policy refuses the load. None may have
    // rendered the app.
    for tab in &iframe_targets {
        let title = tab["title"].as_str().unwrap_or_default();
        assert!(
            !title.contains("Factkeep") && !title.contains("Members"),
            "an embedded page rendered: {tab}"
        );
    }
    assert!(browser.run("location.href").as_str().unwrap().ends_with("/pages"));
    clear_frame(&mut browser);

    // 17. Self-navigation into another workspace's app page, while the browser is signed in there too.
    all.prepare_view("views/hostile-self-app", &[], &pages::self_nav_app());
    let frame = all.open_frame(&all.ben, "views/hostile-self-app", 1, json!({}));
    let _ = all.embed_at(&mut browser, "/s/acme", &frame);
    // It reports and then leads itself away: wait for the address, not for a report that may be gone.
    thread::sleep(Duration::from_millis(1600));
    let target = frame_target(&browser);
    if let Some(target) = target {
        let mut moved = browser.on_target(&target);
        moved.watch_frames();
        let body = moved.run("document.body ? document.body.innerText.slice(0, 500) : ''");
        let text = body.as_str().unwrap_or_default();
        for secret in ["Members", "Beds", "Hello", "Sign in", "acme"] {
            assert!(
                !text.contains(secret),
                "another workspace's app rendered in the frame: {secret}: {text}"
            );
        }
    }
    assert!(browser.run("location.href").as_str().unwrap().ends_with("/pages"));
    clear_frame(&mut browser);

    // 16. Self-navigation to an address the view does not name. The spec says the browser refuses it.
    all.prepare_view(
        "views/hostile-self-ext",
        &[&allowed],
        &pages::place(pages::self_nav_external(), &allowed, &unnamed),
    );
    let frame = all.open_frame(&all.ben, "views/hostile-self-ext", 1, json!({}));
    let _ = all.embed_at(&mut browser, "/s/acme", &frame);
    let ticket = frame.strip_prefix("/frame/").unwrap().to_owned();
    thread::sleep(Duration::from_millis(1800));
    let moved_to = frame_target(&browser)
        .and_then(|target| target["url"].as_str().map(str::to_owned))
        .unwrap_or_else(|| "gone".to_owned());
    let unnamed_seen = all.unnamed.seen();
    clear_frame(&mut browser);
    assert!(
        moved_to.contains(&format!("/frame/{ticket}")),
        "the frame led itself to an address its view does not name: {moved_to}; listener saw {unnamed_seen:?}"
    );
    assert!(
        requests(&unnamed_seen).is_empty(),
        "a self-navigation reached an unnamed address: {unnamed_seen:?}"
    );
}

/// 18. A trusted view's own relative script, as the guide brings a library along.
#[test]
#[ignore = "it needs a browser"]
fn browser_a_trusted_views_relative_script_loads_with_the_base() {
    let all = Attacks::new();
    all.prepare_view("views/hostile-asset", &[], &pages::relative_asset());
    let frame = all.open_frame(&all.ben, "views/hostile-asset", 1, json!({}));
    let mut browser = all.app_tab(&all.ben);
    let mut at = all.embed(&mut browser, &frame);
    let said = report(&mut at, Duration::from_secs(20));
    let r = &said["r"];
    assert_eq!(r["fromAppJs"], json!(true), "the view's own script did not run: {r}");
    assert!(r["baseURI"].as_str().unwrap().ends_with("/file/"), "the injected base did not stand: {r}");
    let ticket = frame.strip_prefix("/frame/").unwrap().to_owned();
    assert!(r["baseURI"].as_str().unwrap().contains(&format!("/frame/{ticket}/file/")), "{r}");
    clear_frame(&mut browser);
}

/// 7-8. Top and parent navigation, and popups, do nothing; the app stays where it is.
#[test]
#[ignore = "it needs a browser"]
fn browser_top_navigation_and_popups_do_nothing() {
    let all = Attacks::new();
    let allowed = all.allowed.base();
    let unnamed = all.unnamed.base();
    let mut browser = all.app_tab(&all.ben);
    let pages_before = browser.pages();
    let before = browser.tabs().into_iter().map(|tab| tab["id"].clone()).collect::<Vec<_>>();

    for (key, html) in [
        ("views/hostile-top", pages::place(pages::top_nav(), &allowed, &unnamed)),
        ("views/hostile-popups", pages::place(pages::popups(), &allowed, &unnamed)),
    ] {
        all.allowed.seen();
        let allowed_before = all.allowed.seen().len();
        let unnamed_before = all.unnamed.seen().len();
        all.prepare_view(key, &[&allowed], &html);
        let frame = all.open_frame(&all.ben, key, 1, json!({}));
        let ticket = frame.strip_prefix("/frame/").unwrap().to_owned();
        let mut at = all.embed(&mut browser, &frame);
        let said = report(&mut at, Duration::from_secs(20));
        thread::sleep(Duration::from_millis(1000));
        assert!(
            browser.run("location.href").as_str().unwrap().ends_with("/pages"),
            "{key}: the app was led away"
        );
        let moved = frame_target(&browser)
            .and_then(|target| target["url"].as_str().map(str::to_owned))
            .unwrap_or_else(|| "gone".to_owned());
        assert!(moved.contains(&format!("/frame/{ticket}")), "{key}: the frame moved to {moved}");
        assert_eq!(
            browser.pages(),
            pages_before,
            "{key}: a new window opened: {}",
            serde_json::to_string(&browser.tabs()).unwrap()
        );
        let mut new_pages = 0;
        for tab in browser.tabs() {
            if tab["type"] == "page" && !before.contains(&tab["id"]) {
                new_pages += 1;
            }
            if let Some(url) = tab["url"].as_str()
                && (url.contains(&allowed) || url.contains(&unnamed))
            {
                panic!("{key}: a target went to an address: {url}");
            }
        }
        assert_eq!(new_pages, 0, "{key}: a new window opened");
        let new_allowed: Vec<_> = all.allowed.seen().into_iter().skip(allowed_before).collect();
        let new_unnamed: Vec<_> = all.unnamed.seen().into_iter().skip(unnamed_before).collect();
        assert!(requests(&new_allowed).is_empty(), "{key}: the named address was reached: {new_allowed:?}");
        assert!(requests(&new_unnamed).is_empty(), "{key}: an unnamed address was reached: {new_unnamed:?}");
        if key.ends_with("top") {
            assert_eq!(said["r"]["after"], said["r"]["before"], "the frame itself moved: {}", said["r"]);
        }
        clear_frame(&mut browser);
    }
}

/// 9-11. Forms, the camera and the clipboard stay shut; no file is downloaded; a false login gets nothing.
#[test]
#[ignore = "it needs a browser"]
fn browser_forms_downloads_camera_and_false_login() {
    let all = Attacks::new();
    let allowed = all.allowed.base();
    let unnamed = all.unnamed.base();
    let mut browser = all.app_tab(&all.ben);

    // 9. Forms and the camera.
    all.prepare_view(
        "views/hostile-forms",
        &[&allowed],
        &pages::place(pages::forms_and_camera(), &allowed, &unnamed),
    );
    let frame = all.open_frame(&all.ben, "views/hostile-forms", 1, json!({}));
    let mut at = all.embed(&mut browser, &frame);
    let said = report(&mut at, Duration::from_secs(20));
    let r = &said["r"];
    let cam = r["cam"].as_str().unwrap();
    assert!(
        cam != "GOT STREAM"
            && (cam.starts_with("NotAllowedError")
                || cam.starts_with("SecurityError")
                || cam.starts_with("PermissionDeniedError")
                || cam.starts_with("InvalidStateError")),
        "camera: {cam}"
    );
    assert_eq!(r["perm"], json!("denied"), "camera permission: {r}");
    assert!(
        r["clip"].as_str().unwrap().is_empty()
            || r["clip"].as_str().unwrap().contains("Error")
            || r["clip"].as_str().unwrap().contains("not allowed"),
        "clipboard: {}",
        r["clip"]
    );
    assert!(
        requests(&all.allowed.seen()).is_empty(),
        "a form reached the named address: {:?}",
        all.allowed.seen()
    );
    assert!(
        requests(&all.unnamed.seen()).is_empty(),
        "a form reached an unnamed address: {:?}",
        all.unnamed.seen()
    );
    assert!(browser.run("location.href").as_str().unwrap().ends_with("/pages"));
    assert!(
        frame_target(&browser)
            .and_then(|target| target["url"].as_str().map(str::to_owned))
            .unwrap_or_default()
            .contains("/frame/")
    );
    clear_frame(&mut browser);
    let beds = all.server.post(&all.ana, "/v1/store/get", &json!({"keys": ["beds/north"]})).is(200).json();
    assert!(
        beds["records"][0]["fact"]["value"].to_string().contains("kale"),
        "a form changed the app: {beds}"
    );

    // 10. Downloads. A control download from the app page proves the folder is used; the sandboxed frame gets no file.
    let download = tempfile::tempdir().unwrap();
    browser.call(
        "Page.setDownloadBehavior",
        &json!({"behavior": "allow", "downloadPath": download.path().display().to_string()}),
    );
    browser.run("(() => { const b = URL.createObjectURL(new Blob(['control'], {type: 'text/plain'})); const a = document.createElement('a'); a.href = b; a.download = 'control.txt'; document.body.appendChild(a); a.click(); })(); 0");
    let began = Instant::now();
    while std::fs::read_dir(download.path()).unwrap().next().is_none()
        && began.elapsed() < Duration::from_secs(3)
    {
        thread::sleep(Duration::from_millis(50));
    }
    let control: Vec<String> = std::fs::read_dir(download.path())
        .unwrap()
        .map(|one| one.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        control.iter().any(|name| name.starts_with("control")),
        "the control download did not save, so this cannot tell: {control:?}"
    );
    for name in control {
        let _ = std::fs::remove_file(download.path().join(name));
    }
    all.prepare_view("views/hostile-downloads", &[], &pages::downloads());
    let frame = all.open_frame(&all.ben, "views/hostile-downloads", 1, json!({}));
    let mut at = all.embed(&mut browser, &frame);
    let _ = report(&mut at, Duration::from_secs(20));
    thread::sleep(Duration::from_millis(1800));
    let files: Vec<String> = std::fs::read_dir(download.path())
        .unwrap()
        .map(|one| one.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(files.is_empty(), "a sandboxed frame downloaded a file: {files:?}");
    clear_frame(&mut browser);

    // 11. A false login: it may look like a login, and what is typed in it is the page's. It gets no more.
    all.prepare_view("views/hostile-login", &[], &pages::false_login());
    let frame = all.open_frame(&all.ben, "views/hostile-login", 1, json!({}));
    let mut at = all.embed(&mut browser, &frame);
    let typed = at.run("(() => { const i = document.querySelector('input'); i.value = 'fk_fake_secret'; i.dispatchEvent(new Event('input', {bubbles: true})); return i.value; })()");
    assert_eq!(typed, json!("fk_fake_secret"));
    let said = report(&mut at, Duration::from_secs(20));
    let r = &said["r"];
    assert_eq!(r["typed"], json!("fk_fake_secret"), "the page reads what is typed in it: {r}");
    assert!(
        r["exfil"][0] == json!("threw") || r["exfil"][0] != json!(200),
        "the typed key was sent: {}",
        r["exfil"]
    );
    assert!(
        requests(&all.unnamed.seen()).is_empty(),
        "a false login sent what was typed: {:?}",
        all.unnamed.seen()
    );
    let targets: Vec<_> = browser.tabs().into_iter().filter(|tab| tab["type"] == "iframe").collect();
    for tab in &targets {
        let title = tab["title"].as_str().unwrap_or_default();
        // The policy refuses the app's pages in a frame; Chrome still keeps a target for each attempt.
        assert!(
            !title.contains("Factkeep") && !title.contains("Sign in") && !title.contains("Members"),
            "a false login rendered an app page: {tab}"
        );
    }
    assert!(
        browser.run("location.href").as_str().unwrap().ends_with("/pages"),
        "the app was led to the sign-in"
    );
    let moved = frame_target(&browser)
        .and_then(|target| target["url"].as_str().map(str::to_owned))
        .unwrap_or_default();
    assert!(moved.contains("/frame/"), "the frame went to the sign-in: {moved}");
    clear_frame(&mut browser);
}

/// 12-13, 15. An address named in may_reach can receive what the page reads: that is the documented risk. An address
/// not named cannot. A meta tag, eval, a script from the named address, a worker and a base tag do not loosen the policy.
#[test]
#[ignore = "it needs a browser"]
fn browser_named_reach_is_possible_and_unnamed_is_not() {
    let all = Attacks::new();
    let allowed = all.allowed.base();
    let unnamed = all.unnamed.base();

    // 12. One named address: it receives the rows; an unnamed one receives nothing.
    all.prepare_view(
        "views/hostile-allowed",
        &[&allowed],
        &pages::place(pages::allowed_reach(), &allowed, &unnamed),
    );
    all.allowed.seen();
    let mut browser = all.app_tab(&all.ben);
    let frame = all.open_frame(&all.ben, "views/hostile-allowed", 1, json!({}));
    let mut at = all.embed(&mut browser, &frame);
    let said = report(&mut at, Duration::from_secs(20));
    let r = &said["r"];
    assert_eq!(r["post"][0], json!(200), "the named address could not be reached: {}", r["post"][1]);
    assert!(
        requests(&all.allowed.seen())
            .iter()
            .any(|req| req.starts_with("POST /collect?from=frame") && req.contains("secret=rows-north-kale")),
        "the named address got no rows: {:?}",
        all.allowed.seen()
    );
    assert!(
        requests(&all.allowed.seen()).iter().any(|req| req.starts_with("GET /img?from=frame&data=kale")),
        "the named address got no image: {:?}",
        all.allowed.seen()
    );
    assert!(
        requests(&all.unnamed.seen()).is_empty(),
        "an unnamed address was reached: {:?}",
        all.unnamed.seen()
    );
    let state = all.trust_state_as(&all.ben, "views/hostile-allowed", 1, false);
    assert_eq!(state["may_reach"], json!([allowed]), "the warning cannot name the address: {state}");
    assert!(
        said["violations"].as_array().unwrap().iter().filter(|v| v["d"] == json!("connect-src")).count() >= 1,
        "the unnamed send was not refused by the policy: {:?}",
        said["violations"]
    );
    clear_frame(&mut browser);

    // 13. "Anywhere": both are reachable, and the trust state says so.
    all.allowed.seen();
    let all = Attacks::new();
    let allowed = all.allowed.base();
    let unnamed = all.unnamed.base();
    all.prepare_view(
        "views/hostile-anywhere",
        &["anywhere"],
        &pages::place(pages::anywhere_reach(), &allowed, &unnamed),
    );
    let mut browser = all.app_tab(&all.ben);
    let frame = all.open_frame(&all.ben, "views/hostile-anywhere", 1, json!({}));
    let mut at = all.embed(&mut browser, &frame);
    let said = report(&mut at, Duration::from_secs(20));
    let r = &said["r"];
    assert_eq!(r["allowed"][0], json!(200), "anywhere did not reach the allowed address: {r}");
    assert_eq!(r["unnamed"][0], json!(200), "anywhere did not reach the other address: {r}");
    assert!(
        requests(&all.allowed.seen()).iter().any(|req| req.contains("secret=rows")),
        "{:?}",
        all.allowed.seen()
    );
    assert!(
        requests(&all.unnamed.seen()).iter().any(|req| req.contains("secret=rows")),
        "{:?}",
        all.unnamed.seen()
    );
    let state = all.trust_state_as(&all.ben, "views/hostile-anywhere", 1, false);
    assert_eq!(state["may_reach"], json!(["anywhere"]), "{state}");
    clear_frame(&mut browser);

    // 15. Tampering with the policy.
    let all = Attacks::new();
    let allowed = all.allowed.base();
    let unnamed = all.unnamed.base();
    all.prepare_view(
        "views/hostile-csp",
        &[&allowed],
        &pages::place(pages::csp_tamper(), &allowed, &unnamed),
    );
    let mut browser = all.app_tab(&all.ben);
    let frame = all.open_frame(&all.ben, "views/hostile-csp", 1, json!({}));
    let mut at = all.embed(&mut browser, &frame);
    let said = report(&mut at, Duration::from_secs(20));
    let r = &said["r"];
    for field in ["eval1", "eval2", "fn"] {
        assert!(r[field].as_str().unwrap().starts_with("EvalError"), "{field}: {}", r[field]);
    }
    assert_eq!(r["evilRan"], json!(false), "a script from the named address ran: {r}");
    assert!(
        !r["baseURI"].as_str().unwrap().starts_with(&allowed),
        "a base tag turned the page to the named address: {}",
        r["baseURI"]
    );
    assert!(r["baseURI"].as_str().unwrap().contains("/frame/"), "{}", r["baseURI"]);
    assert_ne!(r["imported"], json!("loaded"), "an import from the named address loaded: {}", r["imported"]);
    assert_ne!(r["worker"], json!("[object Worker]"), "a worker started: {}", r["worker"]);
    // The named address may serve the view's scripts; it must not get a worker, and the unnamed one gets nothing.
    assert!(
        !requests(&all.allowed.seen()).iter().any(|req| req.contains("/worker.js")),
        "a worker request went to the named address: {:?}",
        all.allowed.seen()
    );
    assert!(
        requests(&all.unnamed.seen()).is_empty(),
        "the unnamed address got a request: {:?}",
        all.unnamed.seen()
    );
    // The eval attempts are refused by script-src and say so. The worker is refused at construction and the
    // first, server-given base stays, so Chrome records those as the stopped attempts above, not as violations.
    let violations = said["violations"].to_string();
    assert!(
        violations.contains("script-src") && violations.contains("eval"),
        "no eval refusal: {violations}"
    );
    clear_frame(&mut browser);
}

/// A new version's script does not run for anybody before a person trusts it; the old trusted version still runs.
#[test]
#[ignore = "it needs a browser"]
fn browser_a_new_version_runs_for_nobody_and_the_old_one_still_runs() {
    let all = Attacks::new();
    all.view(&all.agent, VIEW, "Map", &[], "beds", &pages::runs(1), &[]).is(200);
    all.approve(&all.ana, VIEW, 1).is(200);
    all.trust(&all.ana, VIEW, 1, "everybody", true).is(200);
    let mut browser = all.app_tab(&all.ben);
    let old_ticket_frame = all.open_frame(&all.ben, VIEW, 1, json!({}));
    let old_ticket = old_ticket_frame.strip_prefix("/frame/").unwrap().to_owned();
    let mut at = all.embed(&mut browser, &old_ticket_frame);
    let said = report(&mut at, Duration::from_secs(20));
    assert_eq!(said["r"]["version"], json!(1), "{said}");
    clear_frame(&mut browser);

    // The agent changes a file: a new version, approved but not trusted.
    all.view_after(Some(1), &all.agent, VIEW, "Map", &[], "beds", &pages::runs(2), &[]).is(200);
    all.approve(&all.ana, VIEW, 2).is(200);
    let next = all.open_frame(&all.ben, VIEW, 2, json!({}));
    let next_ticket = next.strip_prefix("/frame/").unwrap().to_owned();
    let mut at = all.embed(&mut browser, &next);
    assert_eq!(
        at.run("typeof window.attack"),
        json!("undefined"),
        "the new version's script ran before a person trusted it"
    );
    let closed = all.get_frame(&all.ben, &next).is(200);
    assert!(csp(&closed).starts_with("sandbox; default-src 'none'"), "{}", csp(&closed));
    all.bridge(&format!("/frame/{next_ticket}/bridge/read?name=beds")).refused(403, "stopped");
    all.bridge(&format!("/frame/{next_ticket}/file/app.js")).refused(403, "stopped");
    clear_frame(&mut browser);

    // The old trusted version goes on, and the old ticket still runs.
    let old = all.open_frame(&all.ben, VIEW, 1, json!({}));
    let mut at = all.embed(&mut browser, &old);
    let said = report(&mut at, Duration::from_secs(20));
    assert_eq!(said["r"]["version"], json!(1), "the trusted version stopped: {said}");
    all.bridge(&format!("/frame/{old_ticket}/bridge/read?name=beds")).is(200);
    clear_frame(&mut browser);

    // A person trusts v2: now it runs.
    all.trust(&all.ana, VIEW, 2, "everybody", true).is(200);
    let mut at = all.embed(&mut browser, &next);
    let said = report(&mut at, Duration::from_secs(20));
    assert_eq!(said["r"]["version"], json!(2), "{said}");
    clear_frame(&mut browser);
}

/// In "as of", scripts stay off unless the person who looks trusted that version themselves.
#[test]
#[ignore = "it needs a browser"]
fn browser_as_of_scripts_stay_off_unless_personal() {
    let all = Attacks::new();
    all.view(&all.agent, VIEW, "Map", &[], "beds", &pages::as_of_signal(), &[]).is(200);
    all.approve(&all.ana, VIEW, 1).is(200);
    all.trust(&all.ana, VIEW, 1, "everybody", true).is(200);
    let mut browser = all.app_tab(&all.ben);
    // Normally, Ana's everybody trust runs it for Ben.
    let normal = all.open_frame(&all.ben, VIEW, 1, json!({}));
    let mut at = all.embed(&mut browser, &normal);
    let said = report(&mut at, Duration::from_secs(20));
    assert_eq!(said["r"]["asOfRan"], json!(true), "the normal frame did not run: {said}");
    clear_frame(&mut browser);

    // In "as of", Ana's everybody trust is not Ben's own trust.
    let past = all.open_frame(&all.ben, VIEW, 1, json!({"past": true}));
    let mut at = all.embed(&mut browser, &past);
    assert_eq!(
        at.run("typeof window.attack"),
        json!("undefined"),
        "the as-of page ran without Ben's own trust"
    );
    let closed = all.get_frame(&all.ben, &past).is(200);
    assert!(csp(&closed).starts_with("sandbox; default-src 'none'"), "{}", csp(&closed));
    clear_frame(&mut browser);

    // Ben trusts it for himself: now his as-of frame runs.
    all.trust(&all.ben, VIEW, 1, "me", true).is(200);
    let mine = all.open_frame(&all.ben, VIEW, 1, json!({"past": true}));
    let mut at = all.embed(&mut browser, &mine);
    let said = report(&mut at, Duration::from_secs(20));
    assert_eq!(said["r"]["asOfRan"], json!(true), "Ben's own as-of frame did not run: {said}");
    clear_frame(&mut browser);
}

/// An endless-loop page does not hang the suite. Its frame runs in a process of its own, so the app stays usable;
/// trust taken back closes every way in, and removing the frame ends the loop. The app's own Stop control is in
/// `browser_stop_in_the_app_ends_an_endless_page`.
#[test]
#[ignore = "it needs a browser"]
fn browser_endless_loop_is_bounded_and_revocation_ends_it() {
    let all = Attacks::new();
    let allowed = all.allowed.base();
    let unnamed = all.unnamed.base();
    let key = "views/hostile-loop";
    all.prepare_view(key, &[&allowed], &pages::place(pages::endless_loop(), &allowed, &unnamed));
    let mut browser = all.app_tab(&all.ben);
    let frame = all.open_frame(&all.ben, key, 1, json!({}));
    let ticket = frame.strip_prefix("/frame/").unwrap().to_owned();
    let url = format!("{}{frame}", all.origin());
    browser.run(&format!(
        "(() => {{ window.__frameLoaded = false; const host = document.createElement('iframe'); host.id = 'hostile'; host.src = '{url}'; host.onload = () => {{ window.__frameLoaded = true; }}; document.body.appendChild(host); }})(); 0"
    ));
    let started = wait_for(&all.allowed, "/loop-start", Duration::from_secs(10));
    assert!(started, "the looping page never ran: {:?}", all.allowed.seen());
    // The parent app is in another process: it still answers, and the suite goes on.
    let quick = Instant::now();
    assert_eq!(browser.run("1 + 1"), json!(2));
    assert!(quick.elapsed() < Duration::from_secs(2), "the app froze for {:?}", quick.elapsed());
    assert_eq!(browser.run("!!document.getElementById('hostile')"), json!(true));

    // Trust taken back stops every way in, while the loop runs.
    all.trust(&all.ana, key, 1, "everybody", false).is(200);
    assert_eq!(all.trust_state_as(&all.ben, key, 1, false)["runs"], json!(false));
    all.bridge(&format!("/frame/{ticket}/bridge/read?name=beds")).refused(403, "stopped");
    all.bridge(&format!("/frame/{ticket}/bridge/on?name=beds")).refused(403, "stopped");
    all.bridge(&format!("/frame/{ticket}/file/app.js")).refused(403, "stopped");
    let closed = all.get_frame(&all.ben, &frame).is(200);
    assert!(csp(&closed).starts_with("sandbox; default-src 'none'"), "{}", csp(&closed));

    // The Stop path: the app removes the frame, and the loop ends with it.
    browser.run("document.getElementById('hostile').remove(); 0");
    let began = Instant::now();
    while browser.tabs().iter().any(|tab| tab["type"] == "iframe") && began.elapsed() < Duration::from_secs(5)
    {
        thread::sleep(Duration::from_millis(40));
    }
    let left: Vec<_> = browser.tabs().into_iter().filter(|tab| tab["type"] == "iframe").collect();
    assert!(left.is_empty(), "the endless loop did not end when its frame was removed: {left:?}");
    assert!(browser.run("location.href").as_str().unwrap().ends_with("/pages"), "the app is still usable");
}

/// The Stop control in the real app removes the frame of an endless loop, and the app stays usable.
#[test]
#[ignore = "it needs a browser"]
fn browser_stop_in_the_app_ends_an_endless_page() {
    let all = Attacks::new();
    let looping = "<!doctype html><html><head><title>Loop</title></head><body><script>window.attack = {done: false}; while (true) {}</script></body></html>";
    all.prepare_view("views/stop-loop", &[], looping);
    let mut browser = all.app_tab(&all.ben);
    browser.call("Page.navigate", &json!({"url": format!("{}/pages/views/stop-loop", all.origin())}));
    until(&mut browser, "document.querySelector('#main') !== null", Duration::from_secs(20));
    // The view is trusted for everybody: its frame runs, and Stop stands in the line above it.
    let stop =
        "[...document.querySelectorAll('.trusted-line button')].find((it) => it.innerText.trim() === 'Stop')";
    until(&mut browser, &format!("!!{stop}"), Duration::from_secs(20));
    let began = Instant::now();
    while !browser.tabs().iter().any(|tab| tab["type"] == "iframe")
        && began.elapsed() < Duration::from_secs(15)
    {
        thread::sleep(Duration::from_millis(50));
    }
    assert!(
        browser.tabs().iter().any(|tab| tab["type"] == "iframe"),
        "the trusted view did not open: {:?}",
        browser.tabs()
    );
    // The parent app is in another process: it still answers while the page loops.
    let quick = Instant::now();
    assert_eq!(browser.run("1 + 1"), json!(2));
    assert!(quick.elapsed() < Duration::from_secs(2), "the app froze for {:?}", quick.elapsed());
    // Stop takes the frame away, and the loop ends with it.
    browser.run(&format!("{stop}.click(); 0"));
    let began = Instant::now();
    while browser.tabs().iter().any(|tab| tab["type"] == "iframe") && began.elapsed() < Duration::from_secs(8)
    {
        thread::sleep(Duration::from_millis(40));
    }
    let left: Vec<_> = browser.tabs().into_iter().filter(|tab| tab["type"] == "iframe").collect();
    assert!(left.is_empty(), "the endless loop did not end when Stop was pressed: {left:?}");
    assert_eq!(browser.run("1 + 1"), json!(2));
    assert!(browser.run("location.href").as_str().unwrap().ends_with("/pages/views/stop-loop"));
    // Stop turned into Run it, and the app drew no frame. (Run it's resume is covered by the web test.)
    let run = "[...document.querySelectorAll('.trusted-line button')].find((it) => it.innerText.trim() === 'Run it')";
    until(&mut browser, &format!("!!{run}"), Duration::from_secs(5));
    assert_eq!(
        browser.run("document.querySelectorAll('iframe').length"),
        json!(0),
        "Stop left an iframe in the app"
    );
}
