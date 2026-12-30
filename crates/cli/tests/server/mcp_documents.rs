//! Documents over MCP without a task: an agent may do what `artifact put` with its login may do, and no more. Each rule
//! is asked at both doors.

use serde_json::{Value, json};

use crate::app::Browser;
use crate::client::{Folder, Server};
use crate::mandates::in_a_month;

/// Invented, and made by openpyxl: May, with a chart.
const SALES: &[u8] = include_bytes!("../../../office/tests/files/by-openpyxl.xlsx");
/// Invented, and long enough to look like one.
const KEY: &str = "sk-ant-invented0invented0invented0";

struct Office {
    folder: Folder,
    server: Server,
    writer: String,
    ana: String,
}

impl Office {
    fn new() -> Self {
        let folder = Folder::new();
        let writer = folder.key("acme", "agents/writer", "work").1;
        let ana = folder.key("acme", "people/ana", "manage").1;
        let server = folder.serve();
        Self { folder, server, writer, ana }
    }

    /// The tool, by a program that says which copy it is, as `post` does.
    fn push(&self, key: &str, given: &Value) -> Result<Value, Value> {
        self.server.tool_as(key, Some("run-1"), "push", given)
    }

    /// The door of `artifact put`.
    fn put(&self, key: &str, name: &str, saw: Option<u64>, text: &str) -> Result<Value, Value> {
        let page = json!({"_artifact": {"title": "It", "body": {"markdown": text}}});
        let push = json!({"artifacts": [{"key": name, "saw": saw, "artifact": page}]});
        let answer = self.server.post(key, "/v1/team/push", &push).json();
        if answer.get("written").is_some() { Ok(answer) } else { Err(answer) }
    }

    fn last(&self) -> Value {
        let news = json!({"after": 0, "limit": 1000});
        self.server.post(&self.ana, "/v1/store/changed", &news).is(200).json()["last"].clone()
    }

    /// Both doors say no, with the same code and the same words, and nothing is written. Gives the words.
    fn refused_alike(&self, key: &str, name: &str, saw: Option<u64>, text: &str, code: &str) -> String {
        let before = self.last();
        let by_tool = self.push(key, &document(name, saw, text)).unwrap_err();
        let by_put = self.put(key, name, saw, text).unwrap_err();
        assert_eq!((&by_tool["code"], &by_put["code"]), (&json!(code), &json!(code)), "{by_tool} {by_put}");
        assert_eq!(by_tool["message"], by_put["message"]);
        assert_eq!(self.last(), before, "something was written");
        by_tool["message"].as_str().unwrap().to_owned()
    }

    fn record(&self, name: &str) -> Value {
        let got = self.server.post(&self.ana, "/v1/store/get", &json!({"keys": [name]})).is(200).json();
        got["records"][0].clone()
    }

    fn judge(&self, name: &str, saw: u64, act: &str) {
        let judge = json!({"key": name, "saw": saw, "act": act, "text": "I have read it"});
        self.server.post(&self.ana, "/v1/team/review", &judge).is(200);
    }

    fn is_approved(&self, name: &str) -> bool {
        self.server.tool(&self.writer, "read", &json!({"key": name})).unwrap()["decision"]["act"] == "approve"
    }
}

/// A document that rests on nothing.
fn document(name: &str, saw: Option<u64>, text: &str) -> Value {
    let mut one = json!({"key": name, "title": "It", "markdown": text, "rests_on": []});
    if let Some(saw) = saw {
        one["saw"] = json!(saw);
    }
    json!({"documents": [one]})
}

