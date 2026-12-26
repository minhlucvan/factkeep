use serde_json::{Value, json};

use crate::client::{Folder, Server, mcp_headers};

fn names(server: &Server, key: &str) -> Vec<String> {
    let listed = server.rpc(key, "tools/list", &json!({})).is(200).json();
    let tools = listed["result"]["tools"].as_array().unwrap();
    tools.iter().map(|tool| tool["name"].as_str().unwrap().to_owned()).collect()
}

/// Scenario: mcp-over-http: A client connects with a key
#[test]
fn both_generations_of_clients_connect() {
    let folder = Folder::new();
    let key = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let who = json!({"name": "test", "version": "1"});
    let hello = json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": who});
    let hello = server.rpc(&key, "initialize", &hello).is(200);
    assert!(hello.header("mcp-session-id").is_none(), "{}", hello.head);
    let said = hello.json();
    assert!(said["result"]["instructions"].as_str().unwrap().contains("`claim`"), "{said}");
    let mut today = names(&server, &key);

    let new = |server: &Server, method: &str, name: &str, params: Value| {
        let mut params = params;
        params["_meta"] = json!({
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientInfo": who,
            "io.modelcontextprotocol/clientCapabilities": {},
        });
        let call = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
        let bearer = format!("Bearer {key}");
        let mut headers = mcp_headers(&bearer).to_vec();
        headers[3].1 = "2026-07-28";
        headers.push(("Mcp-Method", method));
        if !name.is_empty() {
            headers.push(("Mcp-Name", name));
        }
        server.ask("POST", "/mcp", &headers, call.to_string().as_bytes()).is(200).json()
    };
    new(&server, "server/discover", "", json!({}));
    let listed = new(&server, "tools/list", "", json!({}));
    let mut next: Vec<String> = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap().to_owned())
        .collect();
    today.sort();
    next.sort();
    assert_eq!(today, next);

    // Nobody says hello again after a new start.
    drop(server);
    let server = folder.serve();
    server.tool(&key, "find", &json!({})).unwrap();
    let found = new(&server, "tools/call", "find", json!({"name": "find", "arguments": {}}));
    assert_eq!(found["result"]["isError"], false, "{found}");
}

/// Scenario: mcp-over-http: A key may only read
#[test]
fn a_reader_sees_no_tool_that_writes() {
    let folder = Folder::new();
    let reader = folder.key("acme", "people/guest", "read").1;
    let server = folder.serve();
    assert_eq!(names(&server, &reader), ["inbox", "read", "find", "get", "explain", "history", "check"]);
    let given = json!({"changes": [{"key": "a", "value": 1, "kind": "observed"}]});
    let held = json!({"task": "sys/tasks/a", "claim": 1});
    for (tool, given) in [
        ("write", given),
        ("claim", json!({})),
        ("push", json!({"held": held, "note": "x"})),
        ("assign", json!({"tasks": []})),
        ("hold", json!({"held": held, "do": "renew"})),
    ] {
        let refused = server.tool(&reader, tool, &given).unwrap_err();
        assert!(refused["error"]["message"].as_str().unwrap().contains("no tool"), "{refused}");
    }
    assert_eq!(
        server.post(&reader, "/v1/store/scan", &json!({"page": {"limit": 9}})).json()["keys"],
        json!([])
    );
}

/// Scenario: mcp-over-http: The tools are few
#[test]
fn the_tools_are_short() {
    let folder = Folder::new();
    let key = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let listed = server.rpc(&key, "tools/list", &json!({})).json()["result"]["tools"].to_string();
    assert!(listed.len() < 10_000, "{} characters", listed.len());
    let hello = json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "t", "version": "1"}});
    let said = server.rpc(&key, "initialize", &hello).json()["result"]["instructions"].to_string();
    assert!(said.len() < 1_000, "{} characters", said.len());
}

/// Agents guess what a fact looks like if nobody shows it, and each wrong guess costs them a call.
#[test]
fn the_example_of_a_fact_works() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let tools = server.rpc(&agent, "tools/list", &json!({})).json()["result"]["tools"].clone();
    let push = tools.as_array().unwrap().iter().find(|tool| tool["name"] == "push").unwrap();
    let facts = &push["inputSchema"]["properties"]["facts"];
    assert_eq!(
        facts["items"]["properties"]["kind"]["enum"],
        json!(["observed", "extracted", "derived", "asserted"])
    );
    let told = facts["description"].as_str().unwrap();
    let example = &told[told.find('{').expect("no example")..=told.rfind('}').unwrap()];
    let example: serde_json::Value = serde_json::from_str(example).unwrap();

    let on = example["rests_on"][0].as_str().unwrap();
    server.write(&person, on, &json!(20), "supported").is(200);
    let task = json!({"tasks": [{"name": "one", "title": "One", "goal": "Do it"}]});
    server.post(&person, "/v1/team/assign", &task).is(200);
    let held = server.tool(&agent, "claim", &json!({})).unwrap()["held"].clone();
    server
        .tool(&agent, "push", &json!({"held": held, "facts": [example], "note": "x", "done": true}))
        .unwrap();
}

/// An agent did this in a trial, and the agents after it went on without the document.
#[test]
fn a_write_never_turns_a_document_into_a_plain_fact() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let log = |text: &str| json!({"_artifact": {"title": "Log", "body": {"markdown": text}}});
    server.write(&agent, "log", &log("one"), "proposed").is(200);
    let newest = || {
        let found = server.post(&agent, "/v1/store/get", &json!({"keys": ["log", "price"]})).is(200).json();
        found["records"].clone()
    };
    let before = newest();
    for key in [&agent, &person] {
        for value in [
            json!({"markdown": "one, two"}),
            json!("one, two"),
            json!(null),
            json!({"_artifact": {}, "a": 1}),
        ] {
            for dry_run in [false, true] {
                let change = json!({"key": "log", "saw": 1, "value": value, "kind": "derived"});
                let other = json!({"key": "price", "value": 1, "kind": "observed"});
                let given = json!({"changes": [other, change], "dry_run": dry_run});
                let refused = server.tool(key, "write", &given).unwrap_err();
                let said = refused["message"].as_str().unwrap();
                assert_eq!(refused["code"], "invalid", "{refused}");
                assert!(said.contains("`log` is a document") && said.contains("_artifact"), "{said}");
            }
        }
    }
    assert_eq!(newest(), before);

    // The refusal says that `get` shows the form to send.
    let shown = server.tool(&agent, "get", &json!({"keys": ["log"]})).unwrap();
    assert_eq!(shown["facts"][0]["value"], log("one"));

    // A document may still get a new text, or only another field.
    let next = json!({"changes": [{"key": "log", "saw": 1, "value": log("one, two"), "kind": "derived"}]});
    server.tool(&agent, "write", &next).unwrap();
    server
        .tool(&agent, "write", &json!({"changes": [{"key": "log", "saw": 2, "text": "What we did"}]}))
        .unwrap();
    let old = json!({"changes": [{"key": "log", "saw": 1, "value": log("three")}]});
    assert_eq!(server.tool(&agent, "write", &old).unwrap_err()["code"], "conflict");
    assert_eq!(newest()[0]["version"], 3);
    assert_eq!(newest()[0]["fact"]["value"], log("one, two"));
}
