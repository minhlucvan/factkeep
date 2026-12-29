//! Documents in parts, over HTTP and by the command line, on a server and on a file.

use std::fs;

use serde_json::{Value, json};

use crate::client::Folder;
use crate::commands::{both, err};

/// Invented, and made by openpyxl: May, with a chart.
const SALES: &[u8] = include_bytes!("../../../office/tests/files/by-openpyxl.xlsx");
/// Invented, and long enough to look like one.
const KEY: &str = "sk-ant-invented0invented0invented0";

/// Scenario: agent-documents: A cell
#[test]
fn a_workbook_is_read_and_changed_by_the_command_line() {
    for team in both() {
        let agent = &team.works;
        fs::write(agent.work.join("may.xlsx"), SALES).unwrap();
        agent.json(&["artifact", "put", "sales/may", "may.xlsx"]);
        let card = agent.run(&["artifact", "read", "sales/may"]);
        assert!(card.status.success(), "{}", err(&card));
        let card = String::from_utf8(card.stdout).unwrap();
        assert!(card.starts_with("sales/may  version 1  ") && card.contains("May!A1"), "{card}");

        let edit = ["artifact", "edit", "sales/may", "--saw", "1", "--cell", "May!B7", "--value", "443"];
        let done = agent.run(&edit);
        assert!(done.status.success(), "{}", err(&done));
        let said = String::from_utf8(done.stdout).unwrap();
        assert!(said.contains("sales/may  version 2  written\nMay!B7: "), "{said}");
        let read = |key: &str| agent.json(&["artifact", "read", key, "May!B7"]);
        assert!(read("sales/may")["text"].as_str().unwrap().contains("443"));
        // The version before is as it was.
        let old = read("sales/may@1");
        assert_eq!(old["version"], 1);
        assert!(!old["text"].as_str().unwrap().contains("443"), "{old}");

        // `"7"` in quotes and `007` are words, and nothing is written if one of the two does not fit.
        let given = json!([{"cell": "May!A2", "value": "007"}, {"cell": "June!A1", "value": 1}]).to_string();
        let refused = agent.type_in(&["artifact", "edit", "sales/may", "--saw", "2", "--edits", "-"], &given);
        assert!(!refused.status.success() && err(&refused).contains("edit 2 of 2"), "{}", err(&refused));
        assert_eq!(agent.json(&["artifact", "read", "sales/may"])["version"], 2);
        let uneven = ["artifact", "edit", "sales/may", "--saw", "2", "--cell", "May!B7"];
        assert!(
            agent.refused_in(&agent.work, &uneven)["message"].as_str().unwrap().contains("--value 0 times")
        );
    }
}

/// Scenario: agent-documents: One file of several
#[test]
fn one_file_of_a_folder_is_read_and_changed() {
    for team in both() {
        let agent = &team.works;
        fs::create_dir(agent.work.join("tea")).unwrap();
        agent.write("tea/app.js", "const tea = 4\n");
        agent.write("tea/index.html", "<p>Tea</p>\n");
        agent.json(&["artifact", "put", "apps/tea", "tea"]);
        let card = agent.json(&["artifact", "read", "apps/tea"]);
        let files: Vec<&str> =
            card["parts"].as_array().unwrap().iter().filter_map(|part| part["file"].as_str()).collect();
        assert_eq!(files, ["app.js", "index.html"], "{card}");
        let edit =
            ["artifact", "edit", "apps/tea", "--saw", "1", "--file", "app.js", "--old", "4", "--new", "5"];
        let done = agent.json(&edit);
        assert_eq!(done["edited"][0]["changes"][0]["file"], "app.js", "{done}");
        let now = agent.json(&["artifact", "read", "apps/tea", "lines 1-1", "--file", "app.js"]);
        assert!(now["text"].as_str().unwrap().contains("tea = 5"), "{now}");
    }
}

/// Scenario: agent-documents: A key in a new document
#[test]
fn a_document_with_a_key_does_not_come_in() {
    for team in both() {
        let agent = &team.works;
        agent.write("shop.md", &format!("# Shop\n\n{KEY}\n"));
        let refused = agent.refused_in(&agent.work, &["artifact", "put", "shop", "shop.md"]);
        let said = refused["message"].as_str().unwrap();
        assert!(said.contains("line 3") && !refused.to_string().contains("invented0"), "{refused}");
        // A PDF comes in, and the answer says that nobody can look into it.
        agent.write("offer.pdf", "%PDF-1.7 invented");
        let done = agent.json(&["artifact", "put", "offer", "offer.pdf"]);
        assert_eq!((&done["unseen"][0]["key"], &done["written"][0]["version"]), (&json!("offer"), &json!(1)));
    }
}

/// Scenario: agent-documents: A page in parts
#[test]
fn a_part_is_read_over_http_with_the_right_to_read() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let reader = folder.key("acme", "people/guest", "read").1;
    let other = folder.key("beta", "agents/writer", "work").1;
    let server = folder.serve();
    let page =
        json!({"_artifact": {"title": "Plan", "body": {"markdown": "# Tea\n\nFour.\n\n# Milk\n\nTwo.\n"}}});
    let push = json!({"artifacts": [{"key": "plan", "artifact": page}]});
    server.post(&agent, "/v1/team/push", &push).is(200);
    let ask = |key: &str, ask: Value| server.post(key, "/v1/ask/document", &ask);
    for key in [&agent, &reader] {
        let read = ask(key, json!({"key": "plan", "part": "# Milk"})).is(200).json();
        let text = read["text"].as_str().unwrap();
        assert!(text.contains("Two.") && !text.contains("Four."), "{read}");
        assert_eq!((&read["version"], &read["title"]), (&json!(1), &json!("Plan")));
    }
    // Another space has no such page, and a part that means nothing says what to write.
    ask(&other, json!({"key": "plan"})).is(404);
    let wrong = ask(&agent, json!({"key": "plan", "part": "page 3"})).is(400).json();
    assert!(wrong.to_string().contains("lines"), "{wrong}");
    let missing = ask(&agent, json!({"key": "plan", "part": "# Mlik"})).is(400).json();
    assert!(missing.to_string().contains("# Milk"), "{missing}");
}
