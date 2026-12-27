//! What a person decided about a page that moved, and about the one that came after it.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod support;

use std::sync::Arc;

use factkeep_contract::{
    At, Author, Body, Cite, CommitId, Committed, Dependency, Expected, Fact, Key, Page, Ran, Recipe, Record,
    Review, Script, Store, StoreError, Unreadable, Version, Write,
};
use factkeep_review::{Asked, Files, Room};
use factkeep_store_memory::MemoryStore;
use serde_json::{Value, json};
use support::*;

const REPORT: &str = "reports/july";

/// Moves a fact as it is, and gives everything that people said about it, which goes along with a page.
fn go<S: Store>(store: &S, from: &str, to: &str) {
    let said = |record: &Record| record.key.as_str().starts_with(&format!("sys/reviews/{from}/"));
    let all: Vec<Record> =
        everything(store).into_iter().filter(|one| one.key == key(from) || said(one)).collect();
    let mut expected = Vec::new();
    let mut writes = Vec::new();
    for one in all {
        let new = key(&one.key.as_str().replacen(from, to, 1));
        expected.push(Expected { key: one.key.clone(), version: Some(one.version) });
        expected.push(Expected { key: new.clone(), version: None });
        writes.push(Write::new(new, one.fact).moved_from(one.key));
    }
    block(store.commit(writes, expected, Author::default())).unwrap();
}

/// A new page where another one stood.
fn put_anew(store: &impl Store, name: &str, fact: Fact) -> Version {
    let expected = vec![Expected { key: key(name), version: None }];
    block(store.commit(vec![Write::new(key(name), fact).anew()], expected, Author::default()))
        .unwrap()
        .versions[0]
}

fn line(home: &Value, name: &str) -> Value {
    home["artifacts"].as_array().unwrap().iter().find(|one| one["key"] == name).unwrap().clone()
}

fn words(seen: &Value) -> Vec<(&str, bool, bool)> {
    let one = |one: &'_ Value| (one["open"].as_bool().unwrap(), one["yours"].as_bool().unwrap());
    let all = seen["comments"].as_array().unwrap().iter();
    all.map(|comment| (comment["words"].as_str().unwrap(), one(comment).0, one(comment).1)).collect()
}

/// Scenario: artifact-reviews: An approved page moves
#[test]
fn a_yes_and_its_seal_go_with_the_page() {
    let desk = desk();
    assert_eq!(desk.decide(REPORT, 1, "approve", "Good.").status, 200);
    let before = desk.see(REPORT);
    go(&*desk.store, REPORT, "archive/july");
    go(&*desk.store, "archive/july", "old/july");
    // Its source goes away too, which changes nothing that anybody read.
    go(&*desk.store, "spend/search", "costs/search");
    for name in ["old/july", REPORT, "archive/july"] {
        let seen = desk.see(name);
        assert_eq!((&seen["key"], &seen["standing"]), (&json!("old/july"), &json!("approved")), "{name}");
        assert_eq!(seen["decision"], before["decision"], "by the same person at the same time");
        assert_eq!((&seen["ignored"], &seen["moved"]), (&json!(0), &json!([])));
        assert_eq!((&seen["gone"], &seen["cannot_read"]), (&json!(false), &json!([])));
        assert_eq!(seen["versions"][0]["act"], "approve");
        assert_eq!(words(&seen), [("Good.", true, true)]);
        let source = &seen["sources"]["spend/search"];
        assert_eq!(
            (&source["gone"], &source["moved"], &source["missing"]),
            (&json!(false), &json!(false), &json!(false))
        );
        assert_eq!((&source["value"], &source["stands"]), (&json!("41200"), &json!("costs/search")));
    }
    let home = desk.get("/api/home").json();
    let line = line(&home, "old/july");
    assert_eq!(
        (&line["standing"], &line["open"], &line["ignored"]),
        (&json!("approved"), &json!(1), &json!(0))
    );
    assert_eq!(home["artifacts"].as_array().unwrap().len(), 1);

    // It goes on where it stands now, and so does what was asked.
    put(&*desk.store, "old/july", report("41,300", SENTENCE, 1));
    let seen = desk.see("old/july");
    assert_eq!(
        (&seen["standing"], &seen["before"], &seen["since"]),
        (&json!("waiting"), &json!(1), &json!(1))
    );
    assert_eq!(desk.decide("old/july", 2, "approve", "").status, 200);
    let comment = seen["comments"][0]["key"].as_str().unwrap();
    assert_eq!(comment, "sys/reviews/old/july/c1");
    let refused = desk.post("/api/settle", json!({"key": "sys/reviews/reports/july/c1"}));
    assert_eq!(refused.status, 409, "{}", refused.text());
    assert!(refused.text().contains("`sys/reviews/old/july/c1`"), "{}", refused.text());
    assert_eq!(desk.post("/api/settle", json!({"key": comment})).status, 200);
    let seen = desk.see("old/july");
    assert_eq!(words(&seen), [("Good.", false, true)]);
    let acts: Vec<_> = seen["versions"].as_array().unwrap().iter().map(|one| one["act"].clone()).collect();
    assert_eq!(acts, ["approve", "approve"]);
}

