//! What agents learned, over the tools and the routes of a server.

use serde_json::{Value, json};

use crate::client::{Folder, Server};

const HERE: &str = "prices/playbooks/ask-first";

fn learned() -> Value {
    json!({"key": HERE, "title": "Ask first", "when": "Two bills differ", "do": "Ask which one counts",
        "why": "The older one was wrong", "ends_if": "There is one bill"})
}

fn claim(server: &Server, person: &str, agent: &str, name: &str) -> Value {
    let task =
        json!({"name": name, "title": name, "goal": "Do it", "scope": "prices", "needs_playbook": true});
    server.tool(person, "assign", &json!({"tasks": [task]})).unwrap();
    server.tool(agent, "claim", &json!({})).unwrap()
}

/// Scenario: playbooks: An agent writes down what it learned
/// Scenario: playbooks: Another agent works in the same scope
/// Scenario: playbooks: A result is approved
#[test]
fn an_agent_with_only_tools_learns() {
    let folder = Folder::new();
    let writer = folder.key("acme", "agents/writer", "work").1;
    let reader = folder.key("acme", "agents/reader", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();

    let claimed = claim(&server, &person, &writer, "one");
    assert!(claimed.get("playbooks").is_none(), "{claimed}");
    assert!(claimed["hand_in"].as_str().unwrap().contains("playbook"), "{claimed}");
    let push = |held: &Value, more: Value| {
        let mut push = json!({"held": held, "note": "x", "done": true});
        push.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        push
    };
    let refused = server.tool(&writer, "push", &push(&claimed["held"], json!({}))).unwrap_err();
    assert!(refused["message"].as_str().unwrap().contains("needs a playbook"), "{refused}");
    let mut empty = learned();
    empty["ends_if"] = json!("");
    let refused = server.tool(&writer, "push", &push(&claimed["held"], json!({"learned": [empty]})));
    assert!(refused.unwrap_err()["message"].as_str().unwrap().contains("`ends_if`"));
    server.tool(&writer, "push", &push(&claimed["held"], json!({"learned": [learned()]}))).unwrap();

    // It comes to its writer only, with its words and its record.
    let claimed = claim(&server, &person, &writer, "two");
    let given = &claimed["playbooks"]["given"][0];
    assert_eq!((&given["playbook"], &given["approved"]), (&json!(format!("{HERE}@1")), &json!(false)));
    assert_eq!((&given["do"], &given["judged"]), (&json!("Ask which one counts"), &json!(0)));
    let may = json!([{"key": "prices/may", "title": "May", "markdown": "Words"}]);
    let more = json!({"used": [given["playbook"]], "documents": may});
    server.tool(&writer, "push", &push(&claimed["held"], more)).unwrap();
    assert!(claim(&server, &person, &reader, "three").get("playbooks").is_none());

    // A program that uses the routes gets the same.
    let judge = |key: &str| {
        server.post(&person, "/v1/team/review", &json!({"key": key, "saw": 1, "act": "approve"})).is(200)
    };
    judge("prices/may");
    judge(HERE);
    let task = json!({"tasks": [{"name": "four", "title": "Four", "goal": "Do it", "scope": "prices"}]});
    server.post(&person, "/v1/team/assign", &task).is(200);
    let claimed = server.post(&reader, "/v1/team/claim", &json!({})).is(200).json();
    let given = &claimed["playbooks"][0];
    assert_eq!(
        (&given["key"], &given["approved"], &given["helped"]),
        (&json!(HERE), &json!(true), &json!(1))
    );
    assert_eq!(given["playbook"]["when"], "Two bills differ");
    let used = json!({"held": claimed["held"], "used": [{"key": HERE, "version": 9}], "note": "x"});
    server.post(&reader, "/v1/team/push", &used).refused(400, "invalid");
    let list = server.post(&reader, "/v1/team/playbooks", &json!({"scope": "prices"})).is(200).json();
    assert_eq!(
        (&list["playbooks"][0]["reach"], &list["playbooks"][0]["judged"]),
        (&json!("proven"), &json!(1))
    );
}
