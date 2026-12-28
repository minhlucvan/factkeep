//! A name that is not there: the refusal says which one, of what kind, and what is near.

use serde_json::{Value, json};

use crate::actions::act;
use crate::bundles::{BEST, Shop, TOOL};
use crate::client::{Answer, Folder, Server};
use crate::commands::Someone;
use crate::reads::look;

fn page(text: &str) -> Value {
    json!({"_artifact": {"title": "Page", "body": {"markdown": text}}})
}

#[track_caller]
fn unknown(answer: &Answer, status: u16, kind: &str, name: &str, nearest: &[&str]) {
    answer.refused(status, "unknown_name");
    let said = answer.json();
    assert_eq!((&said["kind"], &said["name"]), (&json!(kind), &json!(name)), "{said}");
    assert_eq!(said["nearest"], json!(nearest), "{said}");
    let words = said["message"].as_str().unwrap();
    assert!(words.contains(&format!("`{name}`")), "{words}");
    assert!(nearest.iter().all(|near| words.contains(&format!("`{near}`"))), "{words}");
}

struct World {
    server: Server,
    agent: String,
    other: String,
    approver: String,
    manager: String,
    _folder: Folder,
}

impl World {
    fn new() -> Self {
        let folder = Folder::new();
        let agent = folder.key("acme", "agents/writer", "work").1;
        let other = folder.key("beta", "people/bo", "approve").1;
        let manager = folder.key("acme", "people/cy", "manage").1;
        let approver = folder.key("acme", "people/ana", "approve").1;
        let server = folder.serve();
        for (key, text) in [
            ("reports/cafe", "Coffee"),
            ("teas/ash", "---\nstatus: Open\nstock: 5\n---\nx\n"),
            ("teas/elm", "---\nstatus: Later\nGröße: 3\n---\nx\n"),
        ] {
            server.write(&agent, key, &page(text), "proposed").is(200);
        }
        server.write(&other, "plans/secret", &page("Ours"), "proposed").is(200);
        Self { server, agent, other, approver, manager, _folder: folder }
    }

    fn look(&self, what: &str) -> Answer {
        look(&self.server, &self.agent, what)
    }

    fn act(&self, action: &str, ask: &Value) -> Answer {
        act(&self.server, &self.agent, action, ask)
    }

    fn rows(&self, view: &Value) -> Answer {
        self.server.post(&self.agent, "/v1/ask/rows", &json!({"in": "teas", "view": view}))
    }
}

/// Scenario: one-interface: A letter is wrong
/// Scenario: one-interface: Accents and capitals
#[test]
fn a_property_a_view_and_a_choice() {
    let all = World::new();
    let only = json!([{"field": "staus", "test": "is", "value": "Open"}]);
    unknown(
        &all.rows(&json!({"name": "V", "layout": "table", "only": only})),
        404,
        "property",
        "staus",
        &["status"],
    );
    unknown(
        &all.rows(&json!({"name": "V", "layout": "board", "by": "stok"})),
        404,
        "property",
        "stok",
        &["stock"],
    );
    unknown(
        &all.rows(&json!({"name": "V", "layout": "board", "by": "colour"})),
        404,
        "property",
        "colour",
        &[],
    );
    unknown(
        &all.rows(&json!({"name": "V", "layout": "table", "hide": ["grosse"]})),
        404,
        "property",
        "grosse",
        &["Größe"],
    );
    // A page of now has it, so it is there, whatever a person described.
    all.rows(&json!({"name": "V", "layout": "board", "by": "stock"})).is(200);

    let views = json!({"in": "teas", "what": {"views": [{"id": "", "name": "Low", "layout": "table"}]}});
    let saw = all.act("collection.change", &views).is(200).json()["saw"].clone();
    unknown(&all.look("rows?in=teas&view=Lwo"), 404, "view", "Lwo", &["Low"]);
    let choice = json!({"in": "teas", "saw": saw, "what": {"choice": {"property": "field:status", "choice": "Opne", "word": "Now"}}});
    unknown(&all.act("collection.change", &choice), 404, "choice", "Opne", &["Open"]);
}

#[test]
fn an_action_a_field_and_a_word() {
    let all = World::new();
    unknown(&all.act("task.asign", &json!({})), 404, "action", "task.asign", &["task.assign"]);
    unknown(&all.act("eat", &json!({})), 404, "action", "eat", &[]);
    unknown(&all.act("page.save", &json!({"key": "x", "txet": "x"})), 400, "field", "txet", &["text"]);
    unknown(&all.look("page?kye=teas/ash"), 400, "field", "kye", &["key"]);
    let few = json!({"in": "teas", "wrods": "x"});
    unknown(&all.server.post(&all.agent, "/v1/ask/rows", &few), 400, "field", "wrods", &["words"]);
    unknown(&all.look("page?key=teas/ash&form=editer"), 400, "choice", "editer", &["editor"]);
    // Whoever writes a name with odd signs in it reads it as it was, and nothing else comes from it.
    let odd = json!({"`, expected `text": 1});
    unknown(&all.act("page.save", &odd), 400, "field", "`, expected `text", &[]);
    let add = |path: &str| {
        let ask = json!({"nmae": "Mine"}).to_string();
        all.server.with(&all.manager, "POST", path, ask.as_bytes())
    };
    unknown(&add("/v1/do/space.add"), 400, "field", "nmae", &["name"]);
    add("/v1/spaces").refused(400, "invalid");
    // The older addresses say what they always said.
    all.server.post(&all.agent, "/v1/team/assign", &json!({"tsaks": []})).refused(400, "invalid");
    all.server.post(&all.agent, "/v1/none", &json!({})).refused(404, "not_found");
}

