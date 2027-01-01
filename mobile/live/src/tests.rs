use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use super::*;

/// A tiny HTTP server that answers only what a test tells it to. It reads a
/// whole request (headers and body) and closes the connection after the answer.
fn mock_server(
    handler: impl Fn(&str, &str, &str) -> (u16, String) + Send + 'static,
) -> (String, Arc<AtomicBool>, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = format!("http://{}", listener.local_addr().expect("mock address"));
    listener.set_nonblocking(true).expect("nonblocking mock");
    let stop = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&stop);
    let handle = thread::spawn(move || {
        while !flag.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    // Accepted sockets can inherit non-blocking mode from the listener
                    // on macOS; make this one blocking so a request arriving in pieces
                    // is not mistaken for a disconnect.
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                    let mut buf: Vec<u8> = Vec::new();
                    let mut chunk = [0u8; 4096];
                    let mut header_end = None;
                    loop {
                        let n = stream.read(&mut chunk).unwrap_or(0);
                        if n == 0 { break; }
                        buf.extend_from_slice(&chunk[..n]);
                        if let Some(at) = find(&buf, b"\r\n\r\n") {
                            header_end = Some(at);
                            break;
                        }
                    }
                    let Some(at) = header_end else { continue };
                    let head = String::from_utf8_lossy(&buf[..at]).to_string();
                    let first = head.lines().next().unwrap_or("").to_string();
                    let mut words = first.split_whitespace();
                    let method = words.next().unwrap_or("").to_string();
                    let path = words.next().unwrap_or("").to_string();
                    let length: usize = head
                        .lines()
                        .find_map(|line| {
                            let (name, value) = line.split_once(':')?;
                            if name.eq_ignore_ascii_case("content-length") { value.trim().parse().ok() } else { None }
                        })
                        .unwrap_or(0);
                    while buf.len() < at + 4 + length {
                        let n = stream.read(&mut chunk).unwrap_or(0);
                        if n == 0 { break; }
                        buf.extend_from_slice(&chunk[..n]);
                    }
                    let body = String::from_utf8_lossy(&buf[(at + 4).min(buf.len())..]).to_string();
                    let (status, answer) = handler(&method, &path, &body);
                    let response = format!(
                        "HTTP/1.1 {status} x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}",
                        answer.len()
                    );
                    let _ = stream.write_all(response.as_bytes());
                    let _ = stream.flush();
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => thread::sleep(Duration::from_millis(4)),
                Err(_) => break,
            }
        }
    });
    (address, stop, handle)
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
}

fn stop(server: (String, Arc<AtomicBool>, thread::JoinHandle<()>)) {
    server.1.store(true, Ordering::SeqCst);
    let _ = server.2.join();
}

const KEY: &str = "fk_test_key_0123456789abcdef";

fn me() -> String {
    json!({ "workspace": "larkmoor", "title": "Larkmoor Seeds", "name": "people/ana", "role": "manage", "version": "0.2.0", "protocol": 1 }).to_string()
}

fn page() -> String {
    json!({
        "id": "F2-1",
        "key": "handbook/how-we-work",
        "version": 1,
        "newest": 1,
        "text": {
            "markdown": "# How we work here\n\nSay where it comes from.\n\n- A person says yes.\n",
            "key": "handbook/how-we-work",
            "title": "How we work here",
            "by": { "agent": "agents/writer", "session": "s-1" },
            "at": "2026-12-30T23:03:12.115Z",
            "properties": { "list": [ { "name": "owner", "called": "Owner", "held": { "as_is": "Ana" } } ], "beside": [] }
        },
        "review": { "standing": "waiting", "shown": "abc123" }
    })
    .to_string()
}

fn today(waiting: bool) -> String {
    let yes = if waiting {
        json!([{ "kind": "rule", "key": "handbook/how-we-work", "version": 1, "title": "How we work here", "by": "agents/writer", "at": "2026-12-30T23:03:12.115Z" }])
    } else {
        json!([])
    };
    json!({
        "stopped": { "list": [], "total": 0, "complete": true },
        "yes": { "list": yes, "total": 0, "complete": true },
        "own": { "list": [], "total": 0, "complete": true },
        "news": { "list": [{ "kind": "page", "page": { "key": "notes/chioggia", "version": 1 }, "title": "Chioggia", "by": "agents/writer", "at": "2026-12-30T23:01:55.29Z" }], "total": 1, "complete": true },
        "upto": 5
    })
    .to_string()
}

fn chioggia_page() -> String {
    json!({ "key": "notes/chioggia", "version": 1, "text": { "markdown": "# Chioggia\n\nThe price is 50.\n", "key": "notes/chioggia", "title": "Chioggia", "by": { "agent": "agents/writer" }, "at": "2026-12-30T23:01:55.29Z", "properties": { "list": [] } }, "review": { "standing": "waiting" } }).to_string()
}

fn said_by(by: &str, text: &str) -> Value {
    json!({ "key": "sys/reviews/notes/chioggia/c", "version": 1, "by": by, "at": "2026-12-30T23:01:55.29Z", "text": text })
}

fn thread(thread_key: &str, said: Vec<Value>, resolved: bool) -> Value {
    let mut value = json!({ "thread": thread_key, "about": 1, "said": said, "may_resolve": true });
    if resolved {
        value["resolved"] = json!({ "by": "people/ana", "at": "2026-12-31T00:23:53.685Z" });
    }
    value
}

fn open_threads(list: Vec<Value>) -> String {
    let count = list.len();
    json!({ "threads": list, "open": count, "resolved": 0, "newest": count }).to_string()
}

fn resolved_threads(list: Vec<Value>) -> String {
    let count = list.len();
    json!({ "threads": list, "open": 0, "resolved": count, "newest": count }).to_string()
}

fn no_threads() -> String {
    open_threads(Vec::new())
}

#[test]
fn approve_flow_opens_and_refreshes() {
    let approved = Arc::new(AtomicBool::new(false));
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let flag = Arc::clone(&approved);
    let log = Arc::clone(&seen);
    let server = mock_server(move |method, path, body| {
        log.lock().unwrap().push(format!("{method} {path} {body}"));
        match (method, path) {
            ("GET", "/v1/me") => (200, me()),
            ("GET", "/v1/today") => (200, today(!flag.load(Ordering::SeqCst))),
            ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [], "this_week_total": 0 }).to_string()),
            ("GET", p) if p.starts_with("/v1/today/one") => (
                200,
                json!({ "kind": "rule", "key": "handbook/how-we-work", "version": 1, "title": "How we work here", "by": "agents/writer", "at": "2026-12-30T23:03:12.115Z", "reason": "A person says yes to changes of the handbook.", "more": 0, "reaches_total": 0, "shown": "abc123" }).to_string(),
            ),
            ("GET", p) if p.starts_with("/v1/page") => (
                200,
                if p.contains("chioggia") {
                    json!({ "key": "notes/chioggia", "text": { "markdown": "# Chioggia\n\nThe price is 50.\n", "key": "notes/chioggia", "title": "Chioggia", "by": { "agent": "agents/writer" }, "at": "2026-12-30T23:01:55.29Z", "properties": { "list": [] } }, "review": { "standing": "waiting" } }).to_string()
                } else {
                    page()
                },
            ),
            ("POST", "/v1/do/page.decide") => {
                flag.store(true, Ordering::SeqCst);
                (200, json!({ "commit": 6, "key": "handbook/how-we-work", "version": 1 }).to_string())
            }
            _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
        }
    });
    let address = server.0.clone();
    let mut core = LiveCore::new(&address, KEY, 60).expect("live core");
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().waiting.len(), 1);
    assert_eq!(core.state().waiting[0].id, "handbook/how-we-work");
    assert_eq!(core.state().waiting[0].kind, "rule");
    assert_eq!(core.state().demo.person, "Ana");
    assert_eq!(core.state().news.len(), 1);
    assert_eq!(core.state().news[0].page_id.as_deref(), Some("notes/chioggia"));
    // The news page was fetched so a tap can open it.
    assert!(core.state().pages.iter().any(|page| page.id == "notes/chioggia"));

    core.dispatch(&Event::OpenItem { id: "handbook/how-we-work".into() });
    assert_eq!(core.state().screen, "item");
    let item = core.state().item.clone().expect("item opened");
    assert_eq!(item.title, "How we work here");
    assert!(item.body.iter().any(|line| line == "Say where it comes from."), "body: {:?}", item.body);
    assert!(item.body.iter().any(|line| line == "A person says yes."), "body: {:?}", item.body);
    assert!(item.properties.iter().any(|p| p.name == "Owner" && p.value == "Ana"));
    assert_eq!(item.summary, "A person says yes to changes of the handbook.");

    core.dispatch(&Event::Approve { id: "handbook/how-we-work".into() });
    assert_eq!(core.connection().status, "ready");
    assert!(core.state().waiting.is_empty(), "waiting after approve: {:?}", core.waiting_ids());
    assert_eq!(core.state().saved_story.approved, 1);
    assert_eq!(core.state().stats.approved, 1);
    assert_eq!(core.state().screen, "today");
    let toast = core.state().toast.clone().expect("toast");
    assert_eq!(toast.kind, "ok");
    assert!(toast.text.contains("Approved"));
    let bodies: Vec<String> = seen.lock().unwrap().clone();
    let decide = bodies.iter().find(|line| line.starts_with("POST /v1/do/page.decide ")).expect("decide call");
    assert!(decide.contains("\"act\":\"approve\""), "decide body: {decide}");
    assert!(decide.contains("\"saw\":1"), "decide body: {decide}");
    assert!(decide.contains("\"shown\":\"abc123\""), "decide body: {decide}");
    let state = core.state_json();
    assert!(state.contains("\"connection\""));
    assert!(!state.contains(KEY), "the key must never be in the state");
    stop(server);
}

#[test]
fn a_wrong_key_is_signed_out_and_shows_no_data() {
    let server = mock_server(|_, path, _| {
        if path.starts_with("/v1/me") {
            (401, json!({ "code": "no_key", "message": "this needs a good key" }).to_string())
        } else {
            (200, today(true))
        }
    });
    let address = server.0.clone();
    let mut core = LiveCore::new(&address, "fk_wrong", 0).expect("core accepts any key shape");
    core.refresh();
    assert_eq!(core.connection().status, "signedOut");
    assert!(core.connection().is_signed_out());
    assert!(!core.connection().retryable);
    assert_eq!(core.connection().error.as_ref().and_then(|e| e.code.as_deref()), Some("no_key"));
    assert!(core.state().waiting.is_empty());
    assert!(core.state().news.is_empty());
    stop(server);
}

#[test]
fn a_closed_port_is_offline_and_retryable() {
    let mut core = LiveCore::new("http://127.0.0.1:1", KEY, 0).expect("loopback http is allowed");
    core.refresh();
    assert_eq!(core.connection().status, "offline");
    assert!(core.connection().retryable);
    assert!(core.connection().error.as_ref().is_some_and(|error| error.kind == "offline"));
}

#[test]
fn plain_http_beyond_loopback_is_refused_before_any_call() {
    let error = LiveCore::new("http://facts.example.test", KEY, 0).map(|_| ()).unwrap_err();
    assert_eq!(error.kind, "invalid");
    assert!(error.message.contains("https"), "message: {}", error.message);
    let error = LiveCore::new("http://facts.example.test", "", 0).map(|_| ()).unwrap_err();
    assert_eq!(error.kind, "invalid");
}

#[test]
fn later_puts_the_item_aside_on_the_server() {
    let put_aside = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&put_aside);
    let seen = Arc::new(Mutex::new(String::new()));
    let log = Arc::clone(&seen);
    let server = mock_server(move |method, path, body| {
        if method == "POST" && path == "/v1/do/today.later" {
            *log.lock().unwrap() = body.to_string();
            flag.store(true, Ordering::SeqCst);
            return (200, json!({ "commit": 7, "key": "handbook/how-we-work", "version": 1 }).to_string());
        }
        match (method, path) {
            ("GET", "/v1/me") => (200, me()),
            ("GET", "/v1/today") => (200, today(!flag.load(Ordering::SeqCst))),
            ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [] }).to_string()),
            ("GET", p) if p.starts_with("/v1/today/one") => (
                200,
                json!({ "kind": "rule", "key": "handbook/how-we-work", "version": 1, "title": "How we work here", "by": "agents/writer", "at": "2026-12-30T23:03:12.115Z", "more": 0, "reaches_total": 0, "shown": "abc123" }).to_string(),
            ),
            ("GET", p) if p.starts_with("/v1/page") => (200, page()),
            _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
        }
    });
    let address = server.0.clone();
    let mut core = LiveCore::new(&address, KEY, 420).expect("live core");
    core.refresh();
    core.dispatch(&Event::OpenItem { id: "handbook/how-we-work".into() });
    core.dispatch(&Event::Later { id: "handbook/how-we-work".into() });
    assert_eq!(core.connection().status, "ready");
    assert!(core.state().waiting.is_empty());
    assert_eq!(core.state().toast.as_ref().map(|toast| toast.text.as_str()), Some("Kept for later"));
    let body = seen.lock().unwrap().clone();
    assert!(body.contains("\"offset\":420"), "later body: {body}");
    stop(server);
}

#[test]
fn capture_saves_a_page_and_opens_it() {
    let exists = Arc::new(AtomicBool::new(true));
    let saved = Arc::new(Mutex::new(String::new()));
    let flag = Arc::clone(&exists);
    let log = Arc::clone(&saved);
    let server = mock_server(move |method, path, body| {
        match (method, path) {
            ("GET", "/v1/me") => (200, me()),
            ("GET", "/v1/today") => (200, today(false)),
            ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [] }).to_string()),
            ("GET", p) if p.starts_with("/v1/page/threads") => (200, no_threads()),
            ("GET", p) if p.starts_with("/v1/page") => {
                let text = if path.contains("trial-note") {
                    "# Trial note\n\nFirst line.\n\nSecond line.\n"
                } else {
                    "# Chioggia\n\nThe price is 50.\n"
                };
                let key = if path.contains("trial-note") { "notes/trial-note-2" } else { "notes/chioggia" };
                (200, json!({ "key": key, "text": { "markdown": text, "key": key, "title": if path.contains("trial-note") { "Trial note" } else { "Chioggia" }, "by": { "person": "people/ana" }, "at": "2026-12-30T23:04:00Z", "properties": { "list": [] } }, "review": { "standing": "approved" } }).to_string())
            }
            ("POST", "/v1/do/page.save") => {
                *log.lock().unwrap() = body.to_string();
                if flag.load(Ordering::SeqCst) {
                    flag.store(false, Ordering::SeqCst);
                    (409, json!({ "code": "exists", "message": "there is already a page" }).to_string())
                } else {
                    (200, json!({ "commit": 8, "key": "notes/trial-note-2", "version": 1, "written": true }).to_string())
                }
            }
            _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
        }
    });
    let address = server.0.clone();
    let mut core = LiveCore::new(&address, KEY, 0).expect("live core");
    core.refresh();
    core.dispatch(&Event::SavePage { title: "Trial note".into(), body: "First line.\n\nSecond line.".into() });
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "page");
    assert_eq!(core.state().saved_story.added, 1);
    let page = core.state().page.clone().expect("saved page open");
    assert_eq!(page.id, "notes/trial-note-2");
    assert_eq!(page.title, "Trial note");
    assert_eq!(page.body, vec!["First line.".to_string(), "Second line.".to_string()]);
    assert!(core.state().toast.as_ref().is_some_and(|toast| toast.kind == "ok"));
    let body = saved.lock().unwrap().clone();
    assert!(body.contains("\"title\":\"Trial note\""), "save body: {body}");
    assert!(!body.contains("# Trial note"), "the title is not repeated as a heading: {body}");
    assert!(body.contains("First line."), "save body: {body}");
    stop(server);
}

#[test]
fn dates_and_markdown_are_stable() {
    assert_eq!(civil_from_days(0), (1970, 1, 1));
    assert_eq!(civil_from_days(20_454), (2026, 1, 1));
    assert_eq!(days_from_civil(2026, 12, 31), 20_818);
    assert_eq!(weekday_index(0), 4, "1970-01-01 was a Thursday");
    assert_eq!(day_label(20_818), "Thursday 31 December");
    assert_eq!(parse_iso("1970-01-01T00:00:00Z"), Some(0));
    assert_eq!(parse_iso("2026-12-30T23:01:55.29Z"), Some(20_817 * 86_400 + 23 * 3_600 + 60 + 55));
    assert_eq!(relative_when("2026-12-30T23:01:55Z", 20_817 * 86_400 + 23 * 3_600 + 60 + 55 + 120), "2 min ago");
    assert_eq!(relative_when("2026-12-30T23:01:55Z", 20_817 * 86_400 + 23 * 3_600 + 60 + 55 + 60 * 60 * 30), "yesterday");
    assert_eq!(display_person("people/ana"), "Ana");
    assert_eq!(display_person("people/ana/mai"), "Ana / Mai");
    assert_eq!(display_person("agents/writer"), "writer");
    assert_eq!(slugify("What a kilo of Chioggia costs, in EUR"), "what-a-kilo-of-chioggia-costs-in-eur");
    assert_eq!(slugify("!!!"), "note");
    let paragraphs = markdown_paragraphs("# Title\n\nFirst line\nwrapped.\n\n- A bullet\n- Another\n\nLast.\n");
    assert_eq!(paragraphs, vec!["Title", "First line wrapped.", "A bullet", "Another", "Last."]);
    assert_eq!(value_text(&json!("20")), "20");
    assert_eq!(value_text(&json!(["a", "b"])), "a, b");
    assert_eq!(value_text(&json!({ "as_is": "as written" })), "as written");
    assert_eq!(author_name(Some(&json!({ "agent": "agents/writer", "session": "s" }))), "agents/writer");
}

#[test]
fn page_comments_list_open_threads_then_resolved() {
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let log = Arc::clone(&seen);
    let server = mock_server(move |method, path, _body| {
        log.lock().unwrap().push(format!("{method} {path}"));
        match (method, path) {
            ("GET", "/v1/me") => (200, me()),
            ("GET", "/v1/today") => (200, today(false)),
            ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [] }).to_string()),
            ("GET", p) if p.starts_with("/v1/page/threads") => {
                if p.contains("resolved=true") {
                    (200, resolved_threads(vec![thread(
                        "sys/reviews/notes/chioggia/c1",
                        vec![
                            said_by("people/ana", "This price needs a source."),
                            said_by("people/ana", "Added the source now."),
                        ],
                        true,
                    )]))
                } else {
                    (200, open_threads(vec![thread(
                        "sys/reviews/notes/chioggia/c2",
                        vec![
                            said_by("people/ana", "Where is the quote?"),
                            said_by("agents/writer", "   "),
                            said_by("agents/writer", "In the source page."),
                        ],
                        false,
                    )]))
                }
            }
            ("GET", p) if p.starts_with("/v1/page") => (200, chioggia_page()),
            _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
        }
    });
    let address = server.0.clone();
    let mut core = LiveCore::new(&address, KEY, 0).expect("live core");
    core.refresh();
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "page");
    let page = core.state().page.clone().expect("page open");
    let comments: Vec<(String, String, String)> = page.comments.iter().map(|c| (c.by.clone(), c.when.clone(), c.text.clone())).collect();
    let texts: Vec<&str> = comments.iter().map(|c| c.2.as_str()).collect();
    assert_eq!(texts, vec!["Where is the quote?", "In the source page.", "This price needs a source.", "Added the source now."], "open said lines come first, then resolved: {comments:?}");
    assert!(comments.iter().all(|c| !c.1.is_empty()), "every when is non-empty: {comments:?}");
    assert_eq!(comments[0].0, "Ana");
    assert_eq!(comments[1].0, "writer");
    assert_eq!(comments[2].0, "Ana");
    // The grouped thread model: open thread first, then resolved, said in order.
    let threads = page.threads.clone();
    assert_eq!(threads.len(), 2, "open thread then resolved thread: {threads:?}");
    assert_eq!(threads[0].id, "sys/reviews/notes/chioggia/c2");
    assert!(!threads[0].resolved);
    assert!(threads[0].may_resolve);
    assert!(!threads[0].when.is_empty(), "first said line gives the thread's when");
    assert_eq!(threads[0].said.iter().map(|c| c.text.as_str()).collect::<Vec<_>>(), vec!["Where is the quote?", "In the source page."]);
    assert_eq!(threads[1].id, "sys/reviews/notes/chioggia/c1");
    assert!(threads[1].resolved);
    assert!(threads[1].may_resolve);
    assert!(!threads[1].when.is_empty());
    assert_eq!(threads[1].said.iter().map(|c| c.text.as_str()).collect::<Vec<_>>(), vec!["This price needs a source.", "Added the source now."]);
    // The state JSON carries the comments on the open page and on the cached page.
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    let json_comments = state["page"]["comments"].as_array().expect("page.comments in state JSON");
    assert_eq!(json_comments.len(), 4);
    assert_eq!(json_comments[0]["by"], "Ana");
    assert_eq!(json_comments[0]["text"], "Where is the quote?");
    assert!(json_comments[0]["when"].as_str().is_some_and(|when| !when.is_empty()), "when: {}", json_comments[0]["when"]);
    assert_eq!(json_comments[3]["text"], "Added the source now.");
    let json_threads = state["page"]["threads"].as_array().expect("page.threads in state JSON");
    assert_eq!(json_threads.len(), 2);
    assert_eq!(json_threads[0]["id"], "sys/reviews/notes/chioggia/c2");
    assert_eq!(json_threads[0]["resolved"], false);
    assert_eq!(json_threads[0]["mayResolve"], true);
    assert!(json_threads[0]["when"].as_str().is_some_and(|when| !when.is_empty()), "thread when: {}", json_threads[0]["when"]);
    assert_eq!(json_threads[0]["said"][0]["by"], "Ana");
    assert!(json_threads[0]["said"][0]["when"].as_str().is_some_and(|when| !when.is_empty()), "said when: {}", json_threads[0]["said"][0]["when"]);
    assert_eq!(json_threads[0]["said"][0]["text"], "Where is the quote?");
    assert_eq!(json_threads[0]["said"].as_array().unwrap().len(), 2);
    assert_eq!(json_threads[1]["id"], "sys/reviews/notes/chioggia/c1");
    assert_eq!(json_threads[1]["resolved"], true);
    assert_eq!(json_threads[1]["said"].as_array().unwrap().len(), 2);
    let cached = state["pages"].as_array().unwrap().iter().find(|p| p["id"] == "notes/chioggia").expect("cached page");
    assert_eq!(cached["comments"].as_array().unwrap().len(), 4);
    assert_eq!(cached["threads"].as_array().unwrap().len(), 2);
    // Open threads were asked for first, then the resolved ones.
    let requests = seen.lock().unwrap().clone();
    let threads_requests: Vec<&String> = requests.iter().filter(|line| line.contains("/v1/page/threads")).collect();
    assert_eq!(threads_requests.len(), 2, "threads requests: {threads_requests:?}");
    assert!(threads_requests[0].contains("page=notes%2Fchioggia") && !threads_requests[0].contains("resolved=true"), "first: {}", threads_requests[0]);
    assert!(threads_requests[1].contains("resolved=true"), "second: {}", threads_requests[1]);
    // Opening the same page again replaces the comments instead of duplicating them.
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    let again = core.state().page.clone().expect("page open again");
    assert_eq!(again.comments.len(), 4, "comments after a second open: {:?}", again.comments);
    assert_eq!(again.comments[0].text, "Where is the quote?");
    assert_eq!(again.threads.len(), 2, "threads after a second open: {:?}", again.threads);
    stop(server);
}

#[test]
fn a_page_opens_with_a_warning_when_threads_fail() {
    let server = mock_server(|method, path, _body| match (method, path) {
        ("GET", "/v1/me") => (200, me()),
        ("GET", "/v1/today") => (200, today(false)),
        ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [] }).to_string()),
        ("GET", p) if p.starts_with("/v1/page/threads") => (500, json!({ "code": "server", "message": "threads are down" }).to_string()),
        ("GET", p) if p.starts_with("/v1/page") => (200, chioggia_page()),
        _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
    });
    let address = server.0.clone();
    let mut core = LiveCore::new(&address, KEY, 0).expect("live core");
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(core.state().screen, "page");
    let page = core.state().page.clone().expect("page still opens");
    assert_eq!(page.id, "notes/chioggia");
    assert!(page.comments.is_empty(), "no comments when threads fail: {:?}", page.comments);
    assert_eq!(core.connection().status, "ready", "a comments failure does not go offline");
    assert!(core.connection().error.is_none());
    let toast = core.state().toast.clone().expect("warning toast");
    assert_eq!(toast.kind, "warn");
    assert_eq!(toast.text, "Comments couldn't load.");
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(state["connection"]["status"], "ready");
    assert_eq!(state["page"]["comments"], json!([]));
    stop(server);
}

#[test]
fn comments_keep_what_loaded_when_only_the_resolved_request_fails() {
    let server = mock_server(|method, path, _body| match (method, path) {
        ("GET", "/v1/me") => (200, me()),
        ("GET", "/v1/today") => (200, today(false)),
        ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [] }).to_string()),
        ("GET", p) if p.starts_with("/v1/page/threads") => {
            if p.contains("resolved=true") {
                (500, json!({ "code": "server", "message": "resolved threads are down" }).to_string())
            } else {
                (200, open_threads(vec![thread("sys/reviews/notes/chioggia/c2", vec![said_by("people/ana", "An open question.")], false)]))
            }
        }
        ("GET", p) if p.starts_with("/v1/page") => (200, chioggia_page()),
        _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
    });
    let address = server.0.clone();
    let mut core = LiveCore::new(&address, KEY, 0).expect("live core");
    core.refresh();
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(core.state().screen, "page");
    let page = core.state().page.clone().expect("page open");
    assert_eq!(page.comments.len(), 1, "the open thread still loaded: {:?}", page.comments);
    assert_eq!(page.comments[0].by, "Ana");
    assert_eq!(page.comments[0].text, "An open question.");
    assert_eq!(core.connection().status, "ready");
    assert!(core.connection().error.is_none());
    let toast = core.state().toast.clone().expect("warning toast");
    assert_eq!(toast.kind, "warn");
    assert_eq!(toast.text, "Comments couldn't load.");
    stop(server);
}

#[test]
fn refresh_picks_up_new_comments_and_reopen_does_not_duplicate() {
    let fresh = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&fresh);
    let server = mock_server(move |method, path, _body| match (method, path) {
        ("GET", "/v1/me") => (200, me()),
        ("GET", "/v1/today") => (200, today(false)),
        ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [] }).to_string()),
        ("GET", p) if p.starts_with("/v1/page/threads") => {
            if p.contains("resolved=true") {
                (200, resolved_threads(vec![thread(
                    "sys/reviews/notes/chioggia/c1",
                    vec![said_by("people/ana", "This price needs a source."), said_by("people/ana", "Added the source now.")],
                    true,
                )]))
            } else {
                let said = if flag.load(Ordering::SeqCst) {
                    vec![said_by("people/ana", "Where is the quote?"), said_by("agents/writer", "A new reply.")]
                } else {
                    vec![said_by("people/ana", "Where is the quote?")]
                };
                (200, open_threads(vec![thread("sys/reviews/notes/chioggia/c2", said, false)]))
            }
        }
        ("GET", p) if p.starts_with("/v1/page") => (200, chioggia_page()),
        _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
    });
    let address = server.0.clone();
    let mut core = LiveCore::new(&address, KEY, 0).expect("live core");
    core.refresh();
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    let texts = |core: &LiveCore| -> Vec<String> {
        core.state().page.as_ref().map(|page| page.comments.iter().map(|comment| comment.text.clone()).collect()).unwrap_or_default()
    };
    assert_eq!(texts(&core), vec!["Where is the quote?", "This price needs a source.", "Added the source now."]);
    // A new reply arrives on the server; refresh() while the page is open picks it up.
    fresh.store(true, Ordering::SeqCst);
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "page");
    assert_eq!(texts(&core), vec!["Where is the quote?", "A new reply.", "This price needs a source.", "Added the source now."]);
    let cached = core.state().pages.iter().find(|page| page.id == "notes/chioggia").expect("cached page");
    assert_eq!(cached.comments.len(), 4);
    // Back to the root and refresh again: the prefetched page keeps its comments.
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "today");
    core.refresh();
    let cached = core.state().pages.iter().find(|page| page.id == "notes/chioggia").expect("cached page after reload");
    assert_eq!(cached.comments.len(), 4, "reload kept the cached comments: {:?}", cached.comments);
    // Reopening the page shows the same comments, without duplication.
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(texts(&core), vec!["Where is the quote?", "A new reply.", "This price needs a source.", "Added the source now."]);
    stop(server);
}

#[derive(Clone)]
struct LabThread {
    id: String,
    resolved: bool,
    may_resolve: bool,
    said: Vec<(String, String, String)>,
}

/// A tiny stateful lab for the page-thread actions: one page, its threads and
/// the thread write endpoints. requests records every call for body checks.
struct ThreadLab {
    threads: Vec<LabThread>,
    requests: Vec<String>,
    reply_fails: bool,
    threads_fail: bool,
}

impl Default for ThreadLab {
    fn default() -> Self {
        Self { threads: Vec::new(), requests: Vec::new(), reply_fails: false, threads_fail: false }
    }
}

impl ThreadLab {
    fn threads_json(&self, resolved: bool) -> String {
        let list: Vec<Value> = self
            .threads
            .iter()
            .filter(|thread| thread.resolved == resolved)
            .map(|thread| {
                let mut value = json!({
                    "thread": thread.id.as_str(),
                    "about": 1,
                    "may_resolve": thread.may_resolve,
                    "said": thread.said.iter().map(|(by, at, text)| json!({ "key": thread.id.as_str(), "version": 1, "by": by.as_str(), "at": at.as_str(), "text": text.as_str() })).collect::<Vec<_>>(),
                });
                if resolved {
                    value["resolved"] = json!({ "by": "people/ana", "at": "2026-12-31T00:23:53.685Z" });
                }
                value
            })
            .collect();
        let open = self.threads.iter().filter(|thread| !thread.resolved).count();
        let resolved_count = self.threads.len() - open;
        json!({ "threads": list, "open": open, "resolved": resolved_count, "newest": self.threads.len() }).to_string()
    }
}

fn thread_lab_server(lab: Arc<Mutex<ThreadLab>>) -> (String, Arc<AtomicBool>, thread::JoinHandle<()>) {
    mock_server(move |method, path, body| {
        let mut lab = lab.lock().unwrap();
        lab.requests.push(format!("{method} {path} {body}"));
        let request: Value = serde_json::from_str(body).unwrap_or(Value::Null);
        match (method, path) {
            ("GET", "/v1/me") => (200, me()),
            ("GET", "/v1/today") => (200, today(false)),
            ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [] }).to_string()),
            ("GET", p) if p.starts_with("/v1/page/threads") => {
                if lab.threads_fail {
                    (500, json!({ "code": "server", "message": "threads are down" }).to_string())
                } else {
                    (200, lab.threads_json(p.contains("resolved=true")))
                }
            }
            ("GET", p) if p.starts_with("/v1/page") => (200, chioggia_page()),
            ("POST", "/v1/do/thread.begin") => {
                let text = request.get("text").and_then(Value::as_str).unwrap_or("").to_string();
                let id = format!("sys/reviews/notes/chioggia/c{}", lab.threads.len() + 1);
                lab.threads.push(LabThread {
                    id: id.clone(),
                    resolved: false,
                    may_resolve: true,
                    said: vec![("people/ana".into(), "2026-12-30T23:01:55.29Z".into(), text)],
                });
                (200, json!({ "thread": id }).to_string())
            }
            ("POST", "/v1/do/thread.reply") => {
                if lab.reply_fails {
                    return (500, json!({ "code": "server", "message": "reply failed" }).to_string());
                }
                let id = request.get("thread").and_then(Value::as_str).unwrap_or("");
                let text = request.get("text").and_then(Value::as_str).unwrap_or("").to_string();
                if let Some(thread) = lab.threads.iter_mut().find(|thread| thread.id == id) {
                    thread.said.push(("people/ana".into(), "2026-12-30T23:05:00.00Z".into(), text));
                    (200, json!({ "ok": true }).to_string())
                } else {
                    (404, json!({ "code": "not_found", "message": "no such thread" }).to_string())
                }
            }
            ("POST", "/v1/do/thread.resolve") => {
                let id = request.get("thread").and_then(Value::as_str).unwrap_or("");
                if let Some(thread) = lab.threads.iter_mut().find(|thread| thread.id == id) {
                    thread.resolved = true;
                    (200, json!({ "ok": true }).to_string())
                } else {
                    (404, json!({ "code": "not_found", "message": "no such thread" }).to_string())
                }
            }
            ("POST", "/v1/do/thread.open_again") => {
                let id = request.get("thread").and_then(Value::as_str).unwrap_or("");
                if let Some(thread) = lab.threads.iter_mut().find(|thread| thread.id == id) {
                    thread.resolved = false;
                    (200, json!({ "ok": true }).to_string())
                } else {
                    (404, json!({ "code": "not_found", "message": "no such thread" }).to_string())
                }
            }
            _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
        }
    })
}

