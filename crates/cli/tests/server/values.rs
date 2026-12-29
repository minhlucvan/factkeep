//! Who wrote each value of a page, from what, and taking one that waits.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Folder, Server};
use crate::reads::look;

struct World {
    folder: Folder,
    server: Server,
    ana: String,
    agent: String,
}

impl World {
    fn new() -> Self {
        let folder = Folder::new();
        let ana = folder.key("acme", "people/ana", "approve").1;
        let agent = folder.key("acme", "agents/writer", "work").1;
        let server = folder.serve();
        Self { folder, server, ana, agent }
    }

    fn save(&self, who: &str, saw: Option<u64>, text: &str) {
        let page = json!({"key": "seeds/lake", "saw": saw, "title": "Lake", "text": text});
        act(&self.server, who, "page.save", &page).is(200);
    }

    fn story(&self, who: &str) -> Value {
        look(&self.server, who, "page/value?key=seeds/lake&name=germination").is(200).json()
    }

    fn line(&self) -> Value {
        let page = look(&self.server, &self.ana, "page?key=seeds/lake").is(200).json();
        let all = page["text"]["properties"]["list"].as_array().unwrap();
        all.iter().find(|one| one["name"] == "germination").unwrap().clone()
    }

    /// An agent proposes 61.
    fn propose(&self, saw: u64, old: &str) -> Value {
        let ask = json!({"page": "seeds/lake", "saw": saw, "why": "the test of this morning",
            "edits": [{"old": format!("germination: {old}"), "new": "germination: 61"}]});
        act(&self.server, &self.agent, "suggestion.begin", &ask).is(200).json()
    }
}

fn text(germination: &str, below: &str) -> String {
    format!("---\ngermination: {germination}\n---\n\n{below}\n")
}

/// Scenario: value-stories: Someone changes the text after that
/// Scenario: value-stories: What stood there before
#[test]
fn a_value_says_who_wrote_it() {
    let all = World::new();
    all.save(&all.ana, None, &text("90", "One"));
    all.save(&all.agent, Some(1), &text("96", "One"));
    all.save(&all.ana, Some(2), &text("90", "One"));
    for saw in 3..6 {
        all.save(&all.agent, Some(saw), &text("90", &format!("Words {saw}")));
    }
    let story = all.story(&all.ana);
    assert_eq!((&story["now"]["held"], &story["now"]["version"]), (&json!("90"), &json!(3)), "{story}");
    assert_eq!((&story["now"]["by"]["person"], &story["now"]["from"]), (&json!("people/ana"), &Value::Null));
    let before: Vec<_> =
        story["before"].as_array().unwrap().iter().map(|one| (&one["held"], &one["version"])).collect();
    assert_eq!(before, [(&json!("96"), &json!(2)), (&json!("90"), &json!(1))]);
    let line = all.line();
    assert_eq!((&line["by"]["person"], &line["at"]), (&json!("people/ana"), &story["now"]["at"]));
    look(&all.server, &all.ana, "page/value?key=seeds/lake&name=stock").refused(404, "not_found");
}

/// Scenario: value-stories: Each source
#[test]
fn a_value_says_from_which_task_it_comes() {
    let all = World::new();
    let task = json!({"tasks": [{"name": "t", "title": "Test all beans", "goal": "G"}]});
    act(&all.server, &all.ana, "task.assign", &task).is(200);
    let held = act(&all.server, &all.agent, "task.claim", &json!({})).is(200).json()["held"].clone();
    let page = json!({"_artifact": {"title": "Lake", "body": {"markdown": text("88", "One")}}});
    let push = json!({"held": held, "note": "Done", "done": true,
        "artifacts": [{"key": "seeds/lake", "artifact": page}]});
    act(&all.server, &all.agent, "task.hand_in", &push).is(200);
    let story = all.story(&all.ana);
    assert_eq!(story["now"]["from"]["task"]["title"], "Test all beans", "{story}");
}

