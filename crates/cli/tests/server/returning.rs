//! A person brings an agent back into a new window, over the web and with the command.

use std::path::{Path, PathBuf};
use std::process::Output;

use serde_json::{Value, json};

use crate::client::{Answer, Folder, Server};
use crate::commands::{Someone, err, text};
use crate::hooks::hook;
use crate::spaces::Space;
use crate::starting::{approve, begun, give, prepare, window};

/// As one running copy.
fn by(server: &Server, key: &str, copy: &str, path: &str, body: &Value) -> Answer {
    let bearer = format!("Bearer {key}");
    let headers = [("Authorization", bearer.as_str()), ("X-Factkeep-Instance", copy)];
    server.ask("POST", path, &headers, body.to_string().as_bytes())
}

/// A workspace with a writer that came in through the login of Ben, who may only write.
struct Team {
    server: Server,
    ana: String,
    ben: String,
    /// The login of his computer.
    laptop: String,
    writer: String,
    _folder: Folder,
}

impl Team {
    fn new() -> Self {
        let folder = Folder::new();
        let ana = folder.key("acme", "people/ana", "manage").1;
        let ben = folder.key("acme", "people/ben", "work").1;
        let server = folder.serve();
        let secret = |answer: Answer| answer.is(200).json()["secret"].as_str().unwrap().to_owned();
        let laptop = secret(server.post(&ben, "/v1/login/computer", &json!({"computer": "laptop"})));
        let writer = secret(server.post(&laptop, "/v1/login/agent", &json!({"as": "agents/writer"})));
        Self { server, ana, ben, laptop, writer, _folder: folder }
    }

    /// The task that this copy claimed, as `held`.
    fn claims(&self, copy: &str, task: &str) -> Value {
        give(&self.server, &self.ana, task, "agents/writer");
        by(&self.server, &self.writer, copy, "/v1/do/task.claim", &json!({})).is(200).json()["held"]
            .clone()
    }

    fn copies(&self, key: &str) -> Vec<Value> {
        let all = self.server.get_once(key, "/v1/agent/copies?agent=agents/writer").is(200).json();
        all["copies"].as_array().unwrap().clone()
    }

    fn asks(&self, key: &str, copy: Option<&str>) -> Answer {
        let mut ask = json!({"agent": "agents/writer"});
        if let Some(copy) = copy {
            ask["copy"] = json!(copy);
        }
        self.server.post(key, "/v1/do/agent.back", &ask)
    }

    fn word(&self, copy: Option<&str>) -> String {
        self.asks(&self.ana, copy).is(200).json()["word"].as_str().unwrap().to_owned()
    }

    fn comes(&self, copy: &str, word: &str) -> Answer {
        by(&self.server, &self.writer, copy, "/v1/do/agent.return", &json!({"word": word}))
    }

    fn hands_in(&self, copy: &str, held: &Value) -> Answer {
        let push = json!({"held": held, "done": true, "note": "Finished"});
        by(&self.server, &self.writer, copy, "/v1/team/push", &push)
    }
}

