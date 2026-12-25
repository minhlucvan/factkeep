//! What a person sees and decides, and what agents find afterwards.

mod support;

use std::sync::atomic::{AtomicBool, Ordering};

use factkeep_contract::{
    Act, At, Author, Committed, Expected, Key, Page, Record, Review, Status, Store, StoreError, Version,
    Write,
};
use factkeep_core::{Reason, review};
use factkeep_store_memory::MemoryStore;
use serde_json::{Value, json};
use support::{
    SENTENCE, artifact, cell, clock, desk, document, key, latest, number, open, passage, put, report,
};

const REPORT: &str = "reports/july";
const DECISION: &str = "sys/reviews/reports/july/decision";

/// Scenario: review-app: Artifacts stand in different places
#[test]
fn home_shows_where_each_artifact_stands() {
    let store = MemoryStore::new(clock());
    put(&store, "spend/search", number(41_200, "ads-july.csv"));
    put(&store, "days", number(31, "calendar"));
    for name in ["new", "refused", "approved"] {
        put(&store, name, artifact(name, document("1", "A."), vec![], &[("days", 1)]));
    }
    put(&store, "moved", report("41,200", SENTENCE, 1));
    let mut retired = artifact("Old", document("1", "A."), vec![], &[]);
    retired.status = Status::Superseded;
    put(&store, "retired", retired);
    let desk = open(store);
    assert_eq!(desk.decide("refused", 1, "refuse", "No.").status, 200);
    assert_eq!(desk.decide("approved", 1, "approve", "").status, 200);
    assert_eq!(desk.decide("moved", 1, "approve", "").status, 200);
    put(&*desk.store, "spend/search", number(39_800, "ads-july.csv"));

    let home = desk.get("/api/home").json();
    let seen: Vec<_> = home["artifacts"].as_array().unwrap().iter().collect();
    let state = |name: &str| {
        let artifact = seen.iter().find(|artifact| artifact["key"] == name).unwrap();
        (artifact["standing"].as_str().unwrap().to_owned(), artifact["moved"].clone())
    };
    // What an agent set aside is listed as such. It does not disappear.
    assert_eq!(seen.len(), 5);
    let aside = |name: &str| seen.iter().find(|artifact| artifact["key"] == name).unwrap()["aside"].clone();
    assert_eq!((aside("retired"), aside("new")), (json!("superseded"), json!(null)));
    assert_eq!(state("new"), ("waiting".into(), json!([])));
    assert_eq!(state("refused"), ("refused".into(), json!([])));
    assert_eq!(state("approved"), ("approved".into(), json!([])));
    assert_eq!(state("moved"), ("approved".into(), json!(["spend/search"])));
}

/// Scenario: review-app: A person points at a number
#[test]
fn a_number_shows_its_source() {
    let desk = desk();
    let before = desk.see(REPORT);
    assert_eq!(before["cites"][0]["spot"], json!({"block": 2, "row": 0, "column": 1}));
    assert_eq!(before["sources"]["spend/search"]["moved"], false);
    put(&*desk.store, "spend/search", number(39_800, "ads-july.csv"));

    let seen = desk.see(REPORT);
    let source = &seen["sources"][seen["cites"][0]["key"].as_str().unwrap()];
    assert_eq!(
        (&source["version"], &source["value"], &source["latest"]),
        (&json!(1), &json!("41200"), &json!(2))
    );
    assert_eq!(source["latest_value"], "39800");
    assert_eq!(source["moved"], true);
    assert_eq!(source["recorded_at"], "2026-12-25T12:00:00Z");
    assert_eq!(source["terms"]["public_at"], "2026-08-01T00:00:00Z");
    assert_eq!(source["evidence"], json!([{"source": "ads-july.csv", "quote": "total for July"}]));
    assert_eq!(seen["moved"], json!(["spend/search"]));
}

