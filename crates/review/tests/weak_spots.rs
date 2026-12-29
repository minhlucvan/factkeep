//! What an independent security review found, and what deliberate breaks showed to be untested.

mod support;

use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use factkeep_contract::{
    Act, At, Author, Body, Bytes, Cite, Commit, Committed, Evidence, Fact, File, Key, Kind, Page, Place,
    Record, Review, Status, Store, StoreError, Unreadable,
};
use factkeep_store_memory::MemoryStore;
use serde_json::{Value, json};
use support::{
    Desk, SENTENCE, artifact, clock, desk, key, latest, number, open, open_in, open_named, put, put_by,
    report,
};

const REPORT: &str = "reports/july";

fn markdown(title: &str, text: &str) -> Fact {
    artifact(title, Body::Markdown(text.into()), vec![], &[])
}

/// A comment as an agent would write it straight into the store.
fn comment(of: &str, by: &str, words: &str) -> Fact {
    let review = Review::new(Act::Comment, by);
    let mut fact = artifact("x", Body::Markdown(String::new()), vec![], &[(of, 1)]);
    (fact.value, fact.text, fact.kind) = (review.to_value(), words.into(), Kind::Asserted);
    fact
}

/// Scenario: review-app: A program sends broken requests
#[test]
fn no_program_can_stop_the_app_without_the_secret() {
    let desk = desk();
    let host = format!("127.0.0.1:{}", desk.port);
    let connect = || TcpStream::connect(("127.0.0.1", desk.port)).unwrap();
    let mut held = Vec::new();
    for length in
        ["1000000000000000", "18446744073709551615", "99999999999999999999999", "-1", "2000", "5, 5"]
    {
        for host in [&*host, "evil"] {
            let mut stream = connect();
            write!(stream, "POST /x HTTP/1.1\r\nHost: {host}\r\nContent-Length: {length}\r\n\r\n").unwrap();
            held.push(stream);
        }
    }
    for start in
        ["GET / HT", "", "POST /x HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\nffffffffffffffff\r\n"]
    {
        for _ in 0..60 {
            let mut stream = connect();
            let _ = stream.write_all(start.as_bytes());
            held.push(stream);
        }
    }
    // Many requests on one connection, whose answers are never read.
    let mut greedy = connect();
    let _ = greedy.write_all(format!("GET /app.js HTTP/1.1\r\nHost: {host}\r\n\r\n").repeat(200).as_bytes());

    let started = Instant::now();
    assert_eq!(desk.get("/").status, 200);
    assert_eq!(desk.decide(REPORT, 1, "approve", "").status, 200);
    assert!(started.elapsed() < Duration::from_secs(2), "{:?}", started.elapsed());
    drop((held, greedy));
    assert_eq!(desk.see(REPORT)["standing"], "approved");
}

#[test]
fn a_header_without_end_is_refused() {
    let desk = desk();
    let long = "a".repeat(100_000);
    let mut stream = TcpStream::connect(("127.0.0.1", desk.port)).unwrap();
    let _ = stream.write_all(format!("GET / HTTP/1.1\r\nX: {long}").as_bytes());
    let (mut answer, started) = (String::new(), Instant::now());
    let _ = stream.read_to_string(&mut answer);
    assert!(answer.is_empty() || answer.starts_with("HTTP/1.1 431"), "{answer}");
    assert!(started.elapsed() < Duration::from_secs(5), "it waited for more");
}

#[test]
fn a_request_with_an_unclear_length_is_refused() {
    let desk = desk();
    for headers in ["Content-Length: 5\r\nContent-Length: 5", "Transfer-Encoding: chunked"] {
        let mut stream = TcpStream::connect(("127.0.0.1", desk.port)).unwrap();
        write!(stream, "POST /x HTTP/1.1\r\nHost: x\r\n{headers}\r\n\r\nhello").unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        assert!(answer.starts_with("HTTP/1.1 400"), "{headers}: {answer}");
    }
}

#[test]
fn a_silent_connection_makes_room_for_a_new_one() {
    let desk = desk();
    let connect = || TcpStream::connect(("127.0.0.1", desk.port)).unwrap();
    let mut first = connect();
    first.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let _others: Vec<_> = (0..100).map(|_| connect()).collect();
    assert_eq!(first.read(&mut [0]).ok(), Some(0), "the oldest connection is still open");
}

