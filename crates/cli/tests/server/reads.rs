//! The described way to look at something: one address for each read, with a mark of what it answered.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Answer, Folder, Server, said};
use crate::playbooks::{BOOK, SCOPE, Sales};

/// Reads as a program that has a name.
fn look(server: &Server, key: &str, what: &str) -> Answer {
    marked(server, key, what, None)
}

/// The same with a mark from before.
fn marked(server: &Server, key: &str, what: &str, mark: Option<&str>) -> Answer {
    let bearer = format!("Bearer {key}");
    let mut headers = vec![("Authorization", bearer.as_str()), ("X-Factkeep-Instance", "run-1")];
    headers.extend(mark.map(|mark| ("If-None-Match", mark)));
    server.ask("GET", &format!("/v1/{what}"), &headers, b"")
}

fn mark(answer: &Answer) -> String {
    answer.header("etag").expect("it has no mark").to_owned()
}

fn task(name: &str) -> Value {
    json!({"name": name, "title": format!("Do {name}"), "goal": "Write it down"})
}

/// Scenario: one-interface: Nothing has changed
#[test]
fn a_read_that_brings_nothing_new_is_empty() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    act(&server, &agent, "task.assign", &json!({"tasks": [task("one")]})).is(200);
    let first = look(&server, &agent, "tasks").is(200);
    let known = mark(&first);
    // Nobody may keep an answer on a disk, whatever mark it has.
    assert_eq!(first.header("cache-control"), Some("no-store"));
    let again = marked(&server, &agent, "tasks", Some(&known)).is(304);
    assert_eq!((again.body.len(), again.header("etag")), (0, Some(&*known)));
    // As a proxy may write it, and with others beside it.
    for given in [format!("W/{known}"), format!("\"other\", {known}"), "*".into()] {
        marked(&server, &agent, "tasks", Some(&given)).is(304);
    }
    marked(&server, &agent, "tasks", Some("\"other\"")).is(200);

    act(&server, &agent, "task.assign", &json!({"tasks": [task("two")]})).is(200);
    let new = marked(&server, &agent, "tasks", Some(&known)).is(200);
    assert_eq!(new.json()["total"], 2);
    assert_ne!(mark(&new), known);
}

/// Scenario: one-interface: Someone lost the right to read
#[test]
fn a_good_mark_opens_nothing() {
    let folder = Folder::new();
    let (id, reader) = folder.key("acme", "people/guest", "read");
    let other = folder.key("beta", "people/bo", "read").1;
    let person = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let known = mark(&look(&server, &reader, "tasks").is(200));
    marked(&server, &reader, "tasks", Some(&known)).is(304);
    act(&server, &person, "task.assign", &json!({"tasks": [task("one")]})).is(200);
    let known = mark(&look(&server, &reader, "tasks").is(200));
    // Another space says nothing of whether the mark is right in this one.
    marked(&server, &other, "tasks", Some(&known)).is(200);
    said(&["server", "key", "end", &id, "--dir", folder.text()]);
    std::thread::sleep(std::time::Duration::from_secs(1));
    marked(&server, &reader, "tasks", Some(&known)).refused(401, "no_key");
    // A role that is too low is the same.
    let guest = folder.key("acme", "people/other", "read").1;
    let keys = mark(&look(&server, &person, "keys").is(200));
    marked(&server, &guest, "keys", Some(&keys)).refused(403, "forbidden");
}

/// This holds for each read that the description has, also for one that comes later.
#[test]
fn every_read_has_a_mark_and_refuses_what_it_does_not_know() {
    let folder = Folder::new();
    let person = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let said = server.ask("GET", "/v1/openapi.json", &[], b"").is(200).json();
    let mut looked = 0;
    for (path, route) in said["paths"].as_object().unwrap() {
        let read = &route["get"];
        if read["responses"].get("304").is_none() {
            continue;
        }
        let parameters = read["parameters"].as_array().cloned().unwrap_or_default();
        let what = path.strip_prefix("/v1/").unwrap();
        if parameters.iter().all(|one| one["required"] == false) {
            let answer = look(&server, &person, what).is(200);
            marked(&server, &person, what, Some(&mark(&answer))).is(304);
        } else {
            look(&server, &person, what).refused(400, "invalid");
        }
        // These two are older than the table, and pass over what they do not know.
        looked += 1;
        if ["me", "spaces"].contains(&what) {
            continue;
        }
        let refused = look(&server, &person, &format!("{what}?colour=red"));
        refused.refused(400, "invalid");
        assert!(refused.text().contains("colour"), "{path}: {}", refused.text());
    }
    assert!(looked >= 20, "only {looked} reads are described");
}

