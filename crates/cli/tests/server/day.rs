//! Today and the journal over the server, where each person has seen something else.

use serde_json::{Value, json};

use crate::client::{Folder, commit};

/// Scenario: team-day: Two people
#[test]
fn what_one_person_has_seen_is_theirs_and_no_fact() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let bo = folder.key("acme", "people/bo", "read").1;
    let writer = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let page = |name: &str| json!({"_artifact": {"title": name, "body": {"markdown": "Words"}}});
    server.write(&writer, "notes/one", &page("One"), "proposed").is(200);
    server.write(&writer, "notes/two", &page("Two"), "proposed").is(200);
    let today = |key: &str| server.post(key, "/v1/team/today", &json!({})).is(200).json();
    let first = today(&bo);
    assert_eq!((&first["news_total"], &first["news"][0]["title"]), (&json!(2), &json!("Two")), "{first}");
    assert_eq!(
        (&first["news"][0]["kind"], &first["news"][0]["by"]),
        (&json!("page"), &json!("agents/writer"))
    );

    let everything =
        || server.post(&ana, "/v1/store/changed", &json!({"after": 0, "limit": 99})).is(200).json();
    let before = everything();
    let one = json!({"upto": first["upto"], "page": "notes/one"});
    server.post(&bo, "/v1/team/seen", &one).is(200);
    assert_eq!((&today(&bo)["news_total"], &today(&ana)["news_total"]), (&json!(1), &json!(2)));
    server.post(&bo, "/v1/team/seen", &json!({"upto": first["upto"]})).is(200);
    assert_eq!((&today(&bo)["news_total"], &today(&ana)["news_total"]), (&json!(0), &json!(2)));
    assert_eq!(everything(), before, "what someone has seen is no fact");

    server.post(&bo, "/v1/team/seen", &json!({"upto": 9_999})).refused(404, "unknown_commit");
    server.post(&writer, "/v1/team/today", &json!({})).refused(400, "invalid");
    server.post(&writer, "/v1/team/seen", &json!({"upto": first["upto"]})).refused(400, "invalid");
}

/// Scenario: team-day: A day of three agents
#[test]
fn nobody_writes_the_journal() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let writer = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let journal = |ask: Value| server.post(&ana, "/v1/team/journal", &ask).is(200).json()["entries"].clone();
    server.with(&writer, "GET", "/v1/me", b"").is(200);
    server.post(&writer, "/v1/team/inbox", &json!({})).is(200);
    assert_eq!(journal(json!({})), json!([]), "looking for work is no act");
    let document = json!([{"key": "notes/plan", "title": "Plan", "markdown": "Buy"}]);
    let task = json!({"tasks": [{"name": "plan", "title": "Make a plan", "goal": "x"}]});
    server.post(&ana, "/v1/team/assign", &task).is(200);
    let held = server.tool(&writer, "claim", &json!({})).unwrap()["held"].clone();
    let push = json!({"held": held, "documents": document, "note": "It is short", "done": true});
    server.tool(&writer, "push", &push).unwrap();
    let shown = journal(json!({"by": "agents/writer"}));
    assert_eq!(shown.as_array().unwrap().len(), 1, "{shown}");
    let one = &shown[0];
    assert_eq!(
        (&one["act"], &one["title"], &one["words"], &one["pages"]),
        (
            &json!("did"),
            &json!("Make a plan"),
            &json!("It is short"),
            &json!([{"key": "notes/plan", "version": 1}])
        )
    );
    assert_eq!(one["called"], json!({"notes/plan": "Plan"}), "a person reads titles");
    for place in ["sys/journal", "sys/journal/1", "sys/seen/people/ana"] {
        server
            .post(&ana, "/v1/store/commit", &commit(place, &json!(1), "supported"))
            .refused(403, "forbidden");
    }
    let more = json!({"entries": [one]});
    server.post(&ana, "/v1/team/journal", &more).refused(400, "invalid");
    assert_eq!(journal(json!({"by": "agents/writer"})), shown);
}