fn open_chioggia(core: &mut LiveCore) {
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(core.state().screen, "page");
}

#[test]
fn page_comment_starts_a_thread_with_the_page_version() {
    let lab = Arc::new(Mutex::new(ThreadLab::default()));
    let server = thread_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_chioggia(&mut core);
    let tab = core.state().tab.clone();
    let state_json = core.dispatch_json(r#"{"type":"pageComment","text":"Where is the source for this price?"}"#);
    assert_eq!(core.connection().status, "ready");
    let state: Value = serde_json::from_str(&state_json).unwrap();
    assert_eq!(state["screen"], "page");
    assert_eq!(state["tab"], tab);
    assert_eq!(state["toast"]["kind"], "ok");
    assert_eq!(state["toast"]["text"], "Commented");
    let threads = state["page"]["threads"].as_array().expect("page.threads");
    assert_eq!(threads.len(), 1);
    assert_eq!(threads[0]["id"], "sys/reviews/notes/chioggia/c1");
    assert_eq!(threads[0]["resolved"], false);
    assert_eq!(threads[0]["mayResolve"], true);
    assert!(threads[0]["when"].as_str().is_some_and(|when| !when.is_empty()));
    assert_eq!(threads[0]["said"][0]["by"], "Ana");
    assert_eq!(threads[0]["said"][0]["text"], "Where is the source for this price?");
    assert_eq!(state["page"]["comments"].as_array().unwrap().len(), 1);
    let cached = state["pages"].as_array().unwrap().iter().find(|p| p["id"] == "notes/chioggia").expect("cached page");
    assert_eq!(cached["threads"].as_array().unwrap().len(), 1);
    let requests = lab.lock().unwrap().requests.clone();
    let begin = requests.iter().find(|line| line.starts_with("POST /v1/do/thread.begin ")).expect("thread.begin call");
    assert!(begin.contains("\"key\":\"notes/chioggia\""), "begin body: {begin}");
    assert!(begin.contains("\"saw\":1"), "begin sends the page version: {begin}");
    assert!(begin.contains("\"text\":\"Where is the source for this price?\""), "begin body: {begin}");
    stop(server);
}

#[test]
fn thread_reply_appends_to_the_open_thread() {
    let lab = Arc::new(Mutex::new(ThreadLab::default()));
    let server = thread_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_chioggia(&mut core);
    core.dispatch_json(r#"{"type":"pageComment","text":"Where is the source?"}"#);
    let thread_id = core.state().page.as_ref().expect("page").threads[0].id.clone();
    let state_json = core.dispatch_json(&json!({ "type": "threadReply", "thread": &thread_id, "text": "The market sheet." }).to_string());
    let state: Value = serde_json::from_str(&state_json).unwrap();
    assert_eq!(state["toast"]["kind"], "ok");
    assert_eq!(state["toast"]["text"], "Replied");
    assert_eq!(state["screen"], "page");
    let thread = &state["page"]["threads"][0];
    assert_eq!(thread["id"], thread_id);
    assert_eq!(thread["said"].as_array().unwrap().len(), 2);
    assert_eq!(thread["said"][1]["text"], "The market sheet.");
    assert_eq!(thread["said"][1]["by"], "Ana");
    assert_eq!(state["page"]["comments"].as_array().unwrap().len(), 2);
    let requests = lab.lock().unwrap().requests.clone();
    let reply = requests.iter().find(|line| line.starts_with("POST /v1/do/thread.reply ")).expect("thread.reply call");
    assert!(reply.contains(&format!("\"thread\":\"{thread_id}\"")), "reply body: {reply}");
    assert!(reply.contains("\"text\":\"The market sheet.\""), "reply body: {reply}");
    stop(server);
}

#[test]
fn thread_resolve_and_reopen_move_the_thread_between_lists() {
    let lab = Arc::new(Mutex::new(ThreadLab::default()));
    let server = thread_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_chioggia(&mut core);
    core.dispatch_json(r#"{"type":"pageComment","text":"Where is the source?"}"#);
    let thread_id = core.state().page.as_ref().expect("page").threads[0].id.clone();

    let resolved_json = core.dispatch_json(&json!({ "type": "threadResolve", "thread": &thread_id }).to_string());
    let resolved: Value = serde_json::from_str(&resolved_json).unwrap();
    assert_eq!(resolved["toast"]["kind"], "ok");
    assert_eq!(resolved["toast"]["text"], "Resolved");
    assert_eq!(resolved["screen"], "page");
    assert_eq!(resolved["page"]["threads"][0]["resolved"], true);
    assert_eq!(resolved["page"]["comments"].as_array().unwrap().len(), 1, "flat comments keep the resolved said line");
    let requests = lab.lock().unwrap().requests.clone();
    let resolve = requests.iter().find(|line| line.starts_with("POST /v1/do/thread.resolve ")).expect("thread.resolve call");
    assert!(resolve.contains(&format!("\"thread\":\"{thread_id}\"")), "resolve body: {resolve}");

    let reopened_json = core.dispatch_json(&json!({ "type": "threadReopen", "thread": &thread_id }).to_string());
    let reopened: Value = serde_json::from_str(&reopened_json).unwrap();
    assert_eq!(reopened["toast"]["kind"], "ok");
    assert_eq!(reopened["toast"]["text"], "Opened again");
    assert_eq!(reopened["page"]["threads"][0]["resolved"], false);
    let requests = lab.lock().unwrap().requests.clone();
    let reopen = requests.iter().find(|line| line.starts_with("POST /v1/do/thread.open_again ")).expect("thread.open_again call");
    assert!(reopen.contains(&format!("\"thread\":\"{thread_id}\"")), "reopen body: {reopen}");
    stop(server);
}

#[test]
fn empty_thread_text_is_rejected_without_a_request() {
    let lab = Arc::new(Mutex::new(ThreadLab::default()));
    let server = thread_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_chioggia(&mut core);

    let state_json = core.dispatch_json(r#"{"type":"pageComment","text":"   "}"#);
    let state: Value = serde_json::from_str(&state_json).unwrap();
    assert_eq!(state["toast"]["kind"], "warn");
    assert_eq!(state["toast"]["text"], "Write something first.");
    assert_eq!(state["screen"], "page");
    assert_eq!(state["page"]["threads"], json!([]));
    assert_eq!(state["page"]["comments"], json!([]));
    assert_eq!(state["connection"]["status"], "ready");

    let before = serde_json::to_string(&core.state().page).unwrap();
    core.dispatch_json(r#"{"type":"threadReply","thread":"sys/reviews/notes/chioggia/c1","text":" \t "}"#);
    let toast = core.state().toast.clone().expect("warn toast");
    assert_eq!(toast.kind, "warn");
    assert_eq!(toast.text, "Write something first.");
    assert_eq!(serde_json::to_string(&core.state().page).unwrap(), before, "an empty reply changes nothing");
    let requests = lab.lock().unwrap().requests.clone();
    assert!(!requests.iter().any(|line| line.contains("/v1/do/thread.")), "no thread request for empty text: {requests:?}");
    stop(server);
}

#[test]
fn thread_actions_need_an_open_page_and_unknown_thread_is_harmless() {
    let lab = Arc::new(Mutex::new(ThreadLab::default()));
    let server = thread_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    core.refresh();
    assert_eq!(core.state().screen, "today");
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"pageComment","text":"Hello"}"#);
    core.dispatch_json(r#"{"type":"threadReply","thread":"sys/reviews/notes/chioggia/c1","text":"Hi"}"#);
    core.dispatch_json(r#"{"type":"threadResolve","thread":"sys/reviews/notes/chioggia/c1"}"#);
    core.dispatch_json(r#"{"type":"threadReopen","thread":"sys/reviews/notes/chioggia/c1"}"#);
    assert_eq!(core.state_json(), before, "no page open: state unchanged");
    let requests = lab.lock().unwrap().requests.clone();
    assert!(!requests.iter().any(|line| line.contains("/v1/do/thread.")), "no thread request without an open page: {requests:?}");

    open_chioggia(&mut core);
    let unknown = "sys/reviews/notes/chioggia/does-not-exist";
    let state_json = core.dispatch_json(&json!({ "type": "threadReply", "thread": unknown, "text": "Hello?" }).to_string());
    let state: Value = serde_json::from_str(&state_json).unwrap();
    assert_eq!(state["screen"], "page");
    assert_eq!(state["toast"]["kind"], "warn");
    assert!(state["toast"]["text"].as_str().unwrap().starts_with("Couldn't reply: "), "toast: {}", state["toast"]["text"]);
    assert_eq!(state["connection"]["status"], "ready", "reachable refusal keeps the connection ready");
    assert_eq!(state["page"]["threads"], json!([]));
    assert!(core.state().page.is_some(), "the page stays open");
    stop(server);
}

#[test]
fn a_failed_reply_keeps_the_page_and_resyncs_server_truth() {
    let lab = Arc::new(Mutex::new(ThreadLab::default()));
    let server = thread_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_chioggia(&mut core);
    core.dispatch_json(r#"{"type":"pageComment","text":"Where is the source?"}"#);
    let thread_id = core.state().page.as_ref().expect("page").threads[0].id.clone();
    // Someone else adds a said line on the server while this reply is refused.
    {
        let mut lab = lab.lock().unwrap();
        lab.reply_fails = true;
        let thread = lab.threads.iter_mut().find(|thread| thread.id == thread_id).expect("thread");
        thread.said.push(("agents/writer".into(), "2026-12-30T23:02:00.00Z".into(), "A source added elsewhere.".into()));
    }
    let state_json = core.dispatch_json(&json!({ "type": "threadReply", "thread": &thread_id, "text": "My reply" }).to_string());
    let state: Value = serde_json::from_str(&state_json).unwrap();
    assert_eq!(state["screen"], "page");
    assert_eq!(state["connection"]["status"], "ready", "the server is reachable, so the connection stays ready");
    assert_eq!(state["toast"]["kind"], "warn");
    assert_eq!(state["toast"]["text"], "Couldn't reply: reply failed");
    let said = state["page"]["threads"][0]["said"].as_array().unwrap();
    assert_eq!(said.len(), 2, "resync picked up the server's said lines: {said:?}");
    assert_eq!(said[1]["text"], "A source added elsewhere.");
    assert_eq!(state["page"]["comments"].as_array().unwrap().len(), 2);
    let cached = state["pages"].as_array().unwrap().iter().find(|p| p["id"] == "notes/chioggia").expect("cached page");
    assert_eq!(cached["threads"][0]["said"].as_array().unwrap().len(), 2);
    stop(server);
}

#[test]
fn a_failed_reply_keeps_the_page_when_resync_also_fails() {
    let lab = Arc::new(Mutex::new(ThreadLab::default()));
    let server = thread_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_chioggia(&mut core);
    core.dispatch_json(r#"{"type":"pageComment","text":"Where is the source?"}"#);
    let thread_id = core.state().page.as_ref().expect("page").threads[0].id.clone();
    {
        let mut lab = lab.lock().unwrap();
        lab.reply_fails = true;
        lab.threads_fail = true;
    }
    let state_json = core.dispatch_json(&json!({ "type": "threadReply", "thread": &thread_id, "text": "My reply" }).to_string());
    let state: Value = serde_json::from_str(&state_json).unwrap();
    assert_eq!(state["screen"], "page");
    assert_eq!(state["toast"]["kind"], "warn");
    assert_eq!(state["toast"]["text"], "Couldn't reply: reply failed");
    assert_eq!(state["connection"]["status"], "server", "resync failed, so the action error is recorded");
    assert_eq!(state["page"]["threads"][0]["said"].as_array().unwrap().len(), 1, "the existing page data is kept");
    assert_eq!(core.state().page.as_ref().unwrap().threads[0].said.len(), 1);
    stop(server);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FindMode {
    Ok,
    Fail,
    SignedOut,
}

/// A tiny lab for the Search screen: the workspace, one page and /v1/find.
struct SearchLab {
    requests: Vec<String>,
    found: Vec<Value>,
    total: u64,
    complete: bool,
    find_mode: FindMode,
}

impl Default for SearchLab {
    fn default() -> Self {
        Self { requests: Vec::new(), found: Vec::new(), total: 0, complete: true, find_mode: FindMode::Ok }
    }
}

fn search_lab_server(lab: Arc<Mutex<SearchLab>>) -> (String, Arc<AtomicBool>, thread::JoinHandle<()>) {
    mock_server(move |method, path, _body| {
        let mut lab = lab.lock().unwrap();
        lab.requests.push(format!("{method} {path}"));
        match (method, path) {
            ("GET", "/v1/me") => (200, me()),
            ("GET", "/v1/today") => (200, today(false)),
            ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [] }).to_string()),
            ("GET", p) if p.starts_with("/v1/find") => match lab.find_mode {
                FindMode::Ok => (200, json!({ "found": lab.found.clone(), "total": lab.total, "complete": lab.complete }).to_string()),
                FindMode::Fail => (500, json!({ "code": "server", "message": "find is down" }).to_string()),
                FindMode::SignedOut => (401, json!({ "code": "no_key", "message": "this needs a good key" }).to_string()),
            },
            ("GET", p) if p.starts_with("/v1/page/threads") => (200, no_threads()),
            ("GET", p) if p.starts_with("/v1/page") => (200, chioggia_page()),
            _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
        }
    })
}

fn find_requests(lab: &Arc<Mutex<SearchLab>>) -> Vec<String> {
    lab.lock().unwrap().requests.iter().filter(|line| line.contains("/v1/find")).cloned().collect()
}

fn open_search(core: &mut LiveCore) {
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    core.dispatch_json(r#"{"type":"openSearch"}"#);
    assert_eq!(core.state().screen, "search");
}

fn find_words(core: &mut LiveCore, query: &str) -> Value {
    serde_json::from_str(&core.dispatch_json(&json!({ "type": "find", "query": query }).to_string())).expect("state JSON")
}

fn search_found() -> Vec<Value> {
    vec![
        json!({ "key": "notes/chioggia", "id": "F1", "version": 1, "by": { "agent": "agents/writer", "session": "s-1" }, "at": "2026-12-30T23:01:55.29Z", "title": "Chioggia", "opens": true, "line": "The price of a kilo of Chioggia is 50." }),
        json!({ "key": "notes/untitled", "by": { "person": "people/ana" }, "at": "2026-12-30T23:02:00Z", "title": "   ", "line": null }),
        json!({ "key": "notes/no-author", "title": "No author", "at": "2026-12-30T23:03:00Z", "line": "  A trimmed line.  " }),
    ]
}

#[test]
fn open_search_sets_screen_and_is_ignored_until_ready() {
    let lab = Arc::new(Mutex::new(SearchLab::default()));
    let server = search_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    // Not ready yet (status loading): openSearch and find are ignored, no request.
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openSearch"}"#);
    core.dispatch_json(r#"{"type":"find","query":"chioggia"}"#);
    assert_eq!(core.state_json(), before);
    assert!(lab.lock().unwrap().requests.is_empty(), "no request before the workspace is ready");
    // Ready, but not on search: find is ignored without a request.
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"find","query":"chioggia"}"#);
    assert_eq!(core.state_json(), before);
    assert!(find_requests(&lab).is_empty(), "find outside search makes no request");
    // Open a page and show a toast, so openSearch has something to clear.
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(core.state().screen, "page");
    core.dispatch_json(r#"{"type":"pageComment","text":"   "}"#);
    assert!(core.state().toast.is_some(), "a toast is showing before openSearch");
    let tab = core.state().tab.clone();
    let state = serde_json::from_str::<Value>(&core.dispatch_json(r#"{"type":"openSearch"}"#)).unwrap();
    assert_eq!(state["screen"], "search");
    assert_eq!(state["tab"], tab);
    assert_eq!(state["page"], Value::Null);
    assert_eq!(state["item"], Value::Null);
    assert_eq!(state["toast"], Value::Null);
    assert_eq!(state["search"], json!({ "query": "", "results": [], "total": 0, "complete": true }));
    assert!(find_requests(&lab).is_empty(), "openSearch makes no request");
    stop(server);
}

#[test]
fn find_requests_encoded_trimmed_query_and_maps_results() {
    let lab = Arc::new(Mutex::new(SearchLab { found: search_found(), total: 7, complete: false, ..Default::default() }));
    let server = search_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_search(&mut core);
    let tab = core.state().tab.clone();
    let state = find_words(&mut core, "  chioggia  ");
    assert_eq!(state["screen"], "search");
    assert_eq!(state["tab"], tab);
    assert_eq!(state["toast"], Value::Null);
    assert_eq!(state["search"]["query"], "chioggia");
    assert_eq!(state["search"]["total"], 7);
    assert_eq!(state["search"]["complete"], false);
    let results = state["search"]["results"].as_array().expect("search.results");
    assert_eq!(results.len(), 3);
    assert_eq!(results[0]["key"], "notes/chioggia");
    assert_eq!(results[0]["title"], "Chioggia");
    assert_eq!(results[0]["line"], "The price of a kilo of Chioggia is 50.");
    assert_eq!(results[0]["by"], "writer");
    assert!(results[0]["when"].as_str().is_some_and(|when| !when.is_empty()), "when: {}", results[0]["when"]);
    assert_eq!(results[1]["key"], "notes/untitled");
    assert_eq!(results[1]["title"], "notes/untitled", "blank title falls back to the key");
    assert_eq!(results[1]["line"], "", "a missing line is empty");
    assert_eq!(results[1]["by"], "Ana");
    assert_eq!(results[2]["title"], "No author");
    assert_eq!(results[2]["line"], "A trimmed line.");
    assert_eq!(results[2]["by"], "", "a missing author is empty");
    assert_eq!(find_requests(&lab), vec!["GET /v1/find?words=chioggia".to_string()]);
    // A query with a space is URL-encoded.
    find_words(&mut core, "two words");
    assert_eq!(find_requests(&lab)[1], "GET /v1/find?words=two%20words");
    // refresh() while on search keeps the screen and the existing search; it does not rerun find.
    let finds_before = find_requests(&lab).len();
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "search");
    assert_eq!(core.state().search.as_ref().map(|search| search.query.as_str()), Some("two words"));
    assert_eq!(core.state().search.as_ref().map(|search| search.results.len()), Some(3));
    assert_eq!(find_requests(&lab).len(), finds_before, "refresh does not rerun the query");
    stop(server);
}

#[test]
fn empty_find_query_clears_results_without_a_request() {
    let lab = Arc::new(Mutex::new(SearchLab { found: search_found(), total: 7, complete: true, ..Default::default() }));
    let server = search_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_search(&mut core);
    find_words(&mut core, "chioggia");
    assert_eq!(core.state().search.as_ref().map(|search| search.results.len()), Some(3));
    let count = find_requests(&lab).len();
    let state = find_words(&mut core, "   ");
    assert_eq!(find_requests(&lab).len(), count, "a whitespace query makes no request");
    assert_eq!(state["screen"], "search");
    assert_eq!(state["search"], json!({ "query": "", "results": [], "total": 0, "complete": true }));
    assert_eq!(state["toast"], Value::Null);
    stop(server);
}

#[test]
fn find_with_no_results_sets_query_and_empty_results() {
    let lab = Arc::new(Mutex::new(SearchLab { found: Vec::new(), total: 0, complete: true, ..Default::default() }));
    let server = search_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_search(&mut core);
    let state = find_words(&mut core, "zzzz");
    assert_eq!(state["screen"], "search");
    assert_eq!(state["search"], json!({ "query": "zzzz", "results": [], "total": 0, "complete": true }));
    assert_eq!(state["toast"], Value::Null);
    assert_eq!(find_requests(&lab), vec!["GET /v1/find?words=zzzz".to_string()]);
    stop(server);
}

#[test]
fn back_from_a_search_opened_page_returns_to_the_same_results() {
    let lab = Arc::new(Mutex::new(SearchLab {
        found: vec![json!({ "key": "notes/chioggia", "title": "Chioggia", "at": "2026-12-30T23:01:55.29Z", "line": "The price is 50.", "by": { "agent": "agents/writer" } })],
        total: 1,
        complete: true,
        ..Default::default()
    }));
    let server = search_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_search(&mut core);
    find_words(&mut core, "chioggia");
    let search_before = serde_json::to_string(&core.state().search).unwrap();
    let finds_before = find_requests(&lab).len();
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(core.state().screen, "page");
    assert_eq!(core.state().page.as_ref().map(|page| page.id.as_str()), Some("notes/chioggia"));
    assert_eq!(serde_json::to_string(&core.state().search).unwrap(), search_before, "opening a result keeps the search state");
    // refresh while on a page opened from search keeps the page and the return flag.
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "page");
    assert_eq!(core.state().page.as_ref().map(|page| page.id.as_str()), Some("notes/chioggia"));
    let page_requests_before_back = lab.lock().unwrap().requests.iter().filter(|line| line.contains("/v1/page")).count();
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "search");
    assert!(core.state().page.is_none());
    assert_eq!(serde_json::to_string(&core.state().search).unwrap(), search_before, "Back restores the same query/results");
    assert_eq!(find_requests(&lab).len(), finds_before, "Back does not rerun the query");
    let page_requests_after_back = lab.lock().unwrap().requests.iter().filter(|line| line.contains("/v1/page")).count();
    assert_eq!(page_requests_after_back, page_requests_before_back, "Back does not refetch the page or threads");
    // A second Back goes to the root of the tab and clears search.
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "today");
    assert!(core.state().search.is_none());
    stop(server);
}

#[test]
fn tab_and_reset_clear_search_and_return_to_root() {
    let lab = Arc::new(Mutex::new(SearchLab { found: search_found(), total: 7, complete: true, ..Default::default() }));
    let server = search_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_search(&mut core);
    find_words(&mut core, "chioggia");
    core.dispatch(&Event::Tab { tab: "inbox".into() });
    assert_eq!(core.state().screen, "inbox");
    assert_eq!(core.state().tab, "inbox");
    assert!(core.state().search.is_none());
    assert!(core.state().page.is_none());
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "inbox", "Back from the root stays there");
    // Reset while on search lands on the root of the tab and clears search.
    core.dispatch(&Event::Tab { tab: "today".into() });
    open_search(&mut core);
    find_words(&mut core, "chioggia");
    core.dispatch(&Event::Reset);
    assert_eq!(core.state().screen, "today");
    assert_eq!(core.state().tab, "today");
    assert!(core.state().search.is_none());
    assert_eq!(core.state().toast.as_ref().map(|toast| toast.kind.as_str()), Some("info"));
    // Tab from a page opened from search also clears search and lands on the tab root.
    open_search(&mut core);
    find_words(&mut core, "chioggia");
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(core.state().screen, "page");
    core.dispatch(&Event::Tab { tab: "inbox".into() });
    assert_eq!(core.state().screen, "inbox");
    assert!(core.state().search.is_none());
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "inbox", "Back no longer returns to search after Tab");
    stop(server);
}

#[test]
fn failed_find_warns_and_keeps_previous_search_then_signed_out_clears() {
    let lab = Arc::new(Mutex::new(SearchLab { found: search_found(), total: 7, complete: true, ..Default::default() }));
    let server = search_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_search(&mut core);
    find_words(&mut core, "chioggia");
    assert_eq!(core.state().search.as_ref().map(|search| search.results.len()), Some(3));
    lab.lock().unwrap().find_mode = FindMode::Fail;
    let state = find_words(&mut core, "price");
    assert_eq!(state["screen"], "search", "a failed search stays on search");
    assert_eq!(state["search"]["query"], "chioggia", "the previous search value is kept");
    assert_eq!(state["search"]["results"].as_array().unwrap().len(), 3);
    assert_eq!(state["toast"]["kind"], "warn");
    assert_eq!(state["toast"]["text"], "Couldn't search: find is down");
    assert_eq!(state["connection"]["status"], "server");
    assert_eq!(state["connection"]["error"]["code"], "server");
    // Not ready now: openSearch is ignored silently.
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openSearch"}"#);
    assert_eq!(core.state_json(), before);
    // A signed-out find clears the workspace and goes to Today, with the warn toast.
    lab.lock().unwrap().find_mode = FindMode::SignedOut;
    let state = find_words(&mut core, "price");
    assert_eq!(state["screen"], "today");
    assert_eq!(state["search"], Value::Null);
    assert_eq!(state["connection"]["status"], "signedOut");
    assert_eq!(state["toast"]["kind"], "warn");
    assert_eq!(state["toast"]["text"], "Couldn't search: this needs a good key");
    // Still not ready after signing out: openSearch is ignored.
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openSearch"}"#);
    assert_eq!(core.state_json(), before);
    stop(server);
}

#[test]
fn fixture_state_json_has_search_null() {
    let core = factkeep_mobile_core::app::AppCore::new(include_str!("../../mvp/fixture.json")).expect("fixture");
    let state: Value = serde_json::from_str(&core.state_json()).expect("fixture state JSON");
    assert_eq!(state["search"], Value::Null, "fixture state has search: null");
    assert!(state["pages"].as_array().unwrap().iter().all(|page| page["threads"] == json!([])));
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum JournalMode {
    Ok,
    Fail,
    SignedOut,
}

/// A tiny lab for the Journal screen: the workspace, one page and /v1/journal.
struct JournalLab {
    requests: Vec<String>,
    entries: Vec<Value>,
    complete: bool,
    mode: JournalMode,
}

impl Default for JournalLab {
    fn default() -> Self {
        Self { requests: Vec::new(), entries: Vec::new(), complete: true, mode: JournalMode::Ok }
    }
}

fn journal_lab_server(lab: Arc<Mutex<JournalLab>>) -> (String, Arc<AtomicBool>, thread::JoinHandle<()>) {
    mock_server(move |method, path, _body| {
        let mut lab = lab.lock().unwrap();
        lab.requests.push(format!("{method} {path}"));
        match (method, path) {
            ("GET", "/v1/me") => (200, me()),
            ("GET", "/v1/today") => (200, today(false)),
            ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [] }).to_string()),
            ("GET", p) if p.starts_with("/v1/journal") => match lab.mode {
                JournalMode::Ok => (200, json!({ "entries": lab.entries.clone(), "complete": lab.complete, "upto": 4 }).to_string()),
                JournalMode::Fail => (500, json!({ "code": "server", "message": "journal is down" }).to_string()),
                JournalMode::SignedOut => (401, json!({ "code": "no_key", "message": "this needs a good key" }).to_string()),
            },
            ("GET", p) if p.starts_with("/v1/page/threads") => (200, no_threads()),
            ("GET", p) if p.starts_with("/v1/page") => (200, chioggia_page()),
            _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
        }
    })
}

fn journal_requests(lab: &Arc<Mutex<JournalLab>>) -> Vec<String> {
    lab.lock().unwrap().requests.iter().filter(|line| line.contains("/v1/journal")).cloned().collect()
}

fn journal_entry(at: &str, by: &str, act: &str, title: &str, rest: Value) -> Value {
    let mut value = json!({ "at": at, "by": by, "act": act, "title": title });
    if let Value::Object(fields) = rest {
        for (key, field) in fields {
            value[key.as_str()] = field;
        }
    }
    value
}

fn iso_at(epoch: i64) -> String {
    let days = epoch.div_euclid(86_400);
    let secs = epoch.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z", secs / 3600, (secs % 3600) / 60, secs % 60)
}

fn open_journal(core: &mut LiveCore) {
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    core.dispatch_json(r#"{"type":"openJournal"}"#);
    assert_eq!(core.state().screen, "journal");
}

#[test]
fn open_journal_maps_entries_and_clears_search() {
    let now = now_secs();
    let offset: i32 = 420;
    let local_today = (now + i64::from(offset) * 60).div_euclid(86_400);
    let (current_year, _, _) = civil_from_days(local_today);
    let (earlier_year, earlier_month, earlier_day) = civil_from_days(local_today - 3);
    let earlier_label = if earlier_year == current_year {
        format!("{earlier_day} {}", MONTHS[(earlier_month - 1) as usize])
    } else {
        format!("{earlier_day} {} {earlier_year}", MONTHS[(earlier_month - 1) as usize])
    };
    let other_year = current_year - 1;
    let other_label = format!("2 January {other_year}");
    let today_at = iso_at(now);
    let yesterday_at = iso_at(now - 86_400);
    let earlier_at = iso_at(now - 3 * 86_400);
    let other_at = format!("{other_year}-01-02T12:00:00Z");
    let entries = vec![
        journal_entry(&today_at, "people/ana", "did", "How we work here", json!({ "pages": [{"key": "handbook/how-we-work", "version": 1}], "judged": "approved", "called": {"handbook/how-we-work": "How we work here"} })),
        journal_entry(&today_at, "agents/writer", "did", "How we work here", json!({ "pages": [{"key": "handbook/how-we-work", "version": 1}] })),
        journal_entry(&yesterday_at, "agents/writer", "did", "Chioggia", json!({ "pages": [{"key": "notes/chioggia", "version": 1}] })),
        journal_entry(&earlier_at, "people/ana", "did", "price/chioggia", json!({ "pages": [{"key": "price/chioggia", "version": 1}] })),
        journal_entry(&other_at, "people/ana", "learned", "Older thing", json!({})),
    ];
    let lab = Arc::new(Mutex::new(JournalLab { entries, complete: false, ..Default::default() }));
    let server = journal_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, offset).expect("live core");
    // Not ready yet: openJournal is ignored silently, no request.
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openJournal"}"#);
    assert_eq!(core.state_json(), before);
    assert!(lab.lock().unwrap().requests.is_empty(), "no request before ready");
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    core.dispatch_json(r#"{"type":"openSearch"}"#);
    assert_eq!(core.state().screen, "search");
    assert!(core.state().search.is_some());
    let tab = core.state().tab.clone();
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openJournal"}"#)).unwrap();
    assert_eq!(state["screen"], "journal");
    assert_eq!(state["tab"], tab);
    assert_eq!(state["item"], Value::Null);
    assert_eq!(state["page"], Value::Null);
    assert_eq!(state["toast"], Value::Null);
    assert_eq!(state["search"], Value::Null, "openJournal clears search");
    assert_eq!(state["journal"]["complete"], false);
    let rows = state["journal"]["entries"].as_array().expect("journal.entries");
    assert_eq!(rows.len(), 5, "entries stay in server order");
    assert_eq!(rows[0]["sentence"], "You approved How we work here");
    assert_eq!(rows[0]["by"], "Ana");
    assert_eq!(rows[0]["act"], "did");
    assert_eq!(rows[0]["title"], "How we work here");
    assert_eq!(rows[0]["pageKey"], "handbook/how-we-work");
    assert_eq!(rows[0]["day"], "Today");
    assert!(rows[0]["when"].as_str().is_some_and(|when| !when.is_empty()), "when: {}", rows[0]["when"]);
    assert_eq!(rows[1]["sentence"], "writer wrote How we work here");
    assert_eq!(rows[1]["by"], "writer");
    assert_eq!(rows[1]["pageKey"], "handbook/how-we-work");
    assert_eq!(rows[1]["day"], "Today");
    assert_eq!(rows[2]["sentence"], "writer wrote Chioggia");
    assert_eq!(rows[2]["day"], "Yesterday");
    assert_eq!(rows[2]["pageKey"], "notes/chioggia");
    assert_eq!(rows[3]["sentence"], "You wrote price/chioggia");
    assert_eq!(rows[3]["by"], "Ana");
    assert_eq!(rows[3]["day"], earlier_label);
    assert_eq!(rows[3]["pageKey"], "price/chioggia");
    assert_eq!(rows[4]["sentence"], "You learned: Older thing");
    assert_eq!(rows[4]["act"], "learned");
    assert_eq!(rows[4]["day"], other_label);
    assert_eq!(rows[4]["pageKey"], "");
    let mut ids: Vec<&str> = rows.iter().map(|row| row["id"].as_str().expect("id")).collect();
    assert!(ids.iter().all(|id| !id.is_empty()));
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 5, "ids are unique within the list");
    assert_eq!(journal_requests(&lab).len(), 1);
    // openSearch clears the journal, and openJournal clears search again.
    core.dispatch_json(r#"{"type":"openSearch"}"#);
    assert_eq!(core.state().screen, "search");
    assert!(core.state().journal.is_none(), "openSearch clears the journal");
    assert!(core.state().search.is_some());
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openJournal"}"#)).unwrap();
    assert_eq!(state["screen"], "journal");
    assert_eq!(state["search"], Value::Null);
    assert!(core.state().journal.is_some());
    stop(server);
}

#[test]
fn journal_sentences_cover_the_mapped_actions() {
    let at = iso_at(now_secs());
    let entries = vec![
        journal_entry(&at, "agents/writer", "did", "Handbook", json!({ "pages": [{"key": "handbook/how-we-work", "version": 1}] })),
        journal_entry(&at, "agents/writer", "did", "Handbook", json!({ "pages": [{"key": "handbook/how-we-work", "version": 2}] })),
        journal_entry(&at, "people/ana", "did", "Handbook", json!({ "pages": [{"key": "handbook/how-we-work", "version": 1}], "judged": "approved" })),
        journal_entry(&at, "people/ana", "did", "Handbook", json!({ "pages": [{"key": "handbook/how-we-work", "version": 1}], "judged": "refused" })),
        journal_entry(&at, "agents/writer", "did", "Handbook", json!({ "pages": [{"key": "handbook/how-we-work", "version": 1}], "judged": "let_on" })),
        journal_entry(&at, "agents/writer", "did", "Handbook", json!({ "pages": [{"key": "handbook/how-we-work", "version": 1}], "words": "about this." })),
        journal_entry(&at, "people/ana", "not_sure", "Handbook", json!({ "words": "whether it is right" })),
        journal_entry(&at, "agents/writer", "not_sure", "Handbook", json!({})),
        journal_entry(&at, "agents/writer", "learned", "Handbook", json!({})),
        journal_entry(&at, "agents/writer", "did", "Handbook", json!({ "task": "sys/tasks/one" })),
        journal_entry(&at, "agents/writer", "did", "A question", json!({ "under": "handbook/how-we-work", "called": {"handbook/how-we-work": "How we work here"} })),
        journal_entry(&at, "agents/writer", "did", "A question", json!({ "under": "sys/folders/shop", "pages": [{"key": "notes/x", "version": 1}] })),
        journal_entry(&at, "agents/writer", "did", "Old note", json!({ "pages": [{"key": "notes/old", "version": 2}], "trashed": true })),
        journal_entry(&at, "agents/writer", "did", "Shop list", json!({ "pages": [{"key": "notes/shop-list", "version": 1}], "folder": "sys/folders/shop" })),
        journal_entry(&at, "agents/writer", "did", "Shop list", json!({ "pages": [{"key": "notes/shop-list", "version": 2}], "folder": "sys/folders/shop" })),
        journal_entry(&at, "agents/writer", "did", "Shop", json!({ "pages": [{"key": "notes/a", "version": 1}, {"key": "notes/b", "version": 1}], "folder": "sys/folders/shop" })),
        journal_entry(&at, "agents/writer", "did", "Shop", json!({ "pages": [{"key": "notes/a", "version": 1}, {"key": "notes/b", "version": 2}], "folder": "sys/folders/shop" })),
        journal_entry(&at, "agents/writer", "did", "A note", json!({ "words": "did a thing" })),
        journal_entry(&at, "agents/writer", "did", "A note", json!({})),
        journal_entry(&at, "agents/writer", "did", "   ", json!({ "pages": [{"key": "notes/foo", "version": 1}], "called": {"notes/foo": "Foo Called"} })),
        journal_entry(&at, "agents/writer", "did", "", json!({ "pages": [{"key": "handbook/bare", "version": 1}] })),
        journal_entry(&at, "agents/writer", "did", "Waiting thing", json!({ "pages": [{"key": "notes/waiting", "version": 1}], "judged": "waiting", "words": "some words" })),
        journal_entry(&at, "", "did", "Anon", json!({ "pages": [{"key": "notes/anon", "version": 1}] })),
    ];
    let lab = Arc::new(Mutex::new(JournalLab { entries, complete: true, ..Default::default() }));
    let server = journal_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_journal(&mut core);
    let journal = core.state().journal.clone().expect("journal");
    let sentences: Vec<&str> = journal.entries.iter().map(|entry| entry.sentence.as_str()).collect();
    let expected = vec![
        "writer wrote Handbook",
        "writer changed Handbook",
        "You approved Handbook",
        "You refused Handbook",
        "writer let the work go on with Handbook, which is not signed yet",
        "writer said about Handbook",
        "You are not sure: whether it is right",
        "writer is not sure: Handbook",
        "writer learned: Handbook",
        "writer finished Handbook",
        "writer answered a question under How we work here",
        "writer answered a question under shop",
        "writer moved Old note to the trash",
        "Brought in Shop list from shop",
        "Shop list changed in shop",
        "Brought in 2 pages from shop",
        "2 pages changed in shop",
        "writer did a thing",
        "writer A note",
        "writer wrote Foo Called",
        "writer wrote bare",
        "writer wrote Waiting thing",
        "Someone wrote Anon",
    ];
    assert_eq!(sentences, expected);
    assert_eq!(journal.entries[10].page_key, "handbook/how-we-work", "under sets page_key");
    assert_eq!(journal.entries[11].page_key, "sys/folders/shop", "under sets page_key even without called");
    assert_eq!(journal.entries[17].page_key, "", "no pages and no under -> empty page_key");
    assert_eq!(journal.entries[19].title, "Foo Called", "blank title falls back to called[first key]");
    assert_eq!(journal.entries[19].page_key, "notes/foo");
    assert_eq!(journal.entries[20].title, "bare", "blank title falls back to the key's last segment");
    assert_eq!(journal.entries[6].act, "not_sure");
    assert_eq!(journal.entries[8].act, "learned");
    assert_eq!(journal.entries[0].by, "writer");
    assert_eq!(journal.entries[2].by, "Ana");
    assert_eq!(journal.entries[22].by, "", "an absent author has an empty by");
    stop(server);
}

#[test]
fn back_from_a_journal_opened_page_returns_to_the_same_journal() {
    let at = iso_at(now_secs());
    let lab = Arc::new(Mutex::new(JournalLab {
        entries: vec![
            journal_entry(&at, "agents/writer", "did", "Chioggia", json!({ "pages": [{"key": "notes/chioggia", "version": 1}] })),
            journal_entry(&at, "agents/writer", "did", "How we work here", json!({ "pages": [{"key": "handbook/how-we-work", "version": 1}] })),
        ],
        complete: true,
        ..Default::default()
    }));
    let server = journal_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_journal(&mut core);
    let journal_before = serde_json::to_string(&core.state().journal).unwrap();
    let journal_calls = journal_requests(&lab).len();
    assert_eq!(journal_calls, 1);
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(core.state().screen, "page");
    assert_eq!(core.state().page.as_ref().map(|page| page.id.as_str()), Some("notes/chioggia"));
    assert_eq!(serde_json::to_string(&core.state().journal).unwrap(), journal_before, "opening an entry keeps the journal");
    let page_calls_before_back = lab.lock().unwrap().requests.iter().filter(|line| line.contains("/v1/page")).count();
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "journal");
    assert!(core.state().page.is_none());
    assert_eq!(serde_json::to_string(&core.state().journal).unwrap(), journal_before, "Back restores the same journal rows");
    assert_eq!(journal_requests(&lab).len(), journal_calls, "Back does not refetch the journal");
    assert_eq!(lab.lock().unwrap().requests.iter().filter(|line| line.contains("/v1/page")).count(), page_calls_before_back, "Back does not refetch the page");
    // A second Back goes to the root of the tab and clears the journal.
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "today");
    assert!(core.state().journal.is_none());
    stop(server);
}

#[test]
fn tab_reset_and_signout_clear_the_journal_and_return_to_root() {
    let at = iso_at(now_secs());
    let lab = Arc::new(Mutex::new(JournalLab {
        entries: vec![journal_entry(&at, "agents/writer", "did", "Chioggia", json!({ "pages": [{"key": "notes/chioggia", "version": 1}] }))],
        complete: true,
        ..Default::default()
    }));
    let server = journal_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_journal(&mut core);
    core.dispatch(&Event::Tab { tab: "inbox".into() });
    assert_eq!(core.state().screen, "inbox");
    assert_eq!(core.state().tab, "inbox");
    assert!(core.state().journal.is_none());
    assert!(core.state().page.is_none());
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "inbox", "Back from a tab root stays there");
    // Reset while on the journal lands on the root of the tab and clears it.
    core.dispatch(&Event::Tab { tab: "today".into() });
    open_journal(&mut core);
    core.dispatch(&Event::Reset);
    assert_eq!(core.state().screen, "today");
    assert_eq!(core.state().tab, "today");
    assert!(core.state().journal.is_none());
    assert_eq!(core.state().toast.as_ref().map(|toast| toast.kind.as_str()), Some("info"));
    // Tab from a page opened from the journal clears the journal and lands on the tab root.
    open_journal(&mut core);
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(core.state().screen, "page");
    core.dispatch(&Event::Tab { tab: "inbox".into() });
    assert_eq!(core.state().screen, "inbox");
    assert!(core.state().journal.is_none());
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "inbox", "Back no longer returns to the journal after Tab");
    // SignOut clears the journal and lands on Today.
    core.dispatch(&Event::Tab { tab: "today".into() });
    open_journal(&mut core);
    core.dispatch(&Event::SignOut);
    assert_eq!(core.state().screen, "today");
    assert!(core.state().journal.is_none());
    assert_eq!(core.connection().status, "signedOut");
    stop(server);
}