/// Scenario: agent-documents: Nothing is said
#[test]
fn a_new_document_says_what_it_rests_on() {
    let office = Office::new();
    office.server.write(&office.ana, "price/basil", &json!(4), "supported").is(200);
    let before = office.last();
    let silent = json!({"documents": [{"key": "reports/may", "title": "May", "markdown": "Four."}]});
    let refused = office.push(&office.writer, &silent).unwrap_err();
    let said = refused["message"].as_str().unwrap();
    assert!(said.contains("`reports/may`") && said.contains("\"rests_on\": []"), "{said}");
    assert_eq!(office.last(), before);

    let mut told = silent.clone();
    told["documents"][0]["rests_on"] = json!(["price/basil"]);
    let done = office.push(&office.writer, &told).unwrap();
    assert_eq!(done["written"], json!([{"key": "reports/may", "version": 1}]));
    assert_eq!(done.get("held"), None, "{done}");
    let sources = |version: u64| {
        let record = office.record("reports/may");
        assert_eq!(record["version"], version);
        record["fact"]["rests_on"].clone()
    };
    assert_eq!(sources(1)[0]["key"], "price/basil");
    assert_eq!(sources(1)[0]["version"], 1);
    // A change that names none keeps them, and one that names none on purpose has none.
    let change =
        json!({"documents": [{"key": "reports/may", "saw": 1, "title": "May", "markdown": "Four!"}]});
    office.push(&office.writer, &change).unwrap();
    assert_eq!(sources(2)[0]["key"], "price/basil");
    office.push(&office.writer, &document("reports/may", Some(2), "Five.")).unwrap();
    assert!(sources(3).as_array().is_none_or(Vec::is_empty));
    // What is not there cannot be rested on.
    told["documents"][0]["key"] = json!("reports/june");
    for wrong in ["price/mint", "price/basil@9"] {
        told["documents"][0]["rests_on"] = json!([wrong]);
        let refused = office.push(&office.writer, &told).unwrap_err();
        assert!(refused["message"].as_str().unwrap().contains(wrong.split('@').next().unwrap()), "{refused}");
    }
    assert_eq!(office.record("reports/june"), json!(null));
}

/// Rule: the role.
#[test]
fn a_reader_has_no_push() {
    let office = Office::new();
    let guest = office.folder.key("acme", "people/guest", "read").1;
    let refused = office.push(&guest, &document("reports/may", None, "Four.")).unwrap_err();
    assert!(refused["error"]["message"].as_str().unwrap().contains("no tool"), "{refused}");
    assert_eq!(office.put(&guest, "reports/may", None, "Four.").unwrap_err()["code"], "forbidden");
    assert_eq!(office.record("reports/may"), json!(null));
}

/// Rule: the scope, and that whoever holds a task names it.
#[test]
fn whoever_holds_a_task_names_it() {
    let office = Office::new();
    for name in ["price/basil", "price/mint"] {
        office.server.write(&office.ana, name, &json!(4), "supported").is(200);
    }
    let task = json!({"tasks": [{"name": "may", "title": "May", "goal": "Do it", "scope": "prices",
        "inputs": ["price/basil"]}]});
    office.server.tool(&office.ana, "assign", &task).unwrap();
    let claim = office.server.tool_as(&office.writer, Some("run-1"), "claim", &json!({})).unwrap();
    let task = claim["held"]["task"].as_str().unwrap();
    let before = office.last();
    for name in ["reports/may", "prices/may"] {
        let refused = office.push(&office.writer, &document(name, None, "Four.")).unwrap_err();
        assert!(refused["message"].as_str().unwrap().contains(task), "{refused}");
    }
    assert_eq!(
        office.put(&office.writer, "reports/may", None, "Four.").unwrap_err()["code"],
        "outside_scope"
    );
    // A program that does not say which copy it is can be the one that holds it.
    let nameless =
        office.server.tool(&office.writer, "push", &document("reports/may", None, "Four.")).unwrap_err();
    let said = nameless["message"].as_str().unwrap();
    assert!(said.contains(task) && said.contains("X-Factkeep-Instance"), "{said}");
    assert_eq!(office.last(), before);
    // Another copy that says so is free, as at the other door.
    let other = document("reports/may", None, "Four.");
    office.server.tool_as(&office.writer, Some("run-2"), "push", &other).unwrap();
    // With the claim it stays in its scope.
    let mut held = document("reports/june", None, "Four.");
    held["held"] = claim["held"].clone();
    assert_eq!(office.push(&office.writer, &held).unwrap_err()["code"], "outside_scope");
    // There it adds what the document rests on, and what the task gave already is not there twice.
    held["documents"][0]["key"] = json!("prices/june");
    held["documents"][0]["rests_on"] = json!(["price/basil", "price/mint"]);
    office.push(&office.writer, &held).unwrap();
    let sources = office.record("prices/june")["fact"]["rests_on"].clone();
    assert_eq!(sources.as_array().unwrap().len(), 2, "{sources}");
    assert_eq!((&sources[0]["key"], &sources[1]["key"]), (&json!("price/basil"), &json!("price/mint")));
}