/// The first yes comes after the move, and the text was written before it.
#[test]
fn a_page_that_moved_gets_its_first_yes() {
    let desk = desk();
    go(&*desk.store, REPORT, "old/july");
    // Whoever has the page open from before must look where it stands now: another place can give it another weight.
    let shown = desk.see(REPORT)["shown"].clone();
    for (path, body) in [
        ("/api/decide", json!({"key": REPORT, "version": 1, "act": "approve", "shown": shown})),
        ("/api/comment", json!({"key": REPORT, "version": 1, "words": "Hm", "shown": shown})),
    ] {
        let refused = desk.post(path, body);
        assert_eq!(refused.status, 409, "{}", refused.text());
        assert!(refused.text().contains("`old/july`"), "{}", refused.text());
    }
    assert_eq!(
        desk.post("/api/comment", json!({"key": "old/july", "version": 1, "words": "Hm"})).status,
        200
    );
    assert_eq!(desk.decide("old/july", 1, "refuse", "").status, 200);
    assert_eq!(desk.decide("old/july", 1, "approve", "").status, 200);
    let seen = desk.see("old/july");
    assert_eq!((&seen["standing"], &seen["ignored"]), (&json!("approved"), &json!(0)));
    assert_eq!(words(&seen), [("Hm", true, true)]);
    assert!(latest(&*desk.store, "sys/reviews/reports/july/decision").is_none());
}

/// Scenario: artifact-reviews: A new page has the address
#[test]
fn a_new_page_has_a_yes_of_its_own() {
    let desk = desk();
    assert_eq!(desk.decide(REPORT, 1, "approve", "Good.").status, 200);
    go(&*desk.store, REPORT, "archive/july");
    // Even with the same words.
    assert_eq!(put_anew(&*desk.store, REPORT, report("41,200", SENTENCE, 1)), Version(2));
    let seen = desk.see(REPORT);
    assert_eq!((&seen["standing"], &seen["before"]), (&json!("waiting"), &json!(null)));
    assert_eq!((&seen["decision"], &seen["ignored"]), (&json!(null), &json!(0)));
    assert_eq!((words(&seen), seen["versions"].as_array().unwrap().len()), (vec![], 1));
    assert_eq!(line(&desk.get("/api/home").json(), REPORT)["open"], 0);

    // The words of a comment on the other page, put beside this one.
    let mut other = latest(&*desk.store, "sys/reviews/archive/july/c1").unwrap().fact;
    other.text = "About the other page.".into();
    put(&*desk.store, "sys/reviews/reports/july/c7", other);
    assert_eq!(words(&desk.see(REPORT)), []);
    assert_eq!(line(&desk.get("/api/home").json(), REPORT)["open"], 0);

    assert_eq!(desk.decide(REPORT, 2, "refuse", "Too short.").status, 200);
    let seen = desk.see(REPORT);
    assert_eq!((&seen["standing"], &seen["ignored"]), (&json!("refused"), &json!(0)));
    assert_eq!(desk.decide(REPORT, 2, "approve", "Now it is good.").status, 200);
    let (new, old) = (desk.see(REPORT), desk.see("archive/july"));
    assert_eq!((&new["standing"], &old["standing"]), (&json!("approved"), &json!("approved")));
    assert_eq!((&new["ignored"], &old["ignored"]), (&json!(0), &json!(0)));
    assert_eq!(
        (new["decision"]["version"].clone(), old["decision"]["version"].clone()),
        (json!(2), json!(1))
    );
    assert_eq!(words(&old), [("Good.", true, true)]);
    assert_eq!(words(&new), [("Too short.", true, true), ("Now it is good.", true, true)]);
    let home = desk.get("/api/home").json();
    let open = ["archive/july", REPORT].map(|name| line(&home, name)["open"].clone());
    assert_eq!(open, [json!(1), json!(2)]);
}

