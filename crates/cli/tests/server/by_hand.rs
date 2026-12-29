//! People move, change and read tasks in the app, and agents hear of it, over HTTP, with tools and in a folder.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Folder, Server};
use crate::commands::{Someone, both, text};
use crate::reads::look;

struct Shop {
    server: Server,
    ana: String,
    tom: String,
    writer: String,
    reader: String,
    stranger: String,
    _folder: Folder,
}

fn shop() -> Shop {
    let folder = Folder::new();
    let key = |space: &str, name: &str, role: &str| folder.key(space, name, role).1;
    let (ana, tom) = (key("acme", "people/ana", "approve"), key("acme", "people/tom", "work"));
    let (writer, reader) = (key("acme", "agents/writer", "work"), key("acme", "people/guest", "read"));
    let stranger = key("beta", "people/bo", "manage");
    let server = folder.serve();
    for (page, title) in [("shop/launch", "The launch"), ("shop/plan", "The plan"), ("shop/prices", "Prices")]
    {
        let page_of = json!({"_artifact": {"title": title, "body": {"markdown": "Words"}}});
        server.write(&ana, page, &page_of, "supported").is(200);
    }
    Shop { server, ana, tom, writer, reader, stranger, _folder: folder }
}

impl Shop {
    #[track_caller]
    fn asks(&self, whom: &str) -> String {
        let task = json!({"name": "compare", "title": "Compare the prices", "goal": "Look at three shops",
            "for": whom, "page": "shop/launch", "until": "2099-01-08"});
        let asked = act(&self.server, &self.ana, "task.assign", &json!({"tasks": [task]})).is(200).json();
        asked["tasks"][0].as_str().unwrap().to_owned()
    }

    fn version(&self, task: &str) -> Value {
        let all = look(&self.server, &self.ana, "tasks").is(200).json();
        let lines = all["lines"].as_array().unwrap();
        lines.iter().find(|line| line["key"] == task).unwrap()["version"].clone()
    }

    /// How many tasks this question finds.
    #[track_caller]
    fn count(&self, key: &str, question: &str) -> Value {
        look(&self.server, key, &format!("tasks?{question}")).is(200).json()["total"].clone()
    }
}

/// Scenario: tasks-for-people: A person begins and finishes their task
/// Scenario: tasks-for-people: The tasks of a page
/// Scenario: tasks-for-people: The tasks of a person
#[test]
fn a_person_goes_all_the_way_with_a_task() {
    let shop = shop();
    let task = shop.asks("people/tom");
    for (question, many) in [
        ("page=shop", 1),
        ("page=shop%2Flaunch", 1),
        ("page=shop%2Fplan", 0),
        ("for=people%2Ftom", 1),
        ("for_nobody=true", 0),
        ("is=to_do", 1),
        ("is=done", 0),
    ] {
        assert_eq!(shop.count(&shop.tom, question), many, "{question}");
    }

    let to = |saw: &Value, to: &str| json!({"task": task, "saw": saw, "to": to});
    let begun =
        act(&shop.server, &shop.tom, "task.move", &to(&shop.version(&task), "in_work")).is(200).json();
    assert_eq!((&begun["line"]["is"], &begun["undo"]["to"]), (&json!("in_work"), &json!("to_do")), "{begun}");
    let mine = look(&shop.server, &shop.tom, "my-tasks?day=2026-12-29").is(200).json();
    assert_eq!((&mine["this_week"][0]["key"], &mine["this_week_total"]), (&json!(task), &json!(1)), "{mine}");
    let asked = look(&shop.server, &shop.ana, "my-tasks").is(200).json();
    assert_eq!(asked["asked"][0]["key"], json!(task), "{asked}");
    look(&shop.server, &shop.tom, "my-tasks?day=soon").refused(400, "invalid");

    let result =
        json!({"task": task, "saw": begun["line"]["version"], "page": {"key": "shop/prices", "version": 1}});
    act(&shop.server, &shop.tom, "task.add_result", &result).is(200);
    let opened = json!({"task": task, "saw": shop.version(&task)});
    let opened = act(&shop.server, &shop.tom, "task.open_page", &opened).is(200).json();
    assert_eq!(opened["page"]["key"], "shop/launch/compare-the-prices", "{opened}");

    let change = json!({"task": task, "saw": opened["line"]["version"], "title": "Compare all", "until": null,
        "page": "shop/plan"});
    let changed = act(&shop.server, &shop.tom, "task.change", &change).is(200).json();
    let undo = &changed["undo"];
    assert_eq!(
        (&undo["title"], &undo["page"]),
        (&json!("Compare the prices"), &json!("shop/launch")),
        "{changed}"
    );
    assert_eq!(shop.count(&shop.tom, "page=shop%2Fplan"), 1);
    let own = look(&shop.server, &shop.tom, "page?key=shop%2Fplan%2Fcompare-the-prices").is(200).text();
    assert!(own.contains("Compare all"), "{own}");
    act(&shop.server, &shop.tom, "task.change", undo).is(200);
    assert_eq!(shop.count(&shop.tom, "page=shop%2Flaunch"), 1);

    let done = act(&shop.server, &shop.tom, "task.move", &to(&shop.version(&task), "done")).is(200).json();
    assert_eq!(done["line"]["is"], "done", "{done}");
    act(&shop.server, &shop.tom, "task.move", &to(&json!(1), "to_do")).refused(409, "conflict");
}