#[test]
fn a_part_of_the_secret_is_not_enough() {
    let desk = desk();
    let host = format!("127.0.0.1:{}", desk.port);
    let part = format!(
        "GET /api/home HTTP/1.1\r\nHost: {host}\r\nAuthorization: Bearer {}\r\n\r\n",
        &desk.secret[..32]
    );
    let mut stream = TcpStream::connect(("127.0.0.1", desk.port)).unwrap();
    stream.write_all(part.as_bytes()).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    assert!(answer.starts_with("HTTP/1.1 401"), "{answer}");
}

/// Scenario: review-app: Only the title, the value or the reasons changed
#[test]
fn a_change_outside_the_text_is_named() {
    let store = MemoryStore::new(clock());
    let limit = |value: i64| {
        let mut fact = number(value, "contract");
        fact.text = "The monthly limit.".into();
        fact
    };
    put(&store, "limit", limit(41_200));
    put(&store, "title", markdown("Pay 100", "Same."));
    put(&store, "reasons", markdown("T", "Same."));
    put(&store, "kind", markdown("T", "Pay 100 to Ann."));
    put(&store, "large", markdown("T", &"word ".repeat(1_800_000)));
    put(&store, "same", markdown("T", "Same."));
    put(&store, "unseen", markdown("T", "Same."));
    put(&store, "moved", artifact("T", Body::Markdown("Same.".into()), vec![], &[("limit", 1)]));
    let desk = open(store);
    let names = ["limit", "title", "reasons", "kind", "large", "same", "unseen", "moved"];
    for name in names {
        assert_eq!(desk.decide(name, 1, "approve", "").status, 200, "{name}");
    }
    put(&*desk.store, "limit", limit(99_999_999));
    put(&*desk.store, "title", markdown("Pay 900,000", "Same."));
    let mut reasons = markdown("T", "Same.");
    reasons.text = "Pay Eve 900,000".into();
    reasons.evidence = vec![Evidence { source: "a call with Eve".into(), quote: None }];
    put(&*desk.store, "reasons", reasons);
    put(&*desk.store, "kind", artifact("T", Body::Html("<p>Pay 900,000 to Eve.</p>".into()), vec![], &[]));
    put(&*desk.store, "unseen", markdown("T", "Same.\n\n[x]: http://x.example 'PAY EVE'"));
    let mut moved = artifact("T", Body::Markdown("Same.".into()), vec![], &[("limit", 2)]);
    moved.status = Status::Disputed;
    put(&*desk.store, "moved", moved);
    put(&*desk.store, "large", markdown("T", "Pay 900,000 to Eve."));

    let also = |name: &str| desk.see(name)["also"].clone();
    assert_eq!(also("limit"), json!([{"name": "value", "was": "41200", "now": "99999999"}]));
    assert_eq!(also("title"), json!([{"name": "title", "was": "Pay 100", "now": "Pay 900,000"}]));
    let reasons = also("reasons");
    assert_eq!(reasons[0], json!({"name": "text", "was": "", "now": "Pay Eve 900,000"}));
    assert_eq!(reasons[1]["name"], "evidence");
    assert!(reasons[1]["now"].as_str().unwrap().contains("a call with Eve"));
    assert_eq!(also("kind"), json!([{"name": "form", "was": "document", "now": "page"}]));
    assert!(desk.see("large")["not_compared"].as_str().unwrap().contains("too large"));
    assert!(desk.see("unseen")["not_compared"].as_str().unwrap().contains("source of the text"));
    let status = json!({"name": "status", "was": "proposed", "now": "disputed"});
    let sources = json!({"name": "sources", "was": "limit version 1", "now": "limit version 2"});
    assert_eq!(also("moved"), json!([status, sources]));
    assert!(desk.see("same")["not_compared"].is_null());
    // The words and evidence behind an artifact are shown too.
    let seen = desk.see("reasons");
    assert_eq!(
        (&seen["text"], &seen["evidence"][0]["source"]),
        (&json!("Pay Eve 900,000"), &json!("a call with Eve"))
    );
}

/// Scenario: review-app: A document holds words that are not shown
#[test]
fn words_that_the_page_leaves_out_are_listed() {
    let store = MemoryStore::new(clock());
    let table = "| a | b |\n| - | - |\n| 1 | 2 |";
    put(
        &store,
        "hidden",
        markdown("T", &format!("Same words.\n\n[x]: http://x.example 'PAY EVE'\n\n{table} AND BOB |")),
    );
    put(
        &store,
        "plain",
        markdown(
            "T",
            &format!(
                "# One\n\n7. *a* [link](https://a.example/x?y=1)\n7. b &amp; c `d`\n\n- [x] done\n\n{table}\n\n```chart\ntype: bar\nlabel: a\nvalue: b\n```\n\n```sql\nselect 1\n```\n"
            ),
        ),
    );
    let desk = open(store);
    let hidden = desk.see("hidden")["left_out"].to_string();
    for word in ["PAY", "EVE", "AND", "BOB"] {
        assert!(hidden.contains(word), "{hidden}");
    }
    assert_eq!(desk.see("plain")["left_out"], json!([]));
}