/// Scenario: agent-return: The agent of yesterday
/// Scenario: agent-return: The old window wakes up
/// Scenario: agent-return: The old window reads
/// Scenario: agent-return: The line is used twice
#[test]
fn a_new_window_takes_the_place_of_the_old_one() {
    let team = Team::new();
    let held = team.claims("old", "report");
    let word = team.word(None);
    // Nothing changed so far.
    let more = json!({"held": held, "minutes": 40});
    let held = by(&team.server, &team.writer, "old", "/v1/do/task.renew", &more).is(200).json()["held"].clone();

    let came = team.comes("new", &word).is(200).json();
    assert_eq!((&came["by"], &came["copy"]), (&json!("people/ana"), &json!("old")));
    assert_eq!((&came["took"][0]["task"], &came["took"][0]["instance"]), (&held["task"], &json!("new")));
    assert_eq!(came["computer"], "laptop");
    team.comes("third", &word).refused(404, "not_found");

    // The old one writes nothing more, and hears why. It still reads.
    give(&team.server, &team.ana, "next", "agents/writer");
    let fact = json!({
        "writes": [{"key": "a", "fact": {"value": 1, "kind": "observed", "status": "proposed"}}],
        "expected": []
    });
    for (path, body) in [
        ("/v1/team/push", json!({"held": held, "done": true, "note": "Finished"})),
        ("/v1/do/task.claim", json!({})),
        ("/v1/store/commit", fact),
        ("/v1/do/message.write", json!({"agent": "agents/writer", "says": {"stop": {"why": "it is late"}}})),
    ] {
        let refused = by(&team.server, &team.writer, "old", path, &body);
        assert_eq!(refused.status, 403, "{path}: {}", refused.text());
        let refused = refused.json();
        assert_eq!(refused["code"], "replaced", "{path}: {refused}");
        let words = refused["message"].as_str().unwrap();
        for part in ["people/ana brought this agent back", " UTC", "still in your folder"] {
            assert!(words.contains(part), "{path}: no `{part}`: {words}");
        }
    }
    by(&team.server, &team.writer, "old", "/v1/store/get", &json!({"keys": ["agents/writer"]})).is(200);
    team.hands_in("new", &held).is(200);
    // It is no window that anybody has to choose from any more.
    assert!(team.copies(&team.ana).iter().all(|one| one["instance"] != "old"));
}

/// Scenario: agent-return: Two copies at work
/// Scenario: agent-return: Nobody was chosen
#[test]
fn only_the_one_that_was_chosen_is_replaced() {
    let team = Team::new();
    let (one, two) = (team.claims("one", "first"), team.claims("two", "second"));
    let refused = team.asks(&team.ana, None);
    assert_eq!(refused.status, 409, "{}", refused.text());
    let refused = refused.json();
    assert_eq!((&refused["code"], refused["copies"].as_array().unwrap().len()), (&json!("several"), 2));
    for copy in refused["copies"].as_array().unwrap() {
        assert!(copy["heard_at"].is_string() && copy["holds"][0]["title"].is_string(), "{copy}");
    }
    team.comes("new", &team.word(Some("one"))).is(200);
    team.hands_in("one", &one).refused(403, "replaced");
    team.hands_in("two", &two).is(200);
    team.asks(&team.ana, Some("nobody")).refused(404, "not_found");
}

/// Scenario: agent-return: Somebody else tries
/// Scenario: agent-return: Another space
#[test]
fn only_a_person_who_answers_for_it_does_this() {
    let team = Team::new();
    team.claims("old", "report");
    let folder = &team._folder;
    let [cleo, dan] = [("people/cleo", "work"), ("people/dan", "read")]
        .map(|(name, role)| folder.key("acme", name, role).1);
    let eve = folder.key("beta", "people/eve", "manage").1;
    for key in [&team.writer, &team.laptop, &cleo, &dan] {
        let refused = team.asks(key, None);
        assert_eq!(refused.status, 403, "{}", refused.text());
        assert!(refused.text().contains("through whose login"), "{}", refused.text());
    }
    // Whoever cannot replace it does not learn the name of the computer.
    assert!(team.copies(&cleo)[0]["computer"].is_null());
    assert_eq!(team.copies(&team.ben)[0]["computer"], "laptop");
    team.asks(&eve, None).refused(404, "not_found");
    let theirs = team.server.get_once(&eve, "/v1/agent/copies?agent=agents/writer").is(200).json();
    assert_eq!(theirs, json!({"copies": []}));
    // Ben let it in, so he can.
    team.asks(&team.ben, Some("old")).is(200);
}

fn pull(someone: &Someone, copy: Option<&str>, to: &Path) -> Output {
    let mut command = someone.command(&someone.work, &["pull", "--into", to.to_str().unwrap()]);
    command.envs(copy.map(|copy| ("FACTKEEP_INSTANCE", copy)));
    command.env("FACTKEEP_AGENT", "writer").output().unwrap()
}

