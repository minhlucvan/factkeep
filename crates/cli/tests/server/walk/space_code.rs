//! A space handed in as files, read and decided in Today, and the four commands over a folder.
//!
//! The Today part runs on a real server in a real browser. The folder part runs the built program over a store on disk,
//! so that what a person reads and what the files say are the same end to end.

use std::fs;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use serde_json::{Value, json};
use tempfile::TempDir;

use super::frame::Tab;
use crate::client::factkeep;

fn page(title: &str, body: &Value) -> Value {
    json!({"value": {"_artifact": {"title": title, "body": body}}, "kind": "derived"})
}

fn beside(limit: u64) -> Value {
    page(
        "Views",
        &json!({"json": {"format": 3, "properties": [
            {"id": "p-1", "name": "Stock", "field": "stock", "type": "number", "max": limit},
            {"id": "p-2", "name": "Color", "field": "color", "type": "words"}]}}),
    )
}

fn run_cli(here: &Path, envs: &[(&str, &str)], args: &[&str]) -> (i32, Value) {
    let mut command = factkeep(args);
    command.arg("--json").current_dir(here).stdin(Stdio::null());
    for (name, value) in envs {
        command.env(name, value);
    }
    let done = command.output().unwrap();
    let text = if done.stdout.is_empty() { &done.stderr } else { &done.stdout };
    (done.status.code().unwrap(), serde_json::from_slice(text).unwrap())
}

fn edit(file: &Path, from: &str, to: &str) {
    let text = fs::read_to_string(file).unwrap();
    assert!(text.contains(from), "{from} in\n{text}");
    fs::write(file, text.replace(from, to)).unwrap();
}

const VIEW: &str = r#"# What Ana looks at each morning.
view = 1
title = 'What to order'

[read.low]
kind = "variety"
only = [ { property = 'Stock', test = "under", value = 100 } ]
fields = ["title", "Stock"]   # the number that counts

[[show]]
look = "table"
rows = "low"
"#;

const MANDATE: &str = "covers = { from = [\"agents\"] }\nuntil = \"2027-06-30\"\n";

fn keep_file(here: &Path, text: &str) -> Value {
    let hash = factkeep_team::files::Hash::of(text.as_bytes()).to_string();
    let folder = here.join("facts.db.files").join(&hash[..2]);
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(&hash), text).unwrap();
    json!({"sha256": hash, "size": text.len()})
}

fn folder(title: &str, files: &[(&str, &str)], here: &Path) -> Value {
    let all: serde_json::Map<String, Value> =
        files.iter().map(|(name, text)| ((*name).to_owned(), keep_file(here, text))).collect();
    page(title, &json!({"folder": all}))
}

