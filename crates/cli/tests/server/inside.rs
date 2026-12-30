//! The handbook and the skills of an agent in the editor of the web app.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Answer, Folder};
use crate::commands::{Someone, text};
use crate::reads::look;
use crate::spaces::Space;
use crate::starting::{approve, begun, window};

const HANDBOOK: &str = "AGENTS.md";

struct Scribe(Space, Someone);

impl Scribe {
    /// The ready writer under another name, with a yes to its first version.
    fn new() -> Self {
        let (space, someone) = begun();
        act(&space.server, &space.key, "offer.take", &json!({"offer": "writer", "name": "scribe"})).is(200);
        approve(&space, "agents/scribe", 1).is(200);
        Self(space, someone)
    }

    fn open(&self, path: &str) -> Answer {
        self.0.server.get_once(&self.0.key, &format!("/v1/page/file/edit?key=agents/scribe&path={path}"))
    }

    fn save(&self, path: &str, saw: u64, left: &Value) -> Answer {
        let ask = json!({"key": "agents/scribe", "path": path, "saw": saw, "left": left});
        self.0.server.post(&self.0.key, "/v1/do/page.file.save", &ask)
    }

    fn line(&self) -> Value {
        let all = look(&self.0.server, &self.0.key, "agents").is(200).json();
        let all = all["agents"].as_array().unwrap().clone();
        all.into_iter().find(|one| one["agent"] == "agents/scribe").unwrap()
    }

    /// The files of the newest version, each with its hash.
    fn files(&self) -> Value {
        let ask = json!({"keys": ["agents/scribe"], "at": "latest"});
        let found = self.0.server.post(&self.0.key, "/v1/store/get", &ask).is(200).json();
        found["records"][0]["fact"]["value"]["_artifact"]["body"]["folder"].clone()
    }
}

fn paragraph(words: &str) -> Value {
    json!({"node": {"type": "paragraph", "content": [{"type": "text", "text": words}]}})
}

/// All parts of a file as they were.
fn same(file: &Value) -> Vec<Value> {
    let count = file["doc"]["content"].as_array().unwrap().len();
    assert!(count > 1, "{file}");
    (0..count).map(|number| json!({"same": number})).collect()
}

/// Scenario: agents-as-pages: A person changes the handbook
#[test]
fn a_new_handbook_waits_and_the_old_one_counts() {
    let scribe = Scribe::new();
    let before = scribe.files();
    let opened = scribe.open(HANDBOOK).is(200).json();
    assert_eq!(
        (&opened["version"], &opened["newest"], &opened["writes"]),
        (&json!(1), &json!(1), &json!(true))
    );
    let mut left = same(&opened);
    // Whoever changes nothing makes no version.
    let saved = scribe.save(HANDBOOK, 1, &json!(left)).is(200).json();
    assert_eq!((&saved["version"], &saved["written"]), (&json!(1), &json!(false)));

    left.push(paragraph("I write short."));
    let saved = scribe.save(HANDBOOK, 1, &json!(left)).is(200).json();
    assert_eq!(
        (&saved["version"], &saved["written"], &saved["joined"]),
        (&json!(2), &json!(true), &json!(false))
    );
    assert!(saved["doc"].to_string().contains("I write short."));
    let line = scribe.line();
    assert_eq!((&line["approved"], &line["waits"]), (&json!(1), &json!(2)), "{line}");

    let (mut before, mut after) = (before, scribe.files());
    let of_handbook = |files: &mut Value| files.as_object_mut().unwrap().remove(HANDBOOK).unwrap();
    assert_ne!(of_handbook(&mut before), of_handbook(&mut after));
    assert_eq!(before, after, "another file changed");
    let old = scribe
        .0
        .server
        .get_once(&scribe.0.key, "/v1/page/file/edit?key=agents/scribe&path=AGENTS.md&version=1");
    let old = old.is(200).json();
    assert_eq!((&old["writes"], &old["newest"]), (&json!(false), &json!(2)));
    assert!(!old["doc"].to_string().contains("I write short."));
}

/// Scenario: agents-as-pages: Two people write in one skill
#[test]
fn two_changes_of_one_file_are_joined_or_both_are_shown() {
    let scribe = Scribe::new();
    let opened = scribe.open(HANDBOOK).is(200).json();
    let mut end = same(&opened);
    end.push(paragraph("At the end."));
    scribe.save(HANDBOOK, 1, &json!(end)).is(200);
    let mut start = same(&opened);
    start.insert(1, paragraph("Near the start."));
    let saved = scribe.save(HANDBOOK, 1, &json!(start)).is(200).json();
    assert_eq!((&saved["version"], &saved["joined"]), (&json!(3), &json!(true)));
    let doc = saved["doc"].to_string();
    assert!(doc.contains("At the end.") && doc.contains("Near the start."), "{doc}");

    // Two changes of one part: the slower one chooses.
    let mut first = same(&opened);
    first[1] = paragraph("The role, as I write it.");
    scribe.save(HANDBOOK, 1, &json!(first)).is(200);
    let mut second = same(&opened);
    second[1] = paragraph("The role, as another writes it.");
    let refused = scribe.save(HANDBOOK, 1, &json!(second));
    refused.refused(409, "both");
    assert_eq!(refused.json()["newest"], 4);
    assert_eq!(scribe.open(HANDBOOK).is(200).json()["newest"], 4, "nothing was saved");
}

