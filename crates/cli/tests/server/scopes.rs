//! Every way in keeps an agent in the scope of the task it holds: the tools, the routes, the remote store and the
//! command line, on a server and on a store in a file.

use serde_json::{Value, json};

use crate::client::{Answer, Folder, Server, commit};

fn scoped(name: &str, scope: &str) -> Value {
    json!({"name": name, "title": name, "goal": "Do it", "scope": scope})
}

fn page(server: &Server, person: &str, key: &str, text: &str) {
    let page = json!({"_artifact": {"title": "How we work", "body": {"markdown": text}}});
    server.write(person, key, &page, "supported").is(200);
}

fn refused(answer: &Answer) {
    answer.refused(403, "forbidden");
    is_outside(&answer.json()["message"]);
}

fn is_outside(message: &Value) {
    let message = message.as_str().unwrap();
    for part in ["`reports/may`", "`prices`", "\"scope\": \"reports\""] {
        assert!(message.contains(part), "{part} is not in {message}");
    }
}

/// Scenario: agent-tasks: A push reaches outside
#[test]
fn a_whole_task_with_a_scope() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    page(&server, &person, "how-we-work", "Say where a number is from.");
    let judge = json!({"key": "how-we-work", "saw": 1, "act": "approve"});
    server.post(&person, "/v1/team/review", &judge).is(200);
    page(&server, &person, "prices/how-we-work", "Prices are in EUR.");
    server.tool(&person, "assign", &json!({"tasks": [scoped("may", "prices/")]})).unwrap();

    assert_eq!(server.tool(&agent, "inbox", &json!({})).unwrap()["ready"][0]["scope"], "prices");
    let claimed = server.tool(&agent, "claim", &json!({})).unwrap();
    assert_eq!(claimed["scope"], "prices", "{claimed}");
    let pages = &claimed["how_we_work"]["pages"];
    assert_eq!(pages[0]["markdown"], "Say where a number is from.", "{claimed}");
    assert_eq!((&pages[0]["approved"], &pages[1]["approved"]), (&json!(true), &json!(false)));
    assert_eq!(pages[1]["key"], "prices/how-we-work");
    let push = |key: &str| {
        let documents = json!([{"key": key, "title": "May", "markdown": "Words"}]);
        json!({"held": claimed["held"], "note": "x", "documents": documents})
    };
    let refused = server.tool(&agent, "push", &push("reports/may")).unwrap_err();
    assert_eq!(refused["code"], "outside_scope", "{refused}");
    is_outside(&refused["message"]);

    // The plain tool for facts, which knows nothing of the claim.
    let fact = |key: &str| json!({"changes": [{"key": key, "value": 1, "kind": "observed"}]});
    let refused = server.tool(&agent, "write", &fact("reports/may")).unwrap_err();
    is_outside(&refused["message"]);
    server.tool(&agent, "write", &fact("prices/may")).unwrap();

    let next = json!({"held": claimed["held"], "tasks": [scoped("tell", "reports"),
        {"name": "same", "title": "Same", "goal": "Do it"}]});
    let made = server.tool(&agent, "assign", &next).unwrap();
    let board = server.post(&person, "/v1/team/board", &json!({"scope": "reports"})).json();
    assert_eq!((&board["total"], &board["lines"][0]["key"]), (&json!(1), &made["tasks"][0]), "{board}");
    let board = server.post(&person, "/v1/team/board", &json!({"scope": "prices"})).json();
    assert_eq!(board["total"], 2, "{board}");
}

/// The remote store and the routes. A program that gives another name with its commit is still the same one.
///
/// Scenario: agent-tasks: An agent leaves out its claim
#[test]
fn a_program_cannot_step_out_under_another_name() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    server.tool(&person, "assign", &json!({"tasks": [scoped("may", "prices")]})).unwrap();
    let claimed = server.post(&agent, "/v1/team/claim", &json!({})).is(200).json();
    assert_eq!(claimed["task"]["scope"], "prices", "{claimed}");
    let write = |by: Value| {
        let mut write = commit("reports/may", &json!(1), "proposed");
        write["by"] = by;
        write
    };
    for by in
        [json!({}), json!({"session": "other"}), json!({"agent": "agents/other"}), json!({"person": "ana"})]
    {
        refused(&server.post(&agent, "/v1/store/commit", &write(by)));
    }
    // Without a name it can be any program of this agent, so it counts as the agent.
    let bearer = format!("Bearer {agent}");
    let nameless = |path: &str, body: &Value| {
        server.ask("POST", path, &[("Authorization", &bearer)], body.to_string().as_bytes())
    };
    refused(&nameless("/v1/store/commit", &write(json!({"session": "run-2"}))));
    let artifact = json!({"_artifact": {"title": "May", "body": {"markdown": "Words"}}});
    let push = json!({"artifacts": [{"key": "reports/may", "artifact": artifact}]});
    is_outside(&nameless("/v1/team/push", &push).json()["message"]);
    is_outside(&server.post(&agent, "/v1/team/push", &push).json()["message"]);
    // Another program that says its name is free.
    let other = [("Authorization", &*bearer), ("X-Factkeep-Instance", "run-2")];
    server.ask("POST", "/v1/store/commit", &other, write(json!({})).to_string().as_bytes()).is(200);
}