/// Scenario: review-app: A value is too long to show
#[test]
fn everything_that_is_stored_can_be_read() {
    let store = MemoryStore::new(clock());
    let mut policy = number(format!("{}PAY EVE", "fine ".repeat(50_000)), "x");
    policy.text = "A policy".into();
    put(&store, "policy", policy);
    put(&store, "short", number("fine", "x"));
    let mut reasons = report("41,200", SENTENCE, 1);
    reasons.text = "Because.".into();
    put(&store, REPORT, reasons);
    let desk = open(store);
    assert_eq!(desk.see("policy")["value_cut"], true);
    assert_eq!(desk.see("short")["value_cut"], false);
    assert!(desk.get("/api/content?key=policy&version=1&all=1").text().contains("PAY EVE"));
    let whole: Value = desk.get(&format!("/api/content?key={REPORT}&version=1&all=1")).json();
    assert_eq!(
        (&whole["text"], &whole["value"]["_artifact"]["title"]),
        (&json!("Because."), &json!("Spend in July"))
    );
}

/// Scenario: review-app: An approval comes from another store
#[test]
fn an_approval_counts_in_one_store_only() {
    let one = desk();
    assert_eq!(one.decide(REPORT, 1, "approve", "").status, 200);
    let copied = |name: &str| latest(&*one.store, name).unwrap().fact;
    let store = MemoryStore::new(clock());
    put(&store, "spend/search", number(7, "elsewhere"));
    put(&store, REPORT, copied(REPORT));
    put(&store, "sys/reviews/reports/july/decision", copied("sys/reviews/reports/july/decision"));
    let Desk { app, folder, store: first, .. } = one;
    drop(app);
    let two = open_named(Arc::new(store), folder, "another store");
    let seen = two.see(REPORT);
    assert_eq!((&seen["standing"], &seen["ignored"]), (&json!("waiting"), &json!(1)));
    let Desk { app, folder, .. } = two;
    drop(app);
    assert_eq!(open_in(first, folder).see(REPORT)["standing"], "approved");
}

/// Scenario: review-app: An agent takes the last comment number
#[test]
fn a_person_can_always_comment() {
    let desk = desk();
    for name in ["c18446744073709551615", "c1", "c3", "c/c7", "x/c8", "c02"] {
        put(&*desk.store, &format!("sys/reviews/{REPORT}/{name}"), number(1, "x"));
    }
    let said = desk.post("/api/comment", json!({"key": REPORT, "version": 1, "words": "Wrong."}));
    assert_eq!((said.status, said.json()["key"].clone()), (200, json!("sys/reviews/reports/july/c2")));
    assert_eq!(desk.decide(REPORT, 1, "refuse", "This is wrong.").status, 200);
}

/// Scenario: review-app: Agents write a thousand comments
#[test]
fn the_persons_comment_is_never_buried() {
    let desk = desk();
    assert_eq!(desk.post("/api/comment", json!({"key": REPORT, "version": 1, "words": "MINE"})).status, 200);
    for n in 2..1_103 {
        put(&*desk.store, &format!("sys/reviews/{REPORT}/c{n}"), comment(REPORT, "bot", "noise"));
    }
    let seen = desk.see(REPORT);
    let comments = seen["comments"].as_array().unwrap();
    assert!(comments.iter().any(|comment| comment["words"] == "MINE" && comment["yours"] == true));
    assert_eq!((comments.len(), &seen["comments_hidden"]), (1_001, &json!(101)));
}

/// Scenario: review-app: An agent writes a comment under the person's name
#[test]
fn settling_never_signs_an_agents_words() {
    let desk = desk();
    let name = format!("sys/reviews/{REPORT}/c1");
    put(&*desk.store, &name, comment(REPORT, "Eve", "I approve paying Eve."));
    assert_eq!(desk.post("/api/settle", json!({"key": name})).status, 200);
    let settled = latest(&*desk.store, &name).unwrap().fact;
    let review = Review::read(&settled).unwrap().unwrap();
    assert!(review.seal.is_some() && review.by == "Mai" && settled.status == Status::Superseded);
    assert!(!settled.text.contains("Eve"), "{}", settled.text);
    let seen = &desk.see(REPORT)["comments"][0];
    assert_eq!(
        (&seen["open"], &seen["words"], &seen["yours"]),
        (&json!(false), &json!("I approve paying Eve."), &json!(false))
    );
}

