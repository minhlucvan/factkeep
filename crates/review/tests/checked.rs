//! What the page hands to whoever writes a decision in another way, such as the server of a team.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod support;

use std::collections::BTreeMap;
use std::sync::Arc;

use factkeep_contract::{Body, Dependency, Version};
use factkeep_review::{Asked, Desk, Files, Room};
use factkeep_store_memory::MemoryStore;
use serde_json::{Value, json};
use support::*;

/// Everything under an artifact must still be there when the approval is written, also what is two steps down.
#[test]
fn an_approval_names_all_that_must_not_move() {
    let store = Arc::new(MemoryStore::new(clock()));
    put(&*store, "spend/invoice", number(40, "mail/1"));
    let mut search = number(41, "mail/2");
    search.rests_on = vec![Dependency::new(key("spend/invoice"), Version(1))];
    put(&*store, "spend/search", search);
    put(&*store, "spend/other", number(1, "mail/3"));
    put(
        &*store,
        "reports/july",
        artifact("July", Body::Markdown("41".into()), Vec::new(), &[("spend/search", 1)]),
    );
    let files = Files::kept(Box::new(|_, _| Ok(None)), "/files/");
    let desk = Desk::new(
        store,
        "people/ana".into(),
        Arc::new(Room::with_proved_authors(files, |_, _| Err(String::new()))),
    );
    let seen = block(desk.answer(Asked {
        post: false,
        path: "/api/artifact",
        query: "key=reports/july",
        body: &[],
    }));
    let seen: Value = serde_json::from_slice(&seen.body).unwrap();

    let named = |act: &str| {
        let body =
            json!({"key": "reports/july", "version": 1, "shown": seen["shown"], "act": act, "words": "Hm"});
        let checked = block(desk.checked(true, body.to_string().as_bytes()));
        let checked = checked.unwrap_or_else(|_| panic!("{act} was refused")).unwrap();
        let named = checked.unmoved.iter().map(|one| (one.key.to_string(), one.version.0));
        named.collect::<BTreeMap<_, _>>()
    };
    let all = |names: &[&str]| names.iter().map(|name| ((*name).to_owned(), 1)).collect::<BTreeMap<_, _>>();
    assert_eq!(named("approve"), all(&["reports/july", "spend/search", "spend/invoice"]));
    // A refusal also holds if a source moved: the artifact is wrong either way.
    assert_eq!(named("refuse"), all(&["reports/july"]));
}