#[test]
fn the_tasks_are_read() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let mut second = task("two");
    second["after"] = json!(["one"]);
    second["scope"] = json!("sales");
    let made = act(&server, &person, "task.assign", &json!({"tasks": [task("one"), second]})).is(200).json();
    let (one, two) = (made["tasks"][0].as_str().unwrap(), made["tasks"][1].as_str().unwrap());

    let inbox = look(&server, &agent, "inbox?wait=1").is(200).json();
    assert_eq!((&inbox["ready"][0]["key"], &inbox["ready_total"]), (&json!(one), &json!(1)));
    look(&server, &agent, "inbox?wait=61").refused(400, "invalid");
    look(&server, &agent, "inbox?wait=soon").refused(400, "invalid");

    // Each kind of word that can stand in an address: a choice, a number, a yes, and a place with a sign in it.
    let blocked =
        look(&server, &agent, "tasks?stage=blocked&limit=5&names=true&scope=sales%2F").is(200).json();
    assert_eq!((&blocked["total"], &blocked["lines"][0]["key"]), (&json!(1), &json!(two)));
    assert_eq!(blocked["scopes"], json!({"sales": 1}));
    look(&server, &agent, "tasks?stage=eaten").refused(400, "invalid");
    look(&server, &agent, "tasks?limit=1&limit=2").refused(400, "invalid");
    look(&server, &agent, "tasks?asked_by=%ff").refused(400, "invalid");
    look(&server, &agent, "tasks?asked_by=%4").refused(400, "invalid");
    assert_eq!(look(&server, &agent, "tasks?asked_by=no+one").is(200).json()["total"], 0);

    let story = look(&server, &agent, &format!("task?task={two}")).is(200).json();
    assert_eq!((&story["line"]["key"], &story["above"][0]["key"]), (&json!(two), &json!(one)));
    assert_eq!(story["arrows"], json!([{"from": one, "to": two, "asked": false}]));
    look(&server, &agent, "task?task=sys/tasks/none").refused(404, "not_found");
    // The older way says the same.
    let old = server.post(&agent, "/v1/team/task", &json!({"task": two})).is(200).json();
    assert_eq!((&story["task"], &story["steps"]), (&old["task"], &old["steps"]));
}

#[test]
fn the_runs_and_playbooks_are_read() {
    let sales = Sales::approved();
    let (server, writer) = (&sales.server, sales.writer.as_str());
    let works_on = json!({"notes": "sales/blue-cafe/notes", "offer": "sales/blue-cafe/offer"});
    let start = json!({"playbook": "win", "scope": SCOPE, "works_on": works_on});
    let run = act(server, writer, "run.start", &start).is(200).json()["run"].as_str().unwrap().to_owned();
    let runs = look(server, writer, "runs?going=true").is(200).json();
    assert_eq!(runs["runs"][0]["run"], json!(run));
    let story = look(server, writer, &format!("run?run={run}")).is(200).json();
    assert_eq!(story["steps"].as_array().unwrap().len(), 3);
    for (what, old, ask) in [
        ("playbooks".to_owned(), "playbooks", json!({})),
        (format!("playbook?key={BOOK}"), "playbook", json!({"key": BOOK})),
        (format!("run?run={run}"), "run", json!({"run": run})),
        ("tools".to_owned(), "tools", json!({})),
        ("tips".to_owned(), "tips", json!({})),
        ("beginning".to_owned(), "beginning", json!({})),
        (format!("page/questions?page={BOOK}"), "under", json!({"page": BOOK})),
    ] {
        let new = look(server, writer, &what).is(200).json();
        let old = server.post(writer, &format!("/v1/team/{old}"), &ask).is(200).json();
        for (name, value) in old.as_object().unwrap() {
            assert_eq!(new[name], *value, "{what}: {name}");
        }
    }
}

#[test]
fn the_people_and_their_keys_are_read() {
    let folder = Folder::new();
    folder.key("acme", "agents/writer", "work");
    folder.key("beta", "people/bo", "manage");
    let person = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let members = look(&server, &person, "members").is(200).json();
    assert_eq!(
        members["members"],
        json!([{"name": "agents/writer", "role": "work", "stands": "team"}, {"name": "people/ana", "role": "manage"}])
    );
    let agents = look(&server, &person, "agents").is(200).json();
    let writer = &agents["agents"][0];
    assert_eq!((&writer["agent"], &writer["by_hand"]), (&json!("agents/writer"), &json!(true)));
    let keys = look(&server, &person, "keys").is(200);
    assert_eq!(keys.json()["keys"].as_array().unwrap().len(), 2);
    assert!(!keys.text().contains("fk_") && !keys.text().contains("people/bo"), "{}", keys.text());
    assert_eq!(look(&server, &person, "logins").is(200).json(), json!({"logins": [], "agents": []}));
    assert!(look(&server, &person, "ways").is(200).json()["ways"][0]["text"].is_string());
}