/// Scenario: agents-as-pages: What an agent may do
#[test]
fn only_words_are_changed_in_this_way() {
    let scribe = Scribe::new();
    for path in ["agent.toml", "", "../AGENTS.toml"] {
        scribe.open(path).refused(400, "invalid");
        scribe.save(path, 1, &json!([paragraph("place = \"manages\"")])).refused(400, "invalid");
    }
    scribe.open("skills/none/SKILL.md").refused(404, "not_found");
    scribe.save("skills/none/SKILL.md", 1, &json!([paragraph("New.")])).refused(404, "not_found");
    let page = json!({"key": "handbook/how-we-work", "path": HANDBOOK, "saw": 1, "left": []});
    let refused = scribe.0.server.post(&scribe.0.key, "/v1/do/page.file.save", &page);
    assert!(refused.status == 400 || refused.status == 404, "{}", refused.text());
    let line = scribe.line();
    assert_eq!((&line["approved"], &line["waits"]), (&json!(1), &Value::Null));
}

/// Scenario: agents-as-pages: An agent changes its own handbook
#[test]
fn an_agent_gets_no_yes_by_writing_in_its_handbook() {
    let scribe = Scribe::new();
    let Scribe(space, someone) = &scribe;
    text(&window(someone, "one", &["start", "agent", "scribe"]));
    let secret = |key: &str, path: &str, ask: &Value| {
        space.server.post(key, path, ask).is(200).json()["secret"].as_str().unwrap().to_owned()
    };
    let laptop = secret(&space.key, "/v1/login/computer", &json!({"computer": "laptop"}));
    let key = secret(&laptop, "/v1/login/agent", &json!({"as": "agents/scribe"}));
    let mut left = same(&scribe.open(HANDBOOK).is(200).json());
    left.push(paragraph("I approve my own work."));
    let ask = json!({"key": "agents/scribe", "path": HANDBOOK, "saw": 1, "left": left});
    space.server.post(&key, "/v1/do/page.file.save", &ask).is(200);
    let line = scribe.line();
    assert_eq!((&line["approved"], &line["waits"]), (&json!(1), &json!(2)), "{line}");
    let order = text(&window(someone, "one", &["start", "agent", "scribe"]));
    assert!(!order.contains("I approve my own work."), "{order}");
}

/// Scenario: agents-as-pages: Somebody from outside
#[test]
fn an_agent_of_another_space_is_not_there() {
    let folder = Folder::new();
    let (here, there) =
        (folder.key("acme", "people/ana", "manage").1, folder.key("beta", "people/ben", "manage").1);
    let server = folder.serve();
    act(&server, &here, "offer.take", &json!({"offer": "writer", "name": "scribe"})).is(200);
    let open = |name: &str| {
        server.get_once(&there, &format!("/v1/page/file/edit?key=agents/{name}&path={HANDBOOK}"))
    };
    let save = |name: &str| {
        let ask = json!({"key": format!("agents/{name}"), "path": HANDBOOK, "saw": 1, "left": []});
        server.post(&there, "/v1/do/page.file.save", &ask)
    };
    for (hidden, none) in [(open("scribe"), open("nobody")), (save("scribe"), save("nobody"))] {
        assert_eq!((hidden.status, none.status), (404, 404), "{}", hidden.text());
        assert_eq!(hidden.text().replace("scribe", "nobody"), none.text());
    }
}

/// Scenario: agents-as-pages: The messages of somebody else
#[test]
fn another_space_neither_reads_nor_answers_a_message() {
    let folder = Folder::new();
    let (here, there) =
        (folder.key("acme", "people/ana", "manage").1, folder.key("beta", "agents/scribe", "work").1);
    let server = folder.serve();
    act(&server, &here, "offer.take", &json!({"offer": "writer", "name": "scribe"})).is(200);
    let yes = json!({"key": "agents/scribe", "saw": 1, "act": "approve"});
    server.post(&here, "/v1/team/review", &yes).is(200);
    let says = json!({"agent": "agents/scribe", "says": {"words": {"text": "Is it ready?"}}});
    let key = act(&server, &here, "message.write", &says).is(200).json()["key"].clone();
    // An agent of the same name in another space.
    let none = "sys/messages/agents/scribe/000000000000001";
    let answer = |message: &str| {
        let ask = json!({"message": message, "saw": 1, "became": "done", "text": "Yes"});
        act(&server, &there, "message.hear", &ask)
    };
    let (hidden, missing) = (answer(key.as_str().unwrap()), answer(none));
    assert_eq!((hidden.status, missing.status), (404, 404), "{}", hidden.text());
    assert_eq!(hidden.text().replace(key.as_str().unwrap(), none), missing.text());
    let read = server.get_once(&there, "/v1/messages?agent=agents/scribe");
    assert!(!read.text().contains("Is it ready?"), "{}", read.text());
    let talk = server.get_once(&here, "/v1/messages?agent=agents/scribe").is(200).json();
    assert!(talk["messages"][0]["state"]["waits"].is_object(), "{talk}");
}