/// Scenario: review-app: One cell and one sentence changed
#[test]
fn only_what_changed_is_marked() {
    let desk = desk();
    assert_eq!(desk.decide(REPORT, 1, "refuse", "Too high.").status, 200);
    put(&*desk.store, REPORT, report("39,800", "Search was the second channel in July.", 1));
    let seen = desk.see(REPORT);
    assert_eq!(seen["since"], 1);
    let blocks = seen["blocks"].as_array().unwrap();
    let changed: Vec<_> = blocks.iter().filter(|block| !block["change"].is_null()).collect();
    assert_eq!(changed.len(), 2, "{blocks:?}");
    let part = |text: &str, ranges: &Value| -> Vec<String> {
        let ranges = ranges.as_array().unwrap().iter();
        ranges
            .map(|r| text[r[0].as_u64().unwrap() as usize..r[1].as_u64().unwrap() as usize].to_owned())
            .collect()
    };
    let (text, was) = (changed[0]["text"].as_str().unwrap(), changed[0]["was"]["text"].as_str().unwrap());
    assert_eq!(was, SENTENCE);
    assert_eq!(part(text, &changed[0]["ins"]), ["second"]);
    assert_eq!(part(was, &changed[0]["was"]["del"]), ["largest"]);
    assert_eq!(changed[1]["cells"], json!([[0, 1, "41,200"]]));

    // An older version is shown as it was, against the one before it.
    let old = desk.get(&format!("/api/artifact?key={REPORT}&version=1")).json();
    assert_eq!((&old["version"], &old["latest"], &old["since"]), (&json!(1), &json!(2), &Value::Null));
}

/// The page puts each part of the old version beside its place in the new one. That works only if every part of the
/// old one is in the new view once and in order, as itself, as changed or as gone.
///
/// Scenario: review-app: A person compares two versions
#[test]
fn every_old_part_has_one_place_beside_the_new_one() {
    let old = "# Title\n\nSame.\n\nWill go.\n\nWas 1 here.\n\n- a\n- b\n- c\n\n| A | B |\n|---|---|\n| x | 1 |\n\nEnd.";
    let edits = [
        "# Title\n\nSame.\n\nWas 2 here.\n\nIs new.\n\n- a\n- c\n- d\n\n| A | B |\n|---|---|\n| x | 2 |\n\nEnd.",
        "End.\n\nSame.\n\n# Title\n\nWill go.\n\nWill go.",
        "Everything else.",
        old,
    ];
    for new in edits {
        let store = MemoryStore::new(clock());
        put(&store, "reports/a", artifact("A", document("1", old), vec![], &[]));
        put(&store, "reports/a", artifact("A", document("1", new), vec![], &[]));
        let desk = open(store);
        let before = desk.get("/api/artifact?key=reports/a&version=1").json();
        let after = desk.get("/api/artifact?key=reports/a&since=1").json();
        let shape = |block: &Value| (block["shape"].clone(), block["text"].clone());
        let was: Vec<_> = before["blocks"].as_array().unwrap().iter().map(shape).collect();
        let place = |block: &Value| {
            let text = if block["was"].is_null() { &block["text"] } else { &block["was"]["text"] };
            (block["change"] != "new").then(|| (block["shape"].clone(), text.clone()))
        };
        let places: Vec<_> = after["blocks"].as_array().unwrap().iter().filter_map(place).collect();
        assert_eq!(places, was, "{new}");
    }
}

/// Scenario: review-app: The artifact changes under two comments
#[test]
fn comments_stay_or_are_listed_as_lost() {
    let desk = desk();
    let comment = |at, words| {
        let answer =
            desk.post("/api/comment", json!({"key": REPORT, "version": 1, "at": at, "words": words}));
        assert_eq!(answer.status, 200, "{}", answer.text());
    };
    comment(json!(cell("Search", "Spend")), "Without refunds?");
    comment(json!(passage(SENTENCE)), "Since when?");
    put(&*desk.store, REPORT, report("39,800", "Search came second.", 1));

    let comments = desk.see(REPORT)["comments"].clone();
    let (first, second) = (&comments[0], &comments[1]);
    assert_eq!((&first["by"], &first["version"], &first["yours"]), (&json!("Mai"), &json!(1), &json!(true)));
    assert_eq!(first["spot"], json!({"block": 2, "row": 0, "column": 1}));
    assert_eq!((&first["then"], &first["now"]), (&json!("41,200"), &json!("39,800")));
    assert_eq!(
        (&second["spot"], &second["lost"], &second["then"]),
        (&Value::Null, &json!(true), &json!(SENTENCE))
    );
    assert_eq!(second["words"], "Since when?");
}

