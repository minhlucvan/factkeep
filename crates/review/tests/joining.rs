//! The cases of `crates/core/tests/joining.json`, for the editor too. It gets each text as the document that the server
//! sends, so both sides hold the same rule.

use std::fs;
use std::path::Path;

use factkeep_review::to_editor;
use serde_json::{Value, json};

const FOR_THE_EDITOR: &str = "web/app/page/editor/joining.json";

#[test]
fn the_editor_has_the_same_cases() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cases = fs::read_to_string(root.join("crates/core/tests/joining.json")).unwrap();
    let cases: Vec<Value> = serde_json::from_str(&cases).unwrap();
    let parts = |text: &Value| to_editor(text.as_str().unwrap())["content"].clone();
    let texts = |case: &Value, names: &[&str]| -> serde_json::Map<String, Value> {
        names
            .iter()
            .filter(|name| case[**name].is_string())
            .map(|name| ((*name).into(), parts(&case[*name])))
            .collect()
    };
    let wanted = cases.iter().map(|case| {
        let mut one = texts(case, &["before", "mine", "theirs", "joined"]);
        one.insert("what".into(), case["what"].clone());
        if let Some(clashes) = case["clashes"].as_array() {
            let clashes: Vec<_> =
                clashes.iter().map(|clash| texts(clash, &["before", "mine", "theirs"])).collect();
            one.insert("clashes".into(), json!(clashes));
        }
        one
    });
    let wanted = json!(wanted.collect::<Vec<_>>());
    let has = fs::read_to_string(root.join(FOR_THE_EDITOR)).unwrap_or_default();
    if serde_json::from_str::<Value>(&has).ok().as_ref() != Some(&wanted) {
        let new = root.join("target/joining.json");
        fs::write(&new, format!("{}\n", serde_json::to_string_pretty(&wanted).unwrap())).unwrap();
        panic!(
            "the cases are others now: copy target/joining.json to {FOR_THE_EDITOR}, and run the tests of `web`"
        );
    }
}
