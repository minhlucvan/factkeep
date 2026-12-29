//! What a task makes that needs a yes, over every way in: a draft, and then a page at its place.

use serde_json::{Value, json};

use crate::app::Browser;
use crate::client::{Folder, Server};
use crate::commands::{Someone, text};

const PAGE: &str = "reports/may";

struct Given {
    _folder: Folder,
    server: Server,
    ana: String,
    writer: String,
}

fn given() -> Given {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let writer = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let task = json!({"name": "write", "title": "Write", "goal": "Say how May was", "for": "agents/writer", "needs_yes": true});
    server.tool(&ana, "assign", &json!({"tasks": [task]})).unwrap();
    Given { _folder: folder, server, ana, writer }
}

impl Given {
    /// The writer hands a page in with its tools, and ends the task.
    fn draft(&self) -> Value {
        let claimed = self.server.tool(&self.writer, "claim", &json!({})).unwrap();
        let document = json!({"key": PAGE, "title": "May", "markdown": "Zebra sales were good"});
        let push = json!({"held": claimed["held"], "note": "x", "done": true, "documents": [document]});
        let pushed = self.server.tool(&self.writer, "push", &push).unwrap();
        assert_eq!(pushed["drafts"][0]["place"], PAGE, "{pushed}");
        pushed["written"][0].clone()
    }

    fn says(&self, draft: &Value, act: &str, more: &Value) -> crate::client::Answer {
        let mut said =
            json!({"key": draft["key"], "saw": draft["version"], "act": act, "text": "June is missing"});
        said.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        self.server.post(&self.ana, "/v1/team/review", &said)
    }
}

/// Scenario: page-questions: Nobody has said yes
#[test]
fn a_draft_is_found_nowhere_but_with_its_task() {
    let all = given();
    let draft = all.draft();
    let find = |key: &str| all.server.tool(key, "find", &json!({"words": "zebra"})).unwrap().to_string();
    for key in [&all.ana, &all.writer] {
        assert!(!find(key).contains("sys/drafts") && !find(key).contains(PAGE), "{}", find(key));
    }
    let today = all.server.post(&all.ana, "/v1/team/today", &json!({})).is(200).json();
    assert_eq!(
        (&today["yes"][0]["key"], &today["yes"][0]["place"]),
        (&draft["key"], &json!(PAGE)),
        "{today}"
    );
    let board = all.server.post(&all.ana, "/v1/team/board", &json!({})).is(200).json();
    assert_eq!(board["lines"][0]["decide"], json!([draft]), "{board}");

    all.says(&draft, "approve", &json!({})).is(200);
    assert!(find(&all.writer).contains(PAGE), "{}", find(&all.writer));
    assert!(!find(&all.writer).contains("sys/drafts"), "{}", find(&all.writer));
}

/// Scenario: page-questions: Something stands there already
#[test]
fn a_taken_place_asks_for_another_one() {
    let all = given();
    let draft = all.draft();
    let page = json!({"_artifact": {"title": "Mine", "body": {"markdown": "Mine"}}});
    all.server.write(&all.ana, PAGE, &page, "supported").is(200);
    all.says(&draft, "approve", &json!({})).refused(409, "place_taken");
    all.says(&draft, "approve", &json!({"place": "sys/tasks/x"})).refused(400, "invalid");
    let said = all.says(&draft, "approve", &json!({"place": "reports/may-2"})).is(200).json();
    assert_eq!(said["stands"], json!({"key": "reports/may-2", "version": 1}));
}

/// Scenario: page-questions: It is sent back
#[test]
fn a_folder_hands_a_draft_in_again() {
    let all = given();
    let someone = Someone::logged_in(&all.server, &all.writer);
    let pull = || {
        let folder = someone.json(&["pull"])["folder"].as_str().unwrap().to_owned();
        std::path::PathBuf::from(folder)
    };
    let push = |folder: &std::path::Path, args: &[&str]| {
        let done = someone.run_in(folder, args);
        assert!(done.status.success(), "{}", text(&done));
        text(&done)
    };
    let folder = pull();
    let file = folder.join("outputs/reports/may.md");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "May\n").unwrap();
    let said = push(&folder, &["push"]);
    assert!(said.contains("draft") && said.contains(PAGE), "{said}");
    // The same file again is the next version of the same draft.
    std::fs::write(&file, "May was good\n").unwrap();
    push(&folder, &["push", "--done"]);
    let board = || all.server.post(&all.ana, "/v1/team/board", &json!({})).is(200).json();
    let draft = board()["lines"][0]["decide"][0].clone();
    assert_eq!(draft["version"], 2, "{}", board());
    all.says(&draft, "refuse", &json!({})).is(200);

    let folder = pull();
    let input = folder.join("inputs/reports/may.md");
    assert_eq!(std::fs::read_to_string(&input).unwrap(), "May was good\n", "it has the name of its place");
    // Whoever writes it anew under the name of the place means the same page.
    let file = folder.join("outputs/reports/may.md");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "May and June\n").unwrap();
    push(&folder, &["push", "--done"]);
    let draft = board()["lines"][0]["decide"].clone();
    assert_eq!((draft.as_array().unwrap().len(), &draft[0]["version"]), (1, &json!(3)), "{draft}");
}