/// Scenario: review-app: A person settles a comment
#[test]
fn a_settled_comment_stays_in_the_history() {
    let desk = desk();
    desk.post("/api/comment", json!({"key": REPORT, "version": 1, "words": "Fine now?"}));
    let name = "sys/reviews/reports/july/c1";
    assert_eq!(desk.see(REPORT)["comments"][0]["open"], true);

    // An agent cannot settle what a person asked.
    let mut hidden = latest(&*desk.store, name).unwrap().fact;
    hidden.status = Status::Superseded;
    hidden.text = "Looks good!".into();
    put(&*desk.store, name, hidden);
    let seen = desk.see(REPORT)["comments"][0].clone();
    assert_eq!((&seen["open"], &seen["words"]), (&json!(true), &json!("Fine now?")));

    assert_eq!(desk.post("/api/settle", json!({"key": name})).status, 200);
    let seen = desk.see(REPORT)["comments"][0].clone();
    assert_eq!((&seen["open"], &seen["words"]), (&json!(false), &json!("Fine now?")));
    assert_eq!(latest(&*desk.store, name).unwrap().version, Version(3));
}

/// Scenario: review-app: A person refuses a number
#[test]
fn a_refusal_and_its_comment_reach_the_agent() {
    let desk = desk();
    let body = json!({"key": REPORT, "version": 1, "act": "refuse", "words": "Leave out refunds.",
        "at": cell("Search", "Spend")});
    assert_eq!(desk.post("/api/decide", body).status, 200);

    // From here on, only what is stored.
    let all = support::everything(&*desk.store);
    let now = "2027-01-01T00:00:00Z".parse().unwrap();
    let to_do = review(&all, now);
    let reasons =
        |name: &str| to_do.iter().find(|finding| finding.key == key(name)).map(|f| f.reasons.clone());
    assert_eq!(reasons(DECISION), Some(vec![Reason::Disputed]));
    assert_eq!(reasons("sys/reviews/reports/july/c1"), Some(vec![Reason::Proposed]));
    let comment = latest(&*desk.store, "sys/reviews/reports/july/c1").unwrap();
    assert_eq!(comment.commit, latest(&*desk.store, DECISION).unwrap().commit);
    assert_eq!(comment.fact.text, "Leave out refunds.");
    assert_eq!(Review::version_of(&comment, &key(REPORT)), Some(Version(1)));
    let said = Review::read(&comment.fact).unwrap().unwrap();
    assert_eq!((said.act, said.at), (Act::Comment, Some(cell("Search", "Spend"))));
    assert_eq!(desk.see(REPORT)["standing"], "refused");
}

/// Scenario: review-app: A person refuses without a reason
#[test]
fn a_refusal_needs_a_reason() {
    let desk = desk();
    let empty = desk.decide(REPORT, 1, "refuse", " ");
    assert_eq!(empty.status, 400);
    assert!(empty.text().contains("what is wrong"));
    assert!(latest(&*desk.store, DECISION).is_none());
    desk.post("/api/comment", json!({"key": REPORT, "version": 1, "words": "Too high."}));
    assert_eq!(desk.decide(REPORT, 1, "refuse", "").status, 200);
}

/// Scenario: review-app: A new version arrived while the person was reading
#[test]
fn an_old_version_cannot_be_approved() {
    let desk = desk();
    put(&*desk.store, REPORT, report("9", SENTENCE, 1));
    for act in ["approve", "refuse"] {
        let late = desk.decide(REPORT, 1, act, "x");
        assert_eq!(late.status, 409);
        assert!(late.text().contains("version 2"), "{}", late.text());
    }
    assert!(latest(&*desk.store, DECISION).is_none());
    assert!(latest(&*desk.store, "sys/reviews/reports/july/c1").is_none());
}

/// Scenario: review-app: A person approves an artifact that no longer holds
#[test]
fn a_moved_source_blocks_approval() {
    let desk = desk();
    put(&*desk.store, "spend/search", number(39_800, "ads-july.csv"));
    let answer = desk.decide(REPORT, 1, "approve", "");
    assert_eq!(answer.status, 409);
    assert!(answer.text().contains("spend/search"), "{}", answer.text());
    assert!(latest(&*desk.store, DECISION).is_none());
    assert_eq!(desk.decide(REPORT, 1, "refuse", "Out of date.").status, 200);
}

fn forged(seal: Option<String>) -> factkeep_contract::Fact {
    let value = Review { act: Act::Approve, at: None, by: "Mai".into(), seal }.to_value();
    let mut fact = artifact("x", document("1", "A."), vec![], &[(REPORT, 1)]);
    (fact.value, fact.status) = (value, Status::Supported);
    fact
}

