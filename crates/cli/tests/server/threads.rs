//! People talk about a page in the app, and agents that are named answer there.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Folder, Server};
use crate::commands::person;
use crate::reads::look;

const PAGE: &str = "shop/launch";

struct Shop {
    server: Server,
    ana: String,
    tom: String,
    stock: String,
    reader: String,
    stranger: String,
    _folder: Folder,
}

fn shop() -> Shop {
    let folder = Folder::new();
    let key = |space: &str, name: &str, role: &str| folder.key(space, name, role).1;
    let (ana, tom) = (key("acme", "people/ana", "approve"), key("acme", "people/tom", "work"));
    let (stock, reader) = (key("acme", "agents/stock", "work"), key("acme", "people/guest", "read"));
    let stranger = key("beta", "people/bo", "manage");
    let server = folder.serve();
    let page = json!({"_artifact": {"title": "The launch", "body": {"markdown": "We have 42 shops."}}});
    server.write(&ana, PAGE, &page, "supported").is(200);
    Shop { server, ana, tom, stock, reader, stranger, _folder: folder }
}

impl Shop {
    fn begins(&self, by: &str, text: &str, names: &[&str]) -> Value {
        let at = json!({"passage": {"quote": "42 shops", "before": "", "after": ""}});
        let ask = json!({"key": PAGE, "saw": 1, "text": text, "at": at, "mentions": names});
        act(&self.server, by, "thread.begin", &ask).is(200).json()
    }

    fn threads(&self, key: &str, resolved: bool) -> Value {
        look(&self.server, key, &format!("page/threads?page=shop%2Flaunch&resolved={resolved}"))
            .is(200)
            .json()
    }
}

/// Scenario: page-threads: A thread on marked words
/// Scenario: page-threads: An agent is named
/// Scenario: page-threads: A thread is resolved and opened again
#[test]
fn a_thread_goes_all_the_way() {
    let shop = shop();
    let begun = shop.begins(&shop.ana, "Is this still right?", &["agents/stock"]);
    let thread = &begun["thread"];
    let all = shop.threads(&shop.tom, false);
    let one = &all["threads"][0];
    assert_eq!((&one["thread"], &one["said"][0]["text"]), (thread, &json!("Is this still right?")), "{all}");
    let asked = &one["asked"][0];
    assert_eq!((&asked["agent"], &asked["quiet"]), (&json!("agents/stock"), &json!(true)), "{all}");

    // What was said before is information for the agent, and the question is the question.
    let more = json!({"thread": thread, "text": "Look at the list too", "mentions": ["agents/stock"]});
    act(&shop.server, &shop.tom, "thread.reply", &more).is(200);
    let first = shop.server.tool(&shop.stock, "claim", &json!({})).unwrap();
    assert_eq!(first["goal"], "Is this still right?", "{first}");
    let asked = &shop.threads(&shop.tom, false)["threads"][0]["asked"][0];
    assert_eq!(asked["quiet"], json!(false), "it was heard from just now: {asked}");
    let answer =
        json!({"held": first["held"], "do": "reply", "text": "No, 40.", "rests_on": ["shop/launch@1"]});
    shop.server.tool(&shop.stock, "hold", &answer).unwrap();
    let second = shop.server.tool(&shop.stock, "claim", &json!({})).unwrap();
    assert_eq!(second["goal"], "Look at the list too", "{second}");
    let before = second["from_outside"]["text"].as_str().unwrap();
    assert!(before.contains("42 shops") && before.contains("Is this still right?"), "{second}");

    let one = &shop.threads(&shop.ana, false)["threads"][0];
    let answer = one["said"].as_array().unwrap().iter().find(|said| said["is_answer"] == json!(true));
    let answer = answer.unwrap();
    assert_eq!(answer["text"], "No, 40.", "{one}");
    assert!(answer["doc"].is_object() && answer.get("kept").is_none(), "{answer}");

    let turn = json!({"thread": thread});
    let resolved = act(&shop.server, &shop.ana, "thread.resolve", &turn).is(200).json();
    assert_eq!(resolved["resolved"]["by"], "people/ana", "{resolved}");
    let (open, closed) = (shop.threads(&shop.ana, false), shop.threads(&shop.ana, true));
    assert_eq!((&open["open"], &closed["threads"][0]["thread"]), (&json!(0), thread), "{open} {closed}");
    act(&shop.server, &shop.ana, "thread.open_again", &turn).is(200);
    assert_eq!(shop.threads(&shop.ana, false)["open"], json!(1));
}

