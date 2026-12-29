//! A person says what they need, an agent suggests the pages, and writes those that the person chose.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Folder, Server};
use crate::commands::{Someone, person, text};
use crate::reads::look;

const WORDS: &str = "We open a shop in Porto. I need all that the team must know.";

struct Shop {
    server: Server,
    ana: String,
    tom: String,
    writer: String,
    reader: String,
    stranger: String,
    folder: Folder,
}

fn shop() -> Shop {
    let folder = Folder::new();
    let key = |space: &str, name: &str, role: &str| folder.key(space, name, role).1;
    let (ana, tom) = (key("acme", "people/ana", "approve"), key("acme", "people/tom", "work"));
    let (writer, reader) = (key("acme", "agents/writer", "work"), key("acme", "people/guest", "read"));
    let stranger = key("beta", "people/bo", "manage");
    let server = folder.serve();
    let page = json!({"_artifact": {"title": "Porto", "body": {"markdown": "A new shop"}}});
    server.write(&ana, "shop/porto", &page, "supported").is(200);
    Shop { server, ana, tom, writer, reader, stranger, folder }
}

fn pages() -> Value {
    json!([{"key": "shop/porto/plan", "title": "Plan", "about": "Who does what"},
        {"key": "shop/porto/rent", "title": "Rent"}])
}

impl Shop {
    fn asks(&self) -> Value {
        let ask = json!({"text": WORDS, "place": "shop/porto", "for": "agents/writer"});
        act(&self.server, &self.ana, "brief.ask", &ask).is(200).json()
    }

    fn brief(&self, key: &str) -> Value {
        let task = key.replace('/', "%2F");
        look(&self.server, &self.ana, &format!("brief?brief={task}")).is(200).json()
    }

    /// Lets it write what was suggested.
    fn writes(&self, brief: &Value) -> Value {
        let ask = json!({"brief": brief["brief"], "saw": brief["version"], "pages": brief["pages"]});
        act(&self.server, &self.ana, "brief.write", &ask).is(200).json()
    }

    /// The drafts that wait for Ana, each with its place.
    fn drafts(&self) -> Vec<String> {
        let today = look(&self.server, &self.ana, "today").is(200).json();
        let list = today["yes"]["list"].as_array().unwrap().iter();
        let mut places: Vec<String> = list.map(|one| one["place"].as_str().unwrap().to_owned()).collect();
        places.sort();
        places
    }
}

/// Scenario: write-from-brief: Any agent does it
#[test]
fn an_agent_does_its_parts_over_mcp() {
    let shop = shop();
    let brief = shop.asks();
    let key = brief["brief"].as_str().unwrap();
    let claimed = shop.server.tool(&shop.writer, "claim", &json!({})).unwrap();
    assert_eq!(claimed["goal"], WORDS, "{claimed}");
    let how = claimed["hand_in"].as_str().unwrap();
    assert!(how.contains("suggest") && !how.contains("`push`"), "{how}");
    let page = json!({"key": "shop/porto/plan", "title": "Plan", "markdown": "Early"});
    let early = json!({"held": claimed["held"], "documents": [page], "done": true});
    let refused = shop.server.tool(&shop.writer, "push", &early).unwrap_err();
    assert!(refused["message"].as_str().unwrap().contains("suggest the pages"), "{refused}");
    let suggest =
        json!({"held": claimed["held"], "do": "suggest", "pages": pages(), "text": "The rent is a guess"});
    shop.server.tool(&shop.writer, "hold", &suggest).unwrap();
    let suggested = shop.brief(key);
    assert_eq!((&suggested["is"], &suggested["note"]), (&json!("suggested"), &json!("The rent is a guess")));

    let writes = shop.writes(&suggested);
    let claimed = shop.server.tool(&shop.writer, "claim", &json!({})).unwrap();
    assert_eq!(claimed["held"]["task"], writes["writes"], "{claimed}");
    assert!(claimed["hand_in"].as_str().unwrap().contains("comment"), "{claimed}");
    let page = |name: &str| json!({"key": format!("shop/porto/{name}"), "title": name, "markdown": "Words"});
    let push = json!({"held": claimed["held"], "documents": [page("plan"), page("rent")]});
    let pushed = shop.server.tool(&shop.writer, "push", &push).unwrap();
    let draft = pushed["drafts"][0]["key"].as_str().unwrap();
    let ask = json!({"held": pushed["held"], "do": "comment", "on": format!("{draft}@1"),
        "text": "Until when does it run?", "names": ["people/ana"]});
    shop.server.tool(&shop.writer, "hold", &ask).unwrap();
    let done = json!({"held": pushed["held"], "documents": [], "done": true, "note": "Both are written"});
    shop.server.tool(&shop.writer, "push", &done).unwrap();
    assert_eq!(shop.brief(key)["is"], "written");
    assert_eq!(shop.drafts(), ["shop/porto/plan", "shop/porto/rent"]);
    let today = look(&shop.server, &shop.ana, "today").is(200).json();
    assert_eq!(today["mentions_total"], json!(1), "{today}");
}