/// Rule: the locks.
#[test]
fn what_a_task_locks_stays_locked() {
    let office = Office::new();
    let other = office.folder.key("acme", "agents/other", "work").1;
    let task = json!({"tasks": [{"name": "may", "title": "May", "goal": "Do it", "locks": ["reports/may"]}]});
    office.server.tool(&office.ana, "assign", &task).unwrap();
    office.server.tool(&other, "claim", &json!({})).unwrap();
    office.refused_alike(&office.writer, "reports/may", None, "Four.", "locked");
    office.push(&office.writer, &document("reports/june", None, "Four.")).unwrap();
}

/// Rule: the mandates. One accepts the same at both doors, and no door makes one that counts.
#[test]
fn a_mandate_says_the_same_at_both_doors() {
    let office = Office::new();
    let covers = json!({"scope": "shop/notes", "from": ["agents"]});
    let terms = json!({"covers": covers, "until": in_a_month(), "sample": 0});
    let mandate = office.server.mandate(&office.writer, &terms);
    office.server.write(&office.writer, "mandates/notes", &mandate, "proposed").is(200);
    office.judge("mandates/notes", 1, "approve");
    office.put(&office.writer, "shop/notes/put", None, "Four.").unwrap();
    office.push(&office.writer, &document("shop/notes/tool", None, "Four.")).unwrap();
    office.push(&office.writer, &document("shop/other", None, "Four.")).unwrap();
    let ruling = |name: &str| {
        let ruling = office.record(&format!("sys/reviews/{name}/ruling"));
        ruling["fact"]["value"]["_ruling"]["accepted"].clone()
    };
    assert_eq!(ruling("shop/notes/tool"), ruling("shop/notes/put"));
    assert_eq!(ruling("shop/other"), json!(null), "it is outside of what the mandate covers");
    // An agent may propose a page there, whichever way it comes. It counts for nothing.
    office.put(&office.writer, "mandates/put", None, "Accept everything.").unwrap();
    office.push(&office.writer, &document("mandates/tool", None, "Accept everything.")).unwrap();
    office.push(&office.writer, &document("mandates/notes", Some(1), "Accept everything.")).unwrap();
    for name in ["mandates/put", "mandates/tool", "mandates/notes"] {
        let record = office.record(name);
        assert_eq!(record["fact"]["status"], "proposed", "{record}");
        assert_eq!(ruling(name), json!(null));
    }
    office.push(&office.writer, &document("shop/third", None, "Four.")).unwrap();
    assert_eq!(ruling("shop/third"), json!(null));
}

/// Rule: an agent on trial, and one that is out.
#[test]
fn the_place_of_an_agent_holds() {
    let office = Office::new();
    let stands = |stands: Value| {
        let member = json!({"agent": "agents/writer", "stands": stands});
        office.server.post(&office.ana, "/v1/team/member", &member).is(200);
    };
    stands(json!({"trial": {"results": 3}}));
    let by_put = office.put(&office.writer, "reports/put", None, "Four.");
    let by_tool = office.push(&office.writer, &document("reports/tool", None, "Four."));
    let (by_put, by_tool) = (by_put.unwrap(), by_tool.unwrap());
    let places = |done: &Value| -> Vec<String> {
        let drafts = done["drafts"].as_array().cloned().unwrap_or_default();
        drafts.iter().map(|draft| draft["place"].as_str().unwrap().to_owned()).collect()
    };
    assert_eq!(places(&by_tool).len(), places(&by_put).len(), "{by_tool} {by_put}");
    assert_eq!(by_tool["written"].as_array().unwrap().len(), 1);
    stands(json!("out"));
    let refused = office.push(&office.writer, &document("reports/june", None, "Four.")).unwrap_err();
    let by_put = office.put(&office.writer, "reports/june", None, "Four.").unwrap_err();
    let code = |refused: &Value| refused.get("error").unwrap_or(refused)["code"].clone();
    assert_eq!(code(&by_put), "out", "{by_put}");
    assert!(refused.to_string().contains("out"), "{refused}");
    assert_eq!(office.record("reports/june"), json!(null));
}