/// Scenario: page-threads: A person is named
#[test]
fn a_named_person_finds_it_in_today() {
    let shop = shop();
    let thread = shop.begins(&shop.ana, "What do you think?", &["people/tom"])["thread"].clone();
    let today = look(&shop.server, &shop.tom, "today").is(200).json();
    assert_eq!((&today["mentions"][0]["thread"], &today["mentions_total"]), (&thread, &json!(1)), "{today}");
    act(&shop.server, &shop.tom, "thread.reply", &json!({"thread": thread, "text": "It is fine"})).is(200);
    let today = look(&shop.server, &shop.tom, "today").is(200).json();
    assert_eq!(today["mentions_total"], json!(0), "{today}");
}

#[test]
fn who_may_not_talk_here() {
    let shop = shop();
    let thread = shop.begins(&shop.ana, "Is this right?", &[])["thread"].clone();
    let begin = json!({"key": PAGE, "saw": 1, "text": "Hello"});
    let reply = json!({"thread": thread, "text": "Hello"});
    let turn = json!({"thread": thread});
    for (action, ask) in [("begin", &begin), ("reply", &reply), ("resolve", &turn), ("open_again", &turn)] {
        let action = format!("thread.{action}");
        let code = if action == "thread.begin" { "unknown_name" } else { "not_found" };
        act(&shop.server, &shop.stranger, &action, ask).refused(404, code);
        act(&shop.server, &shop.reader, &action, ask).refused(403, "forbidden");
        act(&shop.server, "none", &action, ask).refused(401, "no_key");
    }
    look(&shop.server, &shop.stranger, "page/threads?page=shop%2Flaunch").refused(404, "not_found");
    assert_eq!(shop.threads(&shop.reader, false)["open"], json!(1), "who reads the page reads what is said");
    act(&shop.server, &shop.stock, "thread.resolve", &turn).refused(403, "forbidden");
    act(&shop.server, &shop.tom, "thread.resolve", &turn).refused(400, "invalid");
    let all = shop.threads(&shop.ana, false);
    assert_eq!(all["threads"][0]["said"].as_array().unwrap().len(), 1, "nothing was written: {all}");

    let old = json!({"key": PAGE, "saw": 1, "text": "Hello", "shown": "0000000000000000"});
    act(&shop.server, &shop.ana, "thread.begin", &old).refused(409, "conflict");
}

#[test]
fn a_thread_from_the_command_line() {
    let shop = shop();
    let ana = person(&shop.server, &shop.ana);
    let begun = ana.json(&[
        "thread",
        "begin",
        "shop/launch@1",
        "Is this right?",
        "--quote",
        "42 shops",
        "--name",
        "agents/stock",
    ]);
    let thread = begun["thread"].as_str().unwrap();
    ana.json(&["thread", "reply", thread, "Look at the list"]);
    let all = ana.json(&["thread", "list", PAGE]);
    assert_eq!(all["threads"][0]["said"].as_array().unwrap().len(), 2, "{all}");
    ana.json(&["thread", "resolve", thread]);
    assert_eq!(ana.json(&["thread", "list", PAGE, "--resolved"])["resolved"], json!(1));
    ana.json(&["thread", "open-again", thread]);
    assert_eq!(ana.json(&["thread", "list", PAGE])["open"], json!(1));
}

#[test]
fn a_thread_on_a_canvas_element_from_the_command_line() {
    let shop = shop();
    let canvas = json!({"_artifact": {"title": "Sketch", "body": {"canvas": {"format": 1, "elements": [
        {"id": "s1", "at": {"x": 0.0, "y": 0.0, "width": 220.0, "height": 120.0}, "kind": {"sticky": {"text": "Who is it for?"}}}
    ]}}}});
    shop.server.write(&shop.ana, "canvases/launch", &canvas, "supported").is(200);
    let ana = person(&shop.server, &shop.ana);
    let begun = ana.json(&["thread", "begin", "canvases/launch@1", "Is this right?", "--element", "s1"]);
    let thread = begun["thread"].as_str().unwrap();
    let all = look(&shop.server, &shop.tom, "page/threads?page=canvases%2Flaunch").is(200).json();
    assert_eq!(all["threads"][0]["at"], json!({"element": "s1"}), "{all}");
    assert_eq!(all["threads"][0]["thread"], json!(thread), "{all}");
}
