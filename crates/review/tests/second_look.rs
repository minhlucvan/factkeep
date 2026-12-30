//! What an independent review found: ways to have something approved that the person did not see.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod support;

use std::collections::BTreeMap;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

use factkeep_contract::{
    Act, At, Body, Bytes, Cite, Commit, Committed, Dependency, Fact, File, Key, Kind, Page, Period, Record,
    Review, Status, Store, StoreError, Table, Version,
};
use factkeep_store_memory::MemoryStore;
use serde_json::{Value, json};
use support::*;

const REPORT: &str = "reports/july";

/// A store whose versions someone can change in place, as `git commit --amend` does, and that can be made to wait.
struct Amended {
    inner: MemoryStore,
    changed: Mutex<BTreeMap<&'static str, Fact>>,
    held: Mutex<bool>,
    free: Condvar,
    reading: AtomicBool,
}

impl Amended {
    fn new() -> Self {
        Self {
            inner: MemoryStore::new(clock()),
            changed: Mutex::default(),
            held: Mutex::new(false),
            free: Condvar::new(),
            reading: AtomicBool::new(false),
        }
    }

    fn amend(&self, name: &'static str, fact: Fact) {
        self.changed.lock().unwrap().insert(name, fact);
    }

    fn hold(&self, held: bool) {
        *self.held.lock().unwrap() = held;
        self.free.notify_all();
    }

    fn alter(&self, record: &mut Record) {
        if let Some(fact) = self.changed.lock().unwrap().get(record.key.as_str()) {
            record.fact = fact.clone();
        }
    }

    fn wait(&self) {
        let held = self.held.lock().unwrap();
        self.reading.store(*held, Ordering::SeqCst);
        drop(self.free.wait_while(held, |held| *held).unwrap());
    }
}

impl Store for Amended {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        self.wait();
        let mut found = self.inner.get_many(keys, at).await?;
        found.iter_mut().flatten().for_each(|record| self.alter(record));
        Ok(found)
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        let mut found = self.inner.history(keys, at).await?;
        found.iter_mut().flatten().for_each(|record| self.alter(record));
        Ok(found)
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        self.inner.scan(scope, page, at).await
    }

    async fn apply(&self, commit: Commit) -> Result<Committed, StoreError> {
        self.inner.apply(commit).await
    }
}

fn amended() -> Desk<Amended> {
    let store = Amended::new();
    put(&store, "spend/search", number(41_200, "ads-july.csv"));
    put(&store, REPORT, report("41,200", SENTENCE, 1));
    open(store)
}

fn text(markdown: &str) -> Fact {
    artifact("T", Body::Markdown(markdown.into()), vec![], &[])
}

fn pulse(desk: &Desk<Amended>) -> Value {
    desk.get(&format!("/api/pulse?key={REPORT}")).json()["mark"].clone()
}

/// Scenario: review-app: A version changes in place while the person reads
#[test]
fn only_what_was_shown_can_be_decided() {
    for (name, fact) in
        [(REPORT, report("999,999", SENTENCE, 1)), ("spend/search", number(999_999, "ads-july.csv"))]
    {
        let desk = amended();
        let shown = desk.see(REPORT);
        assert_eq!(pulse(&desk), shown["mark"]);
        desk.store.amend(name, fact);
        assert_ne!(pulse(&desk), shown["mark"], "nobody is told that {name} changed");
        let mut asked = json!({"key": REPORT, "version": 1, "words": "Fine.", "shown": shown["shown"]});
        assert_eq!(desk.post("/api/comment", asked.clone()).status, 409, "{name}");
        for act in ["approve", "refuse"] {
            asked["act"] = json!(act);
            let answer = desk.post("/api/decide", asked.clone());
            assert_eq!(answer.status, 409, "{name}: {}", answer.text());
            assert!(answer.text().contains("changed while you were reading"), "{}", answer.text());
        }
        assert!(everything(&*desk.store).iter().all(|record| !Review::is_review_key(&record.key)));
        // After another look, it can be decided.
        assert_eq!(desk.decide(REPORT, 1, "approve", "").status, 200);
        assert_eq!(desk.see(REPORT)["standing"], "approved");
    }
    let desk = amended();
    let blind = json!({"key": REPORT, "version": 1, "act": "approve", "words": "", "shown": null});
    assert_eq!(desk.post("/api/decide", blind).status, 400);
}

