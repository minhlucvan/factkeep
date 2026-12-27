//! Today and the journal over the server, where each person has seen something else.

use serde_json::{Value, json};

use crate::client::{Answer, Folder, Server, commit};
use crate::keys::origin;
use crate::people::sign_in;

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

/// One person at the app.
struct AtTheApp<'a>(&'a Server, String);

impl AtTheApp<'_> {
    fn favourites(&self) -> Value {
        self.0.ask("GET", "/api/favourites", &[("Cookie", &self.1)], b"").is(200).json()["favourites"].clone()
    }

    fn names(&self) -> Vec<String> {
        let found = self.favourites();
        let keys = found.as_array().expect("favourites").iter();
        keys.map(|one| one["key"].as_str().expect("a key").to_owned()).collect()
    }

    fn keep(&self, key: &str, keep: bool) -> Answer {
        let origin = origin(&self.0.address);
        let headers = [("Cookie", self.1.as_str()), origin[0], ("Content-Type", "application/json")];
        let ask = json!({"key": key, "keep": keep}).to_string();
        self.0.ask("POST", "/api/favourites/keep", &headers, ask.as_bytes())
    }
}

/// Scenario: team-day: Two people keep favourites
#[test]
fn favourites_belong_to_one_person_in_one_space() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let bo = folder.key("acme", "people/bo", "read").1;
    let there = folder.key("beta", "people/bo", "work").1;
    let server = folder.serve();
    let page = |name: &str| json!({"_artifact": {"title": name, "body": {"markdown": "Words"}}});
    for name in ["notes/one", "notes/two", "teas/green"] {
        server.write(&ana, name, &page(name), "proposed").is(200);
    }
    server.write(&there, "notes/two", &page("Elsewhere"), "proposed").is(200);
    let facts = || server.post(&ana, "/v1/store/changed", &json!({"after": 0, "limit": 99})).is(200).json();
    let before = facts();
    let at = |key: &str| AtTheApp(&server, sign_in(&server, key));
    let (first, second, elsewhere) = (at(&bo), at(&ana), at(&there));
    assert_eq!(first.favourites(), json!([]));
    first.keep("notes/two", true).is(200);
    first.keep("teas", true).is(200);
    first.keep("notes/two", true).is(200);
    assert_eq!(first.names(), ["notes/two", "teas"], "in the order in which they were kept, each once");
    let found = first.favourites();
    assert_eq!(
        (&found[0]["page"]["title"], &found[1]["page"]),
        (&json!("notes/two"), &json!(null)),
        "{found}"
    );
    assert_eq!((second.names(), elsewhere.names()), (vec![], vec![]), "nobody else sees them");
    elsewhere.keep("notes/two", true).is(200);
    second.keep("notes/two", false).is(200);
    assert_eq!(first.names(), ["notes/two", "teas"], "nobody else takes them away");
    first.keep("notes/two", false).is(200);
    assert_eq!((first.names(), elsewhere.names()), (vec!["teas".to_owned()], vec!["notes/two".to_owned()]));
    assert_eq!(at(&bo).names(), ["teas"], "they are there on another computer too");
    assert_eq!(facts(), before, "a favourite is no fact");
}

/// Scenario: team-day: A favourite goes to the trash
#[test]
fn a_favourite_in_the_trash_is_not_shown() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let push = |saw: Option<u64>, trashed: bool| {
        let page = json!({"title": "Green", "body": {"markdown": "Tea"}, "trashed": trashed});
        let made = json!({"artifacts": [{"key": "teas/green", "saw": saw, "artifact": {"_artifact": page}}]});
        server.post(&key, "/v1/team/push", &made).is(200);
    };
    push(None, false);
    let ana = AtTheApp(&server, sign_in(&server, &key));
    ana.keep("teas/green", true).is(200);
    push(Some(1), true);
    assert_eq!(ana.names(), [""; 0]);
    push(Some(2), false);
    assert_eq!(ana.names(), ["teas/green"]);
}

/// Scenario: team-day: Someone keeps what is not there
#[test]
fn only_what_is_there_becomes_a_favourite() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "work").1;
    let there = folder.key("beta", "people/bo", "work").1;
    let agent = folder.key("beta", "agents/writer", "work").1;
    let server = folder.serve();
    let page = json!({"_artifact": {"title": "Secret", "body": {"markdown": "Words"}}});
    server.write(&there, "notes/secret", &page, "proposed").is(200);
    let ana = AtTheApp(&server, sign_in(&server, &ana));
    for name in ["notes/none", "notes/secret", "sys/keys", "notes"] {
        ana.keep(name, true).refused(404, "not_found");
    }
    ana.keep("not a key", true).refused(400, "invalid");
    assert_eq!(ana.favourites(), json!([]));
    // An agent has no favourites, whichever door it tries.
    server
        .post(&agent, "/api/favourites/keep", &json!({"key": "notes/secret", "keep": true}))
        .refused(403, "forbidden");
    server.ask("GET", "/api/favourites", &[], b"").refused(401, "no_key");
}