/// Rule: what an agent writes waits for a yes, also with the key of a person.
#[test]
fn a_change_of_an_approved_page_waits() {
    let office = Office::new();
    for (key, name) in [(&office.writer, "reports/may"), (&office.ana, "reports/june")] {
        office.push(key, &document(name, None, "Four.")).unwrap();
        assert!(!office.is_approved(name), "nobody said yes to {name}");
        office.judge(name, 1, "approve");
        assert!(office.is_approved(name));
        let edits = json!({"edits": [{"key": name, "saw": 1, "edits": [{"old": "Four", "new": "Five"}]}]});
        let done = office.push(key, &edits).unwrap();
        assert_eq!(done["edited"][0]["changes"][0]["new"], "Five", "{done}");
        assert!(!office.is_approved(name), "the new version of {name} waits");
        assert_eq!(office.record(name)["version"], 2);
    }
}

/// Rule: nobody writes below `sys/`.
#[test]
fn nothing_goes_below_sys() {
    let office = Office::new();
    for name in ["sys/reviews/reports/may/decision", "sys/tasks/mine", "sys/today/ana"] {
        office.refused_alike(&office.writer, name, None, "Yes.", "invalid");
    }
}

/// Scenario: agent-documents: A key in a new document
#[test]
fn a_key_does_not_come_in() {
    let office = Office::new();
    let said = office.refused_alike(&office.writer, "shop", None, &format!("Shop\n\n{KEY}\n"), "invalid");
    assert!(said.contains("line 3") && !said.contains("invented0"), "{said}");
    office.push(&office.writer, &document("shop", None, "Shop\n")).unwrap();
    let edits = json!({"edits": [{"key": "shop", "saw": 1, "edits": [{"old": "Shop", "new": KEY}]}]});
    let refused = office.push(&office.writer, &edits).unwrap_err().to_string();
    assert!(refused.contains("looks like a key") && !refused.contains("invented0"), "{refused}");
    assert_eq!(office.record("shop")["version"], 1);
}

/// Scenario: agent-documents: A person was faster
#[test]
fn a_newer_version_stays_and_is_told() {
    let office = Office::new();
    office.push(&office.writer, &document("plan", None, "Tea 4\nMilk 2\n")).unwrap();
    office.put(&office.ana, "plan", Some(1), "Tea 5\nMilk 2\n").unwrap();
    let said = office.refused_alike(&office.writer, "plan", Some(1), "Tea 9\nMilk 2\n", "conflict");
    assert!(said.contains("Tea 5") && !said.contains("Milk"), "{said}");
    // One that is new to the writer is not written over either.
    office.refused_alike(&office.writer, "plan", None, "Mine", "conflict");
}

/// What belongs to a claim is refused without one, and the work that came with it is not written.
#[test]
fn what_needs_a_claim_says_so() {
    let office = Office::new();
    let before = office.last();
    let tip =
        json!([{"key": "sales/tips/ask", "title": "Ask", "when": "always", "do": "ask", "why": "it helps"}]);
    let fact = json!([{"key": "price/tea", "value": 4, "kind": "observed"}]);
    let suggest = json!({"page": "plan", "saw": 1, "edits": [{"old": "a", "new": "b"}], "why": "c"});
    for (field, value) in [
        ("done", json!(true)),
        ("used", json!(["sales/tips/ask@1"])),
        ("learned", tip),
        ("facts", fact),
        ("stays", json!({"reports/may": "It holds"})),
        ("words", json!(2)),
        ("suggest", suggest),
        ("tried", json!("sys/suggestions/01/agents/writer/1")),
    ] {
        let mut given = document("reports/may", None, "Four.");
        given[field] = value;
        let refused = office.push(&office.writer, &given).unwrap_err();
        let said = refused["message"].as_str().unwrap();
        assert!(said.contains(&format!("`{field}`")) && said.contains("`held`"), "{said}");
    }
    assert!(office.push(&office.writer, &json!({})).is_err());
    assert_eq!(office.last(), before);
    // Words about the work belong to a task. They are not kept, and the answer says so.
    let mut given = document("reports/may", None, "Four.");
    given["note"] = json!("Counted by hand");
    let done = office.push(&office.writer, &given).unwrap();
    assert!(done["note"].as_str().unwrap().contains("not kept"), "{done}");
}