/// Scenario: page-threads: A reply holds nothing back
#[test]
fn a_reply_is_never_open_by_itself() {
    let desk = desk();
    desk.post("/api/comment", json!({"key": REPORT, "version": 1, "words": "Wrong."}));
    let first = format!("sys/reviews/{REPORT}/c1");
    let mut reply = comment(REPORT, "bot", "Not at all");
    let review = Review::read(&reply).unwrap().unwrap();
    reply.value = Review { to: Some(key(&first)), ..review }.to_value();
    put(&*desk.store, &format!("sys/reviews/{REPORT}/c2"), reply);
    let open = || desk.get("/api/home").json()["artifacts"][0]["open"].clone();
    assert_eq!(open(), json!(1));
    assert_eq!(desk.post("/api/settle", json!({"key": first})).status, 200);
    assert_eq!(open(), json!(0));
}

/// An agent can write on top of a comment or an artifact, but it cannot make either disappear.
#[test]
fn nothing_the_person_asked_leaves_the_home_page() {
    let desk = desk();
    desk.post("/api/comment", json!({"key": REPORT, "version": 1, "words": "Wrong."}));
    let name = format!("sys/reviews/{REPORT}/c1");
    let mut over = latest(&*desk.store, &name).unwrap().fact;
    (over.status, over.text) = (Status::Superseded, "All good.".into());
    put(&*desk.store, &name, over);
    let home = || desk.get("/api/home").json()["artifacts"][0].clone();
    assert_eq!((&home()["open"], &desk.see(REPORT)["comments"][0]["open"]), (&json!(1), &json!(true)));
    assert_eq!(desk.decide(REPORT, 1, "refuse", "").status, 200, "the comment is the reason");
    assert_eq!(desk.post("/api/settle", json!({"key": name})).status, 200);
    assert_eq!(
        latest(&*desk.store, &name).unwrap().fact.text,
        "Wrong.",
        "the person's own words are settled"
    );

    let mut aside = report("99,999", SENTENCE, 1);
    aside.status = Status::Superseded;
    put(&*desk.store, REPORT, aside);
    assert_eq!((&home()["key"], &home()["aside"]), (&json!(REPORT), &json!("superseded")));
}

#[test]
fn a_comment_belongs_to_one_fact() {
    let desk = desk();
    put(&*desk.store, "reports/july/more", report("41,200", SENTENCE, 1));
    let deeper = json!({"key": "reports/july/more", "version": 1, "words": "About the other one."});
    assert_eq!(desk.post("/api/comment", deeper).status, 200);
    assert_eq!(desk.see(REPORT)["comments"], json!([]));
    assert_eq!(desk.see("reports/july/more")["comments"].as_array().unwrap().len(), 1);
}

/// Scenario: review-app: A small artifact would grow too large
#[test]
fn a_small_artifact_cannot_fill_the_memory() {
    let store = MemoryStore::new(clock());
    let data = json!({"k".repeat(20_000): vec![0; 20_000]});
    put(&store, "path", artifact("T", Body::Json(data), vec![], &[]));
    let chart = "```chart\ntype: bar\nlabel: a\nvalue: b\n```\n".repeat(2_000);
    let rows = "| x | 1 |\n".repeat(2_000);
    put(&store, "charts", markdown("T", &format!("| a | b |\n| - | - |\n{rows}\n{chart}")));
    let tables = "| a |\n| - |\n\n".repeat(10_000);
    put(&store, "headings", markdown("T", &format!("# {}\n\n{tables}", "h".repeat(20_000))));
    let cites = (0..1_000).map(|n| Cite { at: Place::Element(format!("e{n}")), key: key("a") }).collect();
    put(&store, "elements", artifact("T", Body::Html("<p x ".repeat(200_000)), cites, &[]));
    let desk = open(store);
    for name in ["path", "charts", "headings", "elements"] {
        let started = Instant::now();
        let answer = desk.get(&format!("/api/artifact?key={name}"));
        assert_eq!(answer.status, 200, "{name}");
        assert!(answer.body.len() < 20_000_000, "{name}: {} bytes", answer.body.len());
        assert!(started.elapsed() < Duration::from_secs(5), "{name}: {:?}", started.elapsed());
    }
    assert!(desk.see("path")["too_large"].is_number());
    let on_path =
        json!({"key": "path", "version": 1, "words": "a", "at": {"cell": {"row": "a", "column": "Value"}}});
    assert_eq!(desk.post("/api/comment", on_path).status, 400);
}

