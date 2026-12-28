//! What an agent may do is held over every way in, and its first results wait for a person.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Folder, HELLO, Server, commit};
use crate::commands::{Someone, err};

/// Hands in the folder of an agent and approves it.
fn seat(server: &Server, person: &str, agent: &str, seat: &str) {
    let someone = Someone::logged_in(server, person);
    let folder = someone.work.join("handbook");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("AGENTS.md"), "You read.\n").unwrap();
    std::fs::write(folder.join("agent.toml"), seat).unwrap();
    let done = someone.run(&["artifact", "put", agent, "handbook"]);
    assert!(done.status.success(), "{}", err(&done));
    server
        .post(person, "/v1/team/review", &json!({"key": agent, "saw": 1, "act": "approve", "text": ""}))
        .is(200);
}

/// Scenario: agent-onboarding: One that only sees writes
#[test]
fn an_agent_that_only_sees_writes_nowhere() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let reader = folder.key("acme", "agents/reader", "work").1;
    let server = folder.serve();
    let page = json!({"_artifact": {"title": "Weekly", "body": {"markdown": "Sales fell."}}});
    server.write(&ana, "notes/weekly", &page, "supported").is(200);
    let task = json!({"tasks": [{"name": "write", "title": "Write", "goal": "Write it"}, {"name": "sort", "title": "Sort", "goal": "Sort it"}]});
    let task = server.post(&ana, "/v1/team/assign", &task).is(200).json()["tasks"][0].clone();
    // It took a task before a person gave it its place.
    let held = server.post(&reader, "/v1/team/claim", &json!({"task": task})).is(200).json()["held"].clone();
    let in_tools = server.tool(&reader, "claim", &json!({})).unwrap()["held"].clone();
    seat(&server, &ana, "agents/reader", "place = \"sees\"\n");
    let ask =
        json!({"page": {"key": "notes/weekly", "version": 1}, "for": "agents/reader", "question": "Why?"});
    server.post(&ana, "/v1/team/ask_page", &ask).is(200);
    let all = |server: &Server| {
        server.post(&ana, "/v1/store/changed", &json!({"after": 0, "limit": 1000})).is(200).json()["records"]
            .clone()
    };
    let before = all(&server);

    let new = json!({"tasks": [{"name": "more", "title": "x", "goal": "x"}]});
    let artifact = json!([{"key": "notes/mine", "saw": null, "artifact": page}]);
    for (path, ask) in [
        ("push", json!({"artifacts": artifact})),
        ("push", json!({"held": held, "artifacts": artifact, "done": true, "note": "x"})),
        ("assign", new.clone()),
        ("claim", json!({"task": task})),
        ("renew", json!({"held": held})),
        ("ask", json!({"held": held, "question": "x"})),
        ("give_up", json!({"held": held, "note": "x"})),
        ("review", json!({"key": "notes/weekly", "saw": 1, "act": "comment", "text": "Hm"})),
        ("start", json!({"playbook": "none", "scope": "notes"})),
        ("query", json!({"tool": "plugins/none/lines", "question": "x"})),
        ("trigger", json!({"bundles": {}})),
    ] {
        server.post(&reader, &format!("/v1/team/{path}"), &ask).refused(403, "only_sees");
    }
    let views = json!({"in": "notes", "what": {"views": [{"id": "", "name": "All", "layout": "list"}]}});
    act(&server, &reader, "collection.change", &views).refused(403, "only_sees");
    let refused = server.post(&reader, "/v1/store/commit", &commit("notes/number", &json!(1), "proposed"));
    refused.refused(403, "forbidden");
    assert!(refused.text().contains("only sees"), "{}", refused.text());
    server.with(&reader, "PUT", &format!("/v1/files/{}", HELLO.1), HELLO.0).refused(403, "only_sees");

    let document = json!([{"key": "notes/mine", "title": "Mine", "markdown": "x"}]);
    for (tool, given) in [
        ("push", json!({"held": in_tools, "documents": document, "note": "x"})),
        ("assign", new),
        ("claim", json!({"task": task})),
        ("write", json!({"changes": [{"key": "notes/number", "value": 1, "kind": "asserted"}]})),
        ("hold", json!({"held": in_tools, "do": "renew"})),
        ("hold", json!({"held": in_tools, "do": "ask", "text": "x"})),
    ] {
        let refused = server.tool(&reader, tool, &given).unwrap_err().to_string();
        assert!(refused.contains("only sees"), "{tool}: {refused}");
    }

    let someone = Someone::logged_in(&server, &reader);
    someone.write("mine.md", "# Mine\n");
    someone.write("more.json", r#"[{"name": "more", "title": "x", "goal": "x"}]"#);
    for args in [
        vec!["artifact", "put", "notes/mine", "mine.md"],
        vec!["add", "notes/number", "--value", "1", "--kind", "asserted"],
        vec!["assign", "more.json"],
    ] {
        let done = someone.run(&args);
        assert!(!done.status.success() && err(&done).contains("only sees"), "{args:?}: {}", err(&done));
    }
    assert_eq!(all(&server), before, "something was stored");

    // It reads, and the question is for it.
    server.post(&reader, "/v1/store/get", &json!({"keys": ["notes/weekly"]})).is(200);
    let claimed = server.tool(&reader, "claim", &json!({})).unwrap();
    assert_eq!(claimed["goal"], "Why?", "{claimed}");
    let reply =
        json!({"held": claimed["held"], "do": "reply", "text": "Rain.", "rests_on": ["notes/weekly@1"]});
    server.tool(&reader, "hold", &reply).unwrap();
}

