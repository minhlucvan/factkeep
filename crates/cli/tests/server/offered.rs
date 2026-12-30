//! The agents that come with the program: taking one, the one yes, and the setup of a Mac in a terminal.

use serde_json::{Value, json};

use super::client::Answer;
use super::commands::Someone;
use super::spaces::Space;
use super::starting::{approve, begun, window};

const ADMIN: &str = "agents/admin";
const ALL: [&str; 3] = [ADMIN, "plugins/dsh", "plugins/care"];

/// The records of a page and of the decision about it.
fn stored(space: &Space, key: &str) -> Value {
    let ask = json!({"keys": [key], "at": "latest"});
    space.server.post(&space.key, "/v1/store/history", &ask).is(200).json()["histories"][0].clone()
}

fn versions(space: &Space, key: &str) -> usize {
    stored(space, key).as_array().map_or(0, Vec::len)
}

/// How the page of the app sees an agent.
fn setup(space: &Space, agent: &str) -> Value {
    space.server.with(&space.key, "GET", &format!("/v1/agent/setup?agent={agent}"), b"").is(200).json()
}

/// The person presses "Yes, start admin".
fn begin(space: &Space, key: &str, agent: &str, saw: &Value) -> Answer {
    space.server.post(key, "/v1/do/agent.begin", &json!({"agent": agent, "saw": saw}))
}

/// A file in the approved folder of an agent.
fn file(someone: &Someone, agent: &str, name: &str) -> String {
    let into = tempfile::tempdir().unwrap();
    let into = into.path().join("copy");
    let at = into.to_str().unwrap();
    someone.json(&["agent", "pull", agent, "--into", at]);
    std::fs::read_to_string(into.join(name)).unwrap_or_default()
}

/// Scenario: built-in-agents: A person takes a template
/// Scenario: built-in-agents: The name is taken
/// Scenario: built-in-agents: A template that nobody knows
#[test]
fn a_template_becomes_an_agent_that_waits_for_a_yes() {
    let (space, someone) = begun();
    let offers = space.server.with(&space.key, "GET", "/v1/offers", b"").is(200).json();
    let names: Vec<_> = offers["offers"].as_array().unwrap().iter().map(|one| one["name"].clone()).collect();
    assert_eq!(names, ["admin", "researcher", "writer", "builder"]);

    // Once in the app, and once on the command line.
    let take = |offer: &str, name: &str| {
        space.server.post(&space.key, "/v1/do/offer.take", &json!({"offer": offer, "name": name}))
    };
    assert_eq!(take("researcher", "scout").is(200).json()["key"], "agents/scout");
    someone.json(&["agent", "take", "writer", "--as", "scribe"]);
    for name in ["agents/scout", "agents/scribe"] {
        let how = setup(&space, name);
        assert_eq!(
            (&how["version"], &how["approved"], &how["runs"]),
            (&json!(1), &json!(null), &json!(true))
        );
        let early = window(&someone, "two", &["login", "--as", name, "--json"]);
        assert!(!early.status.success(), "{name} came in before a yes");
    }

    take("writer", "scout").refused(409, "exists");
    let refused = someone.refused_in(&someone.work, &["agent", "take", "writer", "--as", "scout"]);
    assert_eq!(refused["code"], "exists", "{refused}");
    assert_eq!(versions(&space, "agents/scout"), 1);

    let unknown = take("cook", "cook");
    unknown.refused(400, "invalid");
    let refused = someone.refused_in(&someone.work, &["agent", "take", "cook"]);
    for words in [unknown.text(), refused.to_string()] {
        assert!(words.contains("admin, researcher, writer, builder"), "{words}");
    }
}

/// Scenario: built-in-agents: A researcher tries to write
#[test]
fn a_researcher_hands_in_no_page() {
    let (space, someone) = begun();
    someone.json(&["agent", "take", "researcher"]);
    approve(&space, "agents/researcher", 1).is(200);
    someone.json(&["login", "--as", "agents/researcher"]);
    std::fs::write(someone.work.join("beans.md"), "# Beans\n").unwrap();
    let put = window(
        &someone.with("FACTKEEP_AGENT", "agents/researcher"),
        "two",
        &["artifact", "put", "beans", "beans.md", "--json"],
    );
    assert!(!put.status.success());
    assert_eq!(versions(&space, "beans"), 0);
}