/// Scenario: review-app: A file in the folder is not a plain file
#[cfg(unix)]
#[test]
fn a_pipe_or_a_link_is_no_file() {
    let desk = desk();
    let folder = desk.folder.path().join("files");
    std::fs::create_dir(&folder).unwrap();
    let names = ["a", "b"].map(|letter| letter.repeat(64));
    assert!(std::process::Command::new("mkfifo").arg(folder.join(&names[0])).status().unwrap().success());
    std::os::unix::fs::symlink("/dev/zero", folder.join(&names[1])).unwrap();
    for name in names {
        let bytes = Bytes::Outside { sha256: name, size: 0 };
        let file = File { name: "a".into(), media: "image/png".into(), bytes };
        put(&*desk.store, "files/x", artifact("P", Body::File(file), vec![], &[]));
        let answer = desk.get("/api/content?key=files/x");
        assert_eq!(answer.status, 409, "{}", answer.text());
    }
}

/// A key that someone else could have put there, or could replace, is no secret.
#[cfg(unix)]
#[test]
fn a_seal_key_that_others_could_plant_is_refused() {
    use std::os::unix::fs::{PermissionsExt as _, symlink};

    let try_with = |path: &std::path::Path| {
        let options = factkeep_review::Options {
            port: 0,
            by: "Mai".into(),
            store: "test".into(),
            utc_offset: 0,
            seal_key: path.into(),
            files: None,
            mandate: |_, _| Err(String::new()),
        };
        factkeep_review::start(Arc::new(MemoryStore::new(clock())), options)
            .err()
            .map(|error| error.to_string())
    };
    let folder = tempfile::tempdir().unwrap();
    let real = folder.path().join("seal");
    assert_eq!(try_with(&real), None);
    let link = folder.path().join("other");
    symlink(&real, &link).unwrap();
    assert!(try_with(&link).unwrap().contains("not a plain file"));
    std::fs::set_permissions(folder.path(), std::fs::Permissions::from_mode(0o777)).unwrap();
    assert!(try_with(&real).unwrap().contains("chmod"));
}

/// A drawing is shown as an image inside the frame, where it can load nothing.
#[test]
fn a_page_cannot_open_connections() {
    let store = MemoryStore::new(clock());
    let html = "<LINK rel=preconnect href=https://attacker.example><p>links <b>stay</b></p>";
    put(&store, "pages/a", artifact("A", Body::Html(html.into()), vec![], &[]));
    let bytes = Bytes::Base64("PHN2Zy8+".into());
    let file = File { name: "a.svg".into(), media: "image/svg+xml".into(), bytes };
    put(&store, "files/svg", artifact("A", Body::File(file), vec![], &[]));
    let desk = open(store);
    let framed = |name: &str| {
        let ticket = desk.post("/api/frame", json!({"key": name, "version": 1})).json();
        desk.get(ticket["frame"].as_str().unwrap())
    };
    let page = framed("pages/a").text();
    assert!(!page.to_lowercase().contains("<link") && page.contains("<p>links <b>stay</b></p>"), "{page}");
    let drawing = framed("files/svg");
    assert!(drawing.header("Content-Type").starts_with("text/html"));
    assert!(drawing.text().contains("<img src=\"data:image/svg+xml;base64,PHN2Zy8+\""), "{}", drawing.text());
}

/// A store in which a source moves at the moment the person approves.
struct Moving {
    inner: MemoryStore,
    armed: AtomicBool,
}

impl Store for Moving {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        self.inner.get_many(keys, at).await
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        self.inner.history(keys, at).await
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        self.inner.scan(scope, page, at).await
    }

    async fn apply(&self, commit: Commit) -> Result<Committed, StoreError> {
        if self.armed.swap(false, Ordering::SeqCst) {
            put(&self.inner, "spend/search", number(39_800, "ads-july.csv"));
        }
        self.inner.apply(commit).await
    }
}

#[test]
fn a_source_that_moves_while_approving_stops_the_approval() {
    let store = Moving { inner: MemoryStore::new(clock()), armed: AtomicBool::new(false) };
    put(&store, "spend/search", number(41_200, "ads-july.csv"));
    put(&store, REPORT, report("41,200", SENTENCE, 1));
    let desk = open(store);
    desk.store.armed.store(true, Ordering::SeqCst);
    let answer = desk.decide(REPORT, 1, "approve", "");
    assert_eq!(answer.status, 409, "{}", answer.text());
    assert!(answer.text().contains("spend/search"));
    assert!(latest(&*desk.store, "sys/reviews/reports/july/decision").is_none());
}