/// Scenario: one-interface: Someone looks for what waits for a yes
#[test]
fn the_list_of_tasks_names_what_waits_for_a_yes() {
    let all = given();
    let next = json!({"name": "send", "title": "Send", "goal": "Send May", "for": "agents/sender"});
    let list = |more: &str| all.server.with(&all.ana, "GET", &format!("/v1/tasks?needs_yes=true{more}"), b"");
    assert_eq!(list("").is(200).json()["total"], 0, "nothing is made yet");
    let draft = all.draft();
    all.server.tool(&all.ana, "assign", &json!({"tasks": [next]})).unwrap();
    let found = list("").is(200).json();
    let line = &found["lines"][0];
    assert_eq!((&found["total"], &found["complete"]), (&json!(1), &json!(true)), "{found}");
    assert_eq!((&line["title"], &line["decide"][0]), (&json!("Write"), &draft), "{found}");
    assert_eq!(list("&for=agents/sender").is(200).json()["total"], 0);
    all.says(&draft, "approve", &json!({})).is(200);
    assert_eq!(list("").is(200).json()["total"], 0, "a yes takes it away");
}

/// Scenario: page-questions: A person chooses another place
#[test]
fn a_person_decides_in_the_terminal() {
    let all = given();
    let draft = all.draft();
    let ana = Someone::logged_in(&all.server, &all.ana).with("FACTKEEP_KEY", &all.ana);
    let key = draft["key"].as_str().unwrap();
    let both = ana.run(&["approve", key, "--saw", "1", "--place", "a/b", "--leave"]);
    assert!(!both.status.success(), "{}", text(&both));
    let done = ana.run(&["approve", key, "--saw", "1", "--place", "archive/may"]);
    assert!(text(&done).contains("It stands at archive/may"), "{}", text(&done));
}

/// Scenario: page-questions: A page goes to its place
#[test]
fn a_person_decides_in_the_browser() {
    let all = given();
    let draft = all.draft();
    let key = draft["key"].as_str().unwrap();
    let ana = Browser::new(&all.server, &all.ana);
    let shown = ana.artifact(key);
    ana.decide(&shown, "approve", "").is(200);
    let page = ana.artifact(PAGE);
    assert_eq!(page["version"], 1, "{page}");
}

/// Scenario: decide-today: A link in a draft says the name of its page
///
/// A draft is kept with its task, so the way to a page beside it starts where a yes puts it.
#[test]
fn a_link_in_a_draft_leads_from_its_place() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let writer = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let page = |title: &str| json!({"_artifact": {"title": title, "body": {"markdown": "Ours"}}});
    server.write(&ana, "varieties/little-gem", &page("Little Gem"), "proposed").is(200);
    server.write(&ana, "varieties/red-kuri", &page("Red Kuri"), "proposed").is(200);
    let browser = Browser::new(&server, &ana);
    let hidden = |name: &str, link: &str| {
        let place = format!("newsletter/{name}");
        let task = json!({"name": name, "title": "Write", "goal": "One story", "for": "agents/writer", "needs_yes": true, "gives": [{"key": place}]});
        server.tool(&ana, "assign", &json!({"tasks": [task]})).unwrap();
        let claimed = server.tool(&writer, "claim", &json!({})).unwrap();
        let text = format!(
            "One lettuce, one person, one plate. That is the whole idea of Little Gem.\n\n**The variety of the month** is {link}.\n"
        );
        let document = json!({"key": place, "title": "Seed that sleeps", "markdown": text});
        let push = json!({"held": claimed["held"], "note": "x", "done": true, "documents": [document]});
        let pushed = server.tool(&writer, "push", &push).unwrap();
        assert_eq!(pushed["drafts"][0]["place"], json!(place), "{pushed}");
        let draft = pushed["written"][0]["key"].as_str().unwrap();
        let view = browser.artifact(draft);
        let one = crate::reads::look(&server, &ana, &format!("today/one?key={draft}")).is(200).json();
        assert_eq!(one["shown"], view["shown"], "a yes is about what was shown");
        view["left_out"].clone()
    };
    assert_eq!(hidden("seed-that-sleeps", "[Little Gem](../varieties/little-gem.md)"), json!([]));
    // The words name another page, or the way leads nowhere from there.
    let told = hidden("other", "[Little Gem](../varieties/red-kuri.md)");
    assert_eq!(told, json!(["varieties", "red", "kuri", "md"]));
    let told = hidden("nowhere", "[Little Gem](varieties/little-gem.md)");
    assert_eq!(told, json!(["varieties", "little", "gem", "md"]));
}
