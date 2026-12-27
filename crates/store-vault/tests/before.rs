//! A vault that an earlier Factkeep wrote, with renames, deleted notes and links, gives the answers that it gave there.

#![allow(clippy::unwrap_used, reason = "these are tests: a failure should stop them")]

mod common;

use std::process::{Command, Stdio};

use common::{Repo, VaultStore, time};
use serde_json::Value;

/// The vault, with the history that Git exported.
fn before() -> Repo {
    let repo = Repo::with_vault("vault");
    let mut import = Command::new("git");
    import.arg("-C").arg(repo.dir.path()).args(["fast-import", "--quiet", "--force"]).stdin(Stdio::piped());
    let mut import = import.spawn().unwrap();
    std::io::Write::write_all(&mut import.stdin.take().unwrap(), include_bytes!("before/vault.export"))
        .unwrap();
    assert!(import.wait().unwrap().success());
    repo.git(&["reset", "-q", "--hard"]);
    repo
}

/// Takes out what the earlier program did not know, and fails if a fact has none.
fn without_ids(value: &mut Value) {
    match value {
        Value::Array(items) => items.iter_mut().for_each(without_ids),
        Value::Object(fields) => {
            if fields.contains_key("recorded_at") && fields.contains_key("fact") {
                assert!(fields.remove("id").is_some(), "a record without an id: {fields:?}");
            }
            fields.values_mut().for_each(without_ids);
        }
        _ => {}
    }
}

/// Every answer that a store gives, about every moment, as JSON.
fn answers(store: &impl factkeep_contract::Store) -> serde_json::Value {
    use factkeep_conformance::block_on;
    use factkeep_contract::{At, CommitId, Page};
    use serde_json::json;
    let last = block_on(store.changed(CommitId(0), 1)).unwrap().last.0;
    let mut moments: Vec<At> = (0..=last).map(|commit| At::Commit(CommitId(commit))).collect();
    moments.push(At::Latest);
    for time in
        ["2026-02-28T00:00:00Z", "2026-03-02T12:00:00Z", "2026-03-04T00:00:00Z", "2027-01-01T00:00:00Z"]
    {
        moments.push(At::Time(time.parse().unwrap()));
    }
    let mut all = Vec::new();
    for at in &moments {
        let page = Page { after: None, limit: 1_000 };
        all.push(json!({"scan": at, "is": format!("{:?}", block_on(store.scan(None, page, *at)))}));
    }
    let names = [
        "spend",
        "pace",
        "plans/may",
        "plans/june",
        "gone",
        "back",
        "odd",
        "named/by-field",
        "people/ana",
        "none",
        "sys/reviews/plans/may/decision",
        "notes/renamed",
        "notes/old-name",
        "deep/er/key.with-signs_1",
    ];
    for name in names {
        let key = [factkeep_contract::Key::parse(name).unwrap()];
        for at in &moments {
            let shown = |found: Result<serde_json::Value, factkeep_contract::StoreError>| match found {
                Ok(value) => value,
                Err(error) => json!({"error": error}),
            };
            let get = shown(block_on(store.get_many(&key, *at)).map(|found| json!(found)));
            let history = shown(block_on(store.history(&key, *at)).map(|found| json!(found)));
            all.push(json!({"key": name, "at": at, "get": get, "history": history}));
        }
    }
    for after in 0..=last {
        for limit in [1, 2, 1_000] {
            all.push(json!({"after": after, "limit": limit, "changed": block_on(store.changed(CommitId(after), limit)).unwrap()}));
        }
    }
    json!(all)
}

fn differences(store: &VaultStore) -> Vec<Value> {
    let mut now = answers(store);
    without_ids(&mut now);
    let then: Value = serde_json::from_str(include_str!("before/answers.json")).unwrap();
    let (now, then) = (now.as_array().unwrap(), then.as_array().unwrap());
    assert_eq!(now.len(), then.len());
    now.iter().zip(then).filter(|(now, then)| now != then).map(|(now, _)| now.clone()).collect()
}

/// Scenario: vault-store: A vault that never asked for it
#[test]
fn an_earlier_vault_gives_every_answer_of_before() {
    let repo = before();
    let files = repo.snapshot();
    let store = repo.open();
    assert_eq!(differences(&store), Vec::<Value>::new());
    assert_eq!(repo.snapshot(), files);
    // The same history with a date in the settings that comes after all of it.
    repo.put("factkeep.toml", "follow_renames_from = \"2026-04-01\"\n");
    assert_eq!(differences(&repo.open()), Vec::<Value>::new());
}

/// It shows that the comparison would notice.
#[test]
fn an_earlier_date_changes_the_answers() {
    let repo = before();
    repo.put("factkeep.toml", "follow_renames_from = \"2026-03-01\"\n");
    let store = repo.open();
    assert!(!differences(&store).is_empty());
    let moved = common::get(&store, "notes/old-name", factkeep_contract::At::Latest).unwrap();
    assert_eq!(moved.key.as_str(), "notes/renamed");
    assert_eq!(moved.addresses[0].moved_at, time("2026-03-08T08:00:00Z"));
}