/// Scenario: tasks-for-people: An agent moves a task by hand
#[test]
fn who_may_not_touch_a_task() {
    let shop = shop();
    let task = shop.asks("people/tom");
    let saw = shop.version(&task);
    let page = json!({"key": "shop/prices", "version": 1});
    let asks = [
        ("task.move", json!({"task": task, "saw": saw, "to": "done"})),
        ("task.change", json!({"task": task, "saw": saw, "title": "Mine"})),
        ("task.open_page", json!({"task": task, "saw": saw})),
        ("task.add_result", json!({"task": task, "saw": saw, "page": page})),
    ];
    let computer =
        act(&shop.server, &shop.tom, "login.computer", &json!({"computer": "At home"})).is(200).json();
    let computer = computer["secret"].as_str().unwrap();
    for (action, ask) in &asks {
        act(&shop.server, &shop.stranger, action, ask).refused(404, "not_found");
        act(&shop.server, &shop.reader, action, ask).refused(403, "forbidden");
        act(&shop.server, &shop.writer, action, ask).refused(403, "forbidden");
        act(&shop.server, computer, action, ask).refused(403, "forbidden");
        act(&shop.server, "none", action, ask).refused(401, "no_key");
    }
    assert_eq!(shop.version(&task), saw, "nothing was written");
    assert_eq!(shop.count(&shop.reader, "page=shop"), 1, "who reads the space sees it");
    assert_eq!(shop.count(&shop.stranger, "page=shop"), 0);
    let theirs = look(&shop.server, &shop.stranger, "my-tasks").is(200).json();
    assert_eq!((&theirs["later_total"], &theirs["asked_total"]), (&json!(0), &json!(0)), "{theirs}");
}

/// Scenario: tasks-for-people: The words change while an agent works
#[test]
fn an_agent_with_tools_hears_of_new_words() {
    let shop = shop();
    let task = shop.asks("agents/writer");
    let claimed = shop.server.tool(&shop.writer, "claim", &json!({})).unwrap();
    let change = json!({"task": task, "saw": shop.version(&task), "goal": "Look at five shops"});
    let changed = act(&shop.server, &shop.ana, "task.change", &change).is(200).json();
    assert_eq!(changed["works_by_older"], "agents/writer", "{changed}");
    let renewed =
        shop.server.tool(&shop.writer, "hold", &json!({"held": claimed["held"], "do": "renew"})).unwrap();
    let words = &renewed["new_words"];
    assert_eq!(
        (&words["by"], &words["goal"]),
        (&json!("people/ana"), &json!("Look at five shops")),
        "{renewed}"
    );
    let push = json!({"held": renewed["held"], "note": "Five were compared", "done": true, "words": words["version"]});
    let pushed = shop.server.tool(&shop.writer, "push", &push).unwrap();
    assert!(pushed.get("new_words").is_none(), "{pushed}");
    assert_eq!(shop.count(&shop.ana, "is=done"), 1);
}

/// Scenario: tasks-for-people: The words change while an agent works
#[test]
fn an_agent_in_a_folder_hears_of_new_words() {
    let shop = shop();
    let task = shop.asks("agents/writer");
    let someone = Someone::logged_in(&shop.server, &shop.writer);
    let folder = someone.json(&["pull"])["folder"].as_str().unwrap().to_owned();
    let folder = std::path::Path::new(&folder);
    let writes = |name: &str, words: &str| {
        let file = folder.join("outputs/shop").join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, words).unwrap();
    };
    writes("compared.md", "# Prices\n\nTwo shops");
    let change = json!({"task": task, "saw": shop.version(&task), "goal": "Look at five shops"});
    act(&shop.server, &shop.ana, "task.change", &change).is(200);
    let sent = text(&someone.run_in(folder, &["push", "--note", "Two so far"]));
    assert!(sent.contains("Look at five shops") && sent.contains("push --words"), "{sent}");
    writes("compared.md", "# Prices\n\nFour shops");
    let sent = someone.json_in(folder, &["push", "--note", "Two more"]);
    let version = sent["new_words"]["version"].to_string();
    let sent = someone.json_in(folder, &["push", "--done", "--note", "All five", "--words", &version]);
    assert!(sent["finished"] == true && sent.get("new_words").is_none(), "{sent}");
}

#[test]
fn a_task_for_a_person_from_the_command_line() {
    for team in both() {
        team.asks.write(
            "tasks.json",
            r#"[{"name": "call", "title": "Call the shop", "goal": "Ask for the day",
            "for": "people/ana", "until": "2099-01-08"}]"#,
        );
        let made = team.asks.json(&["assign", "tasks.json"]);
        assert!(made["tasks"][0].is_string(), "{made}");
        let nothing = text(&team.works.run(&["inbox"]));
        assert!(!nothing.contains("Call the shop"), "no agent is offered it: {nothing}");
    }
}