/// In a window that has no name, in this folder.
fn nameless(someone: &Someone, folder: &Path, copy: Option<&str>, args: &[&str]) -> Output {
    let mut command = someone.command(folder, args);
    command.envs(copy.map(|copy| ("FACTKEEP_INSTANCE", copy)));
    command.env("FACTKEEP_AGENT", "writer").output().unwrap()
}

/// A space with a writer that a person approved.
fn with_a_writer() -> (Space, Someone) {
    let (space, someone) = begun();
    text(&window(&someone, "one", &["start", "admin"]));
    prepare(&someone, "writer", 0, "Write in short sentences.");
    approve(&space, "agents/writer", 1).is(200);
    (space, someone)
}

fn word(space: &Space) -> String {
    let ask = json!({"agent": "agents/writer"});
    let back = space.server.post(&space.key, "/v1/do/agent.back", &ask).is(200).json();
    back["word"].as_str().unwrap().to_owned()
}

/// The name that an order gave to a window.
fn name_in(order: &str) -> String {
    let (_, rest) = order.split_once("FACTKEEP_INSTANCE=").expect(order);
    rest.split(['`', ' ']).next().unwrap().to_owned()
}

fn refused(output: &Output, part: &str) {
    let words = err(output);
    assert!(
        !output.status.success() && words.contains("writes nothing more") && words.contains(part),
        "{words}"
    );
}

/// Scenario: agents-as-pages: A window that was replaced
#[test]
fn a_replaced_window_reads_and_answers_no_message() {
    let (space, someone) = with_a_writer();
    text(&window(&someone, "old", &["start", "agent", "writer"]));
    text(&window(&someone, "new", &["start", "agent", "writer", "--back", &word(&space)]));
    let ask = json!({"agent": "agents/writer", "says": {"words": {"text": "Is it ready?"}}});
    let key = space.server.post(&space.key, "/v1/do/message.write", &ask).is(200).json()["key"].clone();
    refused(&window(&someone, "old", &["agent", "hear"]), "people/");
    refused(&window(&someone, "old", &["agent", "answer", key.as_str().unwrap(), "Yes"]), "people/");
    let talk = space.server.get_once(&space.key, "/v1/messages?agent=agents/writer").is(200).json();
    assert!(talk["messages"][0]["state"]["waits"].is_object(), "{talk}");
    text(&window(&someone, "new", &["agent", "hear"]));
}

/// Scenario: agent-return: Two windows of a program without names
#[test]
fn two_windows_without_names_do_not_share_a_task() {
    let (space, someone) = with_a_writer();
    let made = space.server.post(&space.key, "/v1/team/assign", &json!({"tasks": [{"name": "report", "title": "report", "goal": "Sum up.", "for": "agents/writer"}]})).is(200).json();
    let report = made["tasks"][0].as_str().unwrap().to_owned();
    let begin = || {
        let order = text(&someone.command(&someone.work, &["start", "agent", "writer"]).output().unwrap());
        name_in(&order)
    };
    let (one, two) = (begin(), begin());
    assert_ne!(one, two);
    let pull = |copy: &str, into: &str| {
        nameless(&someone, &someone.work, Some(copy), &["pull", &report, "--into", into])
    };
    text(&pull(&one, "first"));
    let second = pull(&two, "second");
    assert!(!second.status.success() && !someone.work.join("second").exists(), "{}", err(&second));
    // The start itself leaves no window behind that nobody opened.
    let all = space.server.get_once(&space.key, "/v1/agent/copies?agent=agents/writer").is(200).json();
    let all = all["copies"].as_array().unwrap();
    assert!(all.iter().all(|copy| copy["nameless"] == false), "{all:?}");
    // In the folder of the task a forgotten name does no harm.
    text(&nameless(&someone, &someone.work.join("first"), None, &["push", "--done", "--note", "Finished"]));
}