/// Scenario: review-app: A source changes in place after the approval
#[test]
fn an_approval_covers_its_sources() {
    let desk = amended();
    desk.decide(REPORT, 1, "approve", "");
    assert_eq!(desk.see(REPORT)["standing"], "approved");
    desk.store.amend("spend/search", number(999_999, "ads-july.csv"));
    let seen = desk.see(REPORT);
    assert_eq!((&seen["standing"], &seen["ignored"]), (&json!("waiting"), &json!(1)));
    assert_eq!(desk.get("/api/home").json()["artifacts"][0]["standing"], "waiting");

    // A refusal asks for a better version, whatever its sources say.
    let desk = amended();
    desk.decide(REPORT, 1, "refuse", "Wrong.");
    desk.store.amend("spend/search", number(999_999, "ads-july.csv"));
    assert_eq!(desk.see(REPORT)["standing"], "refused");
}

/// A seal names the sources it was made for in plain text. Nobody may write another name there.
#[test]
fn the_name_of_the_sources_is_sealed_too() {
    const DECISION: &str = "sys/reviews/reports/july/decision";
    let seal_of = |fact: &Fact| fact.value["_review"]["seal"].as_str().unwrap().to_owned();
    let desk = amended();
    desk.store.amend("spend/search", number(999_999, "ads-july.csv"));
    desk.decide(REPORT, 1, "approve", "");
    let wanted = seal_of(&latest(&*desk.store, DECISION).unwrap().fact);

    let desk = amended();
    desk.decide(REPORT, 1, "approve", "");
    let mut fact = latest(&*desk.store, DECISION).unwrap().fact;
    let mine = seal_of(&fact);
    let (mac, sources) = (mine.split_once('.').unwrap().0, wanted.split_once('.').unwrap().1);
    fact.value["_review"]["seal"] = json!(format!("{mac}.{sources}"));
    desk.store.amend("spend/search", number(999_999, "ads-july.csv"));
    desk.store.amend(DECISION, fact);
    assert_eq!(desk.see(REPORT)["standing"], "waiting");
}

/// Whether the page would say that nothing changed.
fn silent(view: &Value) -> bool {
    let marked = view["blocks"].as_array().unwrap().iter().any(|block| !block["change"].is_null());
    !marked && view["also"].as_array().unwrap().is_empty() && view["not_compared"].is_null()
}

fn between(old: Fact, new: Fact) -> Value {
    let store = MemoryStore::new(clock());
    put(&store, "s/a", number(1, "x"));
    put(&store, "s/b", number(2, "x"));
    put(&store, "w", old);
    put(&store, "w", new);
    open(store).see("w")
}

fn rows(rows: Value) -> Fact {
    let rows = serde_json::from_value(rows).unwrap();
    artifact("T", Body::Table(Table { columns: vec!["N".into(), "V".into()], rows }), vec![], &[])
}

fn also<'a>(view: &'a Value, name: &str) -> &'a Value {
    let all = view["also"].as_array().unwrap();
    all.iter().find(|one| one["name"] == name).unwrap_or(&Value::Null)
}

/// The app can mark what changed in a file, and then nobody has to hear that it cannot. Without the app, or if more than
/// the bytes changed, the warning stands.
#[test]
fn a_file_says_whether_only_its_bytes_changed() {
    let file = |name: &str, media: &str, bytes: &str| {
        let bytes = Bytes::Base64(bytes.into());
        artifact("May", Body::File(File { name: name.into(), media: media.into(), bytes }), vec![], &[])
    };
    let plain = "application/octet-stream";
    let seen = between(file("may.xlsx", plain, "YQ=="), file("may.xlsx", plain, "Yg=="));
    assert!(seen["not_compared"].is_string(), "{seen}");
    assert_eq!(seen["file"]["only_bytes"], true, "{seen}");
    for (name, media) in [("june.xlsx", plain), ("may.xlsx", "application/zip")] {
        let seen = between(file("may.xlsx", plain, "YQ=="), file(name, media, "Yg=="));
        assert!(seen["not_compared"].is_string() && seen["file"]["only_bytes"].is_null(), "{seen}");
    }
    let seen = between(text("Words."), file("may.xlsx", plain, "Yg=="));
    assert!(seen["file"]["only_bytes"].is_null(), "{seen}");
}