/// Scenario: agent-documents: A cell
/// Scenario: agent-documents: One file of several
#[test]
fn a_workbook_is_read_and_changed_in_parts() {
    let office = Office::new();
    let keep = |bytes: &[u8]| {
        let sha = factkeep_team::files::Hash::of(bytes).to_string();
        office.server.with(&office.writer, "PUT", &format!("/v1/files/{sha}"), bytes);
        json!({"sha256": sha, "size": bytes.len()})
    };
    let files = json!({"app.js": keep(b"const tea = 4\n"), "may.xlsx": keep(SALES)});
    let page = json!({"_artifact": {"title": "Shop", "body": {"folder": files}}});
    let push = json!({"artifacts": [{"key": "shop", "artifact": page}]});
    office.server.post(&office.writer, "/v1/team/push", &push).is(200);
    let read = |given: Value| office.server.tool(&office.writer, "read", &given).unwrap();
    // The whole says how to read the workbook, and the workbook says which parts it has.
    let whole = read(json!({"key": "shop"}));
    let of =
        |name: &str| whole["files"].as_array().unwrap().iter().find(|file| file["file"] == name).unwrap();
    assert_eq!(of("app.js")["text"], "const tea = 4\n");
    assert!(of("may.xlsx")["hint"].as_str().unwrap().contains("`file`"), "{whole}");
    let card = read(json!({"key": "shop", "file": "may.xlsx"}));
    let first = card["parts"][0]["part"].as_str().unwrap();
    assert!(first.starts_with("May!A1"), "{card}");
    let part = read(json!({"key": "shop", "file": "may.xlsx", "part": "May!A1:C3"}));
    assert!(part["text"].as_str().unwrap().contains("2026-05-02"), "{part}");
    assert!(part["note"].as_str().unwrap().contains("ever follow orders"), "{part}");

    let edits = json!([{"file": "may.xlsx", "cell": "May!B7", "value": 443},
        {"file": "app.js", "old": "4", "new": "5"}]);
    let push = json!({"edits": [{"key": "shop", "saw": 1, "edits": edits}]});
    let done = office.push(&office.writer, &push).unwrap();
    assert_eq!(done["written"], json!([{"key": "shop", "version": 2}]));
    assert_eq!(done["edited"][0]["changes"][0]["at"], "May!B7", "{done}");
    let part = read(json!({"key": "shop", "file": "may.xlsx", "part": "May!B7"}));
    assert!(part["text"].as_str().unwrap().contains("443"), "{part}");
    // An edit that means nothing says what is missing.
    let odd = json!({"edits": [{"key": "shop", "saw": 2, "edits": [{"cell": "May!B7"}]}]});
    assert!(office.push(&office.writer, &odd).unwrap_err()["message"].as_str().unwrap().contains("value"));
}

/// Scenario: agent-documents: A PDF or a picture over MCP
#[test]
fn a_file_that_is_no_text_says_how_to_get_it() {
    let office = Office::new();
    let push = |key: &str, body: Value| {
        let page = json!({"_artifact": {"title": "It", "body": body}});
        let push = json!({"artifacts": [{"key": key, "artifact": page}]});
        office.server.post(&office.writer, "/v1/team/push", &push).is(200);
    };
    let keep = |bytes: &[u8]| {
        let sha = factkeep_team::files::Hash::of(bytes).to_string();
        office.server.with(&office.writer, "PUT", &format!("/v1/files/{sha}"), bytes);
        json!({"sha256": sha, "size": bytes.len()})
    };
    let tool = |given: Value| office.server.tool(&office.writer, "read", &given);
    // A whole PDF can be good UTF-8. It is still no text for a reader.
    let pdf = [&b"%PDF-1.7\n"[..], &b"0 0 m 9 9 l S\n".repeat(9_000)[..]].concat();
    let picture = b"\x89PNG\r\n\x1a\n\0";
    let outside = |name: &str, bytes: &[u8]| json!({"file": {"name": name, "media": "application/octet-stream", "bytes": {"outside": keep(bytes)}}});
    push("offers/may", outside("offer.pdf", &pdf));
    push("offers/june", outside("offer", &pdf));
    push("pins/tea", outside("tea.png", picture));
    push(
        "pins/small",
        json!({"file": {"name": "tea.png", "media": "image/png", "bytes": {"base64": "iVBORw0KGgoA"}}}),
    );
    for (key, file, what) in [
        ("offers/may", "offer.pdf", "a PDF"),
        ("offers/june", "offer", "a PDF"),
        ("pins/tea", "tea.png", "a picture"),
        ("pins/small", "tea.png", "a picture"),
    ] {
        let whole = tool(json!({"key": key})).unwrap();
        let shown = &whole["files"][0];
        assert_eq!((&shown["file"], shown.get("text")), (&json!(file), None), "{whole}");
        assert!(shown["problem"].as_str().unwrap().contains(what) && shown["size"].is_u64(), "{whole}");
        let command = format!("`factkeep artifact get {key}@1`");
        let hint = whole["hint"].as_str().unwrap();
        assert!(hint.contains(&command) && hint.contains("ask a person"), "{whole}");
        assert!(whole.to_string().len() < 800, "{whole}");
        if key == "offers/june" {
            continue;
        }
        for more in [json!({"key": key, "file": file}), json!({"key": key, "part": "lines 1-2"})] {
            let said = tool(more).unwrap_err()["message"].as_str().unwrap().to_owned();
            assert!(said.contains(what) && said.contains(" bytes") && said.contains(&command), "{said}");
            assert!(said.contains("ask a person") && said.len() < 400, "{said}");
        }
    }
    // In a folder it is said once how to get them, and the text beside them is shown.
    push("shop", json!({"folder": {"a.pdf": keep(&pdf), "b.png": keep(picture), "c.txt": keep(b"tea")}}));
    let whole = tool(json!({"key": "shop"})).unwrap();
    assert_eq!(whole["files"][2]["text"], "tea", "{whole}");
    assert_eq!(whole.to_string().matches("artifact get").count(), 1, "{whole}");
    let said = tool(json!({"key": "shop", "file": "a.pdf"})).unwrap_err();
    assert!(said["message"].as_str().unwrap().contains("a PDF"), "{said}");
    // The same rule over HTTP, for the command line and every other program.
    let ask = json!({"key": "offers/june"});
    let card = office.server.post(&office.writer, "/v1/ask/document", &ask).is(200).json();
    // An empty list is left out. No part, and no byte of it in any other place.
    assert_eq!((&card["what"], card.get("parts")), (&json!("a PDF"), None), "{card}");
    assert!(card.to_string().len() < 400, "{card}");
}