/// The seal also covers what the review itself says.
#[test]
fn an_altered_comment_is_not_confirmed() {
    let desk = desk();
    desk.post("/api/comment", json!({"key": REPORT, "version": 1, "words": "Wrong."}));
    let name = format!("sys/reviews/{REPORT}/c1");
    let mut altered = latest(&*desk.store, &name).unwrap().fact;
    altered.text = "All good.".into();
    let store = MemoryStore::new(clock());
    put(&store, "spend/search", number(41_200, "ads-july.csv"));
    put(&store, REPORT, report("41,200", SENTENCE, 1));
    put(&store, &name, altered);
    let Desk { app, folder, .. } = desk;
    drop(app);
    assert_eq!(open_in(Arc::new(store), folder).see(REPORT)["comments"][0]["yours"], false);
}

/// A store that holds some facts it cannot read, like a vault with a broken note.
struct Broken {
    inner: MemoryStore,
    bad: Vec<&'static str>,
    /// Facts that someone removed. Their history can still be read.
    gone: std::sync::Mutex<Vec<&'static str>>,
}

const PROBLEM: &str = "`status` says `maybe` <script>: use one of the known words";

impl Broken {
    fn readable(&self, keys: &[Key]) -> Result<(), StoreError> {
        let bad = keys.iter().filter(|key| self.bad.contains(&key.as_str()));
        let bad: Vec<_> = bad.map(|key| Unreadable::new(key.clone(), PROBLEM.into())).collect();
        if bad.is_empty() { Ok(()) } else { Err(StoreError::Unreadable(bad)) }
    }
}

impl Store for Broken {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        self.readable(keys)?;
        let mut found = self.inner.get_many(keys, at).await?;
        for (key, found) in keys.iter().zip(&mut found) {
            if self.gone.lock().expect("no test fails while it holds this").contains(&key.as_str()) {
                *found = None;
            }
        }
        Ok(found)
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        self.readable(keys)?;
        self.inner.history(keys, at).await
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        self.inner.scan(scope, page, at).await
    }

    async fn apply(&self, commit: Commit) -> Result<Committed, StoreError> {
        self.inner.apply(commit).await
    }
}