/// Scenario: review-app: A change that the text does not show
#[test]
fn the_kind_of_a_value_is_a_change() {
    let data = |value: Value| artifact("T", Body::Json(value), vec![], &[]);
    let seen = between(
        data(json!({"pay": false, "n": 5, "z": null, "list": [1], "same": 1})),
        data(json!({"pay": "false", "n": "5", "z": "null", "list": {"0": 1}, "same": 2})),
    );
    let kinds = also(&seen, "kinds of value");
    let was = kinds["was"].as_str().unwrap();
    let now = kinds["now"].as_str().unwrap();
    assert!(was.contains("/pay is false") && was.contains("/list is a list"), "{was}");
    assert!(now.contains("/pay is \"false\"") && now.contains("/list is an object"), "{now}");
    assert!(!was.contains("same"), "{was}");
    for (old, new) in [
        (json!([["a", null]]), json!([["a", ""]])),
        (json!([["a", 5]]), json!([["a", "5"]])),
        (json!([[5, "a"]]), json!([["5", "a"]])),
    ] {
        assert!(!also(&between(rows(old), rows(new)), "kinds of value").is_null());
    }
}

/// Scenario: review-app: A change that the text does not show
#[test]
fn another_order_is_a_change() {
    let markdown =
        |one: &str, two: &str| text(&format!("| N | V |\n| - | - |\n| {one} | 1 |\n| {two} | 1 |\n"));
    for seen in [
        between(rows(json!([["a", 1], ["b", 2]])), rows(json!([["b", 2], ["a", 1]]))),
        between(markdown("a", "b"), markdown("b", "a")),
    ] {
        let block = &seen["blocks"][0];
        assert_eq!((&block["change"], &block["reordered"]), (&json!("changed"), &json!("rows")));
    }
    let columns = |names: &str| text(&format!("| {names} |\n| - | - | - |\n| a | 1 | 1 |\n"));
    let seen = between(columns("N | V | W"), columns("N | W | V"));
    assert_eq!(seen["blocks"][0]["reordered"], "columns");
    // A new row above the others is no other order.
    let seen = between(rows(json!([["a", 1], ["b", 2]])), rows(json!([["c", 3], ["a", 1], ["b", 2]])));
    assert!(seen["blocks"][0]["reordered"].is_null(), "{}", seen["blocks"][0]);
}

/// Scenario: review-app: A change that the text does not show
#[test]
fn another_chart_is_a_change() {
    let table = "| N | V |\n| - | - |\n| a | 1 |\n";
    let chart = |kind: &str| format!("\n```chart\ntype: {kind}\nlabel: N\nvalue: V\n```\n");
    let seen = between(text(&format!("{table}{}", chart("bar"))), text(&format!("{table}{}", chart("line"))));
    assert_eq!(
        (&seen["blocks"][1]["change"], &seen["blocks"][1]["drawn_before"]),
        (&json!("changed"), &json!("bars"))
    );
    // The chart is the same words, and shows the numbers of a table that is new above it.
    let other = "\n# B\n\n| N | V |\n| - | - |\n| a | 9 |\n";
    let seen =
        between(text(&format!("{table}{}", chart("bar"))), text(&format!("{table}{other}{}", chart("bar"))));
    let chart = seen["blocks"].as_array().unwrap().last().unwrap();
    assert_eq!((&chart["shape"], &chart["other_table"]), (&json!("chart"), &json!(true)), "{chart}");
}

/// Scenario: review-app: A change that the text does not show
#[test]
fn citations_that_trade_places_are_a_change() {
    let cited = |markdown: &str, places: [(factkeep_contract::Place, &str); 2]| {
        let cites = places.map(|(at, name)| Cite { at, key: key(name) }).to_vec();
        artifact("T", Body::Markdown(markdown.into()), cites, &[("s/a", 1), ("s/b", 1)])
    };
    let table = "| N | V |\n| - | - |\n| a | 1 |\n| b | 2 |\n";
    let cells = |one: &str, two: &str| cited(table, [(cell(one, "V"), "s/a"), (cell(two, "V"), "s/b")]);
    let words = |markdown: &str, one: &str, two: &str| {
        cited(markdown, [(passage_in(markdown, one), "s/a"), (passage_in(markdown, two), "s/b")])
    };
    let (before, after) = ("Ann got 100 and Bob got 200.", "Ann got 100 and Bob got 200 now.");
    for seen in [
        between(cells("a", "b"), cells("b", "a")),
        between(words(before, "100", "200"), words(before, "200", "100")),
        // Also when something else changed, which would draw all the attention.
        between(words(before, "100", "200"), words(after, "200", "100")),
    ] {
        assert!(!also(&seen, "cited places").is_null(), "{}", seen["also"]);
    }
    // A corrected number takes its citation with it. That is no news.
    let seen = between(words(before, "100", "200"), words("Ann got 100 and Bob got 250.", "100", "250"));
    assert!(also(&seen, "cited places").is_null(), "{}", seen["also"]);
}

