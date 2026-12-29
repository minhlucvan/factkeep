//! What a line of Today and of the journal says about a page that changed.

use std::time::Instant;

use factkeep_app::{Address, AnyStore, system_clock};
use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Folder, Server, commit};
use crate::reads::{look, moved, page};

const TEA: &str = "teas/green";

fn front(fields: &str, text: &str) -> Value {
    page("Green tea", &format!("---\n{fields}\n---\n\n{text}\n"))
}

fn price(price: &str) -> Value {
    front(&format!("price: {price}"), "Dry it")
}

/// Writes the next version of a page.
#[track_caller]
fn write(server: &Server, key: &str, name: &str, value: &Value, saw: u64) {
    let mut change = commit(name, value, "proposed");
    if saw > 0 {
        change["expected"][0]["version"] = json!(saw);
    }
    server.post(key, "/v1/store/commit", &change).is(200);
}

/// What the news of this person say of a page.
#[track_caller]
fn news(server: &Server, key: &str, name: &str) -> Value {
    let day = look(server, key, "today").is(200).json();
    let lines = day["news"]["list"].as_array().unwrap();
    let line = lines.iter().find(|one| one["page"]["key"] == name);
    line.unwrap_or_else(|| panic!("no news of {name}: {day}"))["changed"].clone()
}

/// What each line of the journal says, the newest first.
#[track_caller]
fn journal(server: &Server, key: &str) -> Vec<Value> {
    let told = look(server, key, "journal").is(200).json();
    told["entries"].as_array().unwrap().iter().map(|one| one["changed"].clone()).collect()
}

fn one(name: &str, was: &str, now: &str) -> Value {
    json!({"values": [{"name": name, "called": name, "was": was, "now": now}], "more": 0, "text": false})
}

struct World {
    folder: Folder,
    writer: String,
    ana: String,
    bo: String,
    server: Server,
}

impl World {
    fn new() -> Self {
        let folder = Folder::new();
        let writer = folder.key("acme", "agents/writer", "work").1;
        let ana = folder.key("acme", "people/ana", "approve").1;
        let bo = folder.key("acme", "people/bo", "work").1;
        let server = folder.serve();
        Self { folder, writer, ana, bo, server }
    }

    /// This person has seen all that there is, or this page.
    #[track_caller]
    fn sees(&self, key: &str, page: Option<&str>) {
        let upto = look(&self.server, key, "today").is(200).json()["upto"].clone();
        act(&self.server, key, "page.seen", &json!({"upto": upto, "page": page})).is(200);
    }
}

/// Scenario: one-interface: A price changed twice since someone looked
#[test]
fn today_compares_with_what_this_person_saw() {
    let all = World::new();
    let write = |by: &str, value: &Value, saw| write(&all.server, by, TEA, value, saw);
    write(&all.writer, &price("1.20"), 0);
    all.sees(&all.ana, None);
    all.sees(&all.bo, None);
    write(&all.writer, &price("1.30"), 1);
    all.sees(&all.bo, Some(TEA));
    write(&all.writer, &price("1.50"), 2);
    assert_eq!(news(&all.server, &all.ana, TEA), one("price", "1.20", "1.50"));
    assert_eq!(news(&all.server, &all.bo, TEA), one("price", "1.30", "1.50"));
    // Who never looked has nothing to compare with.
    let new = all.folder.key("acme", "people/new", "read").1;
    assert!(news(&all.server, &new, TEA).is_null());

    // What someone wrote or approved, they have seen.
    write(&all.bo, &price("1.60"), 3);
    write(&all.writer, &price("1.70"), 4);
    assert_eq!(news(&all.server, &all.bo, TEA), one("price", "1.60", "1.70"));
    act(&all.server, &all.ana, "page.decide", &json!({"key": TEA, "saw": 5, "act": "approve"})).is(200);
    // To take the marks from the values of a page is to have seen them.
    write(&all.writer, &price("1.80"), 5);
    let upto = look(&all.server, &all.bo, "today").is(200).json()["upto"].clone();
    all.server.post(&all.bo, "/api/page/seen", &json!({"key": TEA, "upto": upto})).is(200);
    write(&all.writer, &price("1.90"), 6);
    assert_eq!(news(&all.server, &all.bo, TEA), one("price", "1.80", "1.90"));
    let new = json!({"key": "teas/new", "text": "x"});
    act(&all.server, &all.writer, "page.save", &new).is(200);
    assert!(
        news(&all.server, &all.ana, "teas/new").is_null(),
        "a page that is new has no values from before"
    );
}