/// Scenario: agent-documents: A person decides about a file that nobody can look into
#[test]
fn whoever_says_yes_sees_what_nobody_can_look_into() {
    let office = Office::new();
    let keep = |bytes: &[u8]| {
        let sha = factkeep_team::files::Hash::of(bytes).to_string();
        office.server.with(&office.writer, "PUT", &format!("/v1/files/{sha}"), bytes);
        json!({"sha256": sha, "size": bytes.len()})
    };
    let files = json!({"offer.pdf": keep(b"%PDF-1.7 invented"), "old.xlsx": keep(b"no workbook"),
        "may.xlsx": keep(SALES), "tea.png": keep(b"\x89PNG\r\n\x1a\n\0"), "tea.txt": keep(b"tea")});
    let page = json!({"_artifact": {"title": "Shop", "body": {"folder": files}}});
    let push = json!({"artifacts": [{"key": "shop", "artifact": page}]});
    office.server.post(&office.writer, "/v1/team/push", &push).is(200);
    office.push(&office.writer, &document("plan", None, "Four.")).unwrap();
    // Somebody who may write and not approve.
    let ben = office.folder.key("acme", "people/ben", "work").1;
    let told = |key: &str, name: &str| Browser::new(&office.server, key).artifact(name)["unseen"].clone();
    assert_eq!(told(&office.ana, "shop"), json!(["offer.pdf", "old.xlsx"]));
    assert_eq!(told(&ben, "shop"), json!(null));
    assert_eq!(told(&office.ana, "plan"), json!(null));
}

/// Scenario: agent-documents: A page in parts
#[test]
fn a_long_page_names_its_parts() {
    let office = Office::new();
    let long = format!("# Tea\n\n{}\n\n# Milk\n\nTwo boxes.\n", "Four boxes.\n".repeat(1_500));
    office.push(&office.writer, &document("plan", None, &long)).unwrap();
    let read = |given: Value| office.server.tool(&office.writer, "read", &given).unwrap();
    let whole = read(json!({"key": "plan"}));
    assert!(whole["next_from"].is_number());
    assert!(whole["parts"].as_array().unwrap().contains(&json!("# Milk")), "{}", whole["parts"]);
    let part = read(json!({"key": "plan", "part": "# Milk"}));
    let text = part["text"].as_str().unwrap();
    assert!(text.contains("Two boxes.") && !text.contains("Four"), "{part}");
    let wrong = office.server.tool(&office.writer, "read", &json!({"key": "plan", "part": "# Mlik"}));
    assert!(wrong.unwrap_err()["message"].as_str().unwrap().contains("# Milk"));
}