/// A page that rests on an address which has another fact now still rests on what it used, and its yes covers that.
#[test]
fn a_yes_covers_what_the_page_used_and_not_what_came_there() {
    let desk = desk();
    assert_eq!(desk.decide(REPORT, 1, "approve", "").status, 200);
    let before = desk.see(REPORT);
    go(&*desk.store, "spend/search", "costs/search");
    put_anew(&*desk.store, "spend/search", number(7, "other.csv"));
    let seen = desk.see(REPORT);
    assert_eq!((&seen["standing"], &seen["moved"]), (&json!("approved"), &json!([])));
    assert_eq!(seen["shown"], before["shown"]);
    let source = &seen["sources"]["spend/search"];
    assert_eq!((&source["value"], &source["latest_value"]), (&json!("41200"), &json!("41200")));
    assert_eq!(
        (&source["stands"], &source["id"]),
        (&json!("costs/search"), &before["sources"]["spend/search"]["id"])
    );

    // It still hears of a change of what it used, at the new place, and only of that.
    put(&*desk.store, "spend/search", number(8, "other.csv"));
    assert_eq!(desk.see(REPORT)["moved"], json!([]));
    put(&*desk.store, "costs/search", number(9, "ads-july.csv"));
    assert_ne!(desk.see(REPORT)["moved"], json!([]));
}

/// What the page used stands somewhere else, and what that one rests on changed since.
#[test]
fn a_source_that_moved_is_told_when_its_own_source_changes() {
    let desk = desk();
    let store = &*desk.store;
    put(store, "raw/clicks", number(1, "clicks.csv"));
    let mut mid = number(2, "clicks.csv");
    mid.rests_on = vec![Dependency { key: key("raw/clicks"), version: Version(1) }];
    put(store, "spend/clicks", mid);
    let mut page = report("41,200", SENTENCE, 1);
    page.rests_on.push(Dependency { key: key("spend/clicks"), version: Version(1) });
    put(store, "reports/clicks", page);
    go(store, "spend/clicks", "costs/clicks");
    let moved = || desk.see("reports/clicks")["sources"]["spend/clicks"]["moved"].clone();
    assert_eq!(moved(), json!(false));
    put(store, "raw/clicks", number(3, "clicks.csv"));
    assert_eq!(moved(), json!(true));
}

/// An open comment says why a version was refused, and says nothing about the next one.
#[test]
fn a_comment_on_an_older_version_is_no_reason_to_refuse_the_newest() {
    let desk = desk();
    go(&*desk.store, REPORT, "old/july");
    let comment = json!({"key": "old/july", "version": 1, "words": "Too short."});
    assert_eq!(desk.post("/api/comment", comment).status, 200);
    put(&*desk.store, "old/july", report("41,300", SENTENCE, 1));
    assert_eq!(desk.decide("old/july", 2, "refuse", "").status, 400);
    assert_eq!(desk.decide("old/july", 2, "refuse", "Still too short.").status, 200);
}