/// A citation of these words, with the text on both sides, as an agent writes it.
fn passage_in(text: &str, quote: &str) -> factkeep_contract::Place {
    let (before, after) = text.split_once(quote).unwrap();
    factkeep_contract::Place::Passage { quote: quote.into(), before: before.into(), after: after.into() }
}

/// Scenario: review-app: A change that the text does not show
#[test]
fn nothing_changed_is_only_said_when_that_is_true() {
    let html = |page: &str| artifact("T", Body::Html(page.into()), vec![], &[]);
    for (old, new) in [
        (html("<p>a</p>\n<p>b</p>"), html("<p>a</p>\r\n<p>b</p>")),
        (text("One.\n\nTwo."), text("One.\n\n\n\nTwo.")),
        (text("a\n\n[x]: http://a.example 'One'\n"), text("a\n\n[x]: http://a.example 'Two'\n")),
    ] {
        let seen = between(old, new);
        assert!(!silent(&seen) || !seen["source"]["lines"].as_array().is_none_or(Vec::is_empty), "{seen}");
    }
    // Someone took a change back: the third version is the first one again.
    let store = MemoryStore::new(clock());
    for words in ["One.", "Two.", "One."] {
        put(&store, "w", text(words));
    }
    let same = open(store).get("/api/artifact?key=w&version=3&since=1").json();
    assert!(same["since"] == 1 && silent(&same), "{same}");
}

/// Scenario: review-app: A person sees all that an approval covers
#[test]
fn every_term_of_a_fact_is_sent() {
    let store = MemoryStore::new(clock());
    for (name, mut fact) in [("artifact", text("The price is 5.")), ("plain", number(5, "x"))] {
        fact.kind = Kind::Observed;
        fact.status = Status::Supported;
        fact.valid = Some(Period {
            from: Some("1999-01-01T00:00:00Z".parse().unwrap()),
            until: Some("1999-02-01T00:00:00Z".parse().unwrap()),
        });
        fact.public_at = Some("2020-01-01T00:00:00Z".parse().unwrap());
        fact.due = Some("2099-01-01T00:00:00Z".parse().unwrap());
        put(&store, name, fact);
    }
    put(&store, "on", artifact("T", Body::Markdown("a".into()), vec![], &[("plain", 1)]));
    let desk = open(store);
    let expected = json!({
        "kind": "observed",
        "status": "supported",
        "valid": {"from": "1999-01-01T00:00:00Z", "until": "1999-02-01T00:00:00Z"},
        "public_at": "2020-01-01T00:00:00Z",
        "due": "2099-01-01T00:00:00Z",
    });
    assert_eq!(desk.see("artifact")["terms"], expected);
    assert_eq!(desk.see("plain")["terms"], expected);
    assert_eq!(desk.see("on")["sources"]["plain"]["terms"], expected);
}

/// Scenario: review-app: An agent approves a proposed fact by itself
#[test]
fn an_unsealed_approval_takes_nothing_off_the_list() {
    let store = MemoryStore::new(clock());
    let mut limit = number(5, "x");
    limit.status = Status::Proposed;
    put(&store, "limit", limit);
    let desk = open(store);
    let listed = || desk.get("/api/home").json()["facts_total"].clone();
    let forged = || {
        let review = Review::new(Act::Approve, "Mai");
        let mut fact = Fact::new(review.to_value(), Kind::Asserted, Status::Supported);
        fact.rests_on = vec![Dependency::new(key("limit"), Version(1))];
        put(&*desk.store, "sys/reviews/limit/decision", fact);
    };
    assert_eq!(listed(), 1);
    forged();
    assert_eq!(listed(), 1);
    assert_eq!(desk.decide("limit", 1, "approve", "").status, 200);
    assert_eq!(listed(), 0);
    // Nor does it take back what the person decided.
    forged();
    assert_eq!(listed(), 0);
}