/// Scenario: agent-onboarding: Five results
#[test]
fn a_person_reads_the_first_results() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let writer = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let line = || -> Value {
        let all = server.post(&ana, "/v1/team/agents", &json!({})).is(200).json();
        all["agents"]
            .as_array()
            .unwrap()
            .iter()
            .find(|line| line["agent"] == "agents/writer")
            .unwrap()
            .clone()
    };
    let first = line();
    assert_eq!((&first["stands"], &first["quiet"]), (&json!("team"), &json!(true)), "{first}");
    let trial = json!({"agent": "agents/writer", "stands": {"trial": {"results": 1}}});
    server.post(&writer, "/v1/team/member", &trial).refused(403, "forbidden");
    let heard = line();
    assert!(heard["heard_at"].is_string() && heard["quiet"] == false, "{heard}");
    let set = server.post(&ana, "/v1/team/member", &trial).is(200).json();
    assert_eq!(set["trial"]["decide"], false, "{set}");

    let task = json!({"tasks": [{"name": "write", "title": "Write", "goal": "Write it"}]});
    server.post(&ana, "/v1/team/assign", &task).is(200);
    let claimed = server.tool(&writer, "claim", &json!({})).unwrap();
    let how = claimed["hand_in"].as_str().unwrap();
    assert!(how.contains("on trial") && how.contains("draft"), "{claimed}");
    let someone = crate::commands::Someone::logged_in(&server, &writer);
    let more = json!({"tasks": [{"name": "more", "title": "More", "goal": "Write more"}]});
    server.post(&ana, "/v1/team/assign", &more).is(200);
    let folder = someone.json(&["pull"])["folder"].as_str().unwrap().to_owned();
    let words = std::fs::read_to_string(std::path::Path::new(&folder).join("TASK.md")).unwrap();
    assert!(words.contains("on trial") && words.contains("draft"), "{words}");
    let document = json!([{"key": "notes/plan", "title": "Plan", "markdown": "Short"}]);
    let push = json!({"held": claimed["held"], "documents": document, "note": "x", "done": true});
    let draft = server.tool(&writer, "push", &push).unwrap()["written"][0]["key"].clone();
    assert_eq!(line()["trial"]["good"], 0);
    let found = || server.tool(&ana, "find", &json!({"words": "plan"})).unwrap().to_string();
    assert!(!found().contains("notes/plan") && !found().contains("sys/drafts"), "{}", found());
    server
        .post(&ana, "/v1/team/review", &json!({"key": draft, "saw": 1, "act": "approve", "text": ""}))
        .is(200);
    assert!(found().contains("notes/plan"), "{}", found());
    let one_of_one = json!({"results": 1, "good": 1, "sent_back": 0, "decide": true});
    assert_eq!(line()["trial"], one_of_one);

    // It is taken in, and this is undone: the count is where it was.
    let place = |who: &str, ask: Value| crate::actions::act(&server, who, "member.place", &ask);
    let taken = place(&ana, json!({"agent": "agents/writer", "stands": "team"})).is(200).json();
    assert_eq!((&taken["decided"], &taken["trial"]), (&json!(2), &Value::Null), "{taken}");
    let undo = json!({"agent": "agents/writer", "undo": 2});
    place(&writer, undo.clone()).refused(403, "forbidden");
    place(&ana, json!({"agent": "agents/writer", "undo": 2, "good": 1})).refused(400, "unknown_name");
    let back = place(&ana, undo.clone()).is(200).json();
    assert_eq!((&back["decided"], &back["trial"]), (&json!(3), &one_of_one), "{back}");
    place(&ana, undo).refused(409, "conflict");
    assert_eq!(line()["trial"], one_of_one);
}

/// Scenario: agent-onboarding: The first decision about an agent is undone
#[test]
fn an_agent_whose_first_decision_is_undone_works_again() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let writer = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let place = |ask: Value| crate::actions::act(&server, &ana, "member.place", &ask);
    let claim = || server.post(&writer, "/v1/team/claim", &json!({}));
    let out = place(json!({"agent": "agents/writer", "stands": "out"})).is(200).json();
    assert_eq!(out["decided"], 1, "{out}");
    assert_ne!(claim().status, 200, "it is out");
    let back = place(json!({"agent": "agents/writer", "undo": 1})).is(200).json();
    assert_eq!((&back["stands"], &back["decided"]), (&json!("team"), &json!(2)), "{back}");
    claim().is(200);
    place(json!({"agent": "agents/writer", "undo": 1})).refused(409, "conflict");
}

/// Scenario: page-questions: Nobody is there
#[test]
fn a_question_says_that_its_agent_is_not_there() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let reader = folder.key("acme", "agents/reader", "work").1;
    let server = folder.serve();
    server.write(&ana, "notes/weekly", &json!("Sales fell."), "supported").is(200);
    let ask =
        json!({"page": {"key": "notes/weekly", "version": 1}, "for": "agents/reader", "question": "Why?"});
    server.post(&ana, "/v1/team/ask_page", &ask).is(200);
    let shown = || {
        server.post(&ana, "/v1/team/under", &json!({"page": "notes/weekly"})).is(200).json()["questions"][0]
            .clone()
    };
    let before = shown();
    assert_eq!(
        (&before["quiet"], &before["stage"], &before["heard_at"]),
        (&json!(true), &json!("ready"), &Value::Null)
    );
    server.post(&reader, "/v1/team/inbox", &json!({})).is(200);
    assert_eq!(shown()["quiet"], false);
}