#[test]
fn failed_journal_warns_and_keeps_the_screen_and_old_journal() {
    let at = iso_at(now_secs());
    let lab = Arc::new(Mutex::new(JournalLab {
        entries: vec![journal_entry(&at, "agents/writer", "did", "Chioggia", json!({ "pages": [{"key": "notes/chioggia", "version": 1}] }))],
        complete: true,
        ..Default::default()
    }));
    let server = journal_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    lab.lock().unwrap().mode = JournalMode::Fail;
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openJournal"}"#)).unwrap();
    assert_eq!(state["screen"], "today", "a failed journal from Today stays on Today");
    assert_eq!(state["journal"], Value::Null);
    assert_eq!(state["toast"]["kind"], "warn");
    assert_eq!(state["toast"]["text"], "Couldn't open the journal: journal is down");
    assert_eq!(state["connection"]["status"], "server");
    // Not ready now: openJournal is ignored silently.
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openJournal"}"#);
    assert_eq!(core.state_json(), before);
    // On the journal, a failed reload keeps the old journal and stays on the journal.
    lab.lock().unwrap().mode = JournalMode::Ok;
    open_journal(&mut core);
    let journal_before = serde_json::to_string(&core.state().journal).unwrap();
    lab.lock().unwrap().mode = JournalMode::Fail;
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openJournal"}"#)).unwrap();
    assert_eq!(state["screen"], "journal");
    assert_eq!(serde_json::to_string(&core.state().journal).unwrap(), journal_before, "a failed reload keeps the old journal");
    assert_eq!(state["toast"]["text"], "Couldn't open the journal: journal is down");
    // A signed-out journal call clears the workspace and goes to Today.
    lab.lock().unwrap().mode = JournalMode::SignedOut;
    core.refresh();
    assert_eq!(core.state().screen, "journal");
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openJournal"}"#)).unwrap();
    assert_eq!(state["screen"], "today");
    assert_eq!(state["journal"], Value::Null);
    assert_eq!(state["connection"]["status"], "signedOut");
    assert_eq!(state["toast"]["text"], "Couldn't open the journal: this needs a good key");
    let journal_before = core.state_json();
    core.dispatch_json(r#"{"type":"openJournal"}"#);
    assert_eq!(core.state_json(), journal_before, "openJournal is ignored when not ready");
    stop(server);
}

#[test]
fn refresh_keeps_the_journal_and_the_journal_return_flag() {
    let at = iso_at(now_secs());
    let lab = Arc::new(Mutex::new(JournalLab {
        entries: vec![
            journal_entry(&at, "agents/writer", "did", "Chioggia", json!({ "pages": [{"key": "notes/chioggia", "version": 1}] })),
            journal_entry(&at, "agents/writer", "did", "How we work here", json!({ "pages": [{"key": "handbook/how-we-work", "version": 1}] })),
        ],
        complete: true,
        ..Default::default()
    }));
    let server = journal_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_journal(&mut core);
    let journal_before = serde_json::to_string(&core.state().journal).unwrap();
    let journal_calls = journal_requests(&lab).len();
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "journal");
    assert_eq!(serde_json::to_string(&core.state().journal).unwrap(), journal_before, "refresh keeps the journal");
    assert_eq!(journal_requests(&lab).len(), journal_calls, "refresh on the journal does not refetch it");
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(core.state().screen, "page");
    core.refresh();
    assert_eq!(core.state().screen, "page", "refresh keeps a page opened from the journal");
    assert_eq!(core.state().page.as_ref().map(|page| page.id.as_str()), Some("notes/chioggia"));
    assert_eq!(serde_json::to_string(&core.state().journal).unwrap(), journal_before);
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "journal");
    assert_eq!(serde_json::to_string(&core.state().journal).unwrap(), journal_before);
    stop(server);
}

#[test]
fn fixture_state_json_has_journal_null() {
    let core = factkeep_mobile_core::app::AppCore::new(include_str!("../../mvp/fixture.json")).expect("fixture");
    let state: Value = serde_json::from_str(&core.state_json()).expect("fixture state JSON");
    assert_eq!(state["journal"], Value::Null, "fixture state has journal: null");
    assert_eq!(state["search"], Value::Null);
}

#[test]
fn open_journal_on_the_journal_reloads_entries() {
    let at = iso_at(now_secs());
    let lab = Arc::new(Mutex::new(JournalLab {
        entries: vec![journal_entry(&at, "agents/writer", "did", "First", json!({ "pages": [{"key": "notes/first", "version": 1}] }))],
        complete: true,
        ..Default::default()
    }));
    let server = journal_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_journal(&mut core);
    assert_eq!(core.state().journal.as_ref().map(|journal| journal.entries.len()), Some(1));
    {
        let mut lab = lab.lock().unwrap();
        lab.entries.insert(0, journal_entry(&at, "people/ana", "did", "Second", json!({ "pages": [{"key": "notes/second", "version": 1}] })));
        lab.complete = false;
    }
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openJournal"}"#)).unwrap();
    assert_eq!(state["screen"], "journal");
    assert_eq!(state["journal"]["entries"].as_array().unwrap().len(), 2);
    assert_eq!(state["journal"]["entries"][0]["sentence"], "You wrote Second");
    assert_eq!(state["journal"]["entries"][1]["sentence"], "writer wrote First");
    assert_eq!(state["journal"]["complete"], false);
    assert_eq!(journal_requests(&lab).len(), 2, "openJournal on the journal refetches");
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "today");
    assert!(core.state().journal.is_none());
    stop(server);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GraphMode {
    Ok,
    Fail,
    SignedOut,
}

/// A tiny lab for the Graph screen: the workspace, one page per kind and /v1/graph.
struct GraphLab {
    requests: Vec<String>,
    graph: Value,
    mode: GraphMode,
}

impl Default for GraphLab {
    fn default() -> Self {
        Self { requests: Vec::new(), graph: json!({ "things": [], "lines": [], "total": 0, "complete": true }), mode: GraphMode::Ok }
    }
}

fn graph_lab_server(lab: Arc<Mutex<GraphLab>>) -> (String, Arc<AtomicBool>, thread::JoinHandle<()>) {
    mock_server(move |method, path, _body| {
        let mut lab = lab.lock().unwrap();
        lab.requests.push(format!("{method} {path}"));
        match (method, path) {
            ("GET", "/v1/me") => (200, me()),
            ("GET", "/v1/today") => (200, today(false)),
            ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [] }).to_string()),
            ("GET", p) if p.starts_with("/v1/journal") => (200, json!({ "entries": [], "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/graph") => match lab.mode {
                GraphMode::Ok => (200, lab.graph.clone().to_string()),
                GraphMode::Fail => (500, json!({ "code": "server", "message": "graph is down" }).to_string()),
                GraphMode::SignedOut => (401, json!({ "code": "no_key", "message": "this needs a good key" }).to_string()),
            },
            ("GET", p) if p.starts_with("/v1/page/threads") => (200, no_threads()),
            ("GET", p) if p.starts_with("/v1/page") => (200, if p.contains("handbook") { page() } else { chioggia_page() }),
            _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
        }
    })
}

fn graph_requests(lab: &Arc<Mutex<GraphLab>>) -> Vec<String> {
    lab.lock().unwrap().requests.iter().filter(|line| line.contains("/v1/graph")).cloned().collect()
}

fn open_graph(core: &mut LiveCore) {
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    core.dispatch_json(r#"{"type":"openGraph"}"#);
    assert_eq!(core.state().screen, "graph");
}

fn graph_fixture() -> Value {
    json!({
        "things": [
            { "key": "agents/writer", "title": "writer", "kind": "agent", "place": "agents" },
            { "key": "handbook/how-we-work", "title": "How we work here", "kind": "page", "place": "handbook", "standing": "approved" },
            { "key": "notes/chioggia", "title": "Chioggia", "kind": "page", "place": "notes", "standing": "nobody" },
            { "key": "people/ana", "title": "ana", "kind": "person", "place": "people" },
            { "key": "price/chioggia", "title": "chioggia", "kind": "value", "place": "price", "standing": "nobody", "value": "50" },
            { "key": "notes/untitled", "title": "   ", "kind": "", "place": "" }
        ],
        "lines": [
            { "from": 1, "to": 0, "kind": "made" },
            { "from": 1, "to": 3, "kind": "approved" },
            { "from": 2, "to": 0, "kind": "made" },
            { "from": 4, "to": 3, "kind": "made" },
            { "from": 2, "to": 1, "kind": "rests" },
            { "from": 4, "to": 1, "kind": "links" },
            { "from": 1, "to": 0, "kind": "made", "behind": true },
            { "from": 0, "to": 4, "kind": "weird" },
            { "from": 99, "to": 0, "kind": "made" },
            { "from": 1, "to": 99, "kind": "made" }
        ],
        "total": 6,
        "complete": false,
        "upto": 4
    })
}

#[test]
fn open_graph_maps_things_lines_and_clears_search_journal() {
    let lab = Arc::new(Mutex::new(GraphLab { graph: graph_fixture(), ..Default::default() }));
    let server = graph_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    // Not ready yet: openGraph is ignored silently, no request.
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openGraph"}"#);
    assert_eq!(core.state_json(), before);
    assert!(lab.lock().unwrap().requests.is_empty(), "no request before ready");
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    core.dispatch_json(r#"{"type":"openSearch"}"#);
    assert!(core.state().search.is_some());
    let tab = core.state().tab.clone();
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openGraph"}"#)).unwrap();
    assert_eq!(state["screen"], "graph");
    assert_eq!(state["tab"], tab);
    assert_eq!(state["item"], Value::Null);
    assert_eq!(state["page"], Value::Null);
    assert_eq!(state["toast"], Value::Null);
    assert_eq!(state["search"], Value::Null, "openGraph clears search");
    assert_eq!(state["journal"], Value::Null);
    assert_eq!(state["graph"]["total"], 6);
    assert_eq!(state["graph"]["complete"], false);
    let things = state["graph"]["things"].as_array().expect("graph.things");
    assert_eq!(things.len(), 6);
    assert_eq!(things[0]["key"], "agents/writer");
    assert_eq!(things[0]["title"], "writer");
    assert_eq!(things[0]["kind"], "agent");
    assert_eq!(things[0]["place"], "agents");
    assert_eq!(things[0]["standing"], "");
    assert_eq!(things[0]["value"], "");
    assert_eq!(things[0]["pageKey"], "");
    assert_eq!(things[1]["key"], "handbook/how-we-work");
    assert_eq!(things[1]["title"], "How we work here");
    assert_eq!(things[1]["kind"], "page");
    assert_eq!(things[1]["place"], "handbook");
    assert_eq!(things[1]["standing"], "approved");
    assert_eq!(things[1]["value"], "");
    assert_eq!(things[1]["pageKey"], "handbook/how-we-work");
    assert_eq!(things[2]["kind"], "page");
    assert_eq!(things[2]["standing"], "nobody");
    assert_eq!(things[2]["pageKey"], "notes/chioggia");
    assert_eq!(things[3]["key"], "people/ana");
    assert_eq!(things[3]["kind"], "person");
    assert_eq!(things[3]["standing"], "");
    assert_eq!(things[3]["pageKey"], "");
    assert_eq!(things[4]["key"], "price/chioggia");
    assert_eq!(things[4]["kind"], "value");
    assert_eq!(things[4]["value"], "50");
    assert_eq!(things[4]["standing"], "nobody");
    assert_eq!(things[4]["pageKey"], "");
    assert_eq!(things[5]["key"], "notes/untitled");
    assert_eq!(things[5]["title"], "untitled", "blank title falls back to the key's last segment");
    assert_eq!(things[5]["kind"], "page", "blank kind falls back to page");
    assert_eq!(things[5]["place"], "notes", "blank place falls back to the key's first segment");
    assert_eq!(things[5]["pageKey"], "notes/untitled");
    let lines = state["graph"]["lines"].as_array().expect("graph.lines");
    assert_eq!(lines.len(), 8, "out-of-range lines are skipped: {lines:?}");
    let sentences: Vec<&str> = lines.iter().map(|line| line["sentence"].as_str().unwrap()).collect();
    assert_eq!(
        sentences,
        vec![
            "How we work here was made by writer",
            "How we work here was approved by Ana",
            "Chioggia was made by writer",
            "price/chioggia was made by Ana",
            "Chioggia rests on How we work here",
            "price/chioggia links to How we work here",
            "How we work here was made by writer (older version)",
            "writer is tied to price/chioggia",
        ]
    );
    assert_eq!(lines[0]["kind"], "made");
    assert_eq!(lines[0]["fromKey"], "handbook/how-we-work");
    assert_eq!(lines[0]["fromTitle"], "How we work here");
    assert_eq!(lines[0]["toKey"], "agents/writer");
    assert_eq!(lines[0]["toTitle"], "writer");
    assert_eq!(lines[0]["behind"], false);
    assert_eq!(lines[6]["behind"], true);
    assert_eq!(lines[6]["id"], "handbook/how-we-work|agents/writer|made#2");
    assert_eq!(lines[7]["kind"], "weird");
    assert_eq!(lines[7]["id"], "agents/writer|price/chioggia|weird");
    let mut ids: Vec<&str> = lines.iter().map(|line| line["id"].as_str().expect("line id")).collect();
    let count = ids.len();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), count, "line ids are unique within the list");
    assert_eq!(graph_requests(&lab).len(), 1);
    // openJournal then openGraph clears the journal too.
    core.dispatch_json(r#"{"type":"openJournal"}"#);
    assert_eq!(core.state().screen, "journal");
    assert!(core.state().journal.is_some());
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openGraph"}"#)).unwrap();
    assert_eq!(state["screen"], "graph");
    assert_eq!(state["journal"], Value::Null, "openGraph clears the journal");
    assert_eq!(state["search"], Value::Null);
    assert_eq!(graph_requests(&lab).len(), 2);
    stop(server);
}

#[test]
fn back_from_a_graph_opened_page_returns_to_the_same_graph() {
    let lab = Arc::new(Mutex::new(GraphLab { graph: graph_fixture(), ..Default::default() }));
    let server = graph_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_graph(&mut core);
    let graph_before = serde_json::to_string(&core.state().graph).unwrap();
    let graph_calls = graph_requests(&lab).len();
    core.dispatch(&Event::OpenPage { id: "handbook/how-we-work".into() });
    assert_eq!(core.state().screen, "page");
    assert_eq!(core.state().page.as_ref().map(|page| page.id.as_str()), Some("handbook/how-we-work"));
    assert_eq!(serde_json::to_string(&core.state().graph).unwrap(), graph_before, "opening a thing keeps the graph");
    let page_calls_before_back = lab.lock().unwrap().requests.iter().filter(|line| line.contains("/v1/page")).count();
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "graph");
    assert!(core.state().page.is_none());
    assert_eq!(serde_json::to_string(&core.state().graph).unwrap(), graph_before, "Back restores the same graph");
    assert_eq!(graph_requests(&lab).len(), graph_calls, "Back does not refetch the graph");
    assert_eq!(lab.lock().unwrap().requests.iter().filter(|line| line.contains("/v1/page")).count(), page_calls_before_back, "Back does not refetch the page");
    // A second Back goes to the root and clears the graph.
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "today");
    assert!(core.state().graph.is_none());
    stop(server);
}

#[test]
fn tab_reset_and_signout_clear_the_graph_and_return_to_root() {
    let lab = Arc::new(Mutex::new(GraphLab { graph: graph_fixture(), ..Default::default() }));
    let server = graph_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_graph(&mut core);
    core.dispatch(&Event::Tab { tab: "inbox".into() });
    assert_eq!(core.state().screen, "inbox");
    assert_eq!(core.state().tab, "inbox");
    assert!(core.state().graph.is_none());
    assert!(core.state().page.is_none());
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "inbox", "Back from a tab root stays there");
    // Reset while on the graph lands on the root of the tab and clears it.
    core.dispatch(&Event::Tab { tab: "today".into() });
    open_graph(&mut core);
    core.dispatch(&Event::Reset);
    assert_eq!(core.state().screen, "today");
    assert_eq!(core.state().tab, "today");
    assert!(core.state().graph.is_none());
    assert_eq!(core.state().toast.as_ref().map(|toast| toast.kind.as_str()), Some("info"));
    // Tab from a page opened from the graph clears the graph and lands on the tab root.
    open_graph(&mut core);
    core.dispatch(&Event::OpenPage { id: "handbook/how-we-work".into() });
    assert_eq!(core.state().screen, "page");
    core.dispatch(&Event::Tab { tab: "inbox".into() });
    assert_eq!(core.state().screen, "inbox");
    assert!(core.state().graph.is_none());
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "inbox", "Back no longer returns to the graph after Tab");
    // SignOut clears the graph and lands on Today.
    core.dispatch(&Event::Tab { tab: "today".into() });
    open_graph(&mut core);
    core.dispatch(&Event::SignOut);
    assert_eq!(core.state().screen, "today");
    assert!(core.state().graph.is_none());
    assert_eq!(core.connection().status, "signedOut");
    stop(server);
}

#[test]
fn failed_graph_warns_and_keeps_the_screen_and_old_graph() {
    let lab = Arc::new(Mutex::new(GraphLab { graph: graph_fixture(), ..Default::default() }));
    let server = graph_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    lab.lock().unwrap().mode = GraphMode::Fail;
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openGraph"}"#)).unwrap();
    assert_eq!(state["screen"], "today", "a failed graph from Today stays on Today");
    assert_eq!(state["graph"], Value::Null);
    assert_eq!(state["toast"]["kind"], "warn");
    assert_eq!(state["toast"]["text"], "Couldn't open the graph: graph is down");
    assert_eq!(state["connection"]["status"], "server");
    // Not ready now: openGraph is ignored silently.
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openGraph"}"#);
    assert_eq!(core.state_json(), before);
    // On the graph, a failed reload keeps the old graph and stays on the graph.
    lab.lock().unwrap().mode = GraphMode::Ok;
    open_graph(&mut core);
    let graph_before = serde_json::to_string(&core.state().graph).unwrap();
    lab.lock().unwrap().mode = GraphMode::Fail;
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openGraph"}"#)).unwrap();
    assert_eq!(state["screen"], "graph");
    assert_eq!(serde_json::to_string(&core.state().graph).unwrap(), graph_before, "a failed reload keeps the old graph");
    assert_eq!(state["toast"]["text"], "Couldn't open the graph: graph is down");
    // A signed-out graph call clears the workspace and goes to Today.
    lab.lock().unwrap().mode = GraphMode::SignedOut;
    core.refresh();
    assert_eq!(core.state().screen, "graph");
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openGraph"}"#)).unwrap();
    assert_eq!(state["screen"], "today");
    assert_eq!(state["graph"], Value::Null);
    assert_eq!(state["connection"]["status"], "signedOut");
    assert_eq!(state["toast"]["text"], "Couldn't open the graph: this needs a good key");
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openGraph"}"#);
    assert_eq!(core.state_json(), before, "openGraph is ignored when not ready");
    stop(server);
}

#[test]
fn refresh_keeps_the_graph_and_the_graph_return_flag() {
    let lab = Arc::new(Mutex::new(GraphLab { graph: graph_fixture(), ..Default::default() }));
    let server = graph_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_graph(&mut core);
    let graph_before = serde_json::to_string(&core.state().graph).unwrap();
    let graph_calls = graph_requests(&lab).len();
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "graph");
    assert_eq!(serde_json::to_string(&core.state().graph).unwrap(), graph_before, "refresh keeps the graph");
    assert_eq!(graph_requests(&lab).len(), graph_calls, "refresh on the graph does not refetch it");
    core.dispatch(&Event::OpenPage { id: "handbook/how-we-work".into() });
    assert_eq!(core.state().screen, "page");
    core.refresh();
    assert_eq!(core.state().screen, "page", "refresh keeps a page opened from the graph");
    assert_eq!(core.state().page.as_ref().map(|page| page.id.as_str()), Some("handbook/how-we-work"));
    assert_eq!(serde_json::to_string(&core.state().graph).unwrap(), graph_before);
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "graph");
    assert_eq!(serde_json::to_string(&core.state().graph).unwrap(), graph_before);
    stop(server);
}

#[test]
fn fixture_state_json_has_graph_null() {
    let core = factkeep_mobile_core::app::AppCore::new(include_str!("../../mvp/fixture.json")).expect("fixture");
    let state: Value = serde_json::from_str(&core.state_json()).expect("fixture state JSON");
    assert_eq!(state["graph"], Value::Null, "fixture state has graph: null");
    assert_eq!(state["journal"], Value::Null);
    assert_eq!(state["search"], Value::Null);
}

#[test]
fn open_graph_on_the_graph_reloads() {
    let lab = Arc::new(Mutex::new(GraphLab { graph: graph_fixture(), ..Default::default() }));
    let server = graph_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_graph(&mut core);
    assert_eq!(core.state().graph.as_ref().map(|graph| graph.things.len()), Some(6));
    lab.lock().unwrap().graph = json!({
        "things": [ { "key": "notes/chioggia", "title": "Chioggia", "kind": "page", "place": "notes", "standing": "nobody" } ],
        "lines": [],
        "total": 1,
        "complete": true
    });
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openGraph"}"#)).unwrap();
    assert_eq!(state["screen"], "graph");
    assert_eq!(state["graph"]["things"].as_array().unwrap().len(), 1);
    assert_eq!(state["graph"]["lines"].as_array().unwrap().len(), 0);
    assert_eq!(state["graph"]["total"], 1);
    assert_eq!(state["graph"]["complete"], true);
    assert_eq!(graph_requests(&lab).len(), 2, "openGraph on the graph refetches");
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "today");
    assert!(core.state().graph.is_none());
    stop(server);
}