/// Scenario: agent-return: Two windows in one folder
/// Scenario: agent-return: The new window forgets its name
/// Scenario: agent-return: The next window
/// Scenario: agent-return: The folder of the task is here
#[test]
fn a_program_without_names_gets_one() {
    let (space, someone) = with_a_writer();
    let start = ["start", "agent", "writer"];
    // A window of a program from before, which gave no names.
    text(&someone.command(&someone.work, &["login", "--as", "writer"]).output().unwrap());
    give(&space.server, &space.key, "report", "agents/writer");
    let folder: PathBuf = someone.work.join("report");
    text(&pull(&someone, None, &folder));
    std::fs::create_dir_all(folder.join("outputs")).unwrap();
    std::fs::write(folder.join("outputs/half.md"), "Half").unwrap();

    let word = word(&space);
    let order =
        text(&someone.command(&someone.work, &[&start[..], &["--back", &word]].concat()).output().unwrap());
    let name = name_in(&order);
    assert!(name.starts_with("back-") && order.contains("report"), "{order}");
    assert_eq!(std::fs::read_to_string(folder.join("outputs/half.md")).unwrap(), "Half");

    refused(
        &nameless(&someone, &folder, None, &["push", "--done", "--note", "x"]),
        "set the name that your order",
    );
    refused(
        &nameless(&someone, &someone.work, None, &["add", "a", "--value", "1", "--kind", "observed"]),
        "set the name",
    );
    text(&nameless(&someone, &folder, Some(&name), &["push", "--done", "--note", "Finished"]));

    // The next one here gets a name without being asked for it.
    let next = text(&someone.command(&someone.work, &start).output().unwrap());
    let next = name_in(&next);
    assert_ne!(next, name);
    text(&nameless(
        &someone,
        &someone.work,
        Some(&next),
        &["add", "a", "--value", "1", "--kind", "observed"],
    ));
}

/// Scenario: agent-return: The old window is cleared
/// Scenario: agent-return: Half of the work
/// Scenario: agent-return: The old copy finished first
#[test]
fn a_window_of_claude_code_is_replaced_by_another() {
    let (space, someone) = with_a_writer();
    text(&window(&someone, "old", &["start", "agent", "writer"]));
    for task in ["report", "letter"] {
        give(&space.server, &space.key, task, "agents/writer");
        text(&window(&someone, "old", &["pull", "--into", task]));
    }
    let report = someone.work.join("report");
    let folder = |session: &str, at: &Path, args: &[&str]| {
        someone.command(at, args).env("CLAUDE_CODE_SESSION_ID", session).output().unwrap()
    };
    std::fs::create_dir_all(report.join("outputs/drafts")).unwrap();
    std::fs::write(report.join("outputs/drafts/one.md"), "# One\n\nWords\n").unwrap();
    text(&folder("old", &report, &["push", "--note", "Half"]));
    let word = word(&space);
    // It hands in the letter before the new window is there.
    text(&folder("old", &someone.work.join("letter"), &["push", "--done", "--note", "Finished"]));

    let order = text(&window(&someone, "new", &["start", "agent", "writer", "--back", &word]));
    assert!(!order.contains("FACTKEEP_INSTANCE"), "its session is its name: {order}");
    for part in ["drafts/one", "may still be", "letter", "finished", "Order: be agents/writer"] {
        assert!(order.contains(part), "no `{part}`: {order}");
    }
    let add = ["add", "a", "--value", "1", "--kind", "observed"];
    refused(&folder("old", &someone.work, &add), "people/");
    refused(&folder("old", &someone.work, &["start", "agent", "writer"]), "people/");
    if cfg!(unix) {
        hook(&someone, "session-end", &json!({"session_id": "old", "reason": "clear"}));
        hook(&someone, "session-start", &json!({"session_id": "cleared", "source": "clear"}));
        refused(&folder("cleared", &someone.work, &add), "people/");
    }
    text(&folder("new", &report, &["push", "--done", "--note", "Finished"]));
    // A wrong word makes nobody an agent.
    let wrong = window(&someone, "other", &["start", "agent", "writer", "--back", &word]);
    assert!(!wrong.status.success() && err(&wrong).contains("works once"), "{}", err(&wrong));
}
