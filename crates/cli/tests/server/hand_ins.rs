//! A space that somebody hands in as files, on a server: who reads it on each way, and the yes. What the rule itself is,
//! `crates/team/tests/space_code.rs` says on each store.

use std::fs;

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Folder, Server};
use crate::commands::{Someone, err};
use crate::reads::look;

const WORD: &str = "marzipan";

struct World {
    _folder: Folder,
    server: Server,
    ana: String,
    writer: String,
    reader: String,
}

impl World {
    fn new() -> Self {
        let folder = Folder::new();
        let key = |name: &str, role: &str| folder.key("acme", name, role).1;
        let (ana, writer) = (key("people/ana", "approve"), key("agents/writer", "work"));
        let reader = key("people/guest", "read");
        let server = folder.serve();
        Self { _folder: folder, server, ana, writer, reader }
    }

    /// An agent hands in a kind that is all about one word.
    fn waits(&self) -> String {
        let kind = format!("title = \"{WORD}\"\n\n[[property]]\nname = \"Stock\"\ntype = \"number\"\n");
        let here =
            json!({"types/sweet/kind.toml": kind, "types/sweet/README.md": format!("About {WORD}.\n")});
        let ask = json!({"title": format!("A kind for {WORD}"), "got": {}, "here": here});
        let done = act(&self.server, &self.writer, "hand_in.begin", &ask).is(200).json();
        done["hand_in"]["key"].as_str().unwrap().to_owned()
    }

    fn one(&self, key: &str, on: &str) -> Value {
        look(&self.server, key, &format!("hand-in?key={on}")).is(200).json()
    }

    fn says(&self, on: &str, yes: bool) -> Value {
        let now = self.one(&self.ana, on);
        json!({"hand_in": on, "saw": now["version"], "yes": yes, "shown": now["shown"], "text": "Too sweet"})
    }
}

/// Scenario: space-code: No way around the doors
#[test]
fn every_other_way_finds_nothing() {
    let world = World::new();
    let on = world.waits();
    let (server, all) = (&world.server, [&world.reader, &world.writer, &world.ana]);
    for key in all {
        let post = |path: &str, ask: Value| server.post(key, path, &ask);
        let page = json!({"after": null, "limit": 1_000});
        let ways = [
            post("/v1/store/get", json!({"keys": [on]})),
            post("/v1/store/history", json!({"keys": [on]})),
            post("/v1/store/scan", json!({"scope": null, "page": page})),
            post("/v1/store/scan", json!({"scope": "sys/hand-ins", "page": page})),
            post("/v1/store/changed", json!({"after": 0, "limit": 1_000})),
            look(server, key, "find?words=marz"),
            look(server, key, "map"),
            look(server, key, &format!("page?key={on}")),
            look(server, key, "changes?since=0"),
            look(server, key, "today"),
        ];
        for (number, way) in ways.iter().enumerate() {
            let said = way.text();
            assert!(!said.contains(WORD), "way {number}: {said}");
            // Whoever names it hears its name again, and nobody else does.
            assert!(!said.contains(&on) || [0, 1, 7].contains(&number), "way {number}: {said}");
        }
        for (tool, ask) in [
            ("find", json!({"words": WORD})),
            ("find", json!({"words": WORD, "scope": "sys/hand-ins"})),
            ("get", json!({"keys": [on]})),
            ("history", json!({"key": on})),
        ] {
            let said = format!("{:?}", server.tool(key, tool, &ask));
            assert!(!said.contains(&format!("About {WORD}")), "{tool}: {said}");
            assert!(!said.contains(&format!("A kind for {WORD}")), "{tool}: {said}");
        }
    }
}

/// Scenario: space-code: No way around the doors
#[test]
fn a_copy_of_all_has_nothing_of_it() {
    let world = World::new();
    world.server.write(&world.writer, "shop/open", &json!(true), "proposed").is(200);
    let on = world.waits();
    let keeper = Someone::logged_in(&world.server, &world.reader);
    let from = format!("http://{}", world.server.address);
    for scope in ["shop", "sys/hand-ins"] {
        let to = format!("sqlite://{}.db", scope.replace('/', "-"));
        let copy = keeper.run(&["edge", "--from", &from, "--scope", scope, "--to", &to, "--yes"]);
        // What Factkeep keeps for itself is no scope at all.
        assert_eq!(copy.status.success(), scope == "shop", "{}", err(&copy));
        let said = format!("{}{}", String::from_utf8_lossy(&copy.stdout), err(&copy));
        assert!(!said.contains(WORD) && !said.contains(&on), "{said}");
    }
    for file in fs::read_dir(&keeper.work).unwrap() {
        let bytes = fs::read(file.unwrap().path()).unwrap_or_default();
        assert!(!crate::client::contains(&bytes, WORD));
    }
}

/// Scenario: space-code: The yes
/// Scenario: space-code: An agent says yes
#[test]
fn a_person_says_yes_to_what_they_read() {
    let world = World::new();
    let on = world.waits();
    let waits = look(&world.server, &world.reader, "hand-ins").is(200).json();
    assert_eq!(waits["hand_ins"][0]["key"], json!(on), "{waits}");
    let good = world.says(&on, true);
    act(&world.server, &world.writer, "hand_in.decide", &good).refused(403, "forbidden");
    act(&world.server, &world.reader, "hand_in.decide", &good).refused(403, "forbidden");
    let mut other = good.clone();
    other["shown"] = json!("0123456789abcdef");
    act(&world.server, &world.ana, "hand_in.decide", &other).refused(409, "out_of_date");
    look(&world.server, &world.ana, "page?key=types/sweet").refused(404, "unknown_name");
    act(&world.server, &world.ana, "hand_in.decide", &good).is(200);
    look(&world.server, &world.ana, "page?key=types/sweet").is(200);
    assert_eq!(world.one(&world.reader, &on)["ended"]["how"], "yes");
    act(&world.server, &world.ana, "hand_in.decide", &good).refused(400, "invalid");
}

/// Scenario: space-code: The yes
#[test]
fn an_agent_and_a_person_do_it_in_the_terminal() {
    let world = World::new();
    let agent = Someone::logged_in(&world.server, &world.writer);
    let person = Someone::logged_in(&world.server, &world.ana).with("FACTKEEP_KEY", &world.ana);
    agent.json(&["space", "get", "acme"]);
    fs::create_dir_all(agent.work.join("acme/types/sweet")).unwrap();
    fs::write(agent.work.join("acme/types/sweet/kind.toml"), "title = \"Sweet\"\n").unwrap();
    let done = agent.json(&["space", "hand-in", "Sweets", "acme"]);
    let on = done["hand_in"]["key"].as_str().unwrap();
    let shown = person.json(&["space", "show", on]);
    assert_eq!(shown["title"], "Sweets");
    let said = person.run(&["space", "yes", on]);
    assert!(!said.status.success() && err(&said).contains("--shown"), "{}", err(&said));
    person.json(&["space", "yes", on, "--shown", shown["shown"].as_str().unwrap()]);
    assert_eq!(agent.json(&["space", "list"])["hand_ins"], json!([]));
    look(&world.server, &world.ana, "page?key=types/sweet").is(200);
    // The folder of the agent says the same as the space now.
    agent.json(&["space", "get", "acme"]);
    assert_eq!(agent.json(&["space", "hand-in", "Again", "acme"])["hand_in"], Value::Null);
}