#[test]
fn a_page() {
    let all = World::new();
    unknown(&all.look("page?key=reports/caef"), 404, "page", "reports/caef", &["reports/cafe"]);
    unknown(&all.look("page/versions?key=teas/ahs"), 404, "page", "teas/ahs", &["teas/ash"]);
    let save = json!({"key": "teas/ahs", "saw": 1, "text": "x"});
    unknown(&all.act("page.save", &save), 404, "page", "teas/ahs", &["teas/ash"]);
    // A new page may have any name that is free, also one that is near.
    all.act("page.save", &json!({"key": "teas/ahs", "text": "x"})).is(200);
    for name in ["aa", "ab", "ac", "ad"] {
        all.act("page.save", &json!({"key": format!("notes/{name}"), "text": "x"})).is(200);
    }
    let three = ["notes/aa", "notes/ab", "notes/ac"];
    unknown(&all.look("page?key=notes/ax"), 404, "page", "notes/ax", &three);
}

/// Scenario: one-interface: An address that no page can have
#[test]
fn a_page_with_an_address_that_cannot_be() {
    let all = World::new();
    let cannot = |answer: &Answer, name: &str, nearest: &[&str]| {
        unknown(answer, 404, "page", name, nearest);
        assert!(answer.text().contains("no page can have the address"), "{}", answer.text());
    };
    let near = ["reports/cafe"];
    for read in ["page?", "page/versions?", "page/made?", "page/content?", "page/file?version=1&path=a&"] {
        cannot(&all.look(&format!("{read}key=reports/caf%C3%A9")), "reports/café", &near);
    }
    cannot(&all.look("page?key=Reports/Cafe"), "Reports/Cafe", &near);
    for (action, mut ask) in [
        ("page.decide", json!({"saw": 1, "act": "approve"})),
        ("page.comment", json!({"saw": 1, "text": "x"})),
        ("page.still_right", json!({"saw": 1, "moved": []})),
        ("page.trash", json!({"saw": 1})),
        ("page.restore", json!({"saw": 1})),
        ("page.set", json!({"name": "a", "was": null, "now": null})),
        ("page.look", json!({"now": {}})),
        ("page.show", json!({"version": 1})),
    ] {
        ask["key"] = json!("Reports/Café");
        let key = all.server.post(&all.approver, &format!("/v1/do/{action}"), &ask);
        cannot(&key, "Reports/Café", &near);
    }
    // One page of another space is as near as none.
    let hidden = all.look("page?key=plans/Secret");
    cannot(&hidden, "plans/Secret", &[]);
    let nowhere = all.look("page?key=plans/Zzzzzz");
    assert_eq!(hidden.text().replace("Secret", "Zzzzzz"), nowhere.text());
    // A new page is not looked for, and its address is still wrong.
    all.act("page.save", &json!({"key": "reports/café", "text": "x"})).refused(400, "invalid");
}

/// Scenario: one-interface: A name of another space
#[test]
fn nothing_is_said_of_another_space() {
    let all = World::new();
    look(&all.server, &all.other, "page?key=plans/secret").is(200);
    let hidden = all.look("page?key=plans/secre");
    unknown(&hidden, 404, "page", "plans/secre", &[]);
    unknown(&all.look("page?key=plans/secret"), 404, "page", "plans/secret", &[]);
    let nowhere = all.look("page?key=plans/zzzzz");
    assert_eq!(hidden.text().replace("secre", "zzzzz"), nowhere.text());
}

#[test]
fn a_tool() {
    let mut shop = Shop::new();
    shop.computer = Someone::logged_in(&shop.server, &shop.ana);
    shop.hand_in(None, "", BEST);
    let ask = |tool: &str| {
        act(&shop.server, &shop.planner, "tool.ask", &json!({"tool": tool, "question": "What?"}))
    };
    // It is there and waits for a yes, so it is not unknown.
    ask(TOOL).refused(400, "invalid");
    shop.judge(1, "approve");
    ask(TOOL).is(200);
    unknown(&ask(&format!("{TOOL}s")), 404, "tool", &format!("{TOOL}s"), &[TOOL]);
}
