//! The browser part of the app writes the shape of a few answers by hand. Each is compared here with a real answer.

use std::collections::BTreeSet;

use serde_json::{Map, Value, json};

use crate::client::{Folder, Server};
use crate::keys::origin;
use crate::people::sign_in;

/// TypeScript checks these samples against its types, and we compare them with what the server says.
const SAMPLES: &str = include_str!("../../../../web/client/shapes.test.ts");

/// What kinds of values are where, without the values.
fn shape(value: &Value) -> Value {
    match value {
        Value::Null => json!("nothing"),
        Value::Bool(_) => json!("yes or no"),
        Value::Number(_) => json!("number"),
        Value::String(_) => json!("words"),
        Value::Array(all) => {
            let kinds: BTreeSet<String> = all.iter().map(|one| shape(one).to_string()).collect();
            json!(kinds)
        }
        Value::Object(all) => {
            all.iter().map(|(name, one)| (name.clone(), shape(one))).collect::<Map<_, _>>().into()
        }
    }
}

fn samples() -> Value {
    let inner = SAMPLES.split_once("/* samples */").unwrap().1.split_once("/* end */").unwrap().0;
    serde_json::from_str(inner).expect("the samples are written as JSON")
}

fn answers(server: &Server, key: &str) -> Value {
    let cookie = sign_in(server, key);
    let origin = origin(&server.address);
    let headers = [("Cookie", cookie.as_str()), origin[0], ("Content-Type", "application/json")];
    let ask = |method: &str, path: &str, body: &Value| {
        let body = if method == "GET" { String::new() } else { body.to_string() };
        server.ask(method, path, &headers, body.as_bytes())
    };
    let text = "---\nkind: green\nseen: [ana, ben]\nraw: {a: 1}\nleft:\n---\n\n# Zhu\n";
    let page =
        json!({"key": "teas/zhu", "artifact": {"_artifact": {"title": "Zhu", "body": {"markdown": text}}}});
    server.post(key, "/v1/team/push", &json!({"artifacts": [page]})).is(200);
    let set = |was: &str, now: &str| {
        ask("POST", "/api/page/field", &json!({"key": "teas/zhu", "name": "kind", "was": was, "now": now}))
    };
    json!({
        "changes": ask("POST", "/v1/team/changed", &json!({"since": 0, "limit": 200, "wait": 15})).is(200).json(),
        "head": ask("GET", "/api/activity?since=9007199254740991", &Value::Null).is(200).json(),
        "me": ask("GET", "/v1/me", &Value::Null).is(200).json(),
        "page": ask("GET", "/api/page?key=teas/zhu", &Value::Null).is(200).json(),
        "field": set("green", "black").is(200).json(),
        "refused": set("green", "white").is(409).json(),
    })
}

/// If the server changes one of these, the browser has to change with it.
#[test]
fn the_shapes_that_the_browser_knows_are_those_of_real_answers() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let (known, real) = (samples(), answers(&server, &key));
    for (name, real) in real.as_object().unwrap() {
        let (known, now) = (shape(&known[name]), shape(real));
        assert_eq!(known, now, "`{name}` in web/client/shapes.test.ts. The server says {real:#}");
    }
    assert_eq!(known.as_object().unwrap().len(), real.as_object().unwrap().len());
}