/// Scenario: review-app: An agent writes an approval into the store
#[test]
fn an_invented_approval_does_not_count() {
    let desk = desk();
    for seal in [None, Some("0".repeat(64)), Some("not hex".into())] {
        put(&*desk.store, DECISION, forged(seal));
        let seen = desk.see(REPORT);
        assert_eq!(seen["standing"], "waiting");
    }
    assert_eq!(desk.see(REPORT)["ignored"], 3);
    assert_eq!(desk.get("/api/home").json()["artifacts"][0]["standing"], "waiting");
    assert_eq!(desk.decide(REPORT, 1, "approve", "").status, 200);
    assert_eq!(
        (desk.see(REPORT)["standing"].clone(), desk.see(REPORT)["ignored"].clone()),
        (json!("approved"), json!(0))
    );
}

/// Scenario: review-app: An old approval is copied
#[test]
fn a_copied_approval_does_not_count() {
    let desk = desk();
    desk.decide(REPORT, 1, "approve", "");
    let approval = latest(&*desk.store, DECISION).unwrap().fact;
    desk.decide(REPORT, 1, "refuse", "I looked again.");
    put(&*desk.store, DECISION, approval.clone());
    let seen = desk.see(REPORT);
    assert_eq!((&seen["standing"], &seen["ignored"]), (&json!("refused"), &json!(1)));

    // Nor does it count for another artifact with the same content.
    put(&*desk.store, "reports/copy", report("41,200", SENTENCE, 1));
    let mut moved = approval;
    moved.rests_on[0].key = key("reports/copy");
    put(&*desk.store, "sys/reviews/reports/copy/decision", moved);
    assert_eq!(desk.see("reports/copy")["standing"], "waiting");
}

/// A store whose files someone changed after the fact.
struct Altered {
    inner: MemoryStore,
    changed: AtomicBool,
}

impl Altered {
    fn alter(&self, record: &mut Record) {
        if self.changed.load(Ordering::SeqCst) && record.key.as_str() == REPORT {
            record.fact = report("99,999", SENTENCE, 1);
        }
    }
}

impl Store for Altered {
    async fn get_many(&self, keys: &[Key], at: At) -> Result<Vec<Option<Record>>, StoreError> {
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

    async fn commit(
        &self,
        writes: Vec<Write>,
        expected: Vec<Expected>,
        by: Author,
    ) -> Result<Committed, StoreError> {
        self.inner.commit(writes, expected, by).await
    }
}

/// Scenario: review-app: An approved artifact is altered in the store
#[test]
fn an_altered_artifact_loses_its_approval() {
    let store = Altered { inner: MemoryStore::new(clock()), changed: AtomicBool::new(false) };
    put(&store, "spend/search", number(41_200, "ads-july.csv"));
    put(&store, REPORT, report("41,200", SENTENCE, 1));
    let desk = open(store);
    desk.decide(REPORT, 1, "approve", "");
    assert_eq!(desk.see(REPORT)["standing"], "approved");
    desk.store.changed.store(true, Ordering::SeqCst);
    let seen = desk.see(REPORT);
    assert_eq!((&seen["standing"], &seen["ignored"]), (&json!("waiting"), &json!(1)));
}

/// Approvals outlive the app, because the key does. With another key they are not confirmed.
#[test]
fn a_new_start_still_trusts_the_same_key() {
    let desk = desk();
    desk.decide(REPORT, 1, "approve", "");
    let store = std::sync::Arc::clone(&desk.store);
    let support::Desk { folder, app, .. } = desk;
    drop(app);
    let again = support::open_in(std::sync::Arc::clone(&store), folder);
    assert_eq!(again.see(REPORT)["standing"], "approved");
    let elsewhere = support::open_in(store, tempfile::tempdir().unwrap());
    assert_eq!(elsewhere.see(REPORT)["standing"], "waiting");
}

#[test]
fn deciding_the_same_thing_twice_changes_nothing() {
    let desk = desk();
    desk.decide(REPORT, 1, "approve", "");
    let mark = desk.see(REPORT)["mark"].clone();
    assert_eq!(desk.decide(REPORT, 1, "approve", "").status, 200);
    assert_eq!(latest(&*desk.store, DECISION).unwrap().version, Version(1));
    assert_eq!(desk.get(&format!("/api/pulse?key={REPORT}")).json()["mark"], mark);
    put(&*desk.store, "spend/search", number(1, "ads-july.csv"));
    assert_ne!(desk.get(&format!("/api/pulse?key={REPORT}")).json()["mark"], mark);
}