/// Scenario: artifact-reviews: An agent copies a decision
#[test]
fn a_copied_or_moved_decision_approves_nothing_else() {
    let desk = desk();
    let store = &*desk.store;
    // The same words, so that only the page tells them apart.
    put(store, "notes/other", report("41,200", SENTENCE, 1));
    put(store, "notes/third", report("41,200", SENTENCE, 1));
    assert_eq!(desk.decide(REPORT, 1, "approve", "").status, 200);
    let decision = Review::decision_key(&key(REPORT));
    let yes = latest(store, decision.as_str()).unwrap();
    put(store, "sys/reviews/notes/other/decision", yes.fact.clone());
    let mut aimed = yes.fact.clone();
    aimed.rests_on[0].key = key("notes/other");
    put(store, "sys/reviews/notes/other/decision", aimed);
    // It can also take the real one, with its seal, to another page.
    let to = key("sys/reviews/notes/third/decision");
    let write = Write::new(to.clone(), yes.fact).moved_from(decision.clone());
    let expected =
        vec![Expected { key: decision, version: Some(yes.version) }, Expected { key: to, version: None }];
    block(store.commit(vec![write], expected, Author::default())).unwrap();
    let home = desk.get("/api/home").json();
    for name in ["notes/other", "notes/third"] {
        assert_eq!(desk.see(name)["standing"], "waiting", "{name}");
        assert_eq!(line(&home, name)["standing"], "waiting", "{name}");
    }
}

/// An agent that moves pages around cannot give a yes to words that nobody approved.
#[test]
fn a_seal_holds_for_the_words_that_the_person_saw() {
    let desk = desk();
    let store = &*desk.store;
    assert_eq!(desk.decide(REPORT, 1, "approve", "").status, 200);
    go(store, REPORT, "archive/july");
    put_anew(store, REPORT, report("99,999", SENTENCE, 1));
    // The decision goes back to where it was written, beside the new page.
    let (from, to) = (key("sys/reviews/archive/july/decision"), Review::decision_key(&key(REPORT)));
    let yes = latest(store, from.as_str()).unwrap();
    let expected = vec![
        Expected { key: from.clone(), version: Some(yes.version) },
        Expected { key: to.clone(), version: None },
    ];
    let back =
        block(store.commit(vec![Write::new(to, yes.fact).moved_from(from)], expected, Author::default()));
    assert!(back.is_ok(), "{back:?}");
    assert_eq!(desk.see(REPORT)["standing"], "waiting");
}

/// Whoever writes the decision in another way, such as a server, needs the addresses of now.
#[test]
fn what_must_not_move_is_named_where_it_stands() {
    let store = Arc::new(MemoryStore::new(clock()));
    put(&*store, "spend/search", number(41, "mail/2"));
    put(&*store, REPORT, report("41", SENTENCE, 1));
    go(&*store, "spend/search", "costs/search");
    go(&*store, REPORT, "old/july");
    let files = Files::kept(Box::new(|_, _| Ok(None)), "/files/");
    let room = Arc::new(Room::with_proved_authors(files));
    let desk = factkeep_review::Desk::new(store, "people/ana".into(), room);
    let ask = Asked { post: false, path: "/api/artifact", query: "key=old/july", body: &[] };
    let seen: Value = serde_json::from_slice(&block(desk.answer(ask)).body).unwrap();
    let body = json!({"key": "old/july", "version": 1, "shown": seen["shown"], "act": "approve"});
    let checked = block(desk.checked(true, body.to_string().as_bytes()));
    let checked = checked.unwrap_or_else(|_| panic!("it was refused")).unwrap();
    let mut named: Vec<_> = checked.unmoved.iter().map(|one| one.key.to_string()).collect();
    named.sort();
    assert_eq!(named, ["costs/search", "old/july"]);
}

