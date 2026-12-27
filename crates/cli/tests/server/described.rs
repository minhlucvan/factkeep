//! What the server says of itself, and whether it is true.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use factkeep_conformance::shapes::misfit_in;
use serde_json::{Value, json};

use crate::client::{Answer, Folder};

static STORED: LazyLock<Value> = LazyLock::new(stored);

/// The description as it is stored in the repository.
fn stored() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/openapi.json");
    let text = fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_slice(&text).unwrap()
}

/// Every answer that a test gets goes through here. The older addresses, which are not described, are passed over:
/// `cargo xtask check` has the list of them.
#[track_caller]
pub fn fits(method: &str, path: &str, answer: &Answer) {
    if let Some(problem) = misfit(&STORED, method, path, answer) {
        panic!("{method} {path} answers what docs/openapi.json does not say: {problem}\n{}", answer.text());
    }
}

/// Why an answer is not what the description says.
fn misfit(said: &Value, method: &str, path: &str, answer: &Answer) -> Option<String> {
    let path = path.split('?').next().unwrap_or_default();
    // The space in front changes nothing.
    let path = path.strip_prefix("/s/").and_then(|rest| rest.find('/').map(|at| &rest[at..])).unwrap_or(path);
    let same = |form: &str| {
        let (form, path) = (form.split('/'), path.split('/'));
        form.clone().count() == path.clone().count()
            && form.zip(path).all(|(form, part)| form == part || form.starts_with('{') && !part.is_empty())
    };
    let (_, route) = said["paths"].as_object()?.iter().find(|(form, _)| same(form))?;
    // Such a head never reaches an address. The connection refuses it by itself.
    if answer.status == 431 {
        return None;
    }
    // A question for the head alone gets the same answer without its body.
    let head = method == "HEAD";
    let action = &route[if head { "get".into() } else { method.to_ascii_lowercase() }];
    if action.is_null() {
        return None;
    }
    let Some(found) = action["responses"].get(answer.status.to_string()) else {
        return Some(format!("the status {} is not there", answer.status));
    };
    if head {
        return None;
    }
    if let Some(codes) = found["x-codes"].as_array() {
        let code = &answer.json()["code"];
        if !codes.contains(code) {
            return Some(format!("the code {code} is not there for {}", answer.status));
        }
    }
    let schema = &found["content"]["application/json"]["schema"];
    if schema.is_null() { None } else { misfit_in(said, schema, &answer.json()) }
}

/// Scenario: one-interface: Answers are what the description says
#[test]
fn an_answer_that_does_not_fit_is_noticed() {
    let answer = |status: u16, body: &Value| Answer {
        status,
        head: String::new(),
        body: body.to_string().into_bytes(),
    };
    let good = json!({"ok": true, "protocol": 1});
    let refusal = |code: &str| json!({"code": code, "message": "no"});
    for (method, path, status, body) in [
        ("GET", "/healthz", 200, good.clone()),
        ("GET", "/s/acme/v1/me?a=/b", 401, refusal("no_key")),
        ("GET", "/v1/files/abc", 404, refusal("not_found")),
        // The older ones are not described.
        ("POST", "/v1/team/inbox", 200, json!(["anything"])),
        ("POST", "/v1/spaces", 200, json!(["anything"])),
    ] {
        assert_eq!(misfit(&STORED, method, path, &answer(status, &body)), None, "{method} {path}");
    }
    for (path, status, body, why) in [
        ("/healthz", 200, json!({"ok": true}), "has no \"protocol\""),
        ("/healthz", 200, json!({"ok": true, "protocol": "1"}), "/protocol"),
        ("/healthz", 204, good, "the status 204"),
        ("/s/acme/v1/me", 401, refusal("no_kay"), "no_kay"),
        ("/v1/files/abc", 404, json!({"code": "not_found"}), "has no \"message\""),
    ] {
        let said = misfit(&STORED, "GET", path, &answer(status, &body)).unwrap_or_default();
        assert!(said.contains(why), "{path}: {said:?}");
    }
}

/// Scenario: one-interface: A program reads the description
#[test]
fn a_program_without_a_key_reads_it() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/yolanda", "approve").1;
    let server = folder.serve();
    server.write(&key, "zebra/stripes", &serde_json::json!("walnut"), "proposed").is(200);
    let answer = server.ask("GET", "/v1/openapi.json", &[], b"").is(200);
    assert_eq!(answer.header("content-type"), Some("application/json"));
    let said = answer.json();
    assert!(said["openapi"].as_str().unwrap().starts_with("3.1."), "{}", said["openapi"]);
    for private in ["people/yolanda", "zebra", "walnut", &server.address] {
        assert!(!answer.text().contains(private), "it has {private}");
    }
    assert_eq!(said, stored(), "the server says what the repository has");
    // Every space says the same, and says it to everybody.
    assert_eq!(server.ask("GET", "/s/other/v1/openapi.json", &[], b"").is(200).json(), said);
    let paths: BTreeSet<&str> = said["paths"].as_object().unwrap().keys().map(String::as_str).collect();
    for path in
        ["/healthz", "/v1/me", "/v1/store/commit", "/v1/files/{sha}", "/v1/join/wait", "/v1/openapi.json"]
    {
        assert!(paths.contains(path), "{path} is not in {paths:?}");
    }
}
