//! How a version was made, as it comes in over HTTP. A login never does.
use std::path::Path;

use serde_json::{Value, json};

use crate::client::{Folder, Server};

const LOGIN: &str = "Tr0ub4dor-7311";

fn commit(key: &str, made: &Value) -> Value {
    let fact = json!({"value": 1, "kind": "observed", "status": "proposed"});
    json!({"writes": [{"key": key, "fact": fact, "made": made}], "expected": [{"key": key}]})
}

/// Whether these bytes are in any file below.
fn is_in(folder: &Path, bytes: &[u8]) -> bool {
    std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()).any(|path| {
        if path.is_dir() {
            return is_in(&path, bytes);
        }
        std::fs::read(&path).is_ok_and(|all| all.windows(bytes.len()).any(|part| part == bytes))
    })
}

fn ways(server: &Server, key: &str, name: &str, made: &Value) -> [String; 3] {
    let plain = server.post(key, "/v1/store/commit", &commit(name, made));
    let fact = json!({"key": name, "set": {"value": 1, "kind": "observed"}, "made": made});
    let pushed = server.post(key, "/v1/team/push", &json!({"facts": [fact]}));
    let change = json!({"key": name, "value": 1, "kind": "observed", "made": made});
    let tool = server.tool(key, "write", &json!({"changes": [change]}));
    assert!((400..500).contains(&plain.status), "{}", plain.text());
    assert!((400..500).contains(&pushed.status), "{}", pushed.text());
    [plain.text(), pushed.text(), tool.unwrap_err().to_string()]
}

/// Scenario: recipes: A query holds a password
#[test]
fn a_login_in_a_recipe_comes_in_nowhere() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let address = format!("postgres://ana:{LOGIN}@db.shop.test/sales");
    let hash = "a".repeat(64);
    let named = [
        (
            "words",
            json!({"how": "query", "words": format!("psql {address} -c 'select 1'"), "ran": {"commit": 1}}),
        ),
        ("words", json!({"how": "formula", "words": format!("password: {LOGIN}")})),
        (
            "path",
            json!({"how": "script", "script": {"file": {"path": format!("run/password={LOGIN}"), "sha256": hash}}}),
        ),
        (
            "step",
            json!({"how": "step", "playbook": {"key": "playbooks/a", "version": 1}, "step": address, "run": "sys/runs/a"}),
        ),
    ];
    // Put where it does not belong, it is no better.
    let misplaced = [
        json!({"how": address, "words": "a"}),
        json!({"how": "query", "words": "a", "ran": address}),
        json!({"how": "query", "words": "a", "ran": {address.clone(): 1}}),
        json!({"how": "formula", "words": "a", address.clone(): 1}),
        json!(address),
    ];
    for key in [&agent, &person] {
        for (field, made) in &named {
            let [plain, pushed, tool] = ways(&server, key, "sales/total", made);
            for said in [&plain, &pushed] {
                assert!(said.contains(&format!("`{field}`")) && said.contains("sales/total"), "{said}");
            }
            assert!([plain, pushed, tool].iter().all(|said| !said.contains(LOGIN)));
        }
        for made in &misplaced {
            let said = ways(&server, key, "sales/total", made);
            assert!(said.iter().all(|said| !said.contains(LOGIN)), "{said:?}");
        }
        // Nor does one come along with a page that moves.
        server.write(key, "desk/own", &json!(1), "proposed");
        let mut to = commit("desk/new", &named[0].1);
        to["writes"][0]["from"] = json!("desk/own");
        to["expected"].as_array_mut().unwrap().push(json!({"key": "desk/own", "version": 1}));
        let said = server.post(key, "/v1/store/commit", &to);
        assert!(said.status >= 400 && said.text().contains("`words`"), "{}", said.text());
    }
    let found = server.post(&person, "/v1/store/get", &json!({"keys": ["sales/total", "desk/new"]})).json();
    assert_eq!(found["records"], json!([null, null]));
    assert!(server.log.lock().unwrap().iter().all(|line| !line.contains(LOGIN)));
    assert!(!is_in(Path::new(folder.text()), LOGIN.as_bytes()));
}

/// Scenario: recipes: Each kind comes back
#[test]
fn a_recipe_without_a_login_comes_back() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let query = json!({"how": "query", "words": "select sum(paid) from sales", "ran": {"commit": 1}});
    let formula = json!({"how": "formula", "words": "spend / days"});
    server.post(&agent, "/v1/store/commit", &commit("a", &query)).is(200);
    let fact = json!({"key": "b", "set": {"value": 1, "kind": "derived"}, "made": formula});
    server.post(&agent, "/v1/team/push", &json!({"facts": [fact]})).is(200);
    let found = server.post(&agent, "/v1/store/get", &json!({"keys": ["a", "b"]})).json();
    assert_eq!((&found["records"][0]["made"], &found["records"][1]["made"]), (&query, &formula));
}