fn made(store: &impl Store, name: &str, recipe: Recipe) {
    let write = Write::new(key(name), artifact(name, Body::Markdown("41".into()), vec![], &[])).made(recipe);
    let expected = vec![Expected { key: key(name), version: None }];
    block(store.commit(vec![write], expected, Author::default())).unwrap();
}

/// Scenario: recipes: A page was made by a query
#[test]
fn a_page_says_beside_the_yes_how_it_was_made() {
    let store = MemoryStore::new(clock());
    let words = "select <b>sum</b>(spend) from sales";
    let at = "2026-07-31T08:00:00Z".parse().unwrap();
    made(&store, "outside", Recipe::Query { words: words.into(), ran: Ran::Time(at) });
    made(&store, "inside", Recipe::Query { words: words.into(), ran: Ran::Commit(CommitId(1)) });
    made(&store, "worked", Recipe::Formula { words: "spend / days".into() });
    let file = Script::File { path: "jobs/sum.py".into(), sha256: "a".repeat(64) };
    made(&store, "file", Recipe::Script { script: file });
    put(&store, "plain", artifact("P", Body::Markdown("1".into()), vec![], &[]));
    let desk = open(store);
    let made = |name: &str| desk.see(name)["made"].clone();
    assert_eq!(made("outside"), json!({"how": "query", "words": words, "at": "2026-07-31T08:00:00Z"}));
    assert_eq!(made("inside"), json!({"how": "query", "words": words, "commit": 1}));
    assert_eq!(made("worked"), json!({"how": "formula", "words": "spend / days"}));
    assert_eq!(made("file"), json!({"how": "script", "file": "jobs/sum.py"}));
    assert_eq!(made("plain"), Value::Null);
}

/// Scenario: recipes: The script has a newer version
#[test]
fn a_page_says_that_a_newer_script_exists() {
    let store = MemoryStore::new(clock());
    put(&store, "jobs/sum", number("print(1)", "a"));
    put(&store, "jobs/sum", number("print(2)", "a"));
    let script = Dependency { key: key("jobs/sum"), version: Version(2) };
    made(&store, "page", Recipe::Script { script: Script::Fact(script.clone()) });
    let step = Recipe::Step { playbook: script, step: "sum".into(), run: Key::parse("sys/runs/r1").unwrap() };
    made(&store, "result", step);
    let desk = open(store);
    let made = |name: &str| desk.see(name)["made"].clone();
    let by = |key: &str, newer: bool| json!({"key": key, "version": 2, "newer": newer});
    assert_eq!(made("page"), json!({"how": "script", "by": by("jobs/sum", false)}));
    assert_eq!(made("result"), json!({"how": "step", "words": "sum", "by": by("jobs/sum", false)}));
    // A move is no newer version.
    go(&*desk.store, "jobs/sum", "tools/sum");
    assert_eq!(made("page")["by"], by("tools/sum", false));
    let mark = desk.see("page")["mark"].clone();
    put(&*desk.store, "tools/sum", number("print(3)", "a"));
    let seen = desk.see("page");
    assert_eq!((&seen["made"]["by"], &seen["moved"]), (&by("tools/sum", true), &json!([])));
    assert_ne!(seen["mark"], mark, "an open page hears of it");
    // Another script where the first one stood is no newer version of it.
    put_anew(&*desk.store, "jobs/sum", number("print(4)", "a"));
    assert_eq!(made("page")["by"], by("tools/sum", true));
}

/// A store that cannot read one fact, wherever that stands.
struct Torn(MemoryStore, &'static str);

impl Torn {
    fn readable(&self, keys: &[Key]) -> Result<(), StoreError> {
        let read = block(self.0.get_many(keys, At::Latest))?;
        if read.iter().flatten().any(|one| one.now().as_str() == self.1) {
            let bad = Unreadable { key: key(self.1), problem: "it is torn".into() };
            return Err(StoreError::Unreadable(vec![bad]));
        }
        Ok(())
    }
}

impl Store for Torn {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
        self.readable(keys)?;
        self.0.get_many(keys, at).await
    }

    async fn history(&self, keys: &[Key], at: At) -> Result<Vec<Vec<Record>>, StoreError> {
        self.readable(keys)?;
        self.0.history(keys, at).await
    }

    async fn scan(&self, scope: Option<&Key>, page: Page, at: At) -> Result<Vec<Key>, StoreError> {
        self.0.scan(scope, page, at).await
    }

    async fn commit(&self, all: Vec<Write>, saw: Vec<Expected>, by: Author) -> Result<Committed, StoreError> {
        self.0.commit(all, saw, by).await
    }
}