/// Scenario: review-app: A comment is about a version that does not exist
#[test]
fn every_comment_can_be_settled() {
    let desk = desk();
    let review = Review::new(Act::Comment, "Mai");
    let mut fact = Fact::new(review.to_value(), Kind::Asserted, Status::Proposed);
    fact.text = "stuck".into();
    fact.rests_on = vec![Dependency::new(key(REPORT), Version(99))];
    put(&*desk.store, "sys/reviews/reports/july/c1", fact);
    assert_eq!(desk.see(REPORT)["comments"][0]["open"], true);
    let answer = desk.post("/api/settle", json!({"key": "sys/reviews/reports/july/c1"}));
    assert_eq!(answer.status, 200, "{}", answer.text());
    assert_eq!(desk.see(REPORT)["comments"][0]["open"], false);
}

/// Scenario: review-app: An artifact rests on very many facts
#[test]
fn the_number_of_sources_is_true() {
    let store = MemoryStore::new(clock());
    let names: Vec<String> = (0..1_100).map(|n| format!("s/f{n:04}")).collect();
    for name in &names {
        put(&store, name, number(1, "x"));
    }
    let sources: Vec<(&str, u64)> = names.iter().map(|name| (name.as_str(), 1)).collect();
    put(&store, "w", artifact("T", Body::Markdown("x".into()), vec![], &sources));
    let seen = open(store).see("w");
    assert_eq!((seen["sources"].as_object().unwrap().len(), &seen["sources_total"]), (1_000, &json!(1_100)));
}

/// Scenario: review-app: A program sends broken requests
#[test]
fn a_flood_does_not_cut_off_an_answer() {
    let desk = amended();
    desk.store.hold(true);
    let (host, secret) = (format!("127.0.0.1:{}", desk.port), desk.secret.clone());
    let person = std::thread::spawn(move || {
        let mut stream = TcpStream::connect(&host).unwrap();
        let ask = format!("GET /api/home HTTP/1.1\r\nHost: {host}\r\nAuthorization: Bearer {secret}\r\n\r\n");
        stream.write_all(ask.as_bytes()).unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).map(|_| answer).unwrap_or_default()
    });
    while !desk.store.reading.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(5));
    }
    let silent: Vec<_> = (0..200).filter_map(|_| TcpStream::connect(("127.0.0.1", desk.port)).ok()).collect();
    // The last of them is in once this program without the secret has its answer.
    assert_eq!(desk.raw("GET /api/home", &[("Host", "x")], "").status, 403);
    desk.store.hold(false);
    let answer = person.join().unwrap();
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer:?}");
    drop(silent);
}

/// Scenario: review-app: A small artifact would grow too large
#[test]
fn a_document_made_to_be_slow_is_read_in_time() {
    let many = |text: &str, times: usize| text.repeat(times);
    let each = |times: usize, one: &dyn Fn(usize) -> String| (0..times).map(one).collect::<String>();
    let cases = [
        ("open", many("[", 200_000)),
        ("links", many("[a](", 50_000)),
        ("quotes", many("> ", 100_000)),
        ("comments", many("<!--", 50_000)),
        ("images", many("![a", 30_000) + &many("](b 'c')", 30_000)),
        ("labels", each(20_000, &|n| format!("[a{n}]: x\n")) + &many("[a1][a2]", 20_000)),
        (
            "defined",
            each(20_000, &|n| format!("[a{n}] "))
                + "\n\n"
                + &each(20_000, &|n| format!("[a{n}]: https://a.example/{n} 'b'\n")),
        ),
        ("signs", each(60_000, &|n| format!("[a](b '&x{n};') "))),
        ("cells", format!("|{}\n|{}\n{}", many("a|", 1_000), many("-|", 1_000), many("|b\n", 1_000))),
    ];
    let store = MemoryStore::new(clock());
    cases.iter().for_each(|(name, markdown)| {
        put(&store, name, text("Before."));
        put(&store, name, text(markdown));
    });
    let desk = open(store);
    for (name, _) in &cases {
        let started = Instant::now();
        let answer = desk.get(&format!("/api/artifact?key={name}"));
        assert_eq!(answer.status, 200, "{name}");
        assert!(started.elapsed() < Duration::from_secs(5), "{name}: {:?}", started.elapsed());
        println!("{name}: {:?}, {} bytes", started.elapsed(), answer.body.len());
    }
}