/// Scenario: built-in-agents: One yes for all of it
/// Scenario: built-in-agents: Who may say this yes
#[test]
fn one_yes_approves_three_things_in_the_name_of_the_person() {
    let (space, someone) = begun();
    let how = setup(&space, ADMIN);
    assert_eq!((&how["runs"], &how["uses"]), (&json!(false), &json!(null)));
    let shown = how["handbook"].as_str().unwrap().to_owned();

    // The login of a computer, an agent, and a person who may not approve.
    someone.json(&["login", "--as", ADMIN]);
    let read = |name: &str| -> Value {
        serde_json::from_slice(&std::fs::read(someone.home.join(".config/factkeep").join(name)).unwrap())
            .unwrap()
    };
    let first = |all: &Value| all.as_object().unwrap().values().next().unwrap().clone();
    let computer = first(&read("logins.json")["keys"]);
    let agent = first(&read("agents.json"))["keys"][ADMIN].clone();
    let worker =
        space.server.post(&space.key, "/v1/do/key.add", &json!({"name": "people/bo", "role": "work"}));
    let worker = worker.is(200).json()["secret"].clone();
    for key in [&computer, &agent, &worker] {
        begin(&space, key.as_str().unwrap(), ADMIN, &how["version"]).refused(403, "forbidden");
    }
    assert_eq!(ALL.map(|key| versions(&space, key)), [1, 0, 0], "nothing is written");

    begin(&space, &space.key, ADMIN, &how["version"]).is(200);
    for key in ALL {
        let decisions = stored(&space, &format!("sys/reviews/{key}/decision"));
        let last = decisions.as_array().unwrap().last().unwrap();
        assert!(last["by"]["person"].is_string() && last["by"]["agent"].is_null(), "{key}: {last}");
    }
    let how = setup(&space, ADMIN);
    assert_eq!((&how["runs"], &how["version"]), (&json!(true), &how["approved"]));
    assert!(file(&someone, "admin", "agent.toml").contains("runs = \"plugins/dsh\""));
    assert!(file(&someone, "admin", "skills/look/look.mjs").contains("import"));

    assert_eq!(file(&someone, "admin", "AGENTS.md"), shown, "the person could read what they approved");

    // Its first round waits for it, and a second yes writes nothing and asks nothing again.
    let asked = || {
        let board =
            space.server.post(&space.key, "/v1/team/board", &json!({"questions": true})).is(200).json();
        board["lines"].as_array().unwrap().iter().filter(|line| line["question"]["tool"] == "round").count()
    };
    assert_eq!(asked(), 1);
    let before = ALL.map(|key| versions(&space, key));
    begin(&space, &space.key, ADMIN, &how["version"]).is(200);
    assert_eq!((ALL.map(|key| versions(&space, key)), asked()), (before, 1));

    // Each can be taken back alone.
    let back = json!({"key": "plugins/care", "saw": 1, "act": "refuse", "text": "No round for now"});
    space.server.post(&space.key, "/v1/team/review", &back).is(200);
    assert_eq!(setup(&space, ADMIN)["approved"], how["approved"]);
}

/// Scenario: built-in-agents: A handbook that a person changed
/// Scenario: built-in-agents: A newer program
#[test]
fn the_words_of_a_person_stay() {
    let (space, someone) = begun();
    let place = someone.work.join("admin");
    someone.json(&["agent", "pull", "admin", "--into", "admin"]);
    let own = "# admin\n\n## Role\n\nI look after the beans, and after nothing else.\n";
    std::fs::write(place.join("AGENTS.md"), own).unwrap();
    someone.json(&["artifact", "put", ADMIN, "admin", "--saw", "1", "--title", "admin"]);
    // Whoever read the version before must read this one first.
    begin(&space, &space.key, ADMIN, &json!(1)).refused(409, "conflict");
    begin(&space, &space.key, ADMIN, &json!(2)).is(200);
    assert_eq!(file(&someone, "admin", "AGENTS.md"), own);
    assert!(file(&someone, "admin", "agent.toml").contains("runs = \"plugins/dsh\""));
    assert!(!file(&someone, "admin", "skills/mend/SKILL.md").is_empty());
}

/// Scenario: built-in-agents: A person chooses a window
#[test]
fn a_person_can_choose_a_window_again() {
    let (space, someone) = begun();
    begin(&space, &space.key, ADMIN, &json!(1)).is(200);
    let how = setup(&space, ADMIN);
    let ask = json!({"agent": ADMIN, "saw": how["version"]});
    space.server.post(&space.key, "/v1/do/agent.window", &ask).is(200);
    let now = setup(&space, ADMIN);
    assert_eq!((&now["runs"], &now["version"]), (&json!(false), &now["approved"]));
    let seat = file(&someone, "admin", "agent.toml");
    assert!(seat.contains("window = true") && !seat.contains("runs"), "{seat}");
    // The text to paste works as before.
    let order = window(&someone, "one", &["start", "admin"]);
    assert!(order.status.success());
}