/// Scenario: write-from-brief: Any agent does it
#[test]
fn an_agent_does_its_parts_on_the_command_line() {
    let shop = shop();
    let (ana, writer) = (person(&shop.server, &shop.ana), Someone::logged_in(&shop.server, &shop.writer));
    let brief = ana.json(&["brief", "ask", "shop/porto", WORDS, "--for", "agents/writer"]);
    let key = brief["brief"].as_str().unwrap();
    let work = tempfile::tempdir().unwrap();
    let first = work.path().join("first");
    writer.json(&["pull", "--into", first.to_str().unwrap()]);
    let task = std::fs::read_to_string(first.join("TASK.md")).unwrap();
    assert!(task.contains(WORDS) && task.contains("factkeep brief suggest"), "{task}");
    std::fs::create_dir_all(first.join("scratch")).unwrap();
    std::fs::write(first.join("scratch/pages.json"), pages().to_string()).unwrap();
    writer.json_in(&first, &["brief", "suggest", "scratch/pages.json", "--note", "The rent is a guess"]);

    let shown = ana.json(&["brief", "show", key]);
    assert_eq!(shown["is"], "suggested", "{shown}");
    let words = text(&ana.run(&["brief", "show", key]));
    assert!(words.contains("its pages wait for you") && words.contains("shop/porto/rent"), "{words}");
    let saw = shown["version"].to_string();
    ana.json(&["brief", "write", key, "--saw", &saw]);
    let second = work.path().join("second");
    writer.json(&["pull", "--into", second.to_str().unwrap()]);
    std::fs::create_dir_all(second.join("outputs/shop/porto")).unwrap();
    for name in ["plan", "rent"] {
        std::fs::write(second.join(format!("outputs/shop/porto/{name}.md")), format!("# {name}\n\nWords"))
            .unwrap();
    }
    writer.json_in(&second, &["push", "--done", "--note", "Both are written"]);
    assert_eq!(ana.json(&["brief", "show", key])["is"], "written");
    assert_eq!(shop.drafts(), ["shop/porto/plan", "shop/porto/rent"]);
    let now = ana.json(&["brief", "show", key])["version"].to_string();
    assert_eq!(ana.json(&["brief", "drop", key, "--saw", &now])["is"], "dropped");
    assert!(shop.drafts().is_empty());
    let new = ana.json(&["brief", "ask", "-", "Faro in May", "--for", "agents/writer"]);
    assert_eq!(new["place"], "faro-in-may", "{new}");
}

/// Scenario: write-from-brief: No place yet
#[test]
fn a_brief_without_a_place() {
    let shop = shop();
    let ask = json!({"text": "Faro in May", "for": "agents/writer"});
    let brief = act(&shop.server, &shop.ana, "brief.ask", &ask).is(200).json();
    assert_eq!((&brief["place"], &brief["is"]), (&json!("faro-in-may"), &json!("asked")));
    let closed = json!({"text": "Faro", "place": "none/there", "for": "agents/writer"});
    assert_eq!(act(&shop.server, &shop.ana, "brief.ask", &closed).status, 404);
    assert_ne!(act(&shop.server, &shop.writer, "brief.ask", &ask).status, 200, "an agent gives none");
}

/// Scenario: write-from-brief: The agent is off
#[test]
fn an_agent_that_is_off() {
    let shop = shop();
    let brief = shop.asks();
    assert_eq!((&brief["quiet"], &brief["heard_at"]), (&json!(true), &Value::Null), "{brief}");
    let key = brief["brief"].as_str().unwrap();
    shop.server.tool(&shop.writer, "inbox", &json!({})).unwrap();
    let now = shop.brief(key);
    assert_eq!((&now["quiet"], &now["is"]), (&json!(false), &json!("asked")), "{now}");
    let of = |who: &str| look(&shop.server, who, "briefs").is(200).json()["briefs"].clone();
    assert_eq!((&of(&shop.ana)[0]["brief"], &of(&shop.ana)[0]["quiet"]), (&brief["brief"], &json!(false)));
    for who in [&shop.tom, &shop.reader, &shop.stranger, &shop.writer] {
        assert_eq!(of(who), json!([]), "nobody sees those of others");
    }
    assert!(now["heard_at"].is_string(), "{now}");
}

#[test]
fn who_may_not_touch_a_brief() {
    let shop = shop();
    let brief = shop.asks();
    let key = &brief["brief"];
    let ask = json!({"text": WORDS, "place": "shop/porto", "for": "agents/writer"});
    let change = json!({"brief": key, "saw": 1, "text": "Only the rent"});
    let write = json!({"brief": key, "saw": 1, "pages": pages()});
    let drops = json!({"brief": key, "saw": 1});
    let suggest = json!({"held": {"task": key, "claim": 1}, "pages": pages()});
    for (action, ask) in [("ask", &ask), ("change", &change), ("write", &write), ("drop", &drops)] {
        let action = format!("brief.{action}");
        act(&shop.server, &shop.stranger, &action, ask).refused(404, "not_found");
        act(&shop.server, &shop.reader, &action, ask).refused(403, "forbidden");
        act(&shop.server, &shop.writer, &action, ask).refused(403, "forbidden");
        act(&shop.server, "none", &action, ask).refused(401, "no_key");
    }
    act(&shop.server, &shop.stranger, "brief.suggest", &suggest).refused(404, "not_found");
    act(&shop.server, &shop.reader, "brief.suggest", &suggest).refused(403, "forbidden");
    act(&shop.server, &shop.tom, "brief.drop", &drops).refused(400, "invalid");
    let task = key.as_str().unwrap().replace('/', "%2F");
    look(&shop.server, &shop.stranger, &format!("brief?brief={task}")).refused(404, "not_found");
    look(&shop.server, &shop.reader, &format!("brief?brief={task}")).is(200);
    assert_eq!(shop.brief(key.as_str().unwrap())["version"], json!(1), "nothing was written");
    let _ = &shop.folder;
}
