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