/// Scenario: value-stories: Each source
#[test]
fn a_value_says_what_its_writer_said_of_it() {
    let all = World::new();
    let reader = all.folder.key("acme", "people/bo", "read").1;
    let stranger = all.folder.key("beta", "people/eve", "approve").1;
    all.save(&all.ana, None, &text("90", "One"));
    let mut set = json!({"key": "seeds/lake", "name": "germination", "was": "90", "now": "88",
        "from": "the count of 3 February"});
    act(&all.server, &reader, "page.set", &set).refused(403, "forbidden");
    act(&all.server, &stranger, "page.set", &set).refused(404, "unknown_name");
    act(&all.server, &all.agent, "page.set", &set).is(200);
    let story = all.story(&reader);
    assert_eq!(story["now"]["from"]["said"], "the count of 3 February", "{story}");
    assert_eq!(story["now"]["by"]["agent"], "agents/writer");
    // Another value of the same page has nothing to do with it, and an empty source says nothing.
    all.save(&all.ana, Some(2), "---\ngermination: 88\nstock: 4\n---\n\nOne\n");
    let stock = look(&all.server, &reader, "page/value?key=seeds/lake&name=stock").is(200).json();
    assert_eq!(stock["now"]["from"], Value::Null, "{stock}");
    assert_eq!(all.story(&reader)["now"]["from"]["said"], "the count of 3 February");
    (set["was"], set["now"], set["from"]) = (json!("88"), json!("70"), json!(" "));
    act(&all.server, &all.ana, "page.set", &set).refused(400, "invalid");
    assert_eq!(all.story(&reader)["now"]["held"], "88");
}

/// Scenario: value-stories: A page of 200 versions
#[test]
fn a_long_story_says_that_there_is_more() {
    let all = World::new();
    all.save(&all.ana, None, &text("0", "One"));
    for saw in 1..23_u64 {
        all.save(&all.ana, Some(saw), &text(&saw.to_string(), "One"));
    }
    let story = all.story(&all.ana);
    assert_eq!((story["before"].as_array().unwrap().len(), &story["more"]), (20, &json!(true)));
}

/// Scenario: value-stories: A person takes it
/// Scenario: value-stories: It is not what the person saw
/// Scenario: value-stories: Someone who may not
#[test]
fn a_waiting_value_is_taken_where_it_stands() {
    let all = World::new();
    let reader = all.folder.key("acme", "people/bo", "read").1;
    let stranger = all.folder.key("beta", "people/eve", "approve").1;
    all.save(&all.ana, None, &text("90", "One"));
    let begun = all.propose(1, "90");
    let waits = all.line()["waits"].clone();
    assert_eq!((&waits["held"], &waits["by"]["agent"]), (&json!("61"), &json!("agents/writer")), "{begun}");
    assert_eq!(waits["from"]["said"], "the test of this morning");
    assert_eq!(all.story(&reader)["waits"], json!([waits]));
    let take = json!({"key": "seeds/lake", "saw": 1, "name": "germination", "yes": true,
        "what": waits["what"], "version": waits["version"]});

    for who in [&reader, &all.agent] {
        act(&all.server, who, "value.take", &take).refused(403, "forbidden");
    }
    act(&all.server, &stranger, "value.take", &take).refused(404, "unknown_name");
    let nothing = look(&all.server, &stranger, "page/value?key=seeds/lake&name=germination");
    nothing.refused(404, "unknown_name");
    assert!(!nothing.text().contains("61") && !nothing.text().contains("Lake"));
    assert_eq!(all.server.get_once("", "/v1/page/value?key=seeds/lake&name=germination").status, 401);

    all.save(&all.ana, Some(1), &text("90", "Two"));
    act(&all.server, &all.ana, "value.take", &take).refused(409, "conflict");
    let mut take = take;
    take["saw"] = json!(2);
    act(&all.server, &all.ana, "value.take", &take).is(200);
    let story = all.story(&all.ana);
    assert_eq!((&story["now"]["held"], &story["now"]["version"]), (&json!("61"), &json!(3)));
    assert_eq!(story["now"]["by"]["person"], "people/ana");
    assert!(story["now"]["from"]["said"].as_str().unwrap().contains("the test of this morning"), "{story}");
    assert_eq!((&story["waits"], &all.line()["waits"]), (&Value::Null, &Value::Null));
    let page = look(&all.server, &all.ana, "page?key=seeds/lake").is(200).json();
    assert_eq!(page["text"]["markdown"], text("61", "Two"));
}