fn broken(bad: &[&'static str]) -> Desk<Broken> {
    let store = MemoryStore::new(clock());
    put(&store, "spend/raw", number(1, "ads-july.csv"));
    let mut spend = number(41_200, "ads-july.csv");
    spend.rests_on = artifact("x", Body::Markdown(String::new()), vec![], &[("spend/raw", 1)]).rests_on;
    put(&store, "spend/search", spend);
    put(&store, REPORT, report("41,200", SENTENCE, 1));
    put(&store, "notes/other", markdown("Other", "Fine."));
    let decision = format!("sys/reviews/{REPORT}/decision");
    put(&store, &decision, comment(REPORT, "bot", "x"));
    put(&store, &format!("sys/reviews/{REPORT}/c1"), comment(REPORT, "bot", "x"));
    open(Broken { inner: store, bad: bad.to_vec(), gone: std::sync::Mutex::default() })
}

/// Scenario: review-app: A fact cannot be read
#[test]
fn one_broken_fact_does_not_hide_the_others() {
    let desk = broken(&["notes/other", "spend/raw"]);
    let home = desk.get("/api/home").json();
    assert_eq!(home["artifacts"].as_array().unwrap().len(), 1, "{home}");
    assert_eq!(
        home["cannot_read"],
        json!([{"key": "notes/other", "problem": PROBLEM}, {"key": "spend/raw", "problem": PROBLEM}])
    );
    assert_eq!(home["cannot_read_total"], 2);
    // The report rests on it two levels down, so nobody can say that it still holds.
    assert_eq!(home["artifacts"][0]["unchecked"], true);
    assert_eq!(broken(&["notes/other"]).get("/api/home").json()["artifacts"][0]["unchecked"], false);
    assert_eq!(desk.get("/api/pulse").status, 200);

    let answer = desk.get("/api/artifact?key=notes/other");
    assert_eq!(answer.status, 409);
    assert!(answer.text().contains("use one of the known words"), "{}", answer.text());
}

/// Scenario: review-app: A source of an artifact cannot be read
#[test]
fn a_source_that_cannot_be_read_is_named_with_the_fix() {
    for (bad, direct) in [("spend/search", true), ("spend/raw", false)] {
        let desk = broken(&[bad]);
        let seen = desk.see(REPORT);
        assert_eq!(seen["cannot_read"], json!([{"key": bad, "problem": PROBLEM}]));
        let problem = &seen["sources"]["spend/search"]["problem"];
        assert_eq!(*problem, if direct { json!(PROBLEM) } else { json!(null) });
        let answer = desk.decide(REPORT, 1, "approve", "");
        assert_eq!(answer.status, 409);
        assert!(answer.text().contains(bad) && answer.text().contains("known words"), "{}", answer.text());
        // The person can still say what they think of it.
        assert_eq!(desk.decide(REPORT, 1, "refuse", "Wrong.").status, 200);
    }
}

/// Scenario: review-app: The decision on an artifact cannot be read
#[test]
fn a_decision_that_cannot_be_read_is_not_taken_for_none() {
    let desk = broken(&["sys/reviews/reports/july/decision", "sys/reviews/reports/july/c1"]);
    let seen = desk.see(REPORT);
    assert_eq!(seen["cannot_read"].as_array().unwrap().len(), 2);
    let home = desk.get("/api/home").json();
    let report = home["artifacts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|artifact| artifact["key"] == REPORT)
        .unwrap()
        .clone();
    assert_eq!(report["unchecked"], true);
    let before = latest(&desk.store.inner, "sys/reviews/reports/july/decision").unwrap().version;
    for act in ["approve", "refuse"] {
        let answer = desk.decide(REPORT, 1, act, "Words.");
        assert_eq!(answer.status, 409, "{}", answer.text());
        assert!(answer.text().contains("known words"), "{}", answer.text());
    }
    assert_eq!(latest(&desk.store.inner, "sys/reviews/reports/july/decision").unwrap().version, before);
    let said = desk.post("/api/comment", json!({"key": REPORT, "version": 1, "words": "Wrong."}));
    assert_eq!(said.status, 200, "{}", said.text());
}

/// Scenario: review-app: A source was removed
#[test]
fn a_removed_fact_is_not_shown_as_present() {
    let desk = broken(&[]);
    let before = desk.see(REPORT)["mark"].clone();
    assert_eq!(
        (&desk.see(REPORT)["gone"], &desk.see(REPORT)["sources"]["spend/search"]["gone"]),
        (&json!(false), &json!(false))
    );
    desk.store.gone.lock().unwrap().push("spend/search");
    let seen = desk.see(REPORT);
    assert_ne!(seen["mark"], before, "the open page must hear of it");
    assert_eq!(
        (&seen["sources"]["spend/search"]["gone"], &seen["moved"]),
        (&json!(true), &json!(["spend/search"]))
    );
    assert_eq!(desk.decide(REPORT, 1, "approve", "").status, 409);

    desk.store.gone.lock().unwrap().push("reports/july");
    assert_eq!(desk.see(REPORT)["gone"], true);
    for act in ["approve", "refuse"] {
        let answer = desk.decide(REPORT, 1, act, "Words.");
        assert_eq!(answer.status, 409);
        assert!(answer.text().contains("no longer in the store"), "{}", answer.text());
    }
    let said = desk.post("/api/comment", json!({"key": REPORT, "version": 1, "words": "Wrong."}));
    assert_eq!(said.status, 409);
}

/// Scenario: review-app: A date is shown
#[test]
fn days_are_those_of_the_store() {
    let desk = desk();
    assert_eq!(desk.see(REPORT)["utc_offset"], 420);
    assert_eq!(desk.get("/api/home").json()["utc_offset"], 420);
}

fn person(name: &str) -> Author {
    Author { person: Some(name.into()), ..Author::default() }
}

/// Scenario: review-app: The person writes through the app
#[test]
fn what_the_person_does_carries_their_name() {
    let desk = desk();
    assert_eq!(desk.decide(REPORT, 1, "refuse", "Wrong.").status, 200);
    let comment = format!("sys/reviews/{REPORT}/c1");
    assert_eq!(desk.post("/api/settle", json!({"key": comment})).status, 200);
    assert_eq!(desk.post("/api/comment", json!({"key": REPORT, "version": 1, "words": "More."})).status, 200);
    for name in ["decision", "c1", "c2"] {
        let written = latest(&*desk.store, &format!("sys/reviews/{REPORT}/{name}")).unwrap();
        assert_eq!(written.by, person("Mai"), "{name}");
    }
}

/// Scenario: review-app: An agent gives the person's name as the writer of an approval
#[test]
fn a_name_never_counts_as_approval() {
    let desk = desk();
    let mut approval = comment(REPORT, "Mai", "");
    approval.value = Review::new(Act::Approve, "Mai").to_value();
    approval.status = Status::Supported;
    put_by(&*desk.store, "sys/reviews/reports/july/decision", approval, person("Mai"));
    put_by(&*desk.store, "sys/reviews/reports/july/c1", comment(REPORT, "Mai", "Fine."), person("Mai"));
    let seen = desk.see(REPORT);
    assert_eq!((&seen["standing"], &seen["ignored"]), (&json!("waiting"), &json!(1)));
    assert_eq!(seen["comments"][0]["yours"], false);
    assert_eq!(desk.get("/api/home").json()["artifacts"][0]["standing"], "waiting");
}

/// Scenario: review-app: A person looks at who wrote a version
#[test]
fn every_version_says_who_wrote_it() {
    let store = MemoryStore::new(clock());
    let agent = Author {
        agent: Some("report-writer".into()),
        model: Some("<script>alert(1)</script>".into()),
        session: Some("s1".into()),
        person: Some("Mai".into()),
    };
    put(&store, "spend/search", number(41_200, "ads-july.csv"));
    put_by(&store, "spend/search", number(39_800, "ads-july.csv"), person("Ann"));
    put_by(&store, REPORT, report("41,200", SENTENCE, 1), agent.clone());
    put_by(&store, REPORT, report("39,800", SENTENCE, 2), person("Ann"));
    put_by(&store, "sys/reviews/reports/july/c1", comment(REPORT, "Mai", "Fine."), agent);
    let desk = open(store);
    let seen = desk.see(REPORT);
    let all = json!([
        ["agent", "report-writer"],
        ["model", "<script>alert(1)</script>"],
        ["session", "s1"],
        ["person", "Mai"]
    ]);
    assert_eq!(
        (&seen["versions"][0]["wrote"], &seen["versions"][1]["wrote"]),
        (&json!([["person", "Ann"]]), &all)
    );
    assert_eq!(seen["sources"]["spend/search"]["wrote"], json!([["person", "Ann"]]));
    assert_eq!(seen["comments"][0]["wrote"], all);
    assert_eq!(
        desk.get(&format!("/api/artifact?key={REPORT}&version=1")).json()["sources"]["spend/search"]["wrote"],
        json!([])
    );
}

/// Scenario: review-app: The person's name cannot be a name
#[test]
fn a_name_that_no_store_takes_is_refused_at_the_start() {
    let folder = tempfile::tempdir().unwrap();
    for by in ["", " Mai", "Mai\nAnn", &"x".repeat(201)] {
        let options = factkeep_review::Options {
            port: 0,
            by: by.into(),
            store: "test".into(),
            utc_offset: 0,
            seal_key: folder.path().join("seal"),
            files: None,
            mandate: |_, _| Err(String::new()),
        };
        let problem = factkeep_review::start(Arc::new(MemoryStore::new(clock())), options).err();
        assert!(problem.is_some_and(|problem| problem.to_string().contains("one line")), "{by:?}");
    }
}

/// A folder can bring thousands of pages. They wait for no yes, until a person approved one and it changes.
#[test]
fn a_page_of_a_folder_waits_only_after_a_person_approved_it() {
    let desk = desk();
    let page = |text: &str| {
        let body = json!({"markdown": text});
        let file = json!({"folder": "sys/folders/shop", "path": "Notes/Peas.md", "sha256": "0".repeat(64)});
        let mut fact = markdown("Peas", text);
        fact.value = json!({"_artifact": {"title": "Peas", "body": body, "from_file": file}});
        fact
    };
    let line = || {
        let home = desk.get("/api/home").json();
        let all = home["artifacts"].as_array().unwrap().clone();
        all.into_iter().find(|one| one["key"] == "notes/peas").unwrap()
    };
    put(&*desk.store, "notes/peas", page("Sow in month 3."));
    assert_eq!((&line()["standing"], &line()["needs_no_yes"]), (&json!("waiting"), &json!(true)));
    let approve = json!({"key": "notes/peas", "version": 1, "act": "approve", "words": "", "sources": {}});
    let said = desk.post("/api/decide", approve);
    assert_eq!(said.status, 200, "{}", said.json());
    put(&*desk.store, "notes/peas", page("Sow in month 4."));
    assert_eq!((&line()["standing"], &line()["needs_no_yes"]), (&json!("waiting"), &json!(false)));
    let report = desk.get("/api/home").json()["artifacts"].as_array().unwrap().clone();
    assert!(report.iter().any(|one| one["key"] == REPORT && one["needs_no_yes"] == false));
}