/// Scenario: review-app: A fact cannot be read
#[test]
fn a_page_says_so_if_what_it_used_moved_and_cannot_be_read() {
    for is_given_away in [false, true] {
        let store = MemoryStore::new(clock());
        put(&store, "spend/search", number(41_200, "ads-july.csv"));
        put(&store, REPORT, report("41,200", SENTENCE, 1));
        put(&store, "notes/above", artifact("Above", Body::Markdown("1".into()), vec![], &[(REPORT, 1)]));
        go(&store, "spend/search", "costs/search");
        go(&store, REPORT, "old/july");
        if is_given_away {
            // The link of the report still names this address.
            put_anew(&store, "spend/search", number(7, "other.csv"));
            put(
                &store,
                "notes/new",
                artifact("New", Body::Markdown("7".into()), vec![], &[("spend/search", 2)]),
            );
        }
        let desk = open(Torn(store, "costs/search"));
        let home = desk.get("/api/home").json();
        for name in ["old/july", "notes/above"] {
            assert_eq!(line(&home, name)["unchecked"], true, "{name}, {is_given_away}: {home}");
            assert_eq!(desk.see(name)["unchecked"], true, "{name}, {is_given_away}");
        }
        assert_eq!(home["cannot_read"], json!([{"key": "costs/search", "problem": "it is torn"}]));
        assert_eq!(desk.see("old/july")["sources"]["spend/search"]["problem"], "it is torn");
        assert_ne!(desk.decide("old/july", 1, "approve", "").status, 200);
        if is_given_away {
            assert_eq!(line(&home, "notes/new")["unchecked"], false);
            assert_eq!(desk.see("notes/new")["unchecked"], false);
        }
    }
}

/// Scenario: review-app: A change that the text does not show
///
/// The newer version names its source where that stands now. A person would look for what changed there, and nothing did.
#[test]
fn a_source_that_moved_is_no_change_of_the_page() {
    let desk = desk();
    let cited = |search: &str, source: &str, version: u64| {
        let cites = vec![Cite { at: cell("Search", "Spend"), key: key(source) }];
        artifact("Spend in July", document(search, SENTENCE), cites, &[(source, version)])
    };
    go(&*desk.store, "spend/search", "costs/search");
    put(&*desk.store, REPORT, cited("41,300", "costs/search", 1));
    let seen = desk.see(REPORT);
    assert_eq!((&seen["since"], &seen["also"]), (&json!(1), &json!([])));

    // With a corrected source, that is all there is to say.
    put(&*desk.store, "costs/search", number(41_400, "ads-july.csv"));
    put(&*desk.store, REPORT, cited("41,400", "costs/search", 2));
    let seen = desk.get(&format!("/api/artifact?key={REPORT}&since=1")).json();
    let sources =
        json!([{"name": "sources", "was": "costs/search version 1", "now": "costs/search version 2"}]);
    assert_eq!(seen["also"], sources);

    // Another fact at the address that was left is another source, though it has the same name.
    put_anew(&*desk.store, "spend/search", number(7, "other.csv"));
    let other = latest(&*desk.store, "spend/search").unwrap().version.0;
    put(&*desk.store, REPORT, cited("7", "spend/search", other));
    let seen = desk.get(&format!("/api/artifact?key={REPORT}&since=1")).json();
    let names: Vec<_> = seen["also"].as_array().unwrap().iter().map(|one| one["name"].clone()).collect();
    assert_eq!(names, ["sources", "cited places"], "{}", seen["also"]);
}