/// The folder of a space with a kind, a view and a mandate, and the hand-in of what changes there.
fn space_commands_end_to_end() {
    let temp = TempDir::new().unwrap();
    let here = temp.path();
    assert_eq!(run_cli(here, &[], &["init", "--store", "sqlite://facts.db"]).0, 0);
    let batch = json!([
        {"key": "types/variety", "set": page("Variety", &json!({"markdown": "What we grow.\n"}))},
        {"key": "types/variety/collection.views", "set": beside(100)},
    ]);
    fs::write(here.join("batch.json"), batch.to_string()).unwrap();
    assert_eq!(run_cli(here, &[], &["apply", "batch.json", "--store", "sqlite://facts.db"]).0, 0);
    assert_eq!(run_cli(here, &[], &["space", "get", "nursery", "--store", "sqlite://facts.db"]).0, 0);
    let folders = json!([
        {"key": "views/to-order", "set": folder("What to order", &[("README.md", "# What to order\n"), ("view.toml", VIEW)], here)},
        {"key": "mandates/small-orders", "set": folder("Small orders", &[("README.md", "# Small orders\n"), ("mandate.toml", MANDATE)], here)},
    ]);
    fs::write(here.join("folders.json"), folders.to_string()).unwrap();
    assert_eq!(run_cli(here, &[], &["apply", "folders.json", "--store", "sqlite://facts.db"]).0, 0);
    let (code, said) = run_cli(here, &[], &["space", "get", "nursery", "--store", "sqlite://facts.db"]);
    assert_eq!(code, 0, "{said}");
    let view = here.join("nursery/views/to-order/view.toml");
    let mandate = here.join("nursery/mandates/small-orders/mandate.toml");
    assert_eq!(fs::read_to_string(&view).unwrap(), VIEW);
    assert_eq!(fs::read_to_string(&mandate).unwrap(), MANDATE);
    edit(&view, "# What Ana", "# What Bo");
    edit(&here.join("nursery/mandates/small-orders/README.md"), "# Small", "# Tiny");
    let agent = [("FACTKEEP_AGENT", "writer")];
    let person = [("FACTKEEP_PERSON", "ana")];
    let (code, said) = run_cli(
        here,
        &agent,
        &["space", "hand-in", "A view and a mandate", "nursery", "--store", "sqlite://facts.db"],
    );
    let on = said["hand_in"]["key"].as_str().unwrap().to_owned();
    assert_eq!(code, 0, "{said}");
    let (code, shown) = run_cli(here, &person, &["space", "show", &on, "--store", "sqlite://facts.db"]);
    assert_eq!(code, 0, "{shown}");
    let says: String = shown["differs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["says"].as_str().unwrap_or_default())
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        says.contains("The view What to order changes") && says.contains("asks for its own yes"),
        "{says}"
    );
    let word = shown["shown"].as_str().unwrap();
    let (code, said) =
        run_cli(here, &person, &["space", "yes", &on, "--shown", word, "--store", "sqlite://facts.db"]);
    assert_eq!(code, 0, "{said}");
    assert_eq!(run_cli(here, &[], &["space", "get", "nursery", "--store", "sqlite://facts.db"]).0, 0);
    assert!(fs::read_to_string(&view).unwrap().contains("# What Bo"));
    assert_eq!(
        fs::read_to_string(here.join("nursery/mandates/small-orders/README.md")).unwrap(),
        "# Tiny orders\n"
    );
    let (code, said) = run_cli(here, &[], &["space", "check", "nursery", "--store", "sqlite://facts.db"]);
    assert_eq!((code, &said["wrong"], &said["differs"]), (0, &json!([]), &json!([])), "{said}");
}

/// Scenario: space-code: It waits in Today
/// Scenario: space-code: The yes
/// Scenario: space-code: There and back
#[test]
#[ignore = "it needs a browser"]
fn a_space_is_handed_in_and_decided_in_today() {
    let (mut tab, address) = Tab::in_a_new_space("Nursery");
    let writer = tab.door.folder().key(&address, "agents/writer", "work").1;
    let kind = "title = \"Order\"\n\n[[property]]\nname = \"Supplier\"\ntype = \"words\"\n";
    let rules = "[[rule]]\nsays = \"Ask what is quiet\"\nwhen = { quiet_days = 7 }\n\
                 then = { tell = \"Is it still open?\", for = \"people/ana\" }\n";
    let ask = json!({
        "title": "Orders, with a rule",
        "got": {},
        "here": {
            "types/order/kind.toml": kind,
            "types/order/README.md": "What people ordered.\n",
            "types/order/rules.toml": rules,
        },
    });
    let done = tab.post_as(&writer, "/v1/do/hand_in.begin", &ask);
    let on = done["hand_in"]["key"].as_str().unwrap().to_owned();
    // A person sees one line in Today, opens it, reads what will be different, and says yes once.
    let row = "[...document.querySelectorAll('#main li')].find((it) => it.textContent.includes('wants to change how the space is built') && it.textContent.includes('Orders, with a rule'))";
    tab.go("/today", &format!("!!{row}"));
    tab.run(&format!("{row}.querySelector('a').click()"));
    tab.until(
        "[...document.querySelectorAll('button')].some((it) => it.checkVisibility() && it.textContent.trim().startsWith('Yes'))",
    );
    tab.until("document.body.innerText.includes('A new kind: Order')");
    assert_eq!(
        tab.run("document.body.innerText.includes('Acts by itself') || document.body.innerText.includes('Look closely')"),
        json!(true),
        "a rule is marked as something that acts by itself"
    );
    tab.run(
        "[...document.querySelectorAll('button')].find((it) => it.checkVisibility() && it.textContent.trim().startsWith('Yes')).click()",
    );
    let mut ended = Value::Null;
    for _ in 0..80 {
        let one = tab.get(&format!("/v1/hand-in?key={on}"));
        if one["ended"]["how"] == "yes" {
            ended = one;
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(ended["ended"]["how"], "yes", "the yes was stored");
    let page = tab.post("/v1/store/get", &json!({"keys": ["types/order"], "at": "latest"}));
    assert!(page.to_string().contains("Order"), "{page}");
    tab.ends_clean();
    space_commands_end_to_end();
}