/// Scenario: one-interface: The journal tells of each act
/// Scenario: one-interface: A line that is no change
#[test]
fn the_journal_compares_with_the_version_before() {
    let all = World::new();
    let write = |value: &Value, saw| write(&all.server, &all.writer, TEA, value, saw);
    write(&price("1.20"), 0);
    write(&price("1.30"), 1);
    write(&price("1.50"), 2);
    let wanted = [one("price", "1.30", "1.50"), one("price", "1.20", "1.30"), Value::Null];
    assert_eq!(journal(&all.server, &all.ana), wanted);

    for (what, words) in [("comment", "Why?"), ("approve", ""), ("refuse", "Too much")] {
        let said = json!({"key": TEA, "saw": 3, "act": what, "text": words});
        all.server.post(&all.ana, "/v1/team/review", &said).is(200);
    }
    let mut thrown = price("9.99");
    thrown["_artifact"]["trashed"] = json!(true);
    write(&thrown, 3);
    let told = journal(&all.server, &all.ana);
    assert_eq!((told.len(), &told[4..]), (7, &wanted[..]));
    assert!(told[..4].iter().all(Value::is_null), "{told:?}");
}

/// Scenario: one-interface: Many values changed, or only the text
#[test]
fn a_line_names_three_values_and_says_whether_the_text_changed() {
    let all = World::new();
    let write = |value: &Value, saw| write(&all.server, &all.writer, TEA, value, saw);
    let five = |of: u8| format!("a: {of}\nb: {of}\nc: {of}\nd: {of}\ne: {of}");
    write(&front(&five(1), "Dry it"), 0);
    all.sees(&all.ana, None);
    let check = |what: &str, wanted: &Value| {
        assert_eq!(&news(&all.server, &all.ana, TEA), wanted, "{what} in Today");
        assert_eq!(&journal(&all.server, &all.ana)[0], wanted, "{what} in the journal");
        all.sees(&all.ana, None);
    };
    write(&front(&five(2), "Dry it"), 1);
    let value = |name: &str| json!({"name": name, "called": name, "was": "1", "now": "2"});
    check("five values", &json!({"values": [value("a"), value("b"), value("c")], "more": 2, "text": false}));

    write(&front(&five(2), "Dry it well"), 2);
    let text = json!({"values": [], "more": 0, "text": true});
    check("the text", &text);

    let mut named = front(&five(2), "Dry it well");
    named["_artifact"]["title"] = json!("Sencha");
    write(&named, 3);
    check("the title", &text);

    let left = front(&five(2).replace("a: 2\n", "tags: [x, y]\n"), "Dry it again");
    write(&left, 4);
    let values = json!([
        {"name": "a", "called": "a", "was": "2", "now": null},
        {"name": "tags", "called": "tags", "was": null, "now": ["x", "y"]}
    ]);
    check(
        "a value that went, one that came, the title and the text",
        &json!({"values": values, "more": 0, "text": true}),
    );

    let table = |cell: &str| json!({"_artifact": {"title": "Prices", "body": {"table": {"columns": ["a"], "rows": [[cell]]}}}});
    write(&table("1"), 5);
    all.sees(&all.ana, None);
    write(&table("2"), 6);
    check("what is no text", &text);
}

/// Scenario: one-interface: A task wrote a page several times
#[test]
fn a_task_is_compared_with_what_was_there_before_it() {
    let all = World::new();
    write(&all.server, &all.writer, TEA, &price("1.20"), 0);
    let task = json!({"tasks": [{"name": "t", "title": "Read the list", "goal": "G"}]});
    act(&all.server, &all.ana, "task.assign", &task).is(200);
    let held = act(&all.server, &all.writer, "task.claim", &json!({})).is(200).json()["held"].clone();
    let push = |held: &Value, cost: &str, saw: u64, done: bool| {
        let page = json!({"key": TEA, "artifact": price(cost), "saw": saw});
        let ask = json!({"held": held, "artifacts": [page], "note": "Read it", "done": done});
        act(&all.server, &all.writer, "task.hand_in", &ask).is(200).json()["held"].clone()
    };
    let held = push(&held, "1.30", 1, false);
    push(&held, "1.50", 2, true);
    let told = look(&all.server, &all.ana, "journal").is(200).json();
    let line = told["entries"].as_array().unwrap().iter().find(|one| one["title"] == "Read the list");
    let line = line.unwrap_or_else(|| panic!("{told}"));
    assert_eq!(line["changed"], one("price", "1.20", "1.50"), "{told}");
}

