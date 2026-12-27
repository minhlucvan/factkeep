//! What the server says of itself, and whether it is true.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::client::Folder;

/// The description as it is stored in the repository.
pub fn stored() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/openapi.json");
    let text = fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_slice(&text).unwrap()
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
