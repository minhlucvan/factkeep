//! One line of a page changes without sending all of it, and a file says what it is.

use std::fs;

use serde_json::{Value, json};

use crate::client::Folder;
use crate::commands::{Someone, both, err};
use crate::people::sign_in;

const PAGE: &str = "# May\n\nBasil sold 440 pots.\nMint sold 120 pots.\n";
const EDIT: &[&str] = &["artifact", "edit", "reports/may", "--saw"];

fn read(someone: &Someone, key: &str) -> String {
    let into = someone.work.join("read");
    let _ = fs::remove_file(&into);
    someone.json(&["artifact", "get", key, "--into", "read"]);
    fs::read_to_string(into).unwrap()
}

/// Scenario: team-commands: An agent changes two lines
#[test]
fn an_agent_changes_two_lines() {
    for team in both() {
        let agent = &team.works;
        agent.write("may.md", PAGE);
        agent.json(&["artifact", "put", "reports/may", "may.md"]);
        let pairs =
            ["1", "--old", "440", "--new", "443", "--old", "Mint sold", "--new", "- Mint gave\n  and"];
        let output = agent.run(&[EDIT, &pairs].concat());
        assert!(output.status.success(), "{}", err(&output));
        let said = String::from_utf8(output.stdout).unwrap();
        let lines: Vec<&str> = said.lines().collect();
        assert_eq!(lines[0], "reports/may  version 2  written");
        assert_eq!(lines[1], "line 3: \"440\" is now \"443\"");
        assert_eq!(lines[2], r#"line 4: "Mint sold" is now "- Mint gave\n  and""#);
        assert!(!said.contains("# May"), "it does not print the page: {said}");
        assert_eq!(
            read(agent, "reports/may"),
            PAGE.replace("440", "443").replace("Mint sold", "- Mint gave\n  and")
        );

        // The same as JSON, which also takes words away.
        let given = json!([{"old": "443", "new": "444"}, {"old": "# May\n\n", "new": ""}]).to_string();
        let output = agent.type_in(&[EDIT, &["2", "--edits", "-", "--json"]].concat(), &given);
        assert!(output.status.success(), "{}", err(&output));
        let said: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(said["written"], json!([{"key": "reports/may", "version": 3}]));
        assert_eq!(said["edited"][0]["changes"][0], json!({"line": 1, "old": "443", "new": "444"}));
        assert!(read(agent, "reports/may").starts_with("Basil sold 444"));

        let refused = agent.refused_in(&agent.work, &[EDIT, &["2", "--old", "a", "--new", "b"]].concat());
        assert_eq!(refused["code"], "conflict");
        assert!(refused["message"].as_str().unwrap().contains("is at 3, not 2"), "{refused}");
        let refused = agent.refused_in(&agent.work, &[EDIT, &["3", "--old", "pots", "--new", ""]].concat());
        assert_eq!(refused["code"], "invalid", "it stands there twice: {refused}");
    }
}

/// Scenario: team-commands: An agent changes two lines
#[test]
fn an_edit_in_a_task_names_its_claim() {
    for team in both() {
        team.asks.write("tasks.json", r#"[{"name": "may", "title": "May", "goal": "Count."}]"#);
        team.asks.json(&["assign", "tasks.json"]);
        let agent = &team.works;
        agent.write("may.md", PAGE);
        agent.json(&["artifact", "put", "reports/may", "may.md"]);
        let held = agent.json(&["claim"])["claimed"]["held"].clone();
        let claim = |held: &Value| format!("{}@{}", held["task"].as_str().unwrap(), held["claim"]);
        let edit = ["1", "--old", "440", "--new", "443", "--claim", &claim(&held)];
        let done = agent.json(&[EDIT, &edit].concat());
        assert_ne!(done["held"], held, "it says which claim to name from now on");
        let task = agent.json(&["get", held["task"].as_str().unwrap()]);
        assert!(task.to_string().contains(r#""outputs":[{"key":"reports/may","version":2}]"#), "{task}");
        let edit = ["2", "--old", "120", "--new", "121", "--claim", &claim(&done["held"])];
        let output = agent.run(&[EDIT, &edit].concat());
        let said = String::from_utf8(output.stdout).unwrap();
        assert!(said.contains("Name the claim from now on as --claim sys/tasks/"), "{said}");

        // A folder of the task has the page as a file, and would not know of an edit beside it.
        let task = held["task"].as_str().unwrap();
        agent.json(&["pull", task, "--into", "job"]);
        let claim = agent.json(&["get", task])["facts"][0]["version"].to_string();
        let edit = ["3", "--old", "121", "--new", "122", "--claim", &format!("{task}@{claim}")];
        let refused = agent.refused_in(&agent.work.join("job"), &[EDIT, &edit].concat());
        assert!(refused["message"].as_str().unwrap().contains("factkeep push"), "{refused}");
    }
}

/// Scenario: team-commands: An agent looks before it writes
#[test]
fn an_agent_looks_before_it_writes() {
    for team in both() {
        let agent = &team.works;
        agent.write("may.md", PAGE);
        agent.json(&["artifact", "put", "reports/may", "may.md"]);
        let edit = [EDIT, &["1", "--old", "440", "--new", "443"]].concat();
        let look = [&edit[..], &["--dry-run"]].concat();
        let said = String::from_utf8(agent.run(&look).stdout).unwrap();
        assert_eq!(said, "reports/may  version 2  would be written\nline 3: \"440\" would be \"443\"\n");
        assert_eq!(agent.json(&look)["dry_run"], true);
        assert_eq!(read(agent, "reports/may"), PAGE);
        agent.json(&edit);
        assert_eq!(agent.refused_in(&agent.work, &look)["code"], "conflict");
    }
}

/// Scenario: team-commands: A pair is not whole
#[test]
fn a_pair_that_is_not_whole_sends_nothing() {
    for team in both() {
        let agent = &team.works;
        agent.write("may.md", PAGE);
        agent.json(&["artifact", "put", "reports/may", "may.md"]);
        agent.write("edits.json", r#"[{"old": "440", "new": "443"}]"#);
        agent.write("odd.json", r#"[{"old": "440", "now": "443"}]"#);
        for args in [
            &["1", "--old", "440", "--new", "443", "--old", "120"][..],
            &["1", "--old", "440", "--new", "443", "--edits", "edits.json"],
            &["1", "--edits", "odd.json"],
            &["1", "--edits", "none.json"],
            &["1"],
        ] {
            let output = agent.run(&[EDIT, args].concat());
            assert_eq!(output.status.code(), Some(2), "{args:?}");
            let said = err(&output);
            let help = "factkeep artifact edit reports/may --saw 1 --old 'old words' --new 'new words'";
            assert!(said.contains(help) || args.contains(&"none.json"), "{args:?}: {said}");
        }
        agent.json(&[EDIT, &["1", "--edits", "edits.json"]].concat());
        assert_eq!(read(agent, "reports/may"), PAGE.replace("440", "443"));
    }
}

fn push(more: &Value) -> Value {
    let mut push = json!({"held": null});
    push.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    push
}

/// What one line of a large page costs. `cargo test -p factkeep --test server costs -- --nocapture` shows the numbers.
#[test]
fn one_line_of_a_large_page_costs_little() {
    let folder = Folder::new();
    let key = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let rows: Vec<String> =
        (0..4_400).map(|row| format!("Pot {row:04} stands in the green house, row {row:04}.")).collect();
    let page = rows.join("\n");
    assert!((195_000..215_000).contains(&page.len()), "{}", page.len());
    let whole = |saw: Option<u64>, text: &str| {
        let artifact = json!({"_artifact": {"title": "Pots", "body": {"markdown": text}}});
        push(&json!({"artifacts": [{"key": "reports/pots", "saw": saw, "artifact": artifact}]}))
    };
    server.post(&key, "/v1/team/push", &whole(None, &page)).is(200);
    let edits = json!([{"old": "Pot 2000 stands in the green house", "new": "Pot 2000 stands outside"}]);
    let small = push(&json!({"edits": [{"key": "reports/pots", "saw": 1, "edits": edits}]}));
    let answer = server.post(&key, "/v1/team/push", &small).is(200);
    assert_eq!(answer.json()["edited"][0]["changes"][0]["line"], 2001);
    let again = whole(Some(2), &page);
    let answer_again = server.post(&key, "/v1/team/push", &again).is(200);
    let (sent, got) = (small.to_string().len(), answer.body.len());
    let (sent_whole, got_whole) = (again.to_string().len(), answer_again.body.len());
    println!(
        "page {} bytes. An edit sends {sent} and gets {got}. The whole page sends {sent_whole} and gets {got_whole}",
        page.len()
    );
    assert!(sent < 300 && got < 400, "{sent} {got}");
    assert!(sent_whole > 200_000);
    server.post(&who_reads(&folder), "/v1/team/push", &small).refused(403, "forbidden");
}

fn who_reads(folder: &Folder) -> String {
    folder.key("acme", "agents/reader", "read").1
}

const SHEET: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

/// Scenario: artifacts: A sheet is stored and downloaded
#[test]
fn a_sheet_is_stored_and_downloaded_as_one() {
    let folder = Folder::new();
    let key = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let agent = Someone::logged_in(&server, &key);
    let cookie = sign_in(&server, &folder.key("acme", "people/ana", "approve").1);
    let large = vec![b'x'; (8 << 20) + 1];
    let word = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
    let slides = "application/vnd.openxmlformats-officedocument.presentationml.presentation";
    for (name, bytes, media) in [
        ("may.xlsx", &b"PK"[..], SHEET),
        ("Order.DOCX", b"PK", word),
        ("deck.pptx", b"PK", slides),
        ("bill.pdf", b"%PDF", "application/pdf"),
        ("large.xlsx", &large, SHEET),
        ("odd.bin", b"PK", "application/octet-stream"),
    ] {
        fs::write(agent.work.join(name), bytes).unwrap();
        let place = format!("files/{}", name.split('.').next().unwrap().to_lowercase());
        agent.json(&["artifact", "put", &place, name]);
        let stored = agent.json(&["get", &place]);
        assert!(stored.to_string().contains(&format!(r#""media":"{media}""#)), "{stored}");
        let get = |path: &str| server.ask("GET", path, &[("Cookie", &cookie)], b"");
        let mut answer = get(&format!("/api/content?key={place}&version=1"));
        if bytes.len() > 100 {
            let elsewhere = answer.is(303).header("location").unwrap().to_owned();
            answer = get(&elsewhere);
        }
        let answer = answer.is(200);
        assert_eq!(answer.header("content-type"), Some(media), "{name}");
        assert_eq!(answer.header("content-disposition"), Some("attachment"));
        assert_eq!(answer.header("x-content-type-options"), Some("nosniff"));
        assert!(answer.body == bytes);
        let seen = get(&format!("/api/artifact?key={place}")).is(200).json();
        assert_eq!(seen["file"]["show"], "none", "nothing opens it");
    }
    // The address of the bytes gives no other type than one from our list.
    let sha = "2d711642b726b04401627ca9fbac32f5c8530fb1903cc4db02258717921a4881";
    fs::write(agent.work.join("x.bin"), b"x").unwrap();
    agent.json(&["artifact", "put", "files/x", "x.bin"]);
    for (kind, sent) in [
        ("?as=html", "application/octet-stream"),
        ("?as=pdf", "application/pdf"),
        ("", "application/octet-stream"),
    ] {
        let answer = server.with(&key, "GET", &format!("/v1/files/{sha}{kind}"), b"").is(200);
        assert_eq!(answer.header("content-type"), Some(sent), "{kind}");
    }
}