/// A page keeps its versions when it moves, and nobody reads them of another page that stands there now.
#[test]
fn a_page_that_moved_is_compared_with_itself() {
    let mut all = World::new();
    write(&all.server, &all.writer, TEA, &price("1.20"), 0);
    all.sees(&all.ana, None);
    all.server.stop();
    assert_eq!(all.server.ended(), Some(0));
    moved(&all.folder, TEA, "teas/sencha", &price("1.50"), 1);
    all.server = all.folder.serve();
    let mut other = commit(TEA, &price("7.00"), "proposed");
    other["writes"][0]["anew"] = json!(true);
    all.server.post(&all.writer, "/v1/store/commit", &other).is(200);
    assert_eq!(news(&all.server, &all.ana, "teas/sencha"), one("price", "1.20", "1.50"));
    assert!(news(&all.server, &all.ana, TEA).is_null());
    let wanted = [Value::Null, one("price", "1.20", "1.50"), Value::Null];
    assert_eq!(journal(&all.server, &all.ana), wanted);
}

/// Scenario: one-interface: An older version cannot be read
#[test]
fn a_damaged_version_takes_only_its_own_values_away() {
    let mut all = World::new();
    write(&all.server, &all.writer, TEA, &page("DAMAGED", "---\nprice: 1.20\n---\n"), 0);
    write(&all.server, &all.writer, "teas/black", &price("2.20"), 0);
    all.sees(&all.ana, None);
    write(&all.server, &all.writer, TEA, &price("1.50"), 1);
    write(&all.server, &all.writer, "teas/black", &price("2.50"), 1);
    all.server.stop();
    assert_eq!(all.server.ended(), Some(0));
    let file = all.folder.path.join("workspaces/acme/facts.db");
    // To open and close it puts everything into one file, whose bytes can go wrong.
    drop(AnyStore::open(&Address::Sqlite(file.clone()), system_clock().unwrap()).unwrap());
    let mut bytes = std::fs::read(&file).unwrap();
    let wanted = b"\"DAMAGED\"";
    let found: Vec<_> = (0..bytes.len()).filter(|at| bytes[*at..].starts_with(wanted)).collect();
    assert!(!found.is_empty(), "the page is not in the file");
    for at in found {
        bytes[at] = b'x';
    }
    std::fs::write(&file, bytes).unwrap();
    all.server = all.folder.serve();
    assert!(news(&all.server, &all.ana, TEA).is_null());
    assert_eq!(news(&all.server, &all.ana, "teas/black"), one("price", "2.20", "2.50"));
    assert!(journal(&all.server, &all.ana).contains(&one("price", "2.20", "2.50")));
}

/// How long Today and the journal take in a space of 1,000 pages that all changed. Its numbers stand in the
/// verification of `describe-one-interface`.
#[test]
#[ignore = "it only measures, and takes a while"]
fn what_changed_among_1000_pages() {
    let all = World::new();
    let words = "Dry it in the shade and turn it twice a day. ".repeat(45);
    let store = |change: &Value| all.server.post(&all.writer, "/v1/store/commit", change).is(200);
    let version = |name: usize, of: u64| {
        let fields = format!("price: {of}\nleft: {of}\nstate: open");
        let mut change = commit(&format!("teas/{name}"), &front(&fields, &words), "proposed");
        if of > 1 {
            change["expected"][0]["version"] = json!(of - 1);
        }
        change
    };
    let measure = |what: &str| {
        for ask in ["today", "today?limit=200", "journal", "journal?limit=200"] {
            let once = || {
                let start = Instant::now();
                look(&all.server, &all.ana, ask).is(200);
                start.elapsed().as_secs_f64() * 1_000.0
            };
            once();
            let mut took: Vec<f64> = (0..41).map(|_| once()).collect();
            took.sort_by(f64::total_cmp);
            println!("{what}, {ask}: half within {:.1} ms, the slowest {:.1} ms", took[20], took[40]);
        }
    };
    for of in 1..10 {
        for part in (0..1_000).collect::<Vec<_>>().chunks(250) {
            let each: Vec<Value> = part.iter().map(|name| version(*name, of)).collect();
            let list = |name: &str| each.iter().map(|one| one[name][0].clone()).collect::<Vec<_>>();
            let mut many = each[0].clone();
            (many["writes"], many["expected"]) = (json!(list("writes")), json!(list("expected")));
            store(&many);
        }
    }
    all.sees(&all.ana, None);
    // A page has a line of its own in the journal only if it has a commit of its own.
    for name in 0..1_000 {
        store(&version(name, 10));
    }
    measure("10 versions each");
    for of in 11..1_001 {
        store(&version(0, of));
    }
    measure("one page with 1,000");
}
