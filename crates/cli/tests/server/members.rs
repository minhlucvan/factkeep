//! Who is in a space, what each may do, and that someone always looks after it.

use std::thread;

use serde_json::{Value, json};

use crate::client::{Answer, Folder, Server, commit};

fn set(server: &Server, key: &str, name: &str, role: &str) -> Answer {
    server.post(key, "/v1/members/role", &json!({"name": name, "role": role}))
}

fn role(server: &Server, key: &str) -> Value {
    server.with(key, "GET", "/v1/me", b"").is(200).json()["role"].clone()
}

#[test]
fn people_and_agents_are_in_one_list() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let bo = folder.key("acme", "people/bo", "read").1;
    let (gone, _) = folder.key("acme", "people/gone", "work");
    crate::client::said(&["server", "key", "end", &gone, "--dir", folder.text()]);
    folder.key("beta", "people/eve", "manage");
    let server = folder.serve();
    // Two keys with one name are one member, with the most that one of them may do.
    folder.key("acme", "people/bo", "approve");
    let computer = server.post(&ana, "/v1/login/computer", &json!({})).is(200).json();
    let computer = computer["secret"].as_str().unwrap();
    server.post(computer, "/v1/login/agent", &json!({"as": "agents/writer"})).is(200);
    let line = |name: &str, role: &str| json!({"name": name, "role": role});
    let mut agent = line("agents/writer", "work");
    agent["stands"] = json!("team");
    let all = json!({"members": [agent, line("people/ana", "manage"), line("people/bo", "approve")]});
    assert_eq!(server.post(&bo, "/v1/members", &json!({})).is(200).json(), all);
}

/// Scenario: spaces: The last one leaves
#[test]
fn someone_always_looks_after_a_space() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let bo = folder.key("acme", "people/bo", "work").1;
    // Someone with this right in another space does not count here.
    folder.key("beta", "people/eve", "manage");
    let server = folder.serve();
    let refused = set(&server, &ana, "people/ana", "work");
    refused.refused(409, "last_one");
    assert!(refused.text().contains("people/bo"), "it says whom to name first: {}", refused.text());
    assert_eq!(role(&server, &ana), "manage");
    set(&server, &ana, "people/bo", "manage").is(200);
    assert_eq!(role(&server, &bo), "manage");
    set(&server, &ana, "people/ana", "work").is(200);
    assert_eq!(role(&server, &ana), "work");
    set(&server, &ana, "people/ana", "manage").refused(403, "forbidden");
    set(&server, &bo, "people/bo", "read").refused(409, "last_one");
    set(&server, &bo, "people/eve", "read").refused(404, "not_found");
    set(&server, &bo, "agents/writer", "read").refused(400, "invalid");
    set(&server, &bo, "people/bo", "owner").refused(400, "invalid");
}

/// Scenario: spaces: The last one leaves
#[test]
fn two_who_take_it_from_each_other_leave_one() {
    for round in 0..10 {
        let folder = Folder::new();
        let ana = folder.key("acme", "people/ana", "manage");
        let bo = folder.key("acme", "people/bo", "manage");
        let server = folder.serve();
        let end = |key: &str, id: &str| server.post(key, "/api/keys/end", &json!({"id": id})).status;
        let done = thread::scope(|scope| {
            let first = scope.spawn(|| match round % 2 {
                0 => set(&server, &ana.1, "people/bo", "read").status,
                _ => end(&ana.1, &bo.0),
            });
            let second = scope.spawn(|| match round % 2 {
                0 => set(&server, &bo.1, "people/ana", "read").status,
                _ => end(&bo.1, &ana.0),
            });
            [first.join().unwrap(), second.join().unwrap()]
        });
        assert_eq!(done.iter().filter(|status| **status == 200).count(), 1, "{done:?}");
    }
}

/// A right that is taken away is gone on every computer of that person, and for their agents.
#[test]
fn a_login_may_never_do_more_than_the_person() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let bo = folder.key("acme", "people/bo", "approve").1;
    let server = folder.serve();
    let secret = |made: Answer| made.is(200).json()["secret"].as_str().unwrap().to_owned();
    let computer = secret(server.post(&bo, "/v1/login/computer", &json!({})));
    let agent = secret(server.post(&computer, "/v1/login/agent", &json!({"as": "agents/writer"})));
    let write = |key: &str| {
        let fact = commit("a/b", &json!(1), "proposed");
        server.post(key, "/v1/store/commit", &fact)
    };
    set(&server, &ana, "people/bo", "read").is(200);
    for key in [&bo, &computer, &agent] {
        assert_eq!(role(&server, key), "read");
        write(key).refused(403, "forbidden");
    }
    server.post(&computer, "/v1/login/agent", &json!({"as": "agents/other"})).refused(403, "forbidden");
    set(&server, &ana, "people/bo", "manage").is(200);
    for (key, may) in [(&bo, "manage"), (&computer, "work"), (&agent, "work")] {
        assert_eq!(role(&server, key), may);
    }
    write(&agent).is(200);
}