#[test]
fn open_search_and_open_journal_clear_the_graph() {
    let lab = Arc::new(Mutex::new(GraphLab { graph: graph_fixture(), ..Default::default() }));
    let server = graph_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_graph(&mut core);
    assert!(core.state().graph.is_some());
    core.dispatch_json(r#"{"type":"openSearch"}"#);
    assert_eq!(core.state().screen, "search");
    assert!(core.state().graph.is_none(), "openSearch clears the graph");
    assert!(core.state().search.is_some());
    core.dispatch_json(r#"{"type":"openGraph"}"#);
    assert_eq!(core.state().screen, "graph");
    assert!(core.state().search.is_none());
    assert!(core.state().graph.is_some());
    core.dispatch_json(r#"{"type":"openJournal"}"#);
    assert_eq!(core.state().screen, "journal");
    assert!(core.state().graph.is_none(), "openJournal clears the graph");
    assert!(core.state().journal.is_some());
    core.dispatch_json(r#"{"type":"openGraph"}"#);
    assert_eq!(core.state().screen, "graph");
    assert!(core.state().journal.is_none());
    assert!(core.state().graph.is_some());
    stop(server);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MembersMode {
    Ok,
    MembersFail,
    SignedOut,
}

/// A tiny lab for the Members screen: /v1/members (required) and /v1/agents (best effort).
struct MembersLab {
    requests: Vec<String>,
    members: Value,
    agents: Value,
    agents_fail: bool,
    mode: MembersMode,
}

impl Default for MembersLab {
    fn default() -> Self {
        Self {
            requests: Vec::new(),
            members: json!({ "members": [], "complete": true }),
            agents: json!({ "agents": [] }),
            agents_fail: false,
            mode: MembersMode::Ok,
        }
    }
}

fn members_lab_server(lab: Arc<Mutex<MembersLab>>) -> (String, Arc<AtomicBool>, thread::JoinHandle<()>) {
    mock_server(move |method, path, _body| {
        let mut lab = lab.lock().unwrap();
        lab.requests.push(format!("{method} {path}"));
        match (method, path) {
            ("GET", "/v1/me") => (200, me()),
            ("GET", "/v1/today") => (200, today(false)),
            ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [] }).to_string()),
            ("GET", p) if p.starts_with("/v1/journal") => (200, json!({ "entries": [], "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/graph") => (200, json!({ "things": [], "lines": [], "total": 0, "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/members") => match lab.mode {
                MembersMode::Ok => (200, lab.members.clone().to_string()),
                MembersMode::MembersFail => (500, json!({ "code": "server", "message": "members are down" }).to_string()),
                MembersMode::SignedOut => (401, json!({ "code": "no_key", "message": "this needs a good key" }).to_string()),
            },
            ("GET", p) if p.starts_with("/v1/agents") => {
                if lab.agents_fail {
                    (500, json!({ "code": "server", "message": "agents are down" }).to_string())
                } else {
                    (200, lab.agents.clone().to_string())
                }
            }
            ("GET", p) if p.starts_with("/v1/page/threads") => (200, no_threads()),
            ("GET", p) if p.starts_with("/v1/page") => (200, if p.contains("handbook") { page() } else { chioggia_page() }),
            _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
        }
    })
}

fn members_requests(lab: &Arc<Mutex<MembersLab>>) -> Vec<String> {
    lab.lock().unwrap().requests.iter().filter(|line| line.contains("/v1/members")).cloned().collect()
}

fn agents_requests(lab: &Arc<Mutex<MembersLab>>) -> Vec<String> {
    lab.lock().unwrap().requests.iter().filter(|line| line.contains("/v1/agents")).cloned().collect()
}

fn open_members(core: &mut LiveCore) {
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    core.dispatch_json(r#"{"type":"openMembers"}"#);
    assert_eq!(core.state().screen, "members");
}

fn fresh_members() -> Value {
    json!({
        "members": [
            { "name": "agents/writer", "role": "work", "stands": "team" },
            { "name": "people/ana", "role": "manage" }
        ],
        "complete": true,
        "upto": 3
    })
}

fn fresh_agents() -> Value {
    json!({
        "agents": [{
            "agent": "agents/writer",
            "seat": { "place": "writes", "window": true, "tools": {} },
            "stands": "team",
            "heard_at": "2026-12-30T23:01:55.29Z",
            "quiet": false,
            "by_hand": true
        }],
        "complete": true,
        "upto": 3
    })
}

#[test]
fn open_members_maps_fresh_lab_and_clears_other_routes() {
    let lab = Arc::new(Mutex::new(MembersLab { members: fresh_members(), agents: fresh_agents(), ..Default::default() }));
    let server = members_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    // Not ready yet: openMembers is ignored silently, no request.
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openMembers"}"#);
    assert_eq!(core.state_json(), before);
    assert!(lab.lock().unwrap().requests.is_empty(), "no request before ready");
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    core.dispatch_json(r#"{"type":"openSearch"}"#);
    assert!(core.state().search.is_some());
    let tab = core.state().tab.clone();
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openMembers"}"#)).unwrap();
    assert_eq!(state["screen"], "members");
    assert_eq!(state["tab"], tab);
    assert_eq!(state["item"], Value::Null);
    assert_eq!(state["page"], Value::Null);
    assert_eq!(state["toast"], Value::Null);
    assert_eq!(state["search"], Value::Null, "openMembers clears search");
    assert_eq!(state["journal"], Value::Null);
    assert_eq!(state["graph"], Value::Null);
    assert_eq!(state["members"]["complete"], true);
    let rows = state["members"]["members"].as_array().expect("members.members");
    assert_eq!(rows.len(), 2);
    // People first: Ana then writer (fresh-lab data).
    assert_eq!(rows[0]["key"], "people/ana");
    assert_eq!(rows[0]["name"], "Ana");
    assert_eq!(rows[0]["kind"], "person");
    assert_eq!(rows[0]["role"], "manage");
    assert_eq!(rows[0]["may"], "looks after it");
    assert_eq!(rows[0]["you"], true);
    assert_eq!(rows[0]["stands"], "");
    assert_eq!(rows[0]["place"], "");
    assert_eq!(rows[0]["quiet"], false);
    assert_eq!(rows[0]["byHand"], false);
    assert_eq!(rows[0]["heard"], "");
    assert_eq!(rows[1]["key"], "agents/writer");
    assert_eq!(rows[1]["name"], "writer");
    assert_eq!(rows[1]["kind"], "agent");
    assert_eq!(rows[1]["role"], "work");
    assert_eq!(rows[1]["may"], "writes");
    assert_eq!(rows[1]["you"], false);
    assert_eq!(rows[1]["stands"], "team");
    assert_eq!(rows[1]["place"], "writes");
    assert_eq!(rows[1]["quiet"], false);
    assert_eq!(rows[1]["byHand"], true);
    assert!(rows[1]["heard"].as_str().is_some_and(|heard| !heard.is_empty()), "agent heard: {}", rows[1]["heard"]);
    assert_eq!(members_requests(&lab).len(), 1);
    assert_eq!(agents_requests(&lab).len(), 1);
    // openMembers clears the journal and graph routes as well.
    core.dispatch_json(r#"{"type":"openJournal"}"#);
    assert!(core.state().journal.is_some());
    core.dispatch_json(r#"{"type":"openMembers"}"#);
    assert_eq!(core.state().screen, "members");
    assert!(core.state().journal.is_none(), "openMembers clears the journal");
    core.dispatch_json(r#"{"type":"openGraph"}"#);
    assert!(core.state().graph.is_some());
    core.dispatch_json(r#"{"type":"openMembers"}"#);
    assert_eq!(core.state().screen, "members");
    assert!(core.state().graph.is_none(), "openMembers clears the graph");
    assert!(core.state().search.is_none());
    assert!(core.state().journal.is_none());
    assert!(core.state().members.is_some());
    stop(server);
}

#[test]
fn members_role_and_may_mapping_and_sort() {
    let lab = Arc::new(Mutex::new(MembersLab {
        members: json!({
            "members": [
                { "name": "people/zed", "role": "read" },
                { "name": "agents/gamma", "role": "work" },
                { "name": "people/amy", "role": "work" },
                { "name": "agents/alpha", "role": "read", "stands": "team" },
                { "name": "people/ana", "role": "manage" },
                { "name": "agents/delta", "role": "work" },
                { "name": "people/bob", "role": "approve" },
                { "name": "agents/echo" },
                { "name": "people/unknown" },
                { "name": "agents/eps", "role": "read" },
                { "name": "agents/beta", "role": "work", "stands": "team" }
            ],
            "complete": false
        }),
        agents: json!({
            "agents": [
                { "agent": "agents/alpha", "seat": { "place": "writes" }, "stands": "team", "heard_at": "2026-12-30T23:01:55.29Z", "quiet": false, "by_hand": true },
                { "agent": "agents/beta", "seat": { "place": "sees" }, "stands": "out", "heard_at": "2026-12-30T23:02:00Z", "quiet": true, "by_hand": false },
                { "agent": "agents/gamma", "seat": { "place": "writes" }, "stands": "team", "heard_at": "2026-12-30T23:03:00Z", "quiet": false, "by_hand": true }
            ],
            "complete": true
        }),
        ..Default::default()
    }));
    let server = members_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_members(&mut core);
    let members = core.state().members.clone().expect("members");
    assert_eq!(members.complete, false);
    let rows: Vec<(String, String, String, bool, String, String, bool, bool, bool)> = members
        .members
        .iter()
        .map(|m| (m.key.clone(), m.name.clone(), m.may.clone(), m.you, m.stands.clone(), m.place.clone(), m.quiet, m.by_hand, !m.heard.is_empty()))
        .collect();
    let expected = vec![
        ("people/amy".to_string(), "Amy".to_string(), "writes".to_string(), false, "".to_string(), "".to_string(), false, false, false),
        ("people/ana".to_string(), "Ana".to_string(), "looks after it".to_string(), true, "".to_string(), "".to_string(), false, false, false),
        ("people/bob".to_string(), "Bob".to_string(), "says yes".to_string(), false, "".to_string(), "".to_string(), false, false, false),
        ("people/unknown".to_string(), "Unknown".to_string(), "writes".to_string(), false, "".to_string(), "".to_string(), false, false, false),
        ("people/zed".to_string(), "Zed".to_string(), "sees".to_string(), false, "".to_string(), "".to_string(), false, false, false),
        ("agents/alpha".to_string(), "alpha".to_string(), "sees".to_string(), false, "team".to_string(), "writes".to_string(), false, true, true),
        ("agents/beta".to_string(), "beta".to_string(), "sees".to_string(), false, "team".to_string(), "sees".to_string(), true, false, true),
        ("agents/delta".to_string(), "delta".to_string(), "writes".to_string(), false, "".to_string(), "".to_string(), false, false, false),
        ("agents/echo".to_string(), "echo".to_string(), "writes".to_string(), false, "".to_string(), "".to_string(), false, false, false),
        ("agents/eps".to_string(), "eps".to_string(), "sees".to_string(), false, "".to_string(), "".to_string(), false, false, false),
        ("agents/gamma".to_string(), "gamma".to_string(), "writes".to_string(), false, "team".to_string(), "writes".to_string(), false, true, true),
    ];
    assert_eq!(rows, expected);
    assert_eq!(members.members.iter().filter(|m| m.you).map(|m| m.key.as_str()).collect::<Vec<_>>(), vec!["people/ana"]);
    stop(server);
}

#[test]
fn agents_failure_still_shows_members() {
    let lab = Arc::new(Mutex::new(MembersLab {
        members: json!({
            "members": [
                { "name": "agents/writer", "role": "work", "stands": "team" },
                { "name": "people/ana", "role": "manage" },
                { "name": "agents/reader", "role": "read" }
            ],
            "complete": true
        }),
        agents_fail: true,
        ..Default::default()
    }));
    let server = members_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_members(&mut core);
    assert_eq!(core.connection().status, "ready", "an agents-only failure does not go offline");
    assert!(core.state().toast.is_none());
    let members = core.state().members.clone().expect("members");
    let keys: Vec<&str> = members.members.iter().map(|m| m.key.as_str()).collect();
    assert_eq!(keys, vec!["people/ana", "agents/reader", "agents/writer"]);
    let writer = members.members.iter().find(|m| m.key == "agents/writer").expect("writer");
    assert_eq!(writer.may, "writes");
    assert_eq!(writer.place, "");
    assert_eq!(writer.stands, "team", "the member's own stands still shows");
    assert!(!writer.quiet && !writer.by_hand);
    assert_eq!(writer.heard, "");
    let reader = members.members.iter().find(|m| m.key == "agents/reader").expect("reader");
    assert_eq!(reader.may, "sees", "an agent whose role is read sees even without a line");
    assert_eq!(reader.place, "");
    assert_eq!(reader.heard, "");
    let ana = members.members.iter().find(|m| m.key == "people/ana").expect("ana");
    assert_eq!(ana.may, "looks after it");
    assert_eq!(members_requests(&lab).len(), 1);
    assert_eq!(agents_requests(&lab).len(), 1, "the best-effort agents call was attempted");
    stop(server);
}

#[test]
fn failed_members_warns_and_keeps_state() {
    let lab = Arc::new(Mutex::new(MembersLab { members: fresh_members(), agents: fresh_agents(), ..Default::default() }));
    let server = members_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    lab.lock().unwrap().mode = MembersMode::MembersFail;
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openMembers"}"#)).unwrap();
    assert_eq!(state["screen"], "today", "a failed members list from Today stays on Today");
    assert_eq!(state["members"], Value::Null);
    assert_eq!(state["toast"]["kind"], "warn");
    assert_eq!(state["toast"]["text"], "Couldn't open the members: members are down");
    assert_eq!(state["connection"]["status"], "server");
    assert!(agents_requests(&lab).is_empty(), "agents is not asked when members fails");
    // Not ready now: openMembers is ignored silently.
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openMembers"}"#);
    assert_eq!(core.state_json(), before);
    // On members, a failed reload keeps the old members and stays on members.
    lab.lock().unwrap().mode = MembersMode::Ok;
    open_members(&mut core);
    let members_before = serde_json::to_string(&core.state().members).unwrap();
    lab.lock().unwrap().mode = MembersMode::MembersFail;
    let agents_before = agents_requests(&lab).len();
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openMembers"}"#)).unwrap();
    assert_eq!(state["screen"], "members");
    assert_eq!(serde_json::to_string(&core.state().members).unwrap(), members_before, "a failed reload keeps the old members");
    assert_eq!(agents_requests(&lab).len(), agents_before, "no agents call after a failed members call");
    assert_eq!(state["toast"]["text"], "Couldn't open the members: members are down");
    // A signed-out members call clears the workspace and goes to Today.
    lab.lock().unwrap().mode = MembersMode::SignedOut;
    core.refresh();
    assert_eq!(core.state().screen, "members");
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openMembers"}"#)).unwrap();
    assert_eq!(state["screen"], "today");
    assert_eq!(state["members"], Value::Null);
    assert_eq!(state["connection"]["status"], "signedOut");
    assert_eq!(state["toast"]["text"], "Couldn't open the members: this needs a good key");
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openMembers"}"#);
    assert_eq!(core.state_json(), before, "openMembers is ignored when not ready");
    stop(server);
}

#[test]
fn back_on_members_returns_to_root() {
    let lab = Arc::new(Mutex::new(MembersLab { members: fresh_members(), agents: fresh_agents(), ..Default::default() }));
    let server = members_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_members(&mut core);
    assert!(core.state().members.is_some());
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "today");
    assert!(core.state().members.is_none(), "Back on members clears the list");
    stop(server);
}

#[test]
fn tab_reset_and_signout_clear_members_and_root() {
    let lab = Arc::new(Mutex::new(MembersLab { members: fresh_members(), agents: fresh_agents(), ..Default::default() }));
    let server = members_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_members(&mut core);
    core.dispatch(&Event::Tab { tab: "inbox".into() });
    assert_eq!(core.state().screen, "inbox");
    assert_eq!(core.state().tab, "inbox");
    assert!(core.state().members.is_none());
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "inbox", "Back from a tab root stays there");
    // Reset while on members lands on the root of the tab and clears it.
    core.dispatch(&Event::Tab { tab: "today".into() });
    open_members(&mut core);
    core.dispatch(&Event::Reset);
    assert_eq!(core.state().screen, "today");
    assert_eq!(core.state().tab, "today");
    assert!(core.state().members.is_none());
    assert_eq!(core.state().toast.as_ref().map(|toast| toast.kind.as_str()), Some("info"));
    // SignOut clears the list and lands on Today.
    open_members(&mut core);
    core.dispatch(&Event::SignOut);
    assert_eq!(core.state().screen, "today");
    assert!(core.state().members.is_none());
    assert_eq!(core.connection().status, "signedOut");
    stop(server);
}

#[test]
fn refresh_keeps_members_and_open_members_reloads() {
    let lab = Arc::new(Mutex::new(MembersLab { members: fresh_members(), agents: fresh_agents(), ..Default::default() }));
    let server = members_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_members(&mut core);
    let members_before = serde_json::to_string(&core.state().members).unwrap();
    let calls = members_requests(&lab).len();
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "members");
    assert_eq!(serde_json::to_string(&core.state().members).unwrap(), members_before, "refresh keeps the members");
    assert_eq!(members_requests(&lab).len(), calls, "refresh on members does not refetch it");
    // openMembers on members reloads/replaces the list.
    lab.lock().unwrap().members = json!({
        "members": [ { "name": "people/ana", "role": "manage" } ],
        "complete": false
    });
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openMembers"}"#)).unwrap();
    assert_eq!(state["screen"], "members");
    assert_eq!(state["members"]["complete"], false);
    assert_eq!(state["members"]["members"].as_array().unwrap().len(), 1);
    assert_eq!(state["members"]["members"][0]["key"], "people/ana");
    assert_eq!(members_requests(&lab).len(), calls + 1, "openMembers on members refetches");
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "today");
    assert!(core.state().members.is_none());
    stop(server);
}

#[test]
fn fixture_state_json_has_members_null() {
    let core = factkeep_mobile_core::app::AppCore::new(include_str!("../../mvp/fixture.json")).expect("fixture");
    let state: Value = serde_json::from_str(&core.state_json()).expect("fixture state JSON");
    assert_eq!(state["members"], Value::Null, "fixture state has members: null");
    assert_eq!(state["graph"], Value::Null);
    assert_eq!(state["journal"], Value::Null);
    assert_eq!(state["search"], Value::Null);
}

#[test]
fn open_search_journal_and_graph_clear_members() {
    let lab = Arc::new(Mutex::new(MembersLab { members: fresh_members(), agents: fresh_agents(), ..Default::default() }));
    let server = members_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_members(&mut core);
    core.dispatch_json(r#"{"type":"openSearch"}"#);
    assert_eq!(core.state().screen, "search");
    assert!(core.state().members.is_none(), "openSearch clears members");
    open_members(&mut core);
    core.dispatch_json(r#"{"type":"openJournal"}"#);
    assert_eq!(core.state().screen, "journal");
    assert!(core.state().members.is_none(), "openJournal clears members");
    open_members(&mut core);
    core.dispatch_json(r#"{"type":"openGraph"}"#);
    assert_eq!(core.state().screen, "graph");
    assert!(core.state().members.is_none(), "openGraph clears members");
    open_members(&mut core);
    assert!(core.state().search.is_none());
    assert!(core.state().journal.is_none());
    assert!(core.state().graph.is_none());
    assert!(core.state().members.is_some());
    stop(server);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TrustMode {
    Ok,
    Fail,
    SignedOut,
}

/// A tiny lab for the Trust page: /v1/trust plus the routes it can clear.
struct TrustLab {
    requests: Vec<String>,
    trust: Value,
    mode: TrustMode,
}

impl Default for TrustLab {
    fn default() -> Self {
        Self { requests: Vec::new(), trust: fresh_trust(), mode: TrustMode::Ok }
    }
}

fn trust_lab_server(lab: Arc<Mutex<TrustLab>>) -> (String, Arc<AtomicBool>, thread::JoinHandle<()>) {
    mock_server(move |method, path, _body| {
        let mut lab = lab.lock().unwrap();
        lab.requests.push(format!("{method} {path}"));
        match (method, path) {
            ("GET", "/v1/me") => (200, me()),
            ("GET", "/v1/today") => (200, today(false)),
            ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [] }).to_string()),
            ("GET", p) if p.starts_with("/v1/journal") => (200, json!({ "entries": [], "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/graph") => (200, json!({ "things": [], "lines": [], "total": 0, "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/members") => (200, json!({ "members": [], "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/agents") => (200, json!({ "agents": [] }).to_string()),
            ("GET", p) if p.starts_with("/v1/trust") => match lab.mode {
                TrustMode::Ok => (200, lab.trust.clone().to_string()),
                TrustMode::Fail => (500, json!({ "code": "server", "message": "trust is down" }).to_string()),
                TrustMode::SignedOut => (401, json!({ "code": "no_key", "message": "this needs a good key" }).to_string()),
            },
            ("GET", p) if p.starts_with("/v1/page/threads") => (200, no_threads()),
            ("GET", p) if p.starts_with("/v1/page") => (200, if p.contains("handbook") { page() } else { chioggia_page() }),
            _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
        }
    })
}

fn trust_requests(lab: &Arc<Mutex<TrustLab>>) -> Vec<String> {
    lab.lock().unwrap().requests.iter().filter(|line| line.contains("/v1/trust")).cloned().collect()
}

fn open_trust(core: &mut LiveCore) {
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    core.dispatch_json(r#"{"type":"openTrust"}"#);
    assert_eq!(core.state().screen, "trust");
}

/// The real fresh-lab rules: 36 rules across the five abouts.
fn fresh_trust_rules() -> Value {
    serde_json::from_str(r#"[{"about":"rules","words":"moving something into or out of the handbook","needs":"a person who may approve"},{"about":"rules","words":"moving something into or out of the policies","needs":"a person who may approve"},{"about":"rules","words":"moving a page that says how work is done","needs":"a person who may approve"},{"about":"rules","words":"moving a playbook","needs":"a person who may approve"},{"about":"rules","words":"moving a tip","needs":"a person who may approve"},{"about":"rules","words":"moving a type","needs":"a person who may approve"},{"about":"rules","words":"moving the rules of a place","needs":"a person who may approve"},{"about":"agents","words":"moving an agent or something that belongs to it","needs":"a person who may approve"},{"about":"agents","words":"deciding who is in the team","needs":"a person who may approve"},{"about":"agents","words":"a yes to what an agent on trial hands in","needs":"a person who may approve"},{"about":"rights","words":"moving a plugin","needs":"a person who may approve"},{"about":"rights","words":"moving a mandate","needs":"a person who may approve"},{"about":"rights","words":"letting a computer in","needs":"a person with their own key, for themselves"},{"about":"rights","words":"making a key for someone, or saying what a person may do","needs":"a person who looks after the space, with their own key"},{"about":"rights","words":"making another space","needs":"a person who looks after the space, with their own key"},{"about":"rights","words":"letting changes count ahead of time, by a yes to a mandate","needs":"a person who may approve"},{"about":"rights","words":"putting a mandate into the trash","needs":"a person who may approve"},{"about":"rights","words":"pausing a mandate","needs":"a person who may approve"},{"about":"rights","words":"going on with a mandate","needs":"a person who may approve"},{"about":"decided","words":"approving or refusing a version","needs":"a person who may approve"},{"about":"decided","words":"writing anything that is not proposed","needs":"a person who may approve"},{"about":"decided","words":"moving what a person approved","needs":"a person who may approve"},{"about":"decided","words":"settling a comment","needs":"a person who may approve"},{"about":"decided","words":"deciding what an agent tries","needs":"a person who may approve"},{"about":"decided","words":"taking back what a mandate accepted","needs":"a person who may approve"},{"about":"waits","words":"answering for a task","needs":"a person who may approve"},{"about":"waits","words":"moving or changing a task by hand, where an agent must claim it and hand it in","needs":"a person who may write"},{"about":"waits","words":"resolving a thread, or opening it again","needs":"a person who may write"},{"about":"waits","words":"giving a brief, or choosing which of its pages are written","needs":"a person who may write"},{"about":"waits","words":"skipping a step","needs":"a person who may approve"},{"about":"waits","words":"stopping a run","needs":"a person who may write"},{"about":"waits","words":"saying who does a step","needs":"a person who may write"},{"about":"waits","words":"saying that a step is done","needs":"a person who may write"},{"about":"waits","words":"sending work back without holding its step","needs":"a person who may write"},{"about":"waits","words":"choosing the place of a result","needs":"a person who may write"},{"about":"waits","words":"signing the results of work","needs":"a person who may approve"}]"#).expect("fresh trust rules")
}

fn fresh_trust() -> Value {
    json!({
        "policies": [],
        "waiting": [],
        "more": 0,
        "rules": fresh_trust_rules(),
        "approvers": ["people/ana"],
        "complete": true,
        "upto": 3
    })
}

#[test]
fn open_trust_maps_fresh_lab_and_clears_other_routes() {
    let lab = Arc::new(Mutex::new(TrustLab::default()));
    let server = trust_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    // Not ready yet: openTrust is ignored silently, no request.
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openTrust"}"#);
    assert_eq!(core.state_json(), before);
    assert!(lab.lock().unwrap().requests.is_empty(), "no request before ready");
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    let tab = core.state().tab.clone();
    core.dispatch_json(r#"{"type":"openSearch"}"#);
    assert!(core.state().search.is_some());
    core.dispatch_json(r#"{"type":"openTrust"}"#);
    assert_eq!(core.state().screen, "trust");
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(state["screen"], "trust");
    assert_eq!(state["tab"], tab);
    assert_eq!(state["item"], Value::Null);
    assert_eq!(state["page"], Value::Null);
    assert_eq!(state["toast"], Value::Null);
    assert_eq!(state["search"], Value::Null, "openTrust clears search");
    assert_eq!(state["journal"], Value::Null);
    assert_eq!(state["graph"], Value::Null);
    assert_eq!(state["members"], Value::Null);
    let trust = &state["trust"];
    assert_eq!(trust["complete"], true);
    assert_eq!(trust["more"], 0);
    assert_eq!(trust["approvers"], json!(["Ana"]));
    assert_eq!(trust["policies"], json!([]));
    assert_eq!(trust["waiting"], json!([]));
    let rules = trust["rules"].as_array().expect("trust.rules");
    assert_eq!(rules.len(), 36, "the fresh lab has 36 fixed rules");
    for (about, count) in [("rules", 7), ("agents", 3), ("rights", 9), ("decided", 6), ("waits", 11)] {
        assert_eq!(rules.iter().filter(|rule| rule["about"] == about).count(), count, "about {about}");
    }
    let table = [
        ("rules", "The rules we work by", "The handbook, policies, playbooks and how we work"),
        ("agents", "What an agent is and may do", "Its handbook, skills, tools and places"),
        ("rights", "What gives rights", "Mandates, plugins and keys"),
        ("decided", "Approving, and moving what a person approved", "An agent can suggest a newer version. It counts only after a yes"),
        ("waits", "Work that waits for a person", "Answering it, skipping a step, or stopping a run"),
    ];
    for (about, name, says) in table {
        let rule = rules.iter().find(|rule| rule["about"] == about).expect("one rule per about");
        assert_eq!(rule["aboutName"], name);
        assert_eq!(rule["aboutSays"], says);
        let words = rule["words"].as_str().expect("words");
        let needs = rule["needs"].as_str().expect("needs");
        let mut chars = words.chars();
        let large = chars.next().expect("first word char").to_uppercase().collect::<String>() + chars.as_str();
        let sentence = format!("{large} needs {needs}.");
        assert_eq!(rule["sentence"], sentence, "sentence for {about}");
        assert_eq!(rule["words"], words, "words are raw");
        assert_eq!(rule["needs"], needs, "needs are raw");
    }
    assert_eq!(rules[0]["sentence"], "Moving something into or out of the handbook needs a person who may approve.");
    assert_eq!(rules[35]["sentence"], "Signing the results of work needs a person who may approve.");
    assert_eq!(rules[0]["about"], "rules", "server order is kept: rules first");
    assert_eq!(rules[35]["about"], "waits", "server order is kept: waits last");
    // openTrust clears the journal, graph and members routes as well.
    for (event, route) in [("openJournal", "journal"), ("openGraph", "graph"), ("openMembers", "members")] {
        core.dispatch_json(&format!(r#"{{"type":"{event}"}}"#));
        assert_ne!(core.state().screen, "trust", "{event} leaves the trust screen");
        core.dispatch_json(r#"{"type":"openTrust"}"#);
        let state: Value = serde_json::from_str(&core.state_json()).unwrap();
        assert_eq!(state["screen"], "trust");
        assert_eq!(state[route], Value::Null, "openTrust clears the {route} route");
        assert_eq!(state["search"], Value::Null);
        assert_eq!(state["trust"]["approvers"], json!(["Ana"]));
    }
    assert_eq!(trust_requests(&lab).len(), 4, "one openTrust per call after ready");
    stop(server);
}

#[test]
fn trust_policies_map_stands_labels_approved_by_and_only_for() {
    let lab = Arc::new(Mutex::new(TrustLab {
        trust: json!({
            "policies": [
                { "key": "policies/handbook-moves", "version": 3, "title": "  Moving pages  ", "stands": "now", "approved_by": "people/ana", "approved_at": iso_at(now_secs() - 120), "only_for": ["handbook", "policies"] },
                { "key": "policies/read-only", "version": 2, "title": "", "stands": "later", "approved_by": "agents/writer", "approved_at": iso_at(now_secs() - 3_600), "only_for": [] },
                { "key": "policies/retired-rule", "version": 1, "title": "Retired rule", "stands": "ended", "approved_at": "", "only_for": ["notes"] },
                { "key": "policies/odd-rule", "version": 1, "title": "Odd rule", "stands": "someday", "approved_by": "", "approved_at": iso_at(now_secs() - 180), "only_for": ["notes"] }
            ],
            "waiting": [],
            "rules": [],
            "approvers": ["people/ana", "agents/writer"],
            "more": 2,
            "complete": false,
            "upto": 3
        }),
        ..Default::default()
    }));
    let server = trust_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_trust(&mut core);
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(state["screen"], "trust");
    let trust = &state["trust"];
    assert_eq!(trust["approvers"], json!(["Ana", "writer"]), "approvers use display names in server order");
    assert_eq!(trust["more"], 2);
    assert_eq!(trust["complete"], false);
    assert_eq!(trust["rules"], json!([]));
    let policies = trust["policies"].as_array().expect("trust.policies");
    assert_eq!(policies.len(), 4);
    assert_eq!(policies[0]["key"], "policies/handbook-moves");
    assert_eq!(policies[0]["title"], "Moving pages", "title is trimmed");
    assert_eq!(policies[0]["stands"], "now");
    assert_eq!(policies[0]["standsLabel"], "Holds now");
    assert_eq!(policies[0]["approvedBy"], "Ana");
    assert_eq!(policies[0]["when"], "2 min ago");
    assert_eq!(policies[0]["onlyFor"], json!(["handbook", "policies"]), "only_for is kept raw");
    assert_eq!(policies[1]["key"], "policies/read-only");
    assert_eq!(policies[1]["title"], "read-only", "a blank title falls back to the key's last segment");
    assert_eq!(policies[1]["stands"], "later");
    assert_eq!(policies[1]["standsLabel"], "Begins later");
    assert_eq!(policies[1]["approvedBy"], "writer");
    assert_eq!(policies[1]["when"], "1 h ago");
    assert_eq!(policies[1]["onlyFor"], json!([]));
    assert_eq!(policies[2]["key"], "policies/retired-rule");
    assert_eq!(policies[2]["title"], "Retired rule");
    assert_eq!(policies[2]["stands"], "ended");
    assert_eq!(policies[2]["standsLabel"], "Ended");
    assert_eq!(policies[2]["approvedBy"], "", "an absent approved_by is an empty label");
    assert_eq!(policies[2]["when"], "", "an empty approved_at has no when label");
    assert_eq!(policies[2]["onlyFor"], json!(["notes"]));
    assert_eq!(policies[3]["key"], "policies/odd-rule");
    assert_eq!(policies[3]["stands"], "someday");
    assert_eq!(policies[3]["standsLabel"], "someday", "unknown stands passes through");
    assert_eq!(policies[3]["approvedBy"], "");
    assert_eq!(policies[3]["when"], "3 min ago");
    assert_eq!(policies[3]["onlyFor"], json!(["notes"]));
    stop(server);
}

#[test]
fn trust_waiting_maps_you_display_someone_newer_trashed_sentences() {
    let lab = Arc::new(Mutex::new(TrustLab {
        trust: json!({
            "policies": [],
            "waiting": [
                { "key": "policies/move-handbook", "version": 4, "title": "Moving the handbook", "by": "people/ana", "at": iso_at(now_secs() - 60), "is_newer": true },
                { "key": "policies/trash-notes", "version": 2, "title": "Old notes", "by": "people/ana", "at": iso_at(now_secs() - 120), "is_newer": false, "trashed": true },
                { "key": "policies/writer-proposal", "version": 1, "title": "Writer's proposal", "by": "agents/writer", "at": iso_at(now_secs() - 3_600), "is_newer": false },
                { "key": "policies/writer-newer", "version": 2, "title": "Writer's newer", "by": "agents/writer", "at": iso_at(now_secs() - 7_200), "is_newer": true },
                { "key": "policies/anon-newer", "version": 1, "title": "Anon newer", "at": iso_at(now_secs() - 86_400), "is_newer": true },
                { "key": "policies/anon-trash", "version": 1, "title": "", "by": "", "at": iso_at(now_secs() - 30), "is_newer": false, "trashed": true }
            ],
            "rules": [],
            "approvers": ["people/ana"],
            "more": 0,
            "complete": true,
            "upto": 3
        }),
        ..Default::default()
    }));
    let server = trust_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_trust(&mut core);
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    let trust = &state["trust"];
    assert_eq!(trust["policies"], json!([]));
    assert_eq!(trust["waiting"].as_array().map(|rows| rows.len()), Some(6));
    let waiting = trust["waiting"].as_array().expect("trust.waiting");
    assert_eq!(waiting[0]["sentence"], "You suggest a newer version of this policy");
    assert_eq!(waiting[0]["newer"], true);
    assert_eq!(waiting[0]["trashed"], false);
    assert_eq!(waiting[0]["when"], "1 min ago");
    assert_eq!(waiting[0]["title"], "Moving the handbook");
    assert_eq!(waiting[0]["key"], "policies/move-handbook");
    assert_eq!(waiting[1]["sentence"], "You want this policy in the trash");
    assert_eq!(waiting[1]["newer"], false);
    assert_eq!(waiting[1]["trashed"], true);
    assert_eq!(waiting[1]["when"], "2 min ago");
    assert_eq!(waiting[2]["sentence"], "writer suggests this policy");
    assert_eq!(waiting[2]["newer"], false);
    assert_eq!(waiting[2]["trashed"], false);
    assert_eq!(waiting[2]["when"], "1 h ago");
    assert_eq!(waiting[3]["sentence"], "writer suggests a newer version of this policy");
    assert_eq!(waiting[3]["newer"], true);
    assert_eq!(waiting[3]["when"], "2 h ago");
    assert_eq!(waiting[4]["sentence"], "Someone suggests a newer version of this policy");
    assert_eq!(waiting[4]["newer"], true);
    assert_eq!(waiting[4]["trashed"], false);
    assert_eq!(waiting[4]["when"], "yesterday");
    assert_eq!(waiting[5]["sentence"], "Someone wants this policy in the trash");
    assert_eq!(waiting[5]["newer"], false);
    assert_eq!(waiting[5]["trashed"], true);
    assert_eq!(waiting[5]["title"], "anon-trash", "a blank title falls back to the key's last segment");
    assert_eq!(waiting[5]["when"], "just now");
    assert!(waiting.iter().all(|row| row["when"].as_str().is_some_and(|when| !when.is_empty())), "every waiting row has a when label");
    stop(server);
}

#[test]
fn trust_rules_unknown_about_falls_back() {
    let lab = Arc::new(Mutex::new(TrustLab {
        trust: json!({
            "policies": [],
            "waiting": [],
            "rules": [
                { "about": "mystery", "words": "doing a new thing", "needs": "a person" },
                { "about": "rules", "words": "signing off", "needs": "a person who may approve" }
            ],
            "approvers": [],
            "more": 0,
            "complete": true,
            "upto": 3
        }),
        ..Default::default()
    }));
    let server = trust_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_trust(&mut core);
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    let trust = &state["trust"];
    assert_eq!(trust["approvers"], json!([]));
    let rules = trust["rules"].as_array().expect("trust.rules");
    assert_eq!(rules.len(), 2);
    assert_eq!(rules[0]["about"], "mystery", "an unknown about passes through");
    assert_eq!(rules[0]["aboutName"], "mystery", "the about name falls back to the raw about");
    assert_eq!(rules[0]["aboutSays"], "", "an unknown about has no description");
    assert_eq!(rules[0]["words"], "doing a new thing");
    assert_eq!(rules[0]["needs"], "a person");
    assert_eq!(rules[0]["sentence"], "Doing a new thing needs a person.");
    assert_eq!(rules[1]["aboutName"], "The rules we work by");
    assert_eq!(rules[1]["sentence"], "Signing off needs a person who may approve.");
    stop(server);
}

#[test]
fn failed_trust_warns_and_keeps_not_ready_ignored() {
    let lab = Arc::new(Mutex::new(TrustLab { mode: TrustMode::Fail, ..Default::default() }));
    let server = trust_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    // Not ready: openTrust is ignored silently, no request.
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openTrust"}"#);
    assert_eq!(core.state_json(), before);
    assert!(trust_requests(&lab).is_empty());
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openTrust"}"#)).unwrap();
    assert_eq!(state["screen"], "today", "a failed trust page from Today stays on Today");
    assert_eq!(state["trust"], Value::Null);
    assert_eq!(state["toast"]["kind"], "warn");
    assert_eq!(state["toast"]["text"], "Couldn't open the trust page: trust is down");
    assert_eq!(state["connection"]["status"], "server");
    // Not ready now: openTrust is ignored silently.
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openTrust"}"#);
    assert_eq!(core.state_json(), before);
    assert_eq!(trust_requests(&lab).len(), 1);
    // On trust, a failed reload keeps the old trust and stays on trust.
    lab.lock().unwrap().mode = TrustMode::Ok;
    open_trust(&mut core);
    let trust_before = serde_json::to_string(&core.state().trust).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&trust_before).unwrap()["rules"].as_array().map(|rules| rules.len()), Some(36));
    lab.lock().unwrap().mode = TrustMode::Fail;
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openTrust"}"#)).unwrap();
    assert_eq!(state["screen"], "trust", "a failed reload stays on trust");
    assert_eq!(state["trust"], serde_json::from_str::<Value>(&trust_before).unwrap(), "a failed reload keeps the old trust");
    assert_eq!(state["toast"]["text"], "Couldn't open the trust page: trust is down");
    assert_eq!(state["connection"]["status"], "server");
    // A signed-out trust call clears the workspace and goes to Today.
    lab.lock().unwrap().mode = TrustMode::SignedOut;
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "trust", "refresh keeps the trust screen");
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openTrust"}"#)).unwrap();
    assert_eq!(state["screen"], "today");
    assert_eq!(state["trust"], Value::Null);
    assert_eq!(state["toast"]["kind"], "warn");
    assert_eq!(state["toast"]["text"], "Couldn't open the trust page: this needs a good key");
    assert_eq!(state["connection"]["status"], "signedOut");
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openTrust"}"#);
    assert_eq!(core.state_json(), before, "openTrust is ignored when not ready");
    stop(server);
}

#[test]
fn back_on_trust_returns_to_root() {
    let lab = Arc::new(Mutex::new(TrustLab::default()));
    let server = trust_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_trust(&mut core);
    assert!(core.state().trust.is_some());
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "today");
    assert_eq!(core.state().tab, "today");
    assert!(core.state().trust.is_none(), "Back on trust clears the trust page");
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "today", "Back on a tab root stays there");
    stop(server);
}

#[test]
fn tab_reset_and_signout_clear_trust_and_root() {
    let lab = Arc::new(Mutex::new(TrustLab::default()));
    let server = trust_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_trust(&mut core);
    core.dispatch(&Event::Tab { tab: "inbox".into() });
    assert_eq!(core.state().screen, "inbox");
    assert_eq!(core.state().tab, "inbox");
    assert!(core.state().trust.is_none());
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "inbox", "Back from a tab root stays there");
    // Reset while on trust lands on the root of the tab and clears it.
    core.dispatch(&Event::Tab { tab: "today".into() });
    open_trust(&mut core);
    core.dispatch(&Event::Reset);
    assert_eq!(core.state().screen, "today");
    assert_eq!(core.state().tab, "today");
    assert!(core.state().trust.is_none());
    assert_eq!(core.state().toast.as_ref().map(|toast| toast.kind.as_str()), Some("info"));
    // SignOut clears the trust page and lands on Today.
    open_trust(&mut core);
    core.dispatch(&Event::SignOut);
    assert_eq!(core.state().screen, "today");
    assert!(core.state().trust.is_none());
    assert_eq!(core.connection().status, "signedOut");
    stop(server);
}

#[test]
fn refresh_keeps_trust_and_open_trust_reloads() {
    let lab = Arc::new(Mutex::new(TrustLab::default()));
    let server = trust_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_trust(&mut core);
    let trust_before = serde_json::to_string(&core.state().trust).unwrap();
    let calls = trust_requests(&lab).len();
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "trust");
    assert_eq!(serde_json::to_string(&core.state().trust).unwrap(), trust_before, "refresh keeps the trust page");
    assert_eq!(trust_requests(&lab).len(), calls, "refresh on trust does not refetch it");
    // openTrust on trust reloads/replaces the page.
    lab.lock().unwrap().trust = json!({
        "policies": [],
        "waiting": [],
        "rules": [],
        "approvers": ["people/ana"],
        "more": 1,
        "complete": false,
        "upto": 3
    });
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openTrust"}"#)).unwrap();
    assert_eq!(state["screen"], "trust");
    assert_eq!(state["trust"]["complete"], false);
    assert_eq!(state["trust"]["more"], 1);
    assert_eq!(state["trust"]["rules"], json!([]));
    assert_eq!(state["trust"]["approvers"], json!(["Ana"]));
    assert_eq!(trust_requests(&lab).len(), calls + 1, "openTrust on trust refetches");
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "today");
    assert!(core.state().trust.is_none());
    stop(server);
}

#[test]
fn fixture_state_json_has_trust_null() {
    let core = factkeep_mobile_core::app::AppCore::new(include_str!("../../mvp/fixture.json")).expect("fixture");
    let state: Value = serde_json::from_str(&core.state_json()).expect("fixture state JSON");
    assert_eq!(state["trust"], Value::Null, "fixture state has trust: null");
    assert_eq!(state["members"], Value::Null);
    assert_eq!(state["graph"], Value::Null);
    assert_eq!(state["journal"], Value::Null);
    assert_eq!(state["search"], Value::Null);
}

#[test]
fn open_search_journal_graph_and_members_clear_trust() {
    let lab = Arc::new(Mutex::new(TrustLab::default()));
    let server = trust_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_trust(&mut core);
    for (event, route) in [("openSearch", "search"), ("openJournal", "journal"), ("openGraph", "graph"), ("openMembers", "members")] {
        core.dispatch_json(&format!(r#"{{"type":"{event}"}}"#));
        assert!(core.state().trust.is_none(), "{event} clears trust");
        assert_ne!(core.state().screen, "trust");
        core.dispatch_json(r#"{"type":"openTrust"}"#);
        assert_eq!(core.state().screen, "trust");
        assert!(core.state().trust.is_some());
        let state: Value = serde_json::from_str(&core.state_json()).unwrap();
        assert_eq!(state[route], Value::Null, "openTrust clears the {route} route");
        assert_eq!(state["trust"]["approvers"], json!(["Ana"]));
    }
    assert_eq!(trust_requests(&lab).len(), 5, "one openTrust per loop round");
    stop(server);
}

#[derive(Clone)]
struct HistoryLab {
    requests: Vec<String>,
    page_version: u64,
    versions: Vec<Value>,
    versions_fail: bool,
    page_fail: bool,
}

impl Default for HistoryLab {
    fn default() -> Self {
        Self {
            requests: Vec::new(),
            page_version: 1,
            versions: vec![history_entry(1, json!({ "agent": "agents/writer" }), iso_at(now_secs() - 300), None)],
            versions_fail: false,
            page_fail: false,
        }
    }
}

/// One version line as the server sends it: from = version unless it is a merged burst.
fn history_entry(version: u64, by: Value, at: String, folder: Option<&str>) -> Value {
    let mut entry = json!({ "version": version, "from": version, "by": by, "at": at });
    if let Some(folder) = folder {
        entry["folder"] = json!(folder);
    }
    entry
}

/// The lab chioggia page: v2 has the edited line.
fn history_page(version: u64) -> String {
    let text = if version >= 2 {
        "# Chioggia\n\nThe price is 50.\n\nIt is sweet, salty and crisp.\n"
    } else {
        "# Chioggia\n\nThe price is 50.\n\nIt is sweet, and a little salty.\n"
    };
    json!({
        "key": "notes/chioggia",
        "version": version,
        "newest": version,
        "text": {
            "markdown": text,
            "key": "notes/chioggia",
            "title": "Chioggia",
            "by": { "agent": "agents/writer" },
            "at": "2026-12-30T23:01:55.29Z",
            "properties": { "list": [] }
        },
        "review": { "standing": "draft" }
    })
    .to_string()
}

fn history_saved_page(version: u64) -> String {
    json!({
        "key": "notes/trial-note",
        "version": version,
        "newest": version,
        "text": {
            "markdown": "# Trial note\n\nFirst line.\n\nSecond line.\n",
            "key": "notes/trial-note",
            "title": "Trial note",
            "by": { "person": "people/ana" },
            "at": "2026-12-30T23:04:00Z",
            "properties": { "list": [] }
        },
        "review": { "standing": "draft" }
    })
    .to_string()
}

fn history_requests(lab: &Arc<Mutex<HistoryLab>>) -> Vec<String> {
    lab.lock().unwrap().requests.iter().filter(|line| line.contains("/v1/page/versions")).cloned().collect()
}

fn history_lab_server(lab: Arc<Mutex<HistoryLab>>) -> (String, Arc<AtomicBool>, thread::JoinHandle<()>) {
    mock_server(move |method, path, _body| {
        let mut lab = lab.lock().unwrap();
        lab.requests.push(format!("{method} {path}"));
        match (method, path) {
            ("GET", "/v1/me") => (200, me()),
            ("GET", "/v1/today") => (200, today(false)),
            ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [] }).to_string()),
            ("GET", p) if p.starts_with("/v1/page/threads") => (200, no_threads()),
            ("GET", p) if p.starts_with("/v1/page/versions") => {
                if lab.versions_fail {
                    (500, json!({ "code": "server", "message": "versions are down" }).to_string())
                } else {
                    (200, json!({ "key": "notes/chioggia", "versions": lab.versions.clone(), "complete": true, "upto": 3 }).to_string())
                }
            }
            ("GET", p) if p.starts_with("/v1/page") => {
                if lab.page_fail {
                    (500, json!({ "code": "server", "message": "page is down" }).to_string())
                } else if p.contains("trial-note") {
                    (200, history_saved_page(lab.page_version))
                } else {
                    (200, history_page(lab.page_version))
                }
            }
            ("POST", "/v1/do/page.save") => (200, json!({ "commit": 8, "key": "notes/trial-note", "version": lab.page_version, "written": true }).to_string()),
            _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
        }
    })
}

#[test]
fn open_page_maps_history_and_caches_it() {
    let lab = Arc::new(Mutex::new(HistoryLab::default()));
    let server = history_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_chioggia(&mut core);
    assert_eq!(core.connection().status, "ready");
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(state["screen"], "page");
    let history = state["page"]["history"].as_array().expect("page.history");
    assert_eq!(history.len(), 1);
    assert_eq!(history[0]["version"], 1);
    assert_eq!(history[0]["from"], 1, "a single version has from == version");
    assert_eq!(history[0]["by"], "writer");
    assert_eq!(history[0]["current"], true);
    assert_eq!(history[0]["folder"], "");
    assert_eq!(history[0]["when"], "5 min ago");
    let cached = state["pages"].as_array().unwrap().iter().find(|page| page["id"] == "notes/chioggia").expect("cached page");
    assert_eq!(cached["history"], state["page"]["history"], "the cached page carries the same history");
    let versions_requests = history_requests(&lab);
    // The news prefetch asks first, then open_page asks for the open page.
    assert_eq!(versions_requests, vec!["GET /v1/page/versions?key=notes%2Fchioggia".to_string(); 2], "the versions request names the page key");
    // Comments/threads still load as before (none here).
    assert_eq!(state["page"]["comments"], json!([]));
    assert_eq!(state["page"]["threads"], json!([]));
    assert_eq!(state["toast"], Value::Null, "a history fetch adds no toast");
    stop(server);
}

#[test]
fn multi_version_history_is_newest_first_keeps_from_and_marks_only_current() {
    let at = now_secs();
    let mut merged = history_entry(6, json!({ "agent": "agents/writer" }), iso_at(at - 60), Some("sys/folders/shop"));
    merged["from"] = json!(5);
    let mut plain = history_entry(4, json!({ "person": "people/ana" }), iso_at(at - 3_600), None);
    plain.as_object_mut().unwrap().remove("from");
    let unknown = history_entry(3, json!({}), iso_at(at - 86_400), None);
    let mut absent = history_entry(2, Value::Null, iso_at(at - 172_800), None);
    absent.as_object_mut().unwrap().remove("by");
    absent["from"] = json!(1);
    let lab = Arc::new(Mutex::new(HistoryLab {
        page_version: 6,
        versions: vec![merged, plain, unknown, absent],
        ..Default::default()
    }));
    let server = history_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_chioggia(&mut core);
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    let history = state["page"]["history"].as_array().expect("page.history");
    assert_eq!(history.iter().map(|line| line["version"].as_u64().unwrap()).collect::<Vec<_>>(), vec![6, 4, 3, 2], "server order is kept, newest first");
    assert_eq!(history.iter().map(|line| line["from"].as_u64().unwrap()).collect::<Vec<_>>(), vec![5, 4, 3, 1], "from passes through; absent from defaults to version");
    assert_eq!(history.iter().map(|line| line["current"].as_bool().unwrap()).collect::<Vec<_>>(), vec![true, false, false, false], "only the page's current version is current");
    assert_eq!(history.iter().map(|line| line["by"].as_str().unwrap().to_string()).collect::<Vec<_>>(), vec!["writer", "Ana", "", ""], "unknown and absent by are empty");
    assert_eq!(history[0]["folder"], "sys/folders/shop", "folder passes through");
    assert_eq!(history[1]["folder"], "", "no folder is an empty string");
    assert_eq!(history[2]["folder"], "");
    assert_eq!(history[3]["folder"], "");
    assert_eq!(history[0]["when"], "1 min ago");
    assert_eq!(history[1]["when"], "1 h ago");
    assert_eq!(history[2]["when"], "yesterday");
    assert_eq!(history[3]["when"], "2 days ago");
    stop(server);
}

#[test]
fn refresh_while_page_open_picks_up_a_new_version() {
    let lab = Arc::new(Mutex::new(HistoryLab::default()));
    let server = history_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_chioggia(&mut core);
    let before: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(before["page"]["history"].as_array().map(|history| history.len()), Some(1));
    assert_eq!(before["page"]["body"][1], "It is sweet, and a little salty.");
    // The agent saves v2; refresh while the page is open picks it up.
    lab.lock().unwrap().page_version = 2;
    lab.lock().unwrap().versions = vec![
        history_entry(2, json!({ "agent": "agents/writer" }), iso_at(now_secs() - 60), None),
        history_entry(1, json!({ "agent": "agents/writer" }), iso_at(now_secs() - 300), None),
    ];
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "page", "refresh keeps the page open");
    assert!(core.state().toast.is_none(), "a good refresh adds no toast");
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    let history = state["page"]["history"].as_array().expect("history after refresh");
    assert_eq!(history.iter().map(|line| line["version"].as_u64().unwrap()).collect::<Vec<_>>(), vec![2, 1]);
    assert_eq!(history.iter().map(|line| line["from"].as_u64().unwrap()).collect::<Vec<_>>(), vec![2, 1]);
    assert_eq!(history.iter().map(|line| line["current"].as_bool().unwrap()).collect::<Vec<_>>(), vec![true, false], "current moves to the new version");
    assert_eq!(history[0]["by"], "writer");
    assert_eq!(history[1]["by"], "writer");
    assert_eq!(state["page"]["body"][1], "It is sweet, salty and crisp.", "the open page shows the new version");
    assert!(state["page"]["body"].as_array().unwrap().iter().all(|line| line != "It is sweet, and a little salty."));
    let cached = state["pages"].as_array().unwrap().iter().find(|page| page["id"] == "notes/chioggia").expect("cached page");
    assert_eq!(cached["history"], state["page"]["history"], "the cached page history moves too");
    stop(server);
}

#[test]
fn history_failure_never_fails_the_page() {
    // A fresh page with no cached history opens with empty history: no failure, no toast.
    let lab = Arc::new(Mutex::new(HistoryLab { versions_fail: true, ..Default::default() }));
    let server = history_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_chioggia(&mut core);
    assert_eq!(core.state().screen, "page");
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(state["page"]["history"], json!([]), "empty history when the versions read fails");
    assert_eq!(state["page"]["id"], "notes/chioggia");
    assert_eq!(state["connection"]["status"], "ready", "the connection stays ready");
    assert_eq!(state["connection"]["error"], Value::Null);
    assert_eq!(state["toast"], Value::Null, "a versions failure adds no toast");
    // Once history loaded, a failed versions read on refresh keeps the cached history.
    lab.lock().unwrap().versions_fail = false;
    lab.lock().unwrap().versions = vec![history_entry(1, json!({ "agent": "agents/writer" }), iso_at(now_secs() - 300), None)];
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    let before: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(before["page"]["history"].as_array().map(|history| history.len()), Some(1), "history loaded on the second open");
    assert_eq!(before["page"]["history"][0]["current"], true);
    lab.lock().unwrap().versions_fail = true;
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "page");
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(state["page"]["history"], before["page"]["history"], "a failed versions refresh keeps the cached history");
    assert_eq!(state["connection"]["status"], "ready");
    assert_eq!(state["toast"], Value::Null);
    // A failed page read on refresh also keeps the cached page and its history.
    lab.lock().unwrap().versions_fail = false;
    lab.lock().unwrap().page_fail = true;
    lab.lock().unwrap().page_version = 2;
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "page");
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(state["page"]["body"][1], "It is sweet, and a little salty.", "a failed page read keeps the cached page");
    assert_eq!(state["page"]["history"], before["page"]["history"], "a failed page read keeps the cached history");
    assert_eq!(state["toast"], Value::Null);
    stop(server);
}

#[test]
fn save_page_attaches_history() {
    let lab = Arc::new(Mutex::new(HistoryLab {
        versions: vec![history_entry(1, json!({ "person": "people/ana" }), iso_at(now_secs() - 60), None)],
        ..Default::default()
    }));
    let server = history_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    core.refresh();
    core.dispatch(&Event::SavePage { title: "Trial note".into(), body: "First line.\n\nSecond line.".into() });
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "page");
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(state["page"]["id"], "notes/trial-note");
    let history = state["page"]["history"].as_array().expect("new page history");
    assert_eq!(history.len(), 1);
    assert_eq!(history[0]["version"], 1);
    assert_eq!(history[0]["from"], 1);
    assert_eq!(history[0]["by"], "Ana");
    assert_eq!(history[0]["current"], true);
    assert_eq!(history[0]["folder"], "");
    assert_eq!(history[0]["when"], "1 min ago");
    let versions_requests = history_requests(&lab);
    assert!(versions_requests.iter().any(|line| line.contains("key=notes%2Ftrial-note")), "versions asked for the new page: {versions_requests:?}");
    let cached = state["pages"].as_array().unwrap().iter().find(|page| page["id"] == "notes/trial-note").expect("cached new page");
    assert_eq!(cached["history"], state["page"]["history"]);
    stop(server);
}

#[test]
fn save_page_history_failure_is_best_effort() {
    let lab = Arc::new(Mutex::new(HistoryLab { versions_fail: true, ..Default::default() }));
    let server = history_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    core.refresh();
    core.dispatch(&Event::SavePage { title: "Trial note".into(), body: "First line.".into() });
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "page");
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(state["page"]["id"], "notes/trial-note");
    assert_eq!(state["page"]["history"], json!([]), "empty history when the versions read fails for a new page");
    assert_eq!(state["connection"]["status"], "ready");
    assert_eq!(state["connection"]["error"], Value::Null);
    assert_eq!(state["toast"]["kind"], "ok", "the save's own toast stays; versions adds no warning");
    assert_eq!(state["toast"]["text"], "Saved “Trial note”");
    stop(server);
}

#[test]
fn page_opened_from_news_prefetch_carries_history() {
    let lab = Arc::new(Mutex::new(HistoryLab::default()));
    let server = history_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    let cached = state["pages"].as_array().unwrap().iter().find(|page| page["id"] == "notes/chioggia").expect("prefetched page");
    let cached_history = cached["history"].as_array().expect("prefetched page history");
    assert_eq!(cached_history.len(), 1, "the prefetched page carries its history");
    assert_eq!(cached_history[0]["version"], 1);
    assert_eq!(cached_history[0]["from"], 1);
    assert_eq!(cached_history[0]["by"], "writer");
    assert_eq!(cached_history[0]["current"], true);
    assert!(history_requests(&lab).iter().any(|line| line.contains("key=notes%2Fchioggia")), "history asked during the news prefetch: {:?}", history_requests(&lab));
    // Opening the page from the news line carries the same history.
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(core.state().screen, "page");
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    let history = state["page"]["history"].as_array().expect("open page history");
    assert_eq!(history.len(), 1);
    assert_eq!(history[0]["version"], 1);
    assert_eq!(history[0]["from"], 1);
    assert_eq!(history[0]["by"], "writer");
    assert_eq!(history[0]["current"], true);
    stop(server);
}

#[test]
fn fixture_state_json_has_history_empty_on_pages() {
    let mut fixture = factkeep_mobile_core::app::AppCore::new(include_str!("../../mvp/fixture.json")).expect("fixture");
    let state: Value = serde_json::from_str(&fixture.state_json()).expect("fixture state JSON");
    let pages = state["pages"].as_array().expect("fixture pages");
    assert_eq!(pages.len(), 3, "the fixture has three pages");
    for page in pages {
        assert_eq!(page["history"], json!([]), "fixture page {} has empty history", page["id"]);
    }
    // A note saved in the fixture also starts with an empty history.
    fixture.dispatch(&Event::SavePage { title: "Fixture note".into(), body: "One line.".into() });
    let saved: Value = serde_json::from_str(&fixture.state_json()).expect("fixture state after save");
    assert_eq!(saved["page"]["title"], "Fixture note");
    assert_eq!(saved["page"]["history"], json!([]));
}
#[derive(Clone)]
struct VersionLab {
    requests: Vec<String>,
    page_version: u64,
    news_version: u64,
    versions: Vec<Value>,
}

impl Default for VersionLab {
    fn default() -> Self {
        Self {
            requests: Vec::new(),
            page_version: 1,
            news_version: 1,
            versions: vec![history_entry(1, json!({ "agent": "agents/writer" }), iso_at(now_secs() - 300), None)],
        }
    }
}

/// Today's news with the line about chioggia naming `news_version`.
fn version_news(news_version: u64) -> String {
    let mut day: Value = serde_json::from_str(&today(false)).expect("today fixture");
    day["news"]["list"][0]["page"]["version"] = json!(news_version);
    day.to_string()
}

/// A page answer that honours the version asked for: a request naming v1 gets
/// the old body, a request naming v2 or no version gets the newest body, so a
/// stale remembered version is visible in the test.
fn version_page(lab: &VersionLab, path: &str) -> String {
    let requested = path.split("version=").nth(1).and_then(|rest| rest.split('&').next()).and_then(|text| text.parse::<u64>().ok());
    history_page(requested.unwrap_or(lab.page_version))
}

fn version_lab_server(lab: Arc<Mutex<VersionLab>>) -> (String, Arc<AtomicBool>, thread::JoinHandle<()>) {
    mock_server(move |method, path, _body| {
        let mut lab = lab.lock().unwrap();
        lab.requests.push(format!("{method} {path}"));
        match (method, path) {
            ("GET", "/v1/me") => (200, me()),
            ("GET", "/v1/today") => (200, version_news(lab.news_version)),
            ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [] }).to_string()),
            ("GET", p) if p.starts_with("/v1/page/threads") => (200, no_threads()),
            ("GET", p) if p.starts_with("/v1/page/versions") => (200, json!({ "key": "notes/chioggia", "versions": lab.versions.clone(), "complete": true, "upto": 3 }).to_string()),
            ("GET", p) if p.starts_with("/v1/page") => (200, version_page(&lab, p)),
            ("GET", p) if p.starts_with("/v1/journal") => (200, json!({ "entries": [], "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/graph") => (200, json!({ "things": [], "lines": [], "total": 0, "complete": true }).to_string()),
            _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
        }
    })
}

/// Bumps chioggia to v2 (Ana edited it after the agent's v1) and sets what the
/// news line names.
fn bump_to_two(lab: &Arc<Mutex<VersionLab>>, news_version: u64) {
    let mut lab = lab.lock().unwrap();
    lab.page_version = 2;
    lab.news_version = news_version;
    lab.versions = vec![
        history_entry(2, json!({ "person": "people/ana" }), iso_at(now_secs() - 60), None),
        history_entry(1, json!({ "agent": "agents/writer" }), iso_at(now_secs() - 300), None),
    ];
}

/// Opens chioggia at v1, bumps the lab to v2, opens the given list route, then
/// reopens the page from there: the newest version must show and be remembered.
fn reopen_from_list_route_shows_newest(route: &str, open_event: &str) {
    let lab = Arc::new(Mutex::new(VersionLab::default()));
    let server = version_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    core.refresh();
    // First open from Today: the news line names v1, so the page shows v1.
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(core.state().page.as_ref().map(|page| page.body[1].as_str()), Some("It is sweet, and a little salty."), "{route}: the first open is v1");
    bump_to_two(&lab, 2);
    core.dispatch_json(open_event);
    assert_eq!(core.state().screen, route);
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(core.state().screen, "page");
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(state["page"]["body"][1], "It is sweet, salty and crisp.", "{route}: the newest version's body");
    let history = state["page"]["history"].as_array().expect("page.history");
    assert_eq!(history.iter().map(|line| line["version"].as_u64().unwrap()).collect::<Vec<_>>(), vec![2, 1], "{route}: newest first");
    assert_eq!(history.iter().map(|line| line["current"].as_bool().unwrap()).collect::<Vec<_>>(), vec![true, false], "{route}: current is the version the page was read at");
    // Back still returns to the origin; reopening from the list still gets v2.
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, route, "{route}: Back returns to the origin");
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    let again: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(again["page"]["body"][1], "It is sweet, salty and crisp.", "{route}: a second reopen gets v2");
    assert_eq!(again["page"]["history"][0]["current"], true);
    // Today (which uses the remembered version) now opens v2 without a refresh:
    // the list-route open remembered the newest version.
    core.dispatch(&Event::Tab { tab: "today".into() });
    assert_eq!(core.state().screen, "today");
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(state["page"]["body"][1], "It is sweet, salty and crisp.", "{route}: the newest version was remembered");
    let history = state["page"]["history"].as_array().expect("page.history");
    assert_eq!(history.iter().map(|line| line["current"].as_bool().unwrap()).collect::<Vec<_>>(), vec![true, false]);
    stop(server);
}

#[test]
fn reopen_from_search_shows_newest_version() {
    reopen_from_list_route_shows_newest("search", r#"{"type":"openSearch"}"#);
}

#[test]
fn reopen_from_journal_shows_newest_version() {
    reopen_from_list_route_shows_newest("journal", r#"{"type":"openJournal"}"#);
}

#[test]
fn reopen_from_graph_shows_newest_version() {
    reopen_from_list_route_shows_newest("graph", r#"{"type":"openGraph"}"#);
}

#[test]
fn today_news_prefetch_updates_remembered_version() {
    let lab = Arc::new(Mutex::new(VersionLab::default()));
    let server = version_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    core.refresh();
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    let first: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(first["page"]["body"][1], "It is sweet, and a little salty.");
    assert_eq!(first["page"]["history"][0]["version"], 1);
    // Back to Today; a newer news line names v2 while the page is already cached.
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "today");
    bump_to_two(&lab, 2);
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "today");
    // From Today (not a list route) the version the news line names is used.
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(state["page"]["body"][1], "It is sweet, salty and crisp.", "the newer news line's v2 is honoured from Today");
    let history = state["page"]["history"].as_array().expect("page.history");
    assert_eq!(history.iter().map(|line| line["version"].as_u64().unwrap()).collect::<Vec<_>>(), vec![2, 1]);
    assert_eq!(history.iter().map(|line| line["current"].as_bool().unwrap()).collect::<Vec<_>>(), vec![true, false]);
    assert!(lab.lock().unwrap().requests.iter().any(|line| line == "GET /v1/page?key=notes%2Fchioggia&version=2"), "Today's open names the remembered news version: {:?}", lab.lock().unwrap().requests);
    stop(server);
}

#[test]
fn refresh_updates_remembered_version() {
    let lab = Arc::new(Mutex::new(VersionLab::default()));
    let server = version_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    core.refresh();
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(core.state().page.as_ref().map(|page| page.body[1].as_str()), Some("It is sweet, and a little salty."));
    // The page is bumped to v2 while the news line still names v1.
    bump_to_two(&lab, 1);
    core.refresh();
    assert_eq!(core.state().screen, "page");
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(state["page"]["body"][1], "It is sweet, salty and crisp.", "refresh while open reads the newest version");
    let history = state["page"]["history"].as_array().expect("page.history");
    assert_eq!(history.iter().map(|line| line["version"].as_u64().unwrap()).collect::<Vec<_>>(), vec![2, 1]);
    assert_eq!(history.iter().map(|line| line["current"].as_bool().unwrap()).collect::<Vec<_>>(), vec![true, false]);
    // Back to Today, then reopen without refreshing: the remembered version is 2.
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "today");
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(state["page"]["body"][1], "It is sweet, salty and crisp.", "the remembered version follows the refresh");
    let history = state["page"]["history"].as_array().expect("page.history");
    assert_eq!(history.iter().map(|line| line["version"].as_u64().unwrap()).collect::<Vec<_>>(), vec![2, 1]);
    assert_eq!(history.iter().map(|line| line["current"].as_bool().unwrap()).collect::<Vec<_>>(), vec![true, false]);
    assert!(lab.lock().unwrap().requests.iter().any(|line| line == "GET /v1/page?key=notes%2Fchioggia&version=2"), "the reopen from Today names the remembered v2: {:?}", lab.lock().unwrap().requests);
    stop(server);
}
#[derive(Clone)]
struct TaskLab {
    requests: Vec<String>,
    tasks: Value,
    task: Value,
    names: Value,
    tasks_fail: bool,
    tasks_signed_out: bool,
    task_fail: bool,
    task_signed_out: bool,
    names_fail: bool,
}

impl Default for TaskLab {
    fn default() -> Self {
        Self {
            requests: Vec::new(),
            tasks: json!({ "lines": [], "total": 0, "complete": true }),
            task: json!({ "task": { "title": "", "goal": "" }, "line": { "key": "" }, "steps": [] }),
            names: json!({ "names": {} }),
            tasks_fail: false,
            tasks_signed_out: false,
            task_fail: false,
            task_signed_out: false,
            names_fail: false,
        }
    }
}

fn task_lab_server(lab: Arc<Mutex<TaskLab>>) -> (String, Arc<AtomicBool>, thread::JoinHandle<()>) {
    mock_server(move |method, path, body| {
        let mut lab = lab.lock().unwrap();
        lab.requests.push(format!("{method} {path} {body}"));
        match (method, path) {
            ("GET", "/v1/me") => (200, me()),
            ("GET", "/v1/today") => (200, today(false)),
            ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [] }).to_string()),
            ("POST", "/v1/ask/names") => {
                if lab.names_fail {
                    (500, json!({ "code": "server", "message": "names are down" }).to_string())
                } else {
                    (200, lab.names.clone().to_string())
                }
            }
            ("GET", p) if p.starts_with("/v1/tasks") => {
                if lab.tasks_signed_out {
                    (401, json!({ "code": "no_key", "message": "this needs a good key" }).to_string())
                } else if lab.tasks_fail {
                    (500, json!({ "code": "server", "message": "tasks are down" }).to_string())
                } else {
                    (200, lab.tasks.clone().to_string())
                }
            }
            ("GET", p) if p.starts_with("/v1/task?") => {
                if lab.task_signed_out {
                    (401, json!({ "code": "no_key", "message": "this needs a good key" }).to_string())
                } else if lab.task_fail {
                    (500, json!({ "code": "server", "message": "task is down" }).to_string())
                } else {
                    (200, lab.task.clone().to_string())
                }
            }
            ("GET", p) if p.starts_with("/v1/page/threads") => (200, no_threads()),
            ("GET", p) if p.starts_with("/v1/page/versions") => (200, json!({ "versions": [], "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/page") => (200, chioggia_page()),
            ("GET", p) if p.starts_with("/v1/journal") => (200, json!({ "entries": [], "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/graph") => (200, json!({ "things": [], "lines": [], "total": 0, "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/members") => (200, json!({ "members": [], "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/agents") => (200, json!({ "agents": [] }).to_string()),
            ("GET", p) if p.starts_with("/v1/trust") => (200, json!({ "policies": [], "waiting": [], "rules": [], "approvers": [], "more": 0, "complete": true }).to_string()),
            _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
        }
    })
}

/// A names answer from (key, title) pairs.
fn names_of(pairs: &[(&str, &str)]) -> Value {
    let mut map = serde_json::Map::new();
    for (key, title) in pairs {
        map.insert((*key).to_string(), json!(title));
    }
    json!({ "names": Value::Object(map) })
}

fn task_key(short: &str) -> String {
    format!("sys/tasks/2026-12-31-test/{short}")
}

fn task_row(short: &str, title: &str, state: Value, is: Option<&str>, for_: Option<&str>) -> Value {
    let mut line = json!({
        "key": task_key(short),
        "title": title,
        "state": state,
        "asked_by": "people/ana",
        "changed_at": iso_at(now_secs() - 60),
    });
    if let Some(is) = is {
        line["is"] = json!(is);
    }
    if let Some(for_) = for_ {
        line["for"] = json!(for_);
    }
    line
}

fn task_board(lines: Vec<Value>, total: u64, complete: bool, next: Option<&str>) -> Value {
    let mut board = json!({ "lines": lines, "total": total, "complete": complete });
    if let Some(next) = next {
        board["next"] = json!(next);
    }
    board
}

fn task_story(line: Value, task: Value, steps: Vec<Value>) -> Value {
    json!({ "task": task, "line": line, "steps": steps })
}

fn tasks_requests(lab: &Arc<Mutex<TaskLab>>) -> Vec<String> {
    lab.lock().unwrap().requests.iter().filter(|line| line.starts_with("GET /v1/tasks")).cloned().collect()
}

fn detail_requests(lab: &Arc<Mutex<TaskLab>>) -> Vec<String> {
    lab.lock().unwrap().requests.iter().filter(|line| line.starts_with("GET /v1/task?")).cloned().collect()
}

/// The keys of the most recent POST /v1/ask/names call.
fn names_keys(lab: &Arc<Mutex<TaskLab>>) -> Vec<String> {
    let requests = lab.lock().unwrap().requests.clone();
    let last = requests.iter().filter(|line| line.starts_with("POST /v1/ask/names ")).last().cloned();
    let Some(line) = last else { return Vec::new(); };
    let body = line.trim_start_matches("POST /v1/ask/names ");
    serde_json::from_str::<Value>(body).ok().and_then(|value| value["keys"].as_array().map(|keys| keys.iter().filter_map(|key| key.as_str().map(str::to_string)).collect())).unwrap_or_default()
}

fn open_board(core: &mut LiveCore) {
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    core.dispatch_json(r#"{"type":"openTasks"}"#);
    assert_eq!(core.state().screen, "tasks");
}

fn open_task(core: &mut LiveCore, key: &str) {
    assert_eq!(core.state().screen, "tasks");
    core.dispatch_json(&json!({ "type": "openTask", "task": key }).to_string());
    assert_eq!(core.state().screen, "task");
}

#[test]
fn fixture_state_json_has_task_fields_null() {
    let core = factkeep_mobile_core::app::AppCore::new(include_str!("../../mvp/fixture.json")).expect("fixture");
    let state: Value = serde_json::from_str(&core.state_json()).expect("fixture state JSON");
    assert_eq!(state["taskBoard"], Value::Null, "fixture state has taskBoard: null");
    assert_eq!(state["task"], Value::Null, "fixture state has task: null");
    assert_eq!(state["screen"], "today");
}

#[test]
fn open_tasks_maps_fresh_empty_board_and_is_ignored_until_ready() {
    let lab = Arc::new(Mutex::new(TaskLab::default()));
    let server = task_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openTasks"}"#);
    assert_eq!(core.state_json(), before, "openTasks is ignored before ready");
    assert!(lab.lock().unwrap().requests.is_empty(), "no request before ready");
    core.refresh();
    let tab = core.state().tab.clone();
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openTasks"}"#)).unwrap();
    assert_eq!(state["screen"], "tasks");
    assert_eq!(state["tab"], tab);
    assert_eq!(state["item"], Value::Null);
    assert_eq!(state["page"], Value::Null);
    assert_eq!(state["toast"], Value::Null);
    assert_eq!(state["search"], Value::Null);
    assert_eq!(state["journal"], Value::Null);
    assert_eq!(state["graph"], Value::Null);
    assert_eq!(state["members"], Value::Null);
    assert_eq!(state["trust"], Value::Null);
    assert_eq!(state["task"], Value::Null);
    assert_eq!(state["taskBoard"]["groups"], json!([]), "an empty board has no groups");
    assert_eq!(state["taskBoard"]["total"], 0);
    assert_eq!(state["taskBoard"]["complete"], true);
    assert_eq!(state["taskBoard"]["more"], false);
    assert_eq!(tasks_requests(&lab).len(), 1);
    assert!(names_keys(&lab).is_empty(), "no names call when there are no keys");
    stop(server);
}

#[test]
fn open_tasks_groups_order_where_labels_and_line_names() {
    let mut you = task_row("you-line", "Mine in work", json!({ "claimed": { "by": "people/ana", "instance": "w1", "until": "2027-01-02T00:00:00Z" } }), None, None);
    you["page"] = json!("notes/chioggia");
    you["asked_by"] = json!("people/ana");
    you["made"] = json!([{ "key": "notes/a" }, { "key": "notes/c" }, { "key": "notes/b" }]);
    you["until"] = json!("2027-01-02");
    let mut alpha = task_row("alpha-line", "Alpha's task", json!("open"), Some("to_do"), Some("agents/alpha"));
    alpha["asked_by"] = json!("agents/writer");
    let mut writer_open = task_row("writer-open", "Open writer task", json!("open"), None, Some("agents/writer"));
    writer_open["page"] = json!("handbook/how-we-work");
    let mut done_decide = task_row("done-decide", "Done but waits", json!("done"), None, Some("agents/writer"));
    done_decide["decide"] = json!([{ "key": "handbook/how-we-work" }]);
    let done_plain = task_row("done-plain", "Plain done", json!("done"), None, Some("agents/writer"));
    let waiting = task_row("waiting", "Waiting task", json!({ "waiting": "Which peas?" }), None, Some("agents/writer"));
    let dropped = task_row("dropped", "Dropped task", json!({ "dropped": "Too late" }), None, Some("agents/writer"));
    let claimed_writer = task_row("claimed-writer", "Claimed for zed", json!({ "claimed": { "by": "agents/writer", "instance": "w2", "until": "2027-01-02T00:00:00Z" } }), None, Some("agents/zed"));
    let zed = task_row("zed-line", "Zed in work", json!("open"), Some("in_work"), Some("agents/zed"));
    let nobody = task_row("nobody-line", "Nobody's task", json!("open"), None, None);
    let lines = vec![you, alpha, writer_open, done_decide, done_plain, waiting, dropped, claimed_writer, zed, nobody];
    let lab = Arc::new(Mutex::new(TaskLab {
        tasks: task_board(lines, 10, true, Some("cursor")),
        names: names_of(&[("notes/chioggia", "Chioggia"), ("notes/a", "Alpha note"), ("notes/b", "Beta note"), ("handbook/how-we-work", "How we work here")]),
        ..Default::default()
    }));
    let server = task_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_board(&mut core);
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    let board = &state["taskBoard"];
    assert_eq!(board["total"], 10);
    assert_eq!(board["complete"], true);
    assert_eq!(board["more"], true, "next present makes more true");
    let groups = board["groups"].as_array().expect("taskBoard.groups");
    let names: Vec<&str> = groups.iter().map(|group| group["name"].as_str().unwrap()).collect();
    assert_eq!(names, vec!["You", "alpha", "writer", "zed", "Nobody yet"], "You first, others by name, Nobody yet last");
    let counts: Vec<usize> = groups.iter().map(|group| group["lines"].as_array().unwrap().len()).collect();
    assert_eq!(counts, vec![1, 1, 6, 1, 1]);
    // You: claimed by the signed-in person; made keeps two titles and counts the rest; until stays raw.
    let you_line = &groups[0]["lines"][0];
    assert_eq!(you_line["key"], task_key("you-line"));
    assert_eq!(you_line["title"], "Mine in work");
    assert_eq!(you_line["where"], "in_work");
    assert_eq!(you_line["whereLabel"], "In work");
    assert_eq!(you_line["forName"], "You");
    assert_eq!(you_line["askedBy"], "You");
    assert_eq!(you_line["pageTitle"], "Chioggia");
    assert_eq!(you_line["made"], json!(["Alpha note", "notes/c"]), "two made titles, names fallback raw key");
    assert_eq!(you_line["madeMore"], 1, "one more made page than the two shown");
    assert_eq!(you_line["until"], "2027-01-02");
    // alpha: explicit is; asked by writer.
    assert_eq!(groups[1]["lines"][0]["forName"], "alpha");
    assert_eq!(groups[1]["lines"][0]["askedBy"], "writer");
    assert_eq!(groups[1]["lines"][0]["where"], "to_do");
    assert_eq!(groups[1]["lines"][0]["whereLabel"], "To do");
    assert_eq!(groups[1]["lines"][0]["made"], json!([]));
    // writer: server order kept; every where label; claimed wins over for.
    let writer = groups[2]["lines"].as_array().unwrap();
    assert_eq!(writer.len(), 6);
    assert_eq!(writer[0]["pageTitle"], "How we work here");
    assert_eq!(writer[0]["where"], "to_do");
    assert_eq!(writer[0]["whereLabel"], "To do");
    assert_eq!(writer[1]["where"], "waits");
    assert_eq!(writer[1]["whereLabel"], "Waits for a yes", "done with decide waits");
    assert_eq!(writer[2]["where"], "done");
    assert_eq!(writer[2]["whereLabel"], "Done");
    assert_eq!(writer[3]["where"], "waits");
    assert_eq!(writer[3]["whereLabel"], "Waits for a yes", "waiting state waits");
    assert_eq!(writer[4]["where"], "dropped");
    assert_eq!(writer[4]["whereLabel"], "Dropped");
    assert_eq!(writer[5]["key"], task_key("claimed-writer"));
    assert_eq!(writer[5]["where"], "in_work");
    assert_eq!(writer[5]["whereLabel"], "In work");
    assert_eq!(writer[5]["forName"], "writer", "claimed.by wins over for zed");
    assert_eq!(writer[0]["forName"], "writer");
    assert_eq!(writer[0]["askedBy"], "You");
    // zed: explicit is wins over the open state.
    assert_eq!(groups[3]["lines"][0]["forName"], "zed");
    assert_eq!(groups[3]["lines"][0]["where"], "in_work");
    assert_eq!(groups[3]["lines"][0]["whereLabel"], "In work");
    // Nobody yet: no for and no claim.
    assert_eq!(groups[4]["lines"][0]["forName"], "Nobody yet");
    assert_eq!(groups[4]["lines"][0]["where"], "to_do");
    assert_eq!(groups[4]["lines"][0]["whereLabel"], "To do");
    assert_eq!(groups[4]["lines"][0]["pageTitle"], "");
    // One names call for all page and made keys, sorted and deduplicated.
    assert_eq!(names_keys(&lab), vec!["handbook/how-we-work", "notes/a", "notes/b", "notes/c", "notes/chioggia"]);
    assert_eq!(tasks_requests(&lab).len(), 1);
    stop(server);
}

#[test]
fn open_tasks_on_tasks_reloads_and_more_follows_next_and_complete() {
    let first = task_row("one", "First task", json!("open"), None, None);
    let second = task_row("two", "Second task", json!("open"), None, None);
    let lab = Arc::new(Mutex::new(TaskLab { tasks: task_board(vec![first.clone()], 1, true, None), ..Default::default() }));
    let server = task_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_board(&mut core);
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(state["taskBoard"]["total"], 1);
    assert_eq!(state["taskBoard"]["more"], false);
    assert_eq!(tasks_requests(&lab).len(), 1);
    // openTasks on the board reloads; complete false makes more true.
    lab.lock().unwrap().tasks = task_board(vec![first, second], 2, false, None);
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openTasks"}"#)).unwrap();
    assert_eq!(state["screen"], "tasks");
    assert_eq!(state["taskBoard"]["complete"], false);
    assert_eq!(state["taskBoard"]["more"], true, "not complete makes more true");
    assert_eq!(state["taskBoard"]["total"], 2);
    assert_eq!(state["taskBoard"]["groups"][0]["lines"].as_array().unwrap().len(), 2, "the new line appears");
    assert_eq!(tasks_requests(&lab).len(), 2, "openTasks on tasks refetches");
    // A complete answer without next is not more.
    let extra = task_row("three", "Third task", json!("open"), None, None);
    lab.lock().unwrap().tasks = task_board(vec![extra], 3, true, None);
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openTasks"}"#)).unwrap();
    assert_eq!(state["taskBoard"]["more"], false);
    assert_eq!(state["taskBoard"]["total"], 3);
    stop(server);
}

#[test]
fn open_tasks_failure_and_signed_out_follow_the_route_pattern() {
    let lab = Arc::new(Mutex::new(TaskLab::default()));
    let server = task_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    core.refresh();
    lab.lock().unwrap().tasks_fail = true;
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openTasks"}"#)).unwrap();
    assert_eq!(state["screen"], "today", "a failed board from Today stays on Today");
    assert_eq!(state["taskBoard"], Value::Null);
    assert_eq!(state["task"], Value::Null);
    assert_eq!(state["toast"]["kind"], "warn");
    assert_eq!(state["toast"]["text"], "Couldn't open tasks: tasks are down");
    assert_eq!(state["connection"]["status"], "server");
    // On the board, a failed reload keeps the old board and the screen.
    lab.lock().unwrap().tasks_fail = false;
    open_board(&mut core);
    let board_before = serde_json::to_string(&core.state().task_board).unwrap();
    lab.lock().unwrap().tasks_fail = true;
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openTasks"}"#)).unwrap();
    assert_eq!(state["screen"], "tasks");
    assert_eq!(serde_json::to_string(&core.state().task_board).unwrap(), board_before, "a failed reload keeps the old board");
    assert_eq!(state["toast"]["text"], "Couldn't open tasks: tasks are down");
    assert_eq!(state["connection"]["status"], "server");
    // Recover, then a signed-out board call clears the workspace and goes to Today.
    lab.lock().unwrap().tasks_fail = false;
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    lab.lock().unwrap().tasks_signed_out = true;
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openTasks"}"#)).unwrap();
    assert_eq!(state["screen"], "today");
    assert_eq!(state["taskBoard"], Value::Null);
    assert_eq!(state["task"], Value::Null);
    assert_eq!(state["connection"]["status"], "signedOut");
    assert_eq!(state["toast"]["text"], "Couldn't open tasks: this needs a good key");
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openTasks"}"#);
    assert_eq!(core.state_json(), before, "openTasks is ignored when not ready");
    stop(server);
}

#[test]
fn open_tasks_names_failure_falls_back_without_failing() {
    let mut line = task_row("one", "One task", json!("open"), None, Some("agents/writer"));
    line["page"] = json!("handbook/how-we-work");
    line["made"] = json!([{ "key": "notes/a" }, { "key": "notes/b" }, { "key": "notes/c" }]);
    let lab = Arc::new(Mutex::new(TaskLab {
        tasks: task_board(vec![line], 1, true, None),
        names_fail: true,
        ..Default::default()
    }));
    let server = task_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_board(&mut core);
    assert_eq!(core.connection().status, "ready", "a names failure is not a board failure");
    assert!(core.connection().error.is_none());
    assert!(core.state().toast.is_none(), "a names failure adds no toast");
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    let line = &state["taskBoard"]["groups"][0]["lines"][0];
    assert_eq!(line["pageTitle"], "handbook/how-we-work", "page title falls back to the raw key");
    assert_eq!(line["made"], json!(["notes/a", "notes/b"]), "made titles fall back to the raw keys");
    assert_eq!(line["madeMore"], 1);
    assert_eq!(names_keys(&lab).len(), 4, "one names call was still made");
    stop(server);
}
#[test]
fn open_task_maps_detail_names_and_every_step_action() {
    let now = now_secs();
    let at = iso_at(now - 300);
    let person = json!({ "person": "people/ana", "session": "default" });
    let agent = json!({ "agent": "agents/writer", "session": "default" });
    let mut line = task_row("compare-offers", "Compare the two offers", json!({ "dropped": "Too late." }), None, Some("agents/writer"));
    line["page"] = json!("notes/chioggia");
    line["asked_by"] = json!("people/ana");
    line["until"] = json!("2027-01-02");
    line["note"] = json!("A note on the task.");
    line["made"] = json!([{ "key": "notes/a" }, { "key": "notes/made-missing" }]);
    line["blocked_by"] = json!([task_key("old-a"), task_key("old-b")]);
    line["decide"] = json!([{ "key": "handbook/how-we-work" }, { "key": "handbook/unknown" }]);
    line["missing"] = json!([task_key("old-c")]);
    let task = json!({
        "title": "Compare the two offers",
        "goal": "# Compare the two offers\n\nCompare the two offers and write down which is cheaper.",
        "asked_by": "people/ana",
        "asked_at": iso_at(now - 120),
        "for": "agents/writer",
        "page": "notes/chioggia",
    });
    let steps = vec![
        json!({ "version": 1, "at": at, "by": person, "state": "open" }),
        json!({ "version": 2, "at": at, "by": agent, "state": { "claimed": { "by": "agents/writer", "instance": "w1", "until": "2027-01-02T00:00:00Z" } }, "note": "Working on it." }),
        json!({ "version": 3, "at": at, "by": agent, "state": { "waiting": "Which offer is cheaper?" }, "note": "Which offer is cheaper?" }),
        json!({ "version": 4, "at": at, "by": person, "state": "open", "note": "people/ana answered: The cheaper one." }),
        json!({ "version": 5, "at": at, "by": agent, "state": "done", "note": "people/ana answered: The cheaper one." }),
        json!({ "version": 6, "at": at, "by": person, "state": "done", "note": "people/ana said yes." }),
        json!({ "version": 7, "at": at, "by": agent, "state": "done", "note": "The newest version." }),
        json!({ "version": 8, "at": at, "by": agent, "state": { "claimed": { "by": "agents/writer", "instance": "w2", "until": "2027-01-02T00:00:00Z" } }, "note": "Taking it again." }),
        json!({ "version": 9, "at": at, "by": agent, "state": "open", "note": "Giving it back." }),
        json!({ "version": 10, "at": at, "by": agent, "state": "open", "note": "Giving it back." }),
        json!({ "version": 11, "at": at, "by": agent, "state": { "dropped": "Too late." }, "note": "Too late." }),
    ];
    let old_a = task_key("old-a");
    let names = names_of(&[("notes/chioggia", "Chioggia"), ("notes/a", "Alpha note"), (old_a.as_str(), "Old A"), ("handbook/how-we-work", "How we work here")]);
    let lab = Arc::new(Mutex::new(TaskLab { tasks: task_board(vec![line.clone()], 1, true, None), task: task_story(line, task, steps), names, ..Default::default() }));
    let server = task_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_board(&mut core);
    let board_before = serde_json::to_string(&core.state().task_board).unwrap();
    open_task(&mut core, &task_key("compare-offers"));
    assert_eq!(core.state().screen, "task");
    assert_eq!(serde_json::to_string(&core.state().task_board).unwrap(), board_before, "openTask keeps the board for Back");
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    let d = &state["task"];
    assert_eq!(d["key"], task_key("compare-offers"));
    assert_eq!(d["title"], "Compare the two offers");
    assert_eq!(d["where"], "dropped");
    assert_eq!(d["whereLabel"], "Dropped");
    assert_eq!(d["goal"], "Compare the two offers and write down which is cheaper.", "the leading title line is stripped from the goal");
    assert_eq!(d["forName"], "writer");
    assert_eq!(d["askedBy"], "You");
    assert_eq!(d["askedWhen"], "2 min ago");
    assert_eq!(d["pageKey"], "notes/chioggia");
    assert_eq!(d["pageTitle"], "Chioggia");
    assert_eq!(d["until"], "2027-01-02");
    assert_eq!(d["note"], "A note on the task.");
    assert_eq!(d["made"], json!([{ "key": "notes/a", "title": "Alpha note" }, { "key": "notes/made-missing", "title": "notes/made-missing" }]));
    assert_eq!(d["blockedBy"], json!([{ "key": old_a, "title": "Old A" }, { "key": task_key("old-b"), "title": "old-b" }]), "a missing task name falls back to its last path segment");
    assert_eq!(d["needsYes"], json!([{ "key": "handbook/how-we-work", "title": "How we work here" }, { "key": "handbook/unknown", "title": "handbook/unknown" }]));
    assert_eq!(d["missing"], json!([{ "key": task_key("old-c"), "title": "old-c" }]));
    let steps = d["steps"].as_array().expect("task.steps");
    let expected: [(u64, &str, &str, &str); 11] = [
        (1, "You", "started it", ""),
        (2, "writer", "took it", "Working on it."),
        (3, "writer", "asked", "Which offer is cheaper?"),
        (4, "You", "answered", "The cheaper one."),
        (5, "writer", "finished it", ""),
        (6, "You", "said yes", "people/ana said yes."),
        (7, "writer", "finished it", "The newest version."),
        (8, "writer", "took it", "Taking it again."),
        (9, "writer", "gave it back", "Giving it back."),
        (10, "writer", "opened it again", ""),
        (11, "writer", "dropped it", "Too late."),
    ];
    assert_eq!(steps.len(), expected.len());
    for (at_step, (version, by, action, words)) in expected.iter().enumerate() {
        assert_eq!(steps[at_step]["version"], *version, "step {at_step} version");
        assert_eq!(steps[at_step]["byName"], *by, "step {at_step} byName");
        assert_eq!(steps[at_step]["action"], *action, "step {at_step} action");
        assert_eq!(steps[at_step]["words"], *words, "step {at_step} words");
        assert_eq!(steps[at_step]["when"], "5 min ago", "step {at_step} when");
    }
    let mut expected_keys = vec!["handbook/how-we-work".to_string(), "handbook/unknown".to_string(), "notes/a".to_string(), "notes/chioggia".to_string(), "notes/made-missing".to_string(), old_a, task_key("old-b"), task_key("old-c")];
    expected_keys.sort();
    assert_eq!(names_keys(&lab), expected_keys, "one names call covers the page, made, blocked_by, decide and missing keys");
    assert_eq!(detail_requests(&lab).len(), 1);
    stop(server);
}

#[test]
fn open_task_needs_the_board_screen_a_ready_connection_and_a_key() {
    let lab = Arc::new(Mutex::new(TaskLab::default()));
    let server = task_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    let before = core.state_json();
    core.dispatch_json(&json!({ "type": "openTask", "task": task_key("one") }).to_string());
    assert_eq!(core.state_json(), before, "openTask is ignored before ready");
    assert!(detail_requests(&lab).is_empty());
    core.refresh();
    core.dispatch_json(r#"{"type":"openSearch"}"#);
    assert_eq!(core.state().screen, "search");
    let before = core.state_json();
    core.dispatch_json(&json!({ "type": "openTask", "task": task_key("one") }).to_string());
    assert_eq!(core.state_json(), before, "openTask is ignored off the board");
    assert!(detail_requests(&lab).is_empty());
    open_board(&mut core);
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openTask"}"#);
    core.dispatch_json(r#"{"type":"openTask","task":"   "}"#);
    assert_eq!(core.state_json(), before, "an empty or missing task key does nothing");
    assert!(detail_requests(&lab).is_empty());
    let line = task_row("one", "One task", json!("open"), None, Some("agents/writer"));
    let task = json!({ "title": "One task", "goal": "Do one thing.", "asked_by": "people/ana", "asked_at": iso_at(now_secs() - 60), "for": "agents/writer" });
    lab.lock().unwrap().task = task_story(line, task, vec![json!({ "version": 1, "at": iso_at(now_secs() - 60), "by": { "person": "people/ana" }, "state": "open" })]);
    open_task(&mut core, &task_key("one"));
    assert_eq!(detail_requests(&lab).len(), 1);
    let before = core.state_json();
    core.dispatch_json(&json!({ "type": "openTask", "task": task_key("one") }).to_string());
    assert_eq!(core.state_json(), before, "openTask does nothing while on a task detail");
    assert_eq!(detail_requests(&lab).len(), 1);
    stop(server);
}

#[test]
fn open_task_failure_keeps_the_board_and_warns_and_signed_out_clears() {
    let line = task_row("one", "One task", json!("open"), None, Some("agents/writer"));
    let task = json!({ "title": "One task", "goal": "Do one thing.", "asked_by": "people/ana", "asked_at": iso_at(now_secs() - 60), "for": "agents/writer" });
    let story = task_story(line.clone(), task, vec![json!({ "version": 1, "at": iso_at(now_secs() - 60), "by": { "person": "people/ana" }, "state": "open" })]);
    let lab = Arc::new(Mutex::new(TaskLab { tasks: task_board(vec![line], 1, true, None), task: story, ..Default::default() }));
    let server = task_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_board(&mut core);
    let board_before = serde_json::to_string(&core.state().task_board).unwrap();
    lab.lock().unwrap().task_fail = true;
    let state: Value = serde_json::from_str(&core.dispatch_json(&json!({ "type": "openTask", "task": task_key("one") }).to_string())).unwrap();
    assert_eq!(state["screen"], "tasks", "a failed detail keeps the board screen");
    assert_eq!(state["task"], Value::Null);
    assert_eq!(serde_json::to_string(&core.state().task_board).unwrap(), board_before, "a failed detail keeps the board");
    assert_eq!(state["toast"]["kind"], "warn");
    assert_eq!(state["toast"]["text"], "Couldn't open the task: task is down");
    assert_eq!(state["connection"]["status"], "server");
    lab.lock().unwrap().task_fail = false;
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    open_task(&mut core, &task_key("one"));
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "tasks");
    lab.lock().unwrap().task_signed_out = true;
    let state: Value = serde_json::from_str(&core.dispatch_json(&json!({ "type": "openTask", "task": task_key("one") }).to_string())).unwrap();
    assert_eq!(state["screen"], "today", "a signed-out detail clears the workspace");
    assert_eq!(state["taskBoard"], Value::Null);
    assert_eq!(state["task"], Value::Null);
    assert_eq!(state["connection"]["status"], "signedOut");
    assert_eq!(state["toast"]["text"], "Couldn't open the task: this needs a good key");
    stop(server);
}

#[test]
fn back_task_to_board_and_board_to_root_then_tab_reset_signout_clear() {
    let line = task_row("one", "One task", json!("open"), None, Some("agents/writer"));
    let task = json!({ "title": "One task", "goal": "Do one thing.", "asked_by": "people/ana", "asked_at": iso_at(now_secs() - 60), "for": "agents/writer" });
    let story = task_story(line.clone(), task, vec![json!({ "version": 1, "at": iso_at(now_secs() - 60), "by": { "person": "people/ana" }, "state": "open" })]);
    let lab = Arc::new(Mutex::new(TaskLab { tasks: task_board(vec![line], 1, true, None), task: story, ..Default::default() }));
    let server = task_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_board(&mut core);
    let board_before = serde_json::to_string(&core.state().task_board).unwrap();
    let board_calls = tasks_requests(&lab).len();
    open_task(&mut core, &task_key("one"));
    let detail_calls = detail_requests(&lab).len();
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "tasks");
    assert!(core.state().task.is_none());
    assert_eq!(serde_json::to_string(&core.state().task_board).unwrap(), board_before, "Back keeps the board");
    assert_eq!(tasks_requests(&lab).len(), board_calls, "Back does not refetch the board");
    assert_eq!(detail_requests(&lab).len(), detail_calls, "Back does not refetch the detail");
    assert!(core.state().item.is_none() && core.state().page.is_none() && core.state().toast.is_none());
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "today");
    assert!(core.state().task_board.is_none());
    assert!(core.state().task.is_none());
    // Tab from the board clears it and lands on the tab root.
    open_board(&mut core);
    core.dispatch(&Event::Tab { tab: "inbox".into() });
    assert_eq!(core.state().screen, "inbox");
    assert_eq!(core.state().tab, "inbox");
    assert!(core.state().task_board.is_none());
    assert!(core.state().task.is_none());
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "inbox", "Back from a tab root stays there");
    core.dispatch(&Event::Tab { tab: "today".into() });
    // Reset on the board goes to the tab root.
    open_board(&mut core);
    core.dispatch(&Event::Reset);
    assert_eq!(core.state().screen, "today");
    assert!(core.state().task_board.is_none());
    assert_eq!(core.state().toast.as_ref().map(|toast| toast.kind.as_str()), Some("info"));
    // Reset on the detail goes to the root too.
    open_board(&mut core);
    open_task(&mut core, &task_key("one"));
    core.dispatch(&Event::Reset);
    assert_eq!(core.state().screen, "today");
    assert!(core.state().task_board.is_none());
    assert!(core.state().task.is_none());
    // SignOut clears both.
    open_board(&mut core);
    open_task(&mut core, &task_key("one"));
    core.dispatch(&Event::SignOut);
    assert_eq!(core.state().screen, "today");
    assert!(core.state().task_board.is_none());
    assert!(core.state().task.is_none());
    assert_eq!(core.connection().status, "signedOut");
    stop(server);
}

#[test]
fn refresh_updates_the_board_and_the_open_task_and_keeps_state_on_failure() {
    let first = task_row("one", "First task", json!("open"), None, None);
    let second = task_row("two", "Second task", json!("open"), None, None);
    let line = task_row("detail-one", "First detail", json!("open"), None, Some("agents/writer"));
    let task = json!({ "title": "First detail", "goal": "Do it.", "asked_by": "people/ana", "asked_at": iso_at(now_secs() - 60), "for": "agents/writer" });
    let story_one = task_story(line.clone(), task.clone(), vec![json!({ "version": 1, "at": iso_at(now_secs() - 60), "by": { "person": "people/ana" }, "state": "open" })]);
    let lab = Arc::new(Mutex::new(TaskLab { tasks: task_board(vec![first.clone()], 1, true, None), task: story_one, ..Default::default() }));
    let server = task_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_board(&mut core);
    assert_eq!(tasks_requests(&lab).len(), 1);
    // Refresh on the board re-fetches /v1/tasks and updates the board.
    lab.lock().unwrap().tasks = task_board(vec![first, second], 2, false, None);
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "tasks", "refresh keeps the board screen");
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(state["taskBoard"]["total"], 2);
    assert_eq!(state["taskBoard"]["complete"], false);
    assert_eq!(state["taskBoard"]["groups"][0]["lines"].as_array().unwrap().len(), 2);
    assert_eq!(tasks_requests(&lab).len(), 2, "refresh on the board refetches /v1/tasks");
    // Open a task, then refresh on it: only /v1/task is refetched and the detail updates.
    open_task(&mut core, &task_key("detail-one"));
    let task_calls = detail_requests(&lab).len();
    let mut task_two = task.clone();
    task_two["title"] = json!("Second detail");
    let story_two = task_story(line.clone(), task_two, vec![json!({ "version": 1, "at": iso_at(now_secs() - 60), "by": { "person": "people/ana" }, "state": "open" }), json!({ "version": 2, "at": iso_at(now_secs() - 30), "by": { "agent": "agents/writer" }, "state": "done", "note": "Done now." })]);
    lab.lock().unwrap().task = story_two;
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "task", "refresh keeps the task screen");
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    assert_eq!(state["task"]["title"], "Second detail");
    assert_eq!(state["task"]["steps"].as_array().unwrap().len(), 2);
    assert_eq!(state["taskBoard"]["total"], 2, "refresh on a task keeps the board");
    assert_eq!(detail_requests(&lab).len(), task_calls + 1, "refresh on a task refetches /v1/task");
    assert_eq!(tasks_requests(&lab).len(), 2, "refresh on a task does not refetch /v1/tasks");
    // A failed task refresh keeps the detail and the board, and records the refresh error.
    lab.lock().unwrap().task_fail = true;
    core.refresh();
    assert_eq!(core.connection().status, "server");
    assert_eq!(core.state().screen, "task", "a failed task refresh keeps the screen");
    assert_eq!(core.state().task.as_ref().map(|task| task.title.as_str()), Some("Second detail"));
    assert!(core.state().task_board.is_some(), "a failed task refresh keeps the board");
    assert!(core.state().toast.is_none(), "refresh adds no toast");
    // Back to the board; a failed board refresh keeps the old board.
    lab.lock().unwrap().task_fail = false;
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "tasks");
    let board_before = serde_json::to_string(&core.state().task_board).unwrap();
    let board_calls = tasks_requests(&lab).len();
    lab.lock().unwrap().tasks_fail = true;
    core.refresh();
    assert_eq!(core.connection().status, "server");
    assert_eq!(core.state().screen, "tasks", "a failed board refresh keeps the screen");
    assert_eq!(serde_json::to_string(&core.state().task_board).unwrap(), board_before, "a failed board refresh keeps the old board");
    assert_eq!(tasks_requests(&lab).len(), board_calls + 1, "the refresh tried /v1/tasks");
    // Recover: refresh on the board succeeds again.
    lab.lock().unwrap().tasks_fail = false;
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "tasks");
    stop(server);
}

#[test]
fn other_routes_clear_tasks_and_open_tasks_clears_other_routes_and_pages() {
    let line = task_row("one", "One task", json!("open"), None, Some("agents/writer"));
    let task = json!({ "title": "One task", "goal": "Do one thing.", "asked_by": "people/ana", "asked_at": iso_at(now_secs() - 60), "for": "agents/writer" });
    let story = task_story(line.clone(), task, vec![json!({ "version": 1, "at": iso_at(now_secs() - 60), "by": { "person": "people/ana" }, "state": "open" })]);
    let lab = Arc::new(Mutex::new(TaskLab { tasks: task_board(vec![line], 1, true, None), task: story, ..Default::default() }));
    let server = task_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    for (event, route) in [("openSearch", "search"), ("openJournal", "journal"), ("openGraph", "graph"), ("openMembers", "members"), ("openTrust", "trust")] {
        open_board(&mut core);
        let state: Value = serde_json::from_str(&core.dispatch_json(&format!(r#"{{"type":"{event}"}}"#))).unwrap();
        assert_eq!(state["screen"], route);
        assert_eq!(state["taskBoard"], Value::Null, "{event} clears the task board");
        assert_eq!(state["task"], Value::Null, "{event} clears the task detail");
        core.dispatch_json(r#"{"type":"openTasks"}"#);
        assert_eq!(core.state().screen, "tasks");
        assert!(core.state().task_board.is_some());
        assert!(core.state().search.is_none() && core.state().journal.is_none() && core.state().graph.is_none() && core.state().members.is_none() && core.state().trust.is_none(), "openTasks clears the other routes");
    }
    // openSearch from a task detail clears the board and the detail.
    open_board(&mut core);
    open_task(&mut core, &task_key("one"));
    core.dispatch_json(r#"{"type":"openSearch"}"#);
    assert_eq!(core.state().screen, "search");
    assert!(core.state().task_board.is_none() && core.state().task.is_none());
    // openPage from the board clears the board and detail, and opens the page.
    open_board(&mut core);
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(core.state().screen, "page");
    assert!(core.state().task_board.is_none(), "openPage clears the task board");
    assert!(core.state().task.is_none(), "openPage clears the task detail");
    stop(server);
}

#[test]
fn open_task_names_failure_falls_back_without_failing() {
    let mut line = task_row("one", "One task", json!({ "dropped": "Too late" }), None, Some("agents/writer"));
    line["page"] = json!("notes/chioggia");
    line["made"] = json!([{ "key": "notes/a" }]);
    line["blocked_by"] = json!([task_key("old-a")]);
    line["decide"] = json!([{ "key": "handbook/how-we-work" }]);
    line["missing"] = json!([task_key("old-c")]);
    let task = json!({ "title": "One task", "goal": "Do one thing.", "asked_by": "people/ana", "asked_at": iso_at(now_secs() - 60), "for": "agents/writer" });
    let story = task_story(line.clone(), task, vec![json!({ "version": 1, "at": iso_at(now_secs() - 60), "by": { "person": "people/ana" }, "state": { "dropped": "Too late" } })]);
    let lab = Arc::new(Mutex::new(TaskLab { tasks: task_board(vec![line], 1, true, None), task: story, names_fail: true, ..Default::default() }));
    let server = task_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_board(&mut core);
    open_task(&mut core, &task_key("one"));
    assert_eq!(core.connection().status, "ready", "a names failure is not a detail failure");
    assert!(core.connection().error.is_none());
    assert!(core.state().toast.is_none(), "a names failure adds no toast");
    let state: Value = serde_json::from_str(&core.state_json()).unwrap();
    let d = &state["task"];
    assert_eq!(d["pageTitle"], "notes/chioggia", "the page title falls back to the raw key");
    assert_eq!(d["made"], json!([{ "key": "notes/a", "title": "notes/a" }]));
    assert_eq!(d["blockedBy"], json!([{ "key": task_key("old-a"), "title": "old-a" }]), "a task title falls back to its last path segment");
    assert_eq!(d["needsYes"], json!([{ "key": "handbook/how-we-work", "title": "handbook/how-we-work" }]));
    assert_eq!(d["missing"], json!([{ "key": task_key("old-c"), "title": "old-c" }]));
    assert_eq!(d["steps"][0]["action"], "dropped it");
    assert_eq!(d["steps"][0]["words"], "Too late");
    stop(server);
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum EditorSaveMode {
    Ok,
    Joined,
    Both,
    Fail,
}

#[derive(Clone)]
struct EditorLab {
    requests: Vec<String>,
    version: u64,
    title: String,
    markdown: String,
    text_title: Option<String>,
    text_version: Option<u64>,
    response_version: Option<u64>,
    history: Vec<Value>,
    mode: EditorSaveMode,
    page_fail: bool,
    fail_version: Option<u64>,
    save_calls: u32,
}

impl Default for EditorLab {
    fn default() -> Self {
        Self {
            requests: Vec::new(),
            version: 1,
            title: "Chioggia".into(),
            markdown: "# Chioggia\n\nThe price is 50.\n\nIt is sweet, and a little salty.\n".into(),
            text_title: None,
            text_version: None,
            response_version: None,
            history: vec![editor_entry(1, json!({ "agent": "agents/writer" }), iso_at(now_secs() - 300))],
            mode: EditorSaveMode::Ok,
            page_fail: false,
            fail_version: None,
            save_calls: 0,
        }
    }
}

fn editor_entry(version: u64, by: Value, at: String) -> Value {
    json!({ "version": version, "from": version, "by": by, "at": at })
}

/// The raw stored page as GET /v1/page gives it: markdown as stored, title, version.
fn editor_page(lab: &EditorLab) -> String {
    json!({
        "id": "F2-TEST",
        "key": "notes/chioggia",
        "version": lab.response_version.unwrap_or(lab.version),
        "newest": lab.version,
        "text": {
            "markdown": lab.markdown,
            "key": "notes/chioggia",
            "title": lab.text_title.clone().unwrap_or_else(|| lab.title.clone()),
            "version": lab.text_version.unwrap_or(lab.version),
            "by": { "agent": "agents/writer" },
            "at": "2026-12-30T23:01:55.29Z",
            "properties": { "list": [] }
        },
        "review": { "standing": "draft" }
    })
    .to_string()
}

fn editor_lab_server(lab: Arc<Mutex<EditorLab>>) -> (String, Arc<AtomicBool>, thread::JoinHandle<()>) {
    mock_server(move |method, path, body| {
        let mut lab = lab.lock().unwrap();
        lab.requests.push(format!("{method} {path} {body}"));
        match (method, path) {
            ("GET", "/v1/me") => (200, me()),
            ("GET", "/v1/today") => (200, today(false)),
            ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [] }).to_string()),
            ("GET", p) if p.starts_with("/v1/page/threads") => (200, no_threads()),
            ("GET", p) if p.starts_with("/v1/page/versions") => (200, json!({ "versions": lab.history, "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/page") => {
                let requested = p.split("version=").nth(1).and_then(|rest| rest.split('&').next()).and_then(|version| version.parse::<u64>().ok());
                if lab.page_fail || (requested.is_some() && lab.fail_version == requested) {
                    (500, json!({ "code": "server", "message": "page is down" }).to_string())
                } else {
                    (200, editor_page(&lab))
                }
            }
            ("POST", "/v1/do/page.save") => {
                lab.save_calls += 1;
                match lab.mode {
                    EditorSaveMode::Both => (409, json!({ "code": "both", "message": "someone else changed the same part while you did: nothing is saved yet. Look at both, and choose", "clashes": [{ "before": "a", "mine": "b", "theirs": "c" }], "newest": lab.version }).to_string()),
                    EditorSaveMode::Fail => (500, json!({ "code": "server", "message": "save is down" }).to_string()),
                    mode => {
                        let request: Value = serde_json::from_str(body).unwrap_or(Value::Null);
                        let key = request["key"].as_str().unwrap_or("notes/chioggia").to_string();
                        let title = request["title"].as_str().unwrap_or("").to_string();
                        let text = request["text"].as_str().unwrap_or("").to_string();
                        lab.version += 1;
                        lab.title = title;
                        lab.markdown = text;
                        let version = lab.version;
                        lab.history.insert(0, editor_entry(version, json!({ "person": "people/ana" }), iso_at(now_secs())));
                        (200, json!({ "commit": 8, "id": "F2-TEST", "key": key, "version": version, "written": true, "joined": mode == EditorSaveMode::Joined }).to_string())
                    }
                }
            }
            ("GET", p) if p.starts_with("/v1/journal") => (200, json!({ "entries": [], "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/graph") => (200, json!({ "things": [], "lines": [], "total": 0, "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/members") => (200, json!({ "members": [], "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/agents") => (200, json!({ "agents": [] }).to_string()),
            ("GET", p) if p.starts_with("/v1/trust") => (200, json!({ "policies": [], "waiting": [], "rules": [], "approvers": [], "more": 0, "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/tasks") => (200, json!({ "lines": [], "total": 0, "complete": true }).to_string()),
            ("POST", "/v1/ask/names") => (200, json!({ "names": {} }).to_string()),
            _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
        }
    })
}

fn editor_state(core: &LiveCore) -> Value {
    serde_json::from_str(&core.state_json()).expect("state JSON")
}

/// Page reads that ask for the page itself (not threads or versions).
fn editor_page_gets(lab: &Arc<Mutex<EditorLab>>) -> Vec<String> {
    lab.lock().unwrap().requests.iter().filter(|line| line.starts_with("GET /v1/page?key=")).cloned().collect()
}

/// The parsed bodies of POST /v1/do/page.save calls.
fn editor_saves(lab: &Arc<Mutex<EditorLab>>) -> Vec<Value> {
    let requests = lab.lock().unwrap().requests.clone();
    requests
        .iter()
        .filter(|line| line.starts_with("POST /v1/do/page.save "))
        .filter_map(|line| serde_json::from_str::<Value>(line.trim_start_matches("POST /v1/do/page.save ")).ok())
        .collect()
}

fn open_editor(core: &mut LiveCore) {
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(core.state().screen, "page");
    core.dispatch_json(r#"{"type":"editPage"}"#);
    assert_eq!(core.state().screen, "edit");
}

#[test]
fn fixture_state_json_has_edit_null() {
    let core = factkeep_mobile_core::app::AppCore::new(include_str!("../../mvp/fixture.json")).expect("fixture");
    let state: Value = serde_json::from_str(&core.state_json()).expect("fixture state JSON");
    assert_eq!(state["edit"], Value::Null, "fixture state has edit: null");
    assert_eq!(state["screen"], "today");
}

#[test]
fn edit_page_maps_raw_markdown_and_keeps_the_page() {
    let lab = Arc::new(Mutex::new(EditorLab::default()));
    let server = editor_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    core.refresh();
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(core.state().screen, "page");
    let page_before = serde_json::to_value(core.state().page.clone()).unwrap();
    let pages_before = serde_json::to_string(&core.state().pages).unwrap();
    let versions_before = core.page_versions.clone();
    let gets_before = editor_page_gets(&lab).len();
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"editPage"}"#)).unwrap();
    assert_eq!(state["screen"], "edit");
    let edit = &state["edit"];
    assert_eq!(edit["key"], "notes/chioggia");
    assert_eq!(edit["title"], "Chioggia");
    assert_eq!(edit["body"], "# Chioggia\n\nThe price is 50.\n\nIt is sweet, and a little salty.\n", "the editor holds the raw stored Markdown, heading included");
    assert_eq!(edit["version"], 1);
    assert_eq!(state["page"], page_before, "the cached page stays for cancel/Back");
    assert_eq!(serde_json::to_string(&core.state().pages).unwrap(), pages_before, "pages cache stays");
    assert_eq!(core.page_versions, versions_before, "editPage does not change the remembered version");
    assert_eq!(editor_page_gets(&lab).len(), gets_before + 1, "one fresh page read");
    assert!(state["item"].is_null() && state["toast"].is_null());
    assert!(editor_saves(&lab).is_empty(), "editPage saves nothing");
    stop(server);
}

#[test]
fn edit_page_falls_back_to_page_title_and_text_version() {
    let lab = Arc::new(Mutex::new(EditorLab { text_title: Some(String::new()), response_version: Some(0), text_version: Some(3), ..Default::default() }));
    let server = editor_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    core.refresh();
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    let page: Value = editor_state(&core);
    assert_eq!(page["page"]["title"], "chioggia", "map_page falls back to the key's last segment when text.title is empty");
    core.dispatch_json(r#"{"type":"editPage"}"#);
    let state: Value = editor_state(&core);
    assert_eq!(state["screen"], "edit");
    assert_eq!(state["edit"]["title"], "chioggia", "text.title empty falls back to page.title");
    assert_eq!(state["edit"]["version"], 3, "response.version 0 falls back to text.version");
    assert_eq!(state["edit"]["body"], "# Chioggia\n\nThe price is 50.\n\nIt is sweet, and a little salty.\n");
    stop(server);
}

#[test]
fn edit_page_guards_and_refresh_is_ignored_while_editing() {
    let lab = Arc::new(Mutex::new(EditorLab::default()));
    let server = editor_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    // Not ready: ignored, no page read.
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"editPage"}"#);
    assert_eq!(core.state_json(), before);
    assert!(editor_page_gets(&lab).is_empty());
    core.refresh();
    // Not on a page: ignored.
    let before = core.state_json();
    let gets = editor_page_gets(&lab).len();
    core.dispatch_json(r#"{"type":"editPage"}"#);
    assert_eq!(core.state_json(), before);
    assert_eq!(editor_page_gets(&lab).len(), gets);
    // On a page: opens the editor once.
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    let gets = editor_page_gets(&lab).len();
    core.dispatch_json(r#"{"type":"editPage"}"#);
    assert_eq!(core.state().screen, "edit");
    assert_eq!(editor_page_gets(&lab).len(), gets + 1);
    // Already on edit: editPage never refetches or discards the draft.
    let state_before = core.state_json();
    let requests_before = lab.lock().unwrap().requests.len();
    core.dispatch_json(r#"{"type":"editPage"}"#);
    assert_eq!(core.state_json(), state_before);
    assert_eq!(lab.lock().unwrap().requests.len(), requests_before);
    // refresh/retry while editing is a complete no-op: no request, no state change.
    core.refresh();
    assert_eq!(core.state_json(), state_before);
    assert_eq!(lab.lock().unwrap().requests.len(), requests_before, "refresh does nothing while editing");
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "edit");
    assert!(core.state().edit.is_some());
    stop(server);
}

#[test]
fn edit_page_failure_warns_and_keeps_the_page() {
    let lab = Arc::new(Mutex::new(EditorLab::default()));
    let server = editor_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    core.refresh();
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    let page_before = serde_json::to_string(&core.state().page).unwrap();
    lab.lock().unwrap().page_fail = true;
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"editPage"}"#)).unwrap();
    assert_eq!(state["screen"], "page", "a failed editor open keeps the page screen");
    assert_eq!(state["edit"], Value::Null);
    assert_eq!(serde_json::to_string(&core.state().page).unwrap(), page_before, "the page stays as it was");
    assert_eq!(state["toast"]["kind"], "warn");
    assert_eq!(state["toast"]["text"], "Couldn't open the editor: page is down");
    assert_eq!(core.connection().status, "server");
    assert!(core.connection().error.is_some());
    // Recover: refresh on the page works again and the editor opens.
    lab.lock().unwrap().page_fail = false;
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    core.dispatch_json(r#"{"type":"editPage"}"#);
    assert_eq!(core.state().screen, "edit");
    assert_eq!(core.state().edit.as_ref().map(|edit| edit.version), Some(1));
    stop(server);
}

#[test]
fn save_edit_guards_and_empty_title() {
    let lab = Arc::new(Mutex::new(EditorLab::default()));
    let server = editor_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    core.refresh();
    // Off the editor: ignored, no save.
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"saveEdit","title":"X","body":"Y"}"#);
    assert_eq!(core.state_json(), before);
    assert!(editor_saves(&lab).is_empty());
    // On the page (not edit): ignored.
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"saveEdit","title":"X","body":"Y"}"#);
    assert_eq!(core.state_json(), before);
    assert!(editor_saves(&lab).is_empty());
    // Empty title: warned, no request, editor and edit state unchanged.
    core.dispatch_json(r#"{"type":"editPage"}"#);
    let state_before = core.state_json();
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"saveEdit","title":"   ","body":"Some body"}"#)).unwrap();
    assert_eq!(state["screen"], "edit");
    assert_eq!(state["edit"], serde_json::from_str::<Value>(&state_before).unwrap()["edit"], "the edit state is unchanged");
    assert_eq!(state["edit"]["title"], "Chioggia");
    assert_eq!(state["edit"]["body"], "# Chioggia\n\nThe price is 50.\n\nIt is sweet, and a little salty.\n");
    assert_eq!(state["toast"]["kind"], "warn");
    assert_eq!(state["toast"]["text"], "A page needs a title.");
    assert!(editor_saves(&lab).is_empty(), "an empty title sends no save");
    assert_eq!(lab.lock().unwrap().save_calls, 0);
    assert_eq!(core.connection().status, "ready");
    stop(server);
}

#[test]
fn save_edit_saves_trimmed_title_raw_body_and_reloads() {
    let lab = Arc::new(Mutex::new(EditorLab::default()));
    let server = editor_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_editor(&mut core);
    let new_body = "# Chioggia greens\n\nMarkdown body line.\n";
    let state: Value = serde_json::from_str(&core.dispatch_json(&json!({ "type": "saveEdit", "title": "  Chioggia greens  ", "body": new_body }).to_string())).unwrap();
    let saves = editor_saves(&lab);
    assert_eq!(saves.len(), 1);
    assert_eq!(saves[0], json!({ "key": "notes/chioggia", "saw": 1, "title": "Chioggia greens", "text": new_body }), "save body carries the version read, trimmed title and raw Markdown");
    assert_eq!(state["screen"], "page");
    assert_eq!(state["edit"], Value::Null, "a successful save ends the edit");
    assert_eq!(state["toast"]["kind"], "ok");
    assert_eq!(state["toast"]["text"], "Saved “Chioggia greens”");
    assert_eq!(state["page"]["title"], "Chioggia greens");
    assert_eq!(state["page"]["body"], json!(["Markdown body line."]), "the page is reloaded and strips the title heading");
    let history = state["page"]["history"].as_array().expect("page.history");
    assert_eq!(history.iter().map(|line| line["version"].as_u64().unwrap()).collect::<Vec<_>>(), vec![2, 1], "history newest first after the save");
    assert_eq!(history.iter().map(|line| line["current"].as_bool().unwrap()).collect::<Vec<_>>(), vec![true, false], "current is the new version");
    assert_eq!(history[0]["by"], "Ana");
    assert_eq!(history[1]["by"], "writer");
    assert_eq!(core.page_versions.get("notes/chioggia"), Some(&2), "the remembered version moves to the saved version");
    let cached = state["pages"].as_array().unwrap().iter().find(|page| page["id"] == "notes/chioggia").expect("cached page");
    assert_eq!(cached["title"], "Chioggia greens");
    assert_eq!(cached["body"], json!(["Markdown body line."]));
    assert_eq!(cached["history"], state["page"]["history"], "the cached page carries the new history");
    assert!(!core.page_from_search && !core.page_from_journal && !core.page_from_graph, "origin flags are cleared on a successful save");
    assert_eq!(core.connection().status, "ready");
    assert_eq!(lab.lock().unwrap().version, 2);
    assert_eq!(lab.lock().unwrap().title, "Chioggia greens");
    assert_eq!(lab.lock().unwrap().markdown, new_body);
    stop(server);
}

#[test]
fn save_edit_allows_empty_body_and_title_only_change() {
    let lab = Arc::new(Mutex::new(EditorLab::default()));
    let server = editor_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_editor(&mut core);
    let raw = "# Chioggia\n\nThe price is 50.\n\nIt is sweet, and a little salty.\n";
    // Title-only change: the raw Markdown stays as stored.
    let state: Value = serde_json::from_str(&core.dispatch_json(&json!({ "type": "saveEdit", "title": "Chioggia greens", "body": raw }).to_string())).unwrap();
    assert_eq!(state["screen"], "page");
    assert_eq!(state["page"]["title"], "Chioggia greens");
    assert!(state["page"]["body"].as_array().unwrap().iter().any(|line| line == "The price is 50."), "the body stays");
    assert_eq!(state["page"]["history"].as_array().unwrap().len(), 2);
    assert_eq!(state["toast"]["text"], "Saved “Chioggia greens”");
    // Empty body is allowed: edit again, save an empty Markdown with the same title.
    core.dispatch_json(r#"{"type":"editPage"}"#);
    assert_eq!(core.state().screen, "edit");
    assert_eq!(core.state().edit.as_ref().map(|edit| edit.body.as_str()), Some(raw), "the raw body is unchanged after a title-only save");
    let state: Value = serde_json::from_str(&core.dispatch_json(&json!({ "type": "saveEdit", "title": "Chioggia greens", "body": "" }).to_string())).unwrap();
    assert_eq!(state["screen"], "page");
    assert_eq!(state["page"]["title"], "Chioggia greens");
    assert_eq!(state["page"]["body"], json!([]), "an empty Markdown body opens as an empty page body");
    let history = state["page"]["history"].as_array().expect("page.history");
    assert_eq!(history.iter().map(|line| line["version"].as_u64().unwrap()).collect::<Vec<_>>(), vec![3, 2, 1]);
    assert_eq!(history.iter().map(|line| line["current"].as_bool().unwrap()).collect::<Vec<_>>(), vec![true, false, false]);
    assert_eq!(state["toast"]["text"], "Saved “Chioggia greens”");
    assert_eq!(editor_saves(&lab).len(), 2);
    assert_eq!(editor_saves(&lab)[1]["text"], "", "the empty body travels as text: \"\"");
    assert_eq!(core.page_versions.get("notes/chioggia"), Some(&3));
    assert_eq!(lab.lock().unwrap().markdown, "");
    stop(server);
}

#[test]
fn save_edit_joined_reports_both_changes_kept() {
    let lab = Arc::new(Mutex::new(EditorLab { mode: EditorSaveMode::Joined, ..Default::default() }));
    let server = editor_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_editor(&mut core);
    let state: Value = serde_json::from_str(&core.dispatch_json(&json!({ "type": "saveEdit", "title": "Chioggia joins", "body": "# Chioggia joins\n\nBoth lines.\n" }).to_string())).unwrap();
    assert_eq!(state["screen"], "page");
    assert_eq!(state["edit"], Value::Null);
    assert_eq!(state["toast"]["kind"], "ok");
    assert_eq!(state["toast"]["text"], "Saved “Chioggia joins” — both changes are kept.");
    assert_eq!(state["page"]["title"], "Chioggia joins");
    assert_eq!(state["page"]["body"], json!(["Both lines."]));
    assert_eq!(state["page"]["history"].as_array().map(|history| history.len()), Some(2));
    assert_eq!(state["page"]["history"][0]["current"], true);
    assert_eq!(state["page"]["history"][0]["version"], 2);
    assert_eq!(lab.lock().unwrap().version, 2);
    stop(server);
}

#[test]
fn save_edit_both_conflict_keeps_the_edit_and_the_page_and_nothing_is_saved() {
    let lab = Arc::new(Mutex::new(EditorLab::default()));
    let server = editor_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_editor(&mut core);
    let state_before: Value = editor_state(&core);
    let edit_before = state_before["edit"].clone();
    let page_before = state_before["page"].clone();
    let versions_before = core.page_versions.clone();
    lab.lock().unwrap().mode = EditorSaveMode::Both;
    let state: Value = serde_json::from_str(&core.dispatch_json(&json!({ "type": "saveEdit", "title": "Mine", "body": "Mine body" }).to_string())).unwrap();
    assert_eq!(state["screen"], "edit", "a both conflict keeps the editor");
    assert_eq!(state["edit"], edit_before, "the edit key/title/body/version stay exactly as they were");
    assert_eq!(state["page"], page_before, "the page is unchanged");
    assert_eq!(state["toast"]["kind"], "warn");
    assert_eq!(state["toast"]["text"], "Someone else changed this page while you were editing. Nothing was saved.");
    assert_eq!(state["connection"]["status"], "ready", "a both conflict never fails the connection");
    assert_eq!(state["connection"]["error"], Value::Null);
    assert_eq!(core.connection().status, "ready");
    assert!(core.connection().error.is_none());
    assert_eq!(core.page_versions, versions_before, "the remembered version is unchanged");
    assert_eq!(lab.lock().unwrap().version, 1, "nothing was saved on the server");
    assert_eq!(lab.lock().unwrap().save_calls, 1);
    assert_eq!(editor_saves(&lab)[0]["saw"], 1);
    // editPage always refetches: after someone else's save, Back then Edit shows the newest page.
    {
        let mut lab = lab.lock().unwrap();
        lab.mode = EditorSaveMode::Ok;
        lab.version = 2;
        lab.title = "Their title".into();
        lab.markdown = "# Their title\n\nTheirs.\n".into();
        lab.history.insert(0, editor_entry(2, json!({ "person": "people/ana" }), iso_at(now_secs())));
    }
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "page");
    assert_eq!(editor_state(&core)["page"]["title"], "Chioggia", "Back shows the cached page");
    core.dispatch_json(r#"{"type":"editPage"}"#);
    let state = editor_state(&core);
    assert_eq!(state["screen"], "edit");
    assert_eq!(state["edit"]["version"], 2, "editPage fetches the page fresh");
    assert_eq!(state["edit"]["title"], "Their title");
    assert_eq!(state["edit"]["body"], "# Their title\n\nTheirs.\n");
    stop(server);
}

#[test]
fn save_edit_other_failure_keeps_the_editor_without_failing() {
    let lab = Arc::new(Mutex::new(EditorLab::default()));
    let server = editor_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_editor(&mut core);
    let edit_before = editor_state(&core)["edit"].clone();
    let page_before = editor_state(&core)["page"].clone();
    lab.lock().unwrap().mode = EditorSaveMode::Fail;
    let state: Value = serde_json::from_str(&core.dispatch_json(&json!({ "type": "saveEdit", "title": "Mine", "body": "Mine body" }).to_string())).unwrap();
    assert_eq!(state["screen"], "edit", "a failed save keeps the editor");
    assert_eq!(state["edit"], edit_before, "the draft state is unchanged");
    assert_eq!(state["page"], page_before, "the page is unchanged");
    assert_eq!(state["toast"]["kind"], "warn");
    assert_eq!(state["toast"]["text"], "Couldn't save the page: save is down");
    assert_eq!(state["connection"]["status"], "ready", "a failed editor save never flips the connection");
    assert_eq!(state["connection"]["error"], Value::Null);
    assert_eq!(lab.lock().unwrap().version, 1);
    assert_eq!(lab.lock().unwrap().save_calls, 1);
    stop(server);
}

#[test]
fn cancel_edit_and_back_keep_the_cached_page_without_fetching() {
    let lab = Arc::new(Mutex::new(EditorLab::default()));
    let server = editor_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_editor(&mut core);
    let page_before = editor_state(&core)["page"].clone();
    let gets = editor_page_gets(&lab).len();
    // cancelEdit: page kept, edit None, no refetch.
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"cancelEdit"}"#)).unwrap();
    assert_eq!(state["screen"], "page");
    assert_eq!(state["edit"], Value::Null);
    assert_eq!(state["page"], page_before);
    assert!(state["item"].is_null() && state["toast"].is_null());
    assert_eq!(editor_page_gets(&lab).len(), gets, "cancelEdit does not fetch");
    // Back on edit is cancelEdit.
    core.dispatch_json(r#"{"type":"editPage"}"#);
    assert_eq!(core.state().screen, "edit");
    let gets = editor_page_gets(&lab).len();
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "page");
    assert!(core.state().edit.is_none());
    assert_eq!(editor_state(&core)["page"], page_before);
    assert_eq!(editor_page_gets(&lab).len(), gets, "Back from edit does not fetch");
    // Back on the page keeps today's behaviour (opened from Today -> root).
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "today");
    assert!(core.state().page.is_none());
    // Origin flags are preserved through an edit: Search -> page -> edit -> Back -> page -> Back -> Search.
    core.dispatch_json(r#"{"type":"openSearch"}"#);
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(core.state().screen, "page");
    core.dispatch_json(r#"{"type":"editPage"}"#);
    assert_eq!(core.state().screen, "edit");
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "page");
    assert!(core.state().edit.is_none());
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "search", "Back from the page after an edit still returns to Search");
    assert!(core.state().page.is_none());
    // cancelEdit off the editor is a no-op.
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"cancelEdit"}"#);
    assert_eq!(core.state_json(), before);
    stop(server);
}

#[test]
fn tab_reset_routes_and_open_page_clear_the_edit() {
    let lab = Arc::new(Mutex::new(EditorLab::default()));
    let server = editor_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    // Routes clear the edit and its page.
    for (event, route) in [("openSearch", "search"), ("openJournal", "journal"), ("openGraph", "graph"), ("openMembers", "members"), ("openTrust", "trust"), ("openTasks", "tasks")] {
        open_editor(&mut core);
        let state: Value = serde_json::from_str(&core.dispatch_json(&format!(r#"{{"type":"{event}"}}"#))).unwrap();
        assert_eq!(state["screen"], route);
        assert_eq!(state["edit"], Value::Null, "{event} clears the edit");
        assert!(core.state().edit.is_none());
    }
    // openPage from the editor clears the edit and opens the page.
    open_editor(&mut core);
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(core.state().screen, "page");
    assert!(core.state().edit.is_none(), "openPage clears the edit");
    assert!(core.state().page.is_some());
    // Tab clears the edit and lands on the tab root.
    open_editor(&mut core);
    core.dispatch(&Event::Tab { tab: "inbox".into() });
    assert_eq!(core.state().screen, "inbox");
    assert!(core.state().edit.is_none());
    core.dispatch(&Event::Tab { tab: "today".into() });
    // Reset on the editor clears the edit and goes to the tab root.
    open_editor(&mut core);
    core.dispatch(&Event::Reset);
    assert_eq!(core.state().screen, "today");
    assert!(core.state().edit.is_none());
    assert!(core.state().page.is_none(), "Reset leaves the page too");
    assert_eq!(core.state().toast.as_ref().map(|toast| toast.kind.as_str()), Some("info"));
    // SignOut clears the edit.
    open_editor(&mut core);
    core.dispatch(&Event::SignOut);
    assert_eq!(core.state().screen, "today");
    assert!(core.state().edit.is_none());
    assert_eq!(core.connection().status, "signedOut");
    stop(server);
}

#[test]
fn follow_up_page_read_failure_still_ends_on_the_page_with_saved_toast() {
    let lab = Arc::new(Mutex::new(EditorLab::default()));
    let server = editor_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_editor(&mut core);
    // The POST succeeds (v2), but the follow-up page read at v2 fails.
    lab.lock().unwrap().fail_version = Some(2);
    let state: Value = serde_json::from_str(&core.dispatch_json(&json!({ "type": "saveEdit", "title": "Chioggia greens", "body": "# Chioggia greens\n\nNew body.\n" }).to_string())).unwrap();
    assert_eq!(state["screen"], "page", "the editor still ends on the page");
    assert_eq!(state["edit"], Value::Null);
    assert_eq!(state["toast"]["kind"], "ok");
    assert_eq!(state["toast"]["text"], "Saved “Chioggia greens”", "the saved toast is kept despite the failed follow-up read");
    assert_eq!(state["connection"]["status"], "ready", "the failed follow-up read does not fail the connection");
    assert_eq!(lab.lock().unwrap().version, 2, "the server did save v2");
    assert_eq!(core.page_versions.get("notes/chioggia"), Some(&2), "the new version is remembered anyway");
    assert_eq!(state["page"]["title"], "Chioggia", "the old cached page is kept for now");
    assert_eq!(state["page"]["history"][0]["version"], 1);
    // The next refresh reads the newest version and fixes the page.
    lab.lock().unwrap().fail_version = None;
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    let state: Value = editor_state(&core);
    assert_eq!(state["screen"], "page");
    assert_eq!(state["page"]["title"], "Chioggia greens");
    assert_eq!(state["page"]["body"], json!(["New body."]));
    assert_eq!(state["page"]["history"][0]["version"], 2);
    assert_eq!(state["page"]["history"][0]["current"], true);
    assert!(state["edit"].is_null());
    stop(server);
}
#[derive(Clone)]
struct DevicesLab {
    requests: Vec<String>,
    keys: Value,
    keys_fail: bool,
    keys_signed_out: bool,
    end_fail: bool,
    end_signed_out: bool,
    /// The real server's rule: ending the key you are signed in with is refused with `invalid`.
    self_end_refused: bool,
}

impl Default for DevicesLab {
    fn default() -> Self {
        Self { requests: Vec::new(), keys: default_keys(), keys_fail: false, keys_signed_out: false, end_fail: false, end_signed_out: false, self_end_refused: false }
    }
}

fn device_row(id: &str, name: &str, role: &str, made_ago: i64, ends_ago: Option<i64>, ended_ago: Option<i64>) -> Value {
    json!({
        "id": id,
        "name": name,
        "role": role,
        "kind": "hand",
        "made_at": iso_at(now_secs() - made_ago),
        "ends_at": ends_ago.map(|ago| iso_at(now_secs() - ago)),
        "ended_at": ended_ago.map(|ago| iso_at(now_secs() - ago)),
    })
}

fn default_keys() -> Value {
    json!({
        "keys": [
            device_row("me1", "people/ana", "manage", 300, None, None),
            device_row("w1", "agents/writer", "work", 600, None, None),
        ],
        "yours": "me1",
        "complete": true
    })
}

fn devices_lab_server(lab: Arc<Mutex<DevicesLab>>) -> (String, Arc<AtomicBool>, thread::JoinHandle<()>) {
    mock_server(move |method, path, body| {
        let mut lab = lab.lock().unwrap();
        lab.requests.push(format!("{method} {path} {body}"));
        match (method, path) {
            ("GET", "/v1/me") => (200, me()),
            ("GET", "/v1/today") => (200, today(false)),
            ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [] }).to_string()),
            ("GET", p) if p.starts_with("/v1/page/threads") => (200, no_threads()),
            ("GET", p) if p.starts_with("/v1/page/versions") => (200, json!({ "versions": [], "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/page") => (200, chioggia_page()),
            ("GET", "/v1/keys") => {
                if lab.keys_signed_out {
                    (401, json!({ "code": "no_key", "message": "this needs a good key" }).to_string())
                } else if lab.keys_fail {
                    (500, json!({ "code": "server", "message": "keys are down" }).to_string())
                } else {
                    (200, lab.keys.to_string())
                }
            }
            ("POST", "/v1/do/key.end") => {
                if lab.end_signed_out {
                    (401, json!({ "code": "no_key", "message": "this needs a good key" }).to_string())
                } else if lab.end_fail {
                    (500, json!({ "code": "server", "message": "key is down" }).to_string())
                } else {
                    let request: Value = serde_json::from_str(body).unwrap_or(Value::Null);
                    let id = request["id"].as_str().unwrap_or("");
                    if lab.self_end_refused && lab.keys["yours"].as_str() == Some(id) {
                        return (400, json!({ "code": "invalid", "message": "this is the key you are signed in with: sign in with another one that may manage, then end this one" }).to_string());
                    }
                    let mut ended = Value::Null;
                    if let Some(keys) = lab.keys["keys"].as_array_mut() {
                        for key in keys.iter_mut() {
                            if key["id"].as_str() == Some(id) {
                                key["ended_at"] = json!(iso_at(now_secs()));
                                ended = key.clone();
                            }
                        }
                    }
                    (200, json!({ "commit": 9, "key": ended }).to_string())
                }
            }
            ("GET", p) if p.starts_with("/v1/journal") => (200, json!({ "entries": [], "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/graph") => (200, json!({ "things": [], "lines": [], "total": 0, "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/members") => (200, json!({ "members": [], "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/agents") => (200, json!({ "agents": [] }).to_string()),
            ("GET", p) if p.starts_with("/v1/trust") => (200, json!({ "policies": [], "waiting": [], "rules": [], "approvers": [], "more": 0, "complete": true }).to_string()),
            ("GET", p) if p.starts_with("/v1/tasks") => (200, json!({ "lines": [], "total": 0, "complete": true }).to_string()),
            ("POST", "/v1/ask/names") => (200, json!({ "names": {} }).to_string()),
            _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
        }
    })
}

fn keys_requests(lab: &Arc<Mutex<DevicesLab>>) -> Vec<String> {
    lab.lock().unwrap().requests.iter().filter(|line| line.starts_with("GET /v1/keys")).cloned().collect()
}

fn end_requests(lab: &Arc<Mutex<DevicesLab>>) -> Vec<String> {
    lab.lock().unwrap().requests.iter().filter(|line| line.starts_with("POST /v1/do/key.end ")).cloned().collect()
}

fn end_body(lab: &Arc<Mutex<DevicesLab>>, at: usize) -> Value {
    let requests = end_requests(lab);
    serde_json::from_str(requests[at].trim_start_matches("POST /v1/do/key.end ")).expect("end body")
}

fn devices_state(core: &LiveCore) -> Value {
    serde_json::from_str(&core.state_json()).expect("state JSON")
}

fn open_devices(core: &mut LiveCore) {
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    core.dispatch(&Event::Tab { tab: "settings".into() });
    assert_eq!(core.state().screen, "settings");
    core.dispatch_json(r#"{"type":"openDevices"}"#);
    assert_eq!(core.state().screen, "devices");
}

#[test]
fn fixture_state_json_has_devices_null() {
    let core = factkeep_mobile_core::app::AppCore::new(include_str!("../../mvp/fixture.json")).expect("fixture");
    let state: Value = serde_json::from_str(&core.state_json()).expect("fixture state JSON");
    assert_eq!(state["devices"], Value::Null, "fixture state has devices: null");
    assert_eq!(state["edit"], Value::Null);
    assert_eq!(state["screen"], "today");
}

#[test]
fn open_devices_maps_and_orders_keys() {
    let mut keys = vec![
        device_row("me1", "people/ana", "manage", 300, None, None),
        device_row("w1", "agents/writer", "work", 600, None, Some(30)),
        device_row("b1", "people/Bob", "read", 60, Some(60), None),
        device_row("b0", "people/Bob", "read", 120, None, None),
        device_row("a0", "agents/amy", "work", 60, None, None),
        device_row("me2", "people/ana", "manage", 30, None, Some(10)),
    ];
    keys[3]["kind"] = json!("computer");
    let lab = Arc::new(Mutex::new(DevicesLab { keys: json!({ "keys": keys, "yours": "me1", "complete": false }), ..Default::default() }));
    let server = devices_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_devices(&mut core);
    let state = devices_state(&core);
    assert_eq!(state["screen"], "devices");
    assert_eq!(state["tab"], "settings");
    assert_eq!(state["item"], Value::Null);
    assert_eq!(state["page"], Value::Null);
    assert_eq!(state["toast"], Value::Null);
    for route in ["search", "journal", "graph", "members", "trust", "taskBoard", "task", "edit"] {
        assert_eq!(state[route], Value::Null, "{route} is cleared by openDevices");
    }
    let devices = &state["devices"];
    assert_eq!(devices["yours"], "me1");
    assert_eq!(devices["complete"], false);
    let rows = devices["keys"].as_array().expect("devices.keys");
    assert_eq!(rows.len(), 6);
    assert_eq!(rows.iter().map(|key| key["id"].as_str().unwrap()).collect::<Vec<_>>(), vec!["me1", "a0", "me2", "b0", "b1", "w1"], "yours first, then name (case-insensitive), then id");
    assert_eq!(rows.iter().map(|key| key["name"].as_str().unwrap()).collect::<Vec<_>>(), vec!["Ana", "amy", "Ana", "Bob", "Bob", "writer"], "display names");
    assert_eq!(rows.iter().map(|key| key["you"].as_bool().unwrap()).collect::<Vec<_>>(), vec![true, false, false, false, false, false]);
    assert_eq!(rows.iter().map(|key| key["active"].as_bool().unwrap()).collect::<Vec<_>>(), vec![true, true, false, true, false, false], "ended or past its end is not active");
    assert_eq!(rows[0]["role"], "manage");
    assert_eq!(rows[0]["kind"], "hand");
    assert_eq!(rows[0]["made"], "5 min ago");
    assert_eq!(rows[0]["ends"], "");
    assert_eq!(rows[0]["ended"], "");
    assert_eq!(rows[1]["kind"], "hand");
    assert_eq!(rows[2]["ended"], "just now", "the other key of the current person is not you");
    assert_eq!(rows[2]["you"], false);
    assert_eq!(rows[2]["active"], false);
    assert_eq!(rows[3]["kind"], "computer", "kind is raw");
    assert_eq!(rows[3]["role"], "read");
    assert_eq!(rows[3]["made"], "2 min ago");
    assert_eq!(rows[3]["ends"], "");
    assert_eq!(rows[3]["ended"], "");
    assert_eq!(rows[3]["active"], true);
    assert_eq!(rows[4]["ends"], "1 min ago", "a past ends_at gets a relative label and is inactive");
    assert_eq!(rows[4]["active"], false);
    assert_eq!(rows[4]["ended"], "");
    assert_eq!(rows[5]["made"], "10 min ago");
    assert_eq!(rows[5]["ended"], "just now");
    assert_eq!(rows[5]["active"], false);
    assert_eq!(keys_requests(&lab).len(), 1);
    stop(server);
}

#[test]
fn open_devices_guards_and_reloads_on_devices() {
    let lab = Arc::new(Mutex::new(DevicesLab::default()));
    let server = devices_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openDevices"}"#);
    assert_eq!(core.state_json(), before, "openDevices is ignored before ready");
    assert!(keys_requests(&lab).is_empty());
    core.refresh();
    // Only from Settings: ignored on Today.
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openDevices"}"#);
    assert_eq!(core.state_json(), before, "openDevices is ignored off Settings");
    assert!(keys_requests(&lab).is_empty());
    core.dispatch(&Event::Tab { tab: "settings".into() });
    core.dispatch_json(r#"{"type":"openDevices"}"#);
    assert_eq!(core.state().screen, "devices");
    assert_eq!(keys_requests(&lab).len(), 1);
    let first = devices_state(&core)["devices"].clone();
    assert_eq!(first["keys"].as_array().map(|keys| keys.len()), Some(2));
    // On devices: openDevices reloads/replaces.
    lab.lock().unwrap().keys = json!({
        "keys": [device_row("me1", "people/ana", "manage", 300, None, None)],
        "yours": "me1",
        "complete": false
    });
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openDevices"}"#)).unwrap();
    assert_eq!(state["screen"], "devices");
    assert_eq!(keys_requests(&lab).len(), 2, "openDevices on devices refetches");
    assert_eq!(state["devices"]["keys"].as_array().map(|keys| keys.len()), Some(1));
    assert_eq!(state["devices"]["complete"], false);
    stop(server);
}

#[test]
fn open_devices_failure_keeps_state_and_warns() {
    let lab = Arc::new(Mutex::new(DevicesLab::default()));
    let server = devices_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    core.refresh();
    core.dispatch(&Event::Tab { tab: "settings".into() });
    lab.lock().unwrap().keys_fail = true;
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openDevices"}"#)).unwrap();
    assert_eq!(state["screen"], "settings", "a failed open keeps Settings");
    assert_eq!(state["devices"], Value::Null);
    assert_eq!(state["toast"]["kind"], "warn");
    assert_eq!(state["toast"]["text"], "Couldn't open devices: keys are down");
    assert_eq!(state["connection"]["status"], "server");
    // On devices, a failed reload keeps the list and screen.
    lab.lock().unwrap().keys_fail = false;
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    core.dispatch_json(r#"{"type":"openDevices"}"#);
    assert_eq!(core.state().screen, "devices");
    let devices_before = serde_json::to_string(&core.state().devices).unwrap();
    lab.lock().unwrap().keys_fail = true;
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openDevices"}"#)).unwrap();
    assert_eq!(state["screen"], "devices");
    assert_eq!(serde_json::to_string(&core.state().devices).unwrap(), devices_before, "a failed reload keeps the list");
    assert_eq!(state["toast"]["text"], "Couldn't open devices: keys are down");
    assert_eq!(state["connection"]["status"], "server");
    // Recover, then a signed-out keys call clears the workspace.
    lab.lock().unwrap().keys_fail = false;
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    lab.lock().unwrap().keys_signed_out = true;
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"openDevices"}"#)).unwrap();
    assert_eq!(state["screen"], "today");
    assert_eq!(state["devices"], Value::Null);
    assert_eq!(state["connection"]["status"], "signedOut");
    assert_eq!(state["toast"]["text"], "Couldn't open devices: this needs a good key");
    stop(server);
}

#[test]
fn end_key_guards_need_devices_ready_and_an_id() {
    let lab = Arc::new(Mutex::new(DevicesLab::default()));
    let server = devices_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"endKey","id":"w1"}"#);
    assert_eq!(core.state_json(), before, "endKey is ignored before ready");
    core.refresh();
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"endKey","id":"w1"}"#);
    assert_eq!(core.state_json(), before, "endKey is ignored on Today");
    core.dispatch(&Event::Tab { tab: "settings".into() });
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"endKey","id":"w1"}"#);
    assert_eq!(core.state_json(), before, "endKey is ignored on Settings");
    assert!(end_requests(&lab).is_empty());
    core.dispatch_json(r#"{"type":"openDevices"}"#);
    assert_eq!(core.state().screen, "devices");
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"endKey"}"#);
    core.dispatch_json(r#"{"type":"endKey","id":"   "}"#);
    assert_eq!(core.state_json(), before, "a missing or empty id does nothing");
    assert!(end_requests(&lab).is_empty());
    stop(server);
}

#[test]
fn end_another_key_posts_id_reloads_and_keeps_the_ended_key_listed() {
    let lab = Arc::new(Mutex::new(DevicesLab::default()));
    let server = devices_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_devices(&mut core);
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"endKey","id":" w1 "}"#)).unwrap();
    let requests = end_requests(&lab);
    assert_eq!(requests.len(), 1);
    assert_eq!(end_body(&lab, 0), json!({ "id": "w1" }), "the id is trimmed and only id travels");
    assert_eq!(keys_requests(&lab).len(), 2, "openDevices plus the reload after ending");
    assert_eq!(state["screen"], "devices", "ending another key keeps the Devices screen");
    assert_eq!(state["tab"], "settings");
    assert_eq!(state["toast"]["kind"], "ok");
    assert_eq!(state["toast"]["text"], "Ended “writer”");
    let rows = state["devices"]["keys"].as_array().expect("devices.keys");
    assert_eq!(rows.len(), 2, "the ended key stays listed");
    assert_eq!(rows[0]["id"], "me1", "yours is still first");
    assert_eq!(rows[0]["you"], true);
    assert_eq!(rows[0]["active"], true);
    assert_eq!(rows[1]["id"], "w1");
    assert_eq!(rows[1]["you"], false);
    assert_eq!(rows[1]["active"], false, "the ended key is inactive");
    assert_eq!(rows[1]["ended"], "just now");
    assert_eq!(state["connection"]["status"], "ready");
    stop(server);
}

#[test]
fn end_yours_signs_out_like_signout_and_keeps_address_and_toast() {
    let lab = Arc::new(Mutex::new(DevicesLab::default()));
    let server = devices_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_devices(&mut core);
    let address = core.connection().address.clone();
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"endKey","id":"me1"}"#)).unwrap();
    assert_eq!(end_body(&lab, 0), json!({ "id": "me1" }));
    assert_eq!(keys_requests(&lab).len(), 1, "ending yours does not reload the list");
    assert_eq!(state["screen"], "today");
    assert_eq!(state["tab"], "today");
    assert_eq!(state["connection"]["status"], "signedOut");
    assert_eq!(state["connection"]["address"], address, "the address is kept");
    assert_eq!(state["connection"]["user"], Value::Null);
    assert_eq!(state["connection"]["workspace"], Value::Null);
    assert_eq!(state["connection"]["role"], Value::Null);
    assert_eq!(state["devices"], Value::Null);
    assert_eq!(state["edit"], Value::Null);
    assert_eq!(state["taskBoard"], Value::Null);
    assert_eq!(state["task"], Value::Null);
    for route in ["item", "page", "search", "journal", "graph", "members", "trust"] {
        assert_eq!(state[route], Value::Null, "{route} is cleared by ending this key");
    }
    assert_eq!(state["waiting"].as_array().map(|list| list.len()), Some(0));
    assert_eq!(state["news"].as_array().map(|list| list.len()), Some(0));
    assert_eq!(state["pages"].as_array().map(|list| list.len()), Some(0));
    assert_eq!(state["toast"]["kind"], "ok");
    assert_eq!(state["toast"]["text"], "Ended this device's key.");
    assert!(!core.page_from_search && !core.page_from_journal && !core.page_from_graph);
    // After the session ended, devices/endKey are ignored (not ready).
    let before = core.state_json();
    core.dispatch_json(r#"{"type":"openDevices"}"#);
    core.dispatch_json(r#"{"type":"endKey","id":"w1"}"#);
    assert_eq!(core.state_json(), before);
    assert_eq!(end_requests(&lab).len(), 1);
    stop(server);
}

#[test]
fn end_key_failure_keeps_the_list_and_warns_and_signed_out_clears() {
    let lab = Arc::new(Mutex::new(DevicesLab::default()));
    let server = devices_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_devices(&mut core);
    let devices_before = serde_json::to_string(&core.state().devices).unwrap();
    lab.lock().unwrap().end_fail = true;
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"endKey","id":"w1"}"#)).unwrap();
    assert_eq!(state["screen"], "devices", "a failed end keeps the Devices screen");
    assert_eq!(serde_json::to_string(&core.state().devices).unwrap(), devices_before, "a failed end keeps the list");
    assert_eq!(state["toast"]["kind"], "warn");
    assert_eq!(state["toast"]["text"], "Couldn't end that key: key is down");
    assert_eq!(state["connection"]["status"], "server");
    assert_eq!(end_requests(&lab).len(), 1);
    // Recover, then a signed-out refusal clears the workspace like everywhere.
    lab.lock().unwrap().end_fail = false;
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "devices");
    lab.lock().unwrap().end_signed_out = true;
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"endKey","id":"w1"}"#)).unwrap();
    assert_eq!(state["screen"], "today");
    assert_eq!(state["devices"], Value::Null);
    assert_eq!(state["connection"]["status"], "signedOut");
    assert_eq!(state["toast"]["kind"], "warn");
    assert_eq!(state["toast"]["text"], "Couldn't end that key: this needs a good key");
    stop(server);
}

#[test]
fn back_from_devices_returns_to_settings_without_fetching() {
    let lab = Arc::new(Mutex::new(DevicesLab::default()));
    let server = devices_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_devices(&mut core);
    let keys_calls = keys_requests(&lab).len();
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "settings", "Back goes to Settings, not Today");
    assert_eq!(core.state().tab, "settings");
    assert!(core.state().devices.is_none());
    assert!(core.state().item.is_none() && core.state().page.is_none() && core.state().toast.is_none());
    assert_eq!(keys_requests(&lab).len(), keys_calls, "Back does not refetch /v1/keys");
    core.dispatch(&Event::Back);
    assert_eq!(core.state().screen, "settings", "Back on Settings stays on Settings");
    assert!(core.state().devices.is_none());
    // Devices can be opened again from Settings.
    core.dispatch_json(r#"{"type":"openDevices"}"#);
    assert_eq!(core.state().screen, "devices");
    assert!(core.state().devices.is_some());
    stop(server);
}

#[test]
fn tab_reset_signout_and_routes_clear_devices() {
    let lab = Arc::new(Mutex::new(DevicesLab::default()));
    let server = devices_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    // Tab clears devices and lands on the tab root.
    open_devices(&mut core);
    core.dispatch(&Event::Tab { tab: "inbox".into() });
    assert_eq!(core.state().screen, "inbox");
    assert_eq!(core.state().tab, "inbox");
    assert!(core.state().devices.is_none());
    // Reset on Devices goes to the tab root and clears devices.
    open_devices(&mut core);
    core.dispatch(&Event::Reset);
    assert_eq!(core.state().screen, "settings", "Reset on Devices lands on the tab root (Settings)");
    assert_eq!(core.state().tab, "settings");
    assert!(core.state().devices.is_none());
    assert_eq!(core.state().toast.as_ref().map(|toast| toast.kind.as_str()), Some("info"));
    // Other routes clear devices; openDevices clears them again.
    for (event, route) in [("openSearch", "search"), ("openJournal", "journal"), ("openGraph", "graph"), ("openMembers", "members"), ("openTrust", "trust"), ("openTasks", "tasks")] {
        open_devices(&mut core);
        let state: Value = serde_json::from_str(&core.dispatch_json(&format!(r#"{{"type":"{event}"}}"#))).unwrap();
        assert_eq!(state["screen"], route);
        assert_eq!(state["devices"], Value::Null, "{event} clears devices");
        assert!(core.state().devices.is_none());
    }
    // openPage from Devices clears devices and opens the page.
    open_devices(&mut core);
    core.dispatch(&Event::OpenPage { id: "notes/chioggia".into() });
    assert_eq!(core.state().screen, "page");
    assert!(core.state().devices.is_none(), "openPage clears devices");
    assert!(core.state().page.is_some());
    // SignOut clears devices.
    open_devices(&mut core);
    core.dispatch(&Event::SignOut);
    assert_eq!(core.state().screen, "today");
    assert!(core.state().devices.is_none());
    assert_eq!(core.connection().status, "signedOut");
    stop(server);
}

#[test]
fn refresh_on_devices_refetches_and_updates_and_failure_keeps_the_list() {
    let lab = Arc::new(Mutex::new(DevicesLab::default()));
    let server = devices_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_devices(&mut core);
    assert_eq!(keys_requests(&lab).len(), 1);
    // Refresh on devices re-fetches /v1/keys and updates the list.
    lab.lock().unwrap().keys = json!({
        "keys": [
            device_row("me1", "people/ana", "manage", 300, None, None),
            device_row("w1", "agents/writer", "work", 600, None, Some(30)),
            device_row("n1", "people/bob", "read", 60, None, None),
        ],
        "yours": "me1",
        "complete": false
    });
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "devices", "refresh keeps the Devices screen");
    let state = devices_state(&core);
    assert_eq!(keys_requests(&lab).len(), 2, "refresh on devices refetches /v1/keys");
    assert_eq!(state["devices"]["complete"], false);
    assert_eq!(state["devices"]["keys"].as_array().map(|keys| keys.len()), Some(3));
    assert_eq!(state["devices"]["keys"][1]["id"], "n1", "Bob sorts before writer");
    assert_eq!(state["devices"]["keys"][2]["id"], "w1", "the ended key stays in the refreshed list");
    assert_eq!(state["devices"]["keys"][2]["active"], false);
    // A failed refresh keeps the list and records the refresh error.
    let devices_before = serde_json::to_string(&core.state().devices).unwrap();
    lab.lock().unwrap().keys_fail = true;
    core.refresh();
    assert_eq!(core.connection().status, "server");
    assert_eq!(core.state().screen, "devices", "a failed refresh keeps the screen");
    assert_eq!(serde_json::to_string(&core.state().devices).unwrap(), devices_before, "a failed refresh keeps the list");
    assert_eq!(keys_requests(&lab).len(), 3, "the refresh tried /v1/keys");
    // Recover, then signedOut on refresh clears devices and goes to Today.
    lab.lock().unwrap().keys_fail = false;
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "devices");
    lab.lock().unwrap().keys_signed_out = true;
    core.refresh();
    assert_eq!(core.connection().status, "signedOut");
    assert_eq!(core.state().screen, "today");
    assert!(core.state().devices.is_none());
    stop(server);
}
#[test]
fn end_yours_refusal_on_the_real_server_rule_keeps_list_and_key_active() {
    let lab = Arc::new(Mutex::new(DevicesLab { self_end_refused: true, ..Default::default() }));
    let server = devices_lab_server(Arc::clone(&lab));
    let mut core = LiveCore::new(&server.0, KEY, 0).expect("live core");
    open_devices(&mut core);
    let devices_before = serde_json::to_string(&core.state().devices).unwrap();
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"endKey","id":"me1"}"#)).unwrap();
    assert_eq!(end_body(&lab, 0), json!({ "id": "me1" }));
    assert_eq!(state["screen"], "devices", "the refusal keeps the Devices screen");
    assert_eq!(serde_json::to_string(&core.state().devices).unwrap(), devices_before, "the refusal keeps the list unchanged");
    let rows = state["devices"]["keys"].as_array().expect("devices.keys");
    let mine = rows.iter().find(|key| key["id"] == "me1").expect("my key");
    assert_eq!(mine["active"], true, "the refused key is still active");
    assert_eq!(mine["ended"], "");
    assert_eq!(mine["you"], true);
    assert_eq!(state["connection"]["status"], "invalid", "the server refusal is recorded on the connection");
    assert_ne!(state["connection"]["status"], "signedOut", "the refusal does not sign the session out");
    assert!(core.connection().error.is_some());
    assert_eq!(state["toast"]["kind"], "warn");
    assert_eq!(state["toast"]["text"], "Couldn't end that key: this is the key you are signed in with: sign in with another one that may manage, then end this one");
    assert_eq!(keys_requests(&lab).len(), 1, "no reload after the refusal");
    // The session keeps working: refresh on Devices makes it ready again and the key is still active.
    core.refresh();
    assert_eq!(core.connection().status, "ready");
    assert_eq!(core.state().screen, "devices");
    let state = devices_state(&core);
    let rows = state["devices"]["keys"].as_array().expect("devices.keys");
    assert_eq!(rows.iter().find(|key| key["id"] == "me1").map(|key| key["active"].clone()), Some(json!(true)));
    // Ending another key still works under the same server rule.
    let state: Value = serde_json::from_str(&core.dispatch_json(r#"{"type":"endKey","id":"w1"}"#)).unwrap();
    assert_eq!(state["screen"], "devices");
    assert_eq!(state["toast"]["kind"], "ok");
    assert_eq!(state["toast"]["text"], "Ended “writer”");
    let rows = state["devices"]["keys"].as_array().expect("devices.keys");
    assert_eq!(rows.iter().find(|key| key["id"] == "w1").map(|key| key["active"].clone()), Some(json!(false)));
    stop(server);
}