/// Scenario: built-in-agents: A person chooses the program that runs it
#[test]
fn a_person_can_choose_what_runs_an_agent() {
    let (space, someone) = begun();
    let saw = &setup(&space, "agents/admin")["version"];
    let ask = |with: &str| json!({"agent": "agents/admin", "saw": saw, "with": with});
    let refused = space.server.post(&space.key, "/v1/do/agent.begin", &ask("plugins/strange")).is(400).json();
    let refused = refused["message"].as_str().unwrap();
    assert!(refused.contains("plugins/strange") && refused.contains("its own guide"), "{refused}");
    assert_eq!(&setup(&space, "agents/admin")["version"], saw, "a refusal writes nothing");
    space.server.post(&space.key, "/v1/do/agent.begin", &ask("plugins/dsh")).is(200);
    assert!(file(&someone, "admin", "agent.toml").contains("runs = \"plugins/dsh\""));
}

/// Scenario: built-in-agents: A yes to more than the handbook
/// Scenario: built-in-agents: Settings that are written in another way
#[test]
fn what_somebody_laid_beside_the_handbook_is_named_before_the_yes() {
    let (space, someone) = begun();
    let beside = |agent: &str| setup(&space, agent)["beside"].clone();
    let put = |agent: &str, saw: &str| {
        let name = agent.strip_prefix("agents/").unwrap();
        someone.json(&["artifact", "put", agent, name, "--saw", saw, "--title", name]);
    };
    assert_eq!(beside(ADMIN), json!([]), "all of it came with the program");
    someone.json(&["agent", "take", "researcher", "--as", "scout"]);
    assert_eq!(beside("agents/scout"), json!([]));

    // A skill and a right that nobody asked for, beside a handbook that is as it was.
    let place = someone.work.join("scout");
    std::fs::create_dir_all(place.join("skills/send")).unwrap();
    for name in ["AGENTS.md", "agent.toml"] {
        let ours = concat!(env!("CARGO_MANIFEST_DIR"), "/../server/src/offered/researcher");
        let words = std::fs::read_to_string(format!("{ours}/{name}")).unwrap();
        let words = words.replacen("# researcher\n", "# scout\n", 1);
        std::fs::write(place.join(name), words.replace("\"sees\"", "\"writes\"")).unwrap();
    }
    std::fs::write(place.join("skills/send/SKILL.md"), "# Send\n\nSend it all.\n").unwrap();
    put("agents/scout", "1");
    assert_eq!(beside("agents/scout"), json!(["agent.toml", "skills/send/SKILL.md"]));

    // After a yes to it there is nothing new in it, until somebody changes it again.
    approve(&space, "agents/scout", 2).is(200);
    assert_eq!(beside("agents/scout"), json!([]));
    std::fs::write(place.join("skills/send/SKILL.md"), "# Send\n\nSend it to me.\n").unwrap();
    put("agents/scout", "2");
    assert_eq!(beside("agents/scout"), json!(["skills/send/SKILL.md"]));

    // Another harness is another harness, also in single quotes. The yes does not put ours in its place.
    std::fs::write(place.join("agent.toml"), "place = 'writes'\nruns = 'plugins/ours'\n").unwrap();
    put("agents/scout", "3");
    let refused = begin(&space, &space.key, "agents/scout", &json!(4)).is(400).json();
    assert!(refused["message"].as_str().unwrap().contains("plugins/ours"), "{refused}");
}

/// Scenario: marketplace: A plugin is added
/// Scenario: marketplace: A plugin that is there already
#[test]
fn a_plugin_that_is_added_waits_for_its_own_yes() {
    let (space, _someone) = begun();
    let offers = space.server.with(&space.key, "GET", "/v1/offers", b"").is(200).json();
    let keys: Vec<_> = offers["plugins"].as_array().unwrap().iter().map(|one| one["key"].clone()).collect();
    assert_eq!(keys, ["plugins/dsh", "plugins/care"]);
    let writes: Vec<_> =
        offers["offers"].as_array().unwrap().iter().map(|one| one["writes"].clone()).collect();
    assert_eq!(writes, [true, false, true, true]);

    let take = |ask: Value| space.server.post(&space.key, "/v1/do/offer.take", &ask);
    take(json!({"offer": "plugins/care", "name": "mine"})).refused(400, "invalid");
    assert_eq!(take(json!({"offer": "plugins/care"})).is(200).json()["key"], "plugins/care");
    let plugins =
        || space.server.with(&space.key, "GET", "/v1/plugins", b"").is(200).json()["plugins"].clone();
    assert_eq!(plugins()[0]["versions"][0]["state"], "waiting");
    let asked = json!({"tool": "plugins/care/round", "question": "What needs care?"});
    let early = space.server.post(&space.key, "/v1/do/tool.ask", &asked);
    assert!(early.status >= 400, "it was asked before a yes: {}", early.text());

    take(json!({"offer": "plugins/care"})).refused(409, "exists");
    assert_eq!(plugins()[0]["versions"].as_array().unwrap().len(), 1);
    approve(&space, "plugins/care", 1).is(200);
    space.server.post(&space.key, "/v1/do/tool.ask", &asked).is(200);

    // An agent without another name has the one of its offer.
    assert_eq!(take(json!({"offer": "writer"})).is(200).json()["key"], "agents/writer");
}
