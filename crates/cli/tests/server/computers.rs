//! One computer with a person and many agents: who logs in, which agent a command is, and where a person decides.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Output, Stdio};
use std::thread;

use serde_json::{Value, json};

use super::client::{Folder, Server, contains, everything, said};
use super::commands::{Someone, err, text};

const SESSION: &str = "CLAUDE_CODE_SESSION_ID";

/// A computer, and what is set in one terminal of it.
struct Desk<'a> {
    someone: &'a Someone,
    env: Vec<(&'a str, &'a str)>,
}

impl Desk<'_> {
    fn run_in(&self, folder: &Path, args: &[&str]) -> Output {
        self.someone.command(folder, args).envs(self.env.iter().copied()).output().unwrap()
    }

    fn run(&self, args: &[&str]) -> Output {
        self.run_in(&self.someone.work, args)
    }

    fn json_in(&self, folder: &Path, args: &[&str]) -> Value {
        let output = self.run_in(folder, &[args, &["--json"]].concat());
        assert!(output.status.success(), "{args:?}: {}", err(&output));
        serde_json::from_slice(&output.stdout).unwrap()
    }

    fn json(&self, args: &[&str]) -> Value {
        self.json_in(&self.someone.work, args)
    }

    /// The code and the message of a command that must be refused.
    fn refused(&self, args: &[&str]) -> (String, String) {
        let output = self.run(&[args, &["--json"]].concat());
        assert_eq!(output.status.code(), Some(2), "{args:?}: {}", String::from_utf8_lossy(&output.stdout));
        let error: Value = serde_json::from_slice(&output.stderr).unwrap();
        (error["code"].as_str().unwrap().into(), error["message"].as_str().unwrap().into())
    }

    fn name(&self) -> String {
        self.json(&["inbox"])["you"]["name"].as_str().unwrap().into()
    }

    fn add(&self, key: &str) {
        self.json(&["add", key, "--value", "5", "--kind", "asserted"]);
    }
}

fn desk<'a>(someone: &'a Someone, env: &[(&'a str, &'a str)]) -> Desk<'a> {
    Desk { someone, env: env.to_vec() }
}

fn address(server: &Server) -> String {
    format!("http://{}", server.address)
}

fn author(server: &Server, key: &str, fact: &str) -> Value {
    let found = server.post(key, "/v1/store/get", &json!({"keys": [fact], "at": "latest"})).is(200).json();
    let by = &found["records"][0]["by"];
    if by["agent"].is_null() { by["person"].clone() } else { by["agent"].clone() }
}

/// The good keys with this name.
fn keys_of(folder: &Folder, name: &str) -> Vec<Value> {
    let list: Value =
        serde_json::from_str(&said(&["server", "key", "list", "--json", "--dir", folder.text()])).unwrap();
    let all = list["keys"].as_array().unwrap().iter();
    all.filter(|key| key["name"] == name && key["ended_at"].is_null()).cloned().collect()
}

/// Scenario: team-commands: A person logs in
/// Scenario: team-commands: A person gives no name
#[test]
fn a_computer_keeps_no_key_that_decides() {
    let folder = Folder::new();
    let (id, key) = folder.key("acme", "people/ana", "manage");
    let server = folder.serve();
    let ana = Someone::new();
    // A program from before kept the own key.
    let kept = ana.home.join(if cfg!(windows) { "factkeep" } else { ".config/factkeep" });
    fs::create_dir_all(&kept).unwrap();
    let old = json!({"last": address(&server), "keys": {address(&server): key}});
    fs::write(kept.join("logins.json"), old.to_string()).unwrap();
    assert_eq!(ana.json(&["inbox"])["you"]["role"], "manage", "it goes on until the next login");

    let words = text(&ana.type_in(&["login", &address(&server)], &key));
    assert!(words.contains("browser") && words.contains("--computer") && !words.contains(&key), "{words}");
    assert!(everything(&ana.home).iter().all(|(_, bytes)| !contains(bytes, &key)), "the own key is kept");
    let you = ana.json(&["inbox"])["you"].clone();
    assert_eq!((&you["name"], &you["role"]), (&json!("people/ana"), &json!("work")));
    let login = |computer: Value| {
        keys_of(&folder, "people/ana")
            .into_iter()
            .any(|key| key["parent"] == id && key["computer"] == computer)
    };
    assert!(login(Value::Null), "nothing about the machine is sent");
    let named = ana.type_in(&["login", &address(&server), "--computer", "the red laptop"], &key);
    assert!(!text(&named).contains("--computer"));
    assert!(login(json!("the red laptop")));
}

/// Scenario: team-commands: An agent takes its name
#[test]
fn an_agent_works_under_its_own_name() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let ana = Someone::logged_in(&server, &key);
    let (person, agent) = (desk(&ana, &[]), desk(&ana, &[(SESSION, "s-1")]));
    let output = agent.run(&["login", "--as", "agents/researcher"]);
    let words = text(&output);
    assert!(words.contains("agents/researcher") && !words.contains("fk_"), "{words}");
    assert!(!err(&output).contains("fk_"));

    ana.write("tasks.json", r#"[{"name": "may", "title": "May", "goal": "Sum up."}]"#);
    agent.json(&["assign", "tasks.json"]);
    agent.json(&["pull", "--into", "may"]);
    let work = ana.work.join("may");
    fs::write(work.join("outputs/may.md"), "# May\n").unwrap();
    agent.json_in(&work, &["push", "--done"]);
    assert_eq!(author(&server, &key, "may"), "agents/researcher");
    assert_eq!(agent.json(&["outbox"])["asked"].as_array().unwrap().len(), 1);
    assert_eq!(person.name(), "people/ana");
    person.add("team/spend");
    assert_eq!(author(&server, &key, "team/spend"), "people/ana");
    // Without the place it is the same name, as with FACTKEEP_AGENT.
    assert_eq!(agent.json(&["login", "--as", "researcher"])["name"], "agents/researcher");
    assert_eq!(keys_of(&folder, "agents/researcher").len(), 1);
}

/// Scenario: team-commands: The same agent comes again
#[test]
fn an_agent_that_comes_again_gets_no_second_key() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let ana = Someone::logged_in(&server, &key);
    let sessions: Vec<String> = (0..6).map(|number| format!("s-{number}")).collect();
    let log_in = |session: &str| {
        let made = desk(&ana, &[(SESSION, session)]).json(&["login", "--as", "agents/researcher"]);
        assert_eq!(made["name"], "agents/researcher", "{made}");
    };
    // All at once, and then once more.
    thread::scope(|scope| sessions.iter().for_each(|session| drop(scope.spawn(|| log_in(session)))));
    log_in("s-0");
    let keys = keys_of(&folder, "agents/researcher");
    assert_eq!(keys.len(), 1);
    for session in &sessions {
        assert_eq!(desk(&ana, &[(SESSION, session)]).name(), "agents/researcher");
    }

    // When its key ended it gets a new one.
    said(&["server", "key", "end", keys[0]["id"].as_str().unwrap(), "--dir", folder.text()]);
    log_in("s-0");
    assert_eq!(desk(&ana, &[(SESSION, "s-1")]).name(), "agents/researcher");
    assert_eq!(keys_of(&folder, "agents/researcher").len(), 1);

    // Another person on this computer does not get the agents of the first.
    let bo = folder.key("acme", "people/bo", "work").1;
    text(&ana.type_in(&["login", &address(&server)], &bo));
    let error = desk(&ana, &[(SESSION, "s-9")]).refused(&["login", "--as", "agents/researcher"]);
    assert_eq!(error.0, "taken", "{error:?}");
}

/// Scenario: team-commands: Nobody is logged in
#[test]
fn an_agent_needs_a_person_who_logged_in() {
    let folder = Folder::new();
    let server = folder.serve();
    let nobody = Someone::new();
    let agent = desk(&nobody, &[(SESSION, "s-1")]);
    let (_, message) = agent.refused(&["login", "--as", "agents/researcher"]);
    assert!(message.contains("factkeep login"), "{message}");
    let (code, message) = agent.refused(&["login", &address(&server), "--as", "agents/researcher"]);
    assert_eq!(code, "no_key");
    assert!(message.contains(&format!("factkeep login {}", address(&server))), "{message}");
    assert!(message.contains("person"), "{message}");
    // On a store without a server nobody logs in.
    let store = format!("sqlite://{}", nobody.work.join("facts.db").display());
    let (_, message) = agent.refused(&["login", "--as", "agents/researcher", "--store", &store]);
    assert!(message.contains("FACTKEEP_AGENT"), "{message}");
}

/// Programs often let an agent write only in its own folder. Then its owner logs it in.
#[cfg(unix)]
#[test]
fn an_agent_that_cannot_write_there_hears_what_helps() {
    use std::os::unix::fs::PermissionsExt;
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let ana = Someone::logged_in(&server, &key);
    let kept = ana.home.join(".config/factkeep");
    let open_to = |mode: u32| {
        for entry in fs::read_dir(&kept).unwrap() {
            fs::set_permissions(entry.unwrap().path(), fs::Permissions::from_mode(mode & 0o600)).unwrap();
        }
        fs::set_permissions(&kept, fs::Permissions::from_mode(mode)).unwrap();
    };
    open_to(0o500);
    let (_, message) = desk(&ana, &[(SESSION, "s-1")]).refused(&["login", "--as", "researcher"]);
    for part in ["factkeep login --as agents/researcher", "FACTKEEP_AGENT=agents/researcher", "own terminal"]
    {
        assert!(message.contains(part), "{message}");
    }
    assert!(keys_of(&folder, "agents/researcher").is_empty(), "a key was made and lost");
    // What the message says works.
    open_to(0o700);
    desk(&ana, &[]).json(&["login", "--as", "agents/researcher"]);
    open_to(0o500);
    let named = desk(&ana, &[(SESSION, "s-1"), ("FACTKEEP_AGENT", "agents/researcher")]);
    named.add("team/spend");
    assert_eq!(author(&server, &key, "team/spend"), "agents/researcher");
    open_to(0o700);
}

/// Scenario: team-commands: Two agents on one computer
/// Scenario: team-commands: Helpers in one session
#[test]
fn many_agents_share_a_computer() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let ana = Someone::logged_in(&server, &key);
    let names = ["agents/a", "agents/b", "agents/c", "agents/d"];
    // The first two have a session each, and the others share one.
    let desks = [
        desk(&ana, &[(SESSION, "s-1")]),
        desk(&ana, &[(SESSION, "s-2")]),
        desk(&ana, &[(SESSION, "s-1"), ("FACTKEEP_AGENT", "agents/c")]),
        desk(&ana, &[(SESSION, "s-1"), ("FACTKEEP_AGENT", "d")]),
    ];
    thread::scope(|scope| {
        for (desk, name) in desks.iter().zip(names) {
            scope.spawn(move || desk.json(&["login", "--as", name]));
        }
    });
    thread::scope(|scope| {
        for (desk, name) in desks.iter().zip(names) {
            scope.spawn(move || (0..3).for_each(|number| desk.add(&format!("{name}/facts/{number}"))));
        }
    });
    for name in names {
        for number in 0..3 {
            assert_eq!(author(&server, &key, &format!("{name}/facts/{number}")), *name);
        }
    }
}

/// Scenario: team-commands: A task folder is opened later
#[test]
fn a_task_folder_knows_its_agent() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let ana = Someone::logged_in(&server, &key);
    let first = desk(&ana, &[(SESSION, "s-1")]);
    first.json(&["login", "--as", "agents/researcher"]);
    ana.write("tasks.json", r#"[{"name": "may", "title": "May", "goal": "Sum up."}]"#);
    first.json(&["assign", "tasks.json"]);
    first.json(&["pull", "--into", "may"]);
    let work = ana.work.join("may");
    fs::write(work.join("outputs/may.md"), "# May\n").unwrap();

    let other = desk(&ana, &[(SESSION, "s-2")]);
    other.json(&["login", "--as", "agents/writer"]);
    for later in
        [&other, &desk(&ana, &[(SESSION, "s-3")]), &desk(&ana, &[("FACTKEEP_AGENT", "agents/writer")])]
    {
        assert_eq!(later.json_in(&work, &["inbox"])["you"]["name"], "agents/researcher");
    }
    other.json_in(&work, &["add", "team/may", "--value", "5", "--kind", "asserted"]);
    other.json_in(&work, &["push", "--done"]);
    for fact in ["may", "team/may"] {
        assert_eq!(author(&server, &key, fact), "agents/researcher");
    }
    assert_eq!(other.name(), "agents/writer");

    // On another server the folder says nothing about who this is.
    let elsewhere = Folder::new();
    let its_key = elsewhere.key("beta", "people/ana", "work").1;
    let second = elsewhere.serve();
    text(&ana.type_in(&["login", &address(&second)], &its_key));
    other.json(&["login", &address(&second), "--as", "agents/writer"]);
    let there = other.json_in(&work, &["inbox", "--store", &address(&second)]);
    assert_eq!(there["you"]["name"], "agents/writer");
}

/// Scenario: team-commands: An agent forgets to log in
#[test]
fn an_agent_never_works_as_its_owner() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let ana = Someone::logged_in(&server, &key);
    desk(&ana, &[]).add("team/spend");
    let agents: [(&[(&str, &str)], &str); 4] = [
        (&[(SESSION, "s-1")], "factkeep login --as agents/"),
        (&[("FACTKEEP_SESSION", "s-2")], "factkeep login --as agents/"),
        (&[("FACTKEEP_AGENT", "researcher")], "factkeep login --as agents/researcher"),
        (&[("AI_AGENT", "some-program")], "FACTKEEP_AGENT"),
    ];
    for (env, line) in agents {
        let agent = desk(&ana, env);
        for args in [
            &["get", "team/spend"][..],
            &["add", "team/new", "--value", "5", "--kind", "asserted"],
            &["inbox"],
            &["pull"],
            &["serve", "--mcp"],
        ] {
            let (code, message) = agent.refused(args);
            assert_eq!(code, "no_agent", "{args:?}: {message}");
            assert!(message.contains(line) && !message.contains("team/spend"), "{message}");
        }
    }
    assert_eq!(desk(&ana, &[]).json(&["find"])["total"], 1);

    // An own key that a program from before kept is that of a person too.
    let old = Someone::new();
    let kept = old.home.join(if cfg!(windows) { "factkeep" } else { ".config/factkeep" });
    fs::create_dir_all(&kept).unwrap();
    let logins = json!({"last": address(&server), "keys": {address(&server): key}});
    fs::write(kept.join("logins.json"), logins.to_string()).unwrap();
    assert_eq!(desk(&old, &[(SESSION, "s-1")]).refused(&["inbox"]).0, "no_agent");

    // Where only an agent logged in with a key of its own, nobody else's name can be taken.
    let own = folder.key("acme", "agents/night", "work").1;
    let machine = Someone::logged_in(&server, &own);
    assert_eq!(desk(&machine, &[(SESSION, "s-1")]).name(), "agents/night");
    // And a key that is given counts more than all else.
    assert_eq!(desk(&ana, &[(SESSION, "s-1"), ("FACTKEEP_KEY", &own)]).name(), "agents/night");
}

/// The tools of an agent use its login as well.
#[test]
fn the_tools_are_those_of_the_agent() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let ana = Someone::logged_in(&server, &key);
    desk(&ana, &[(SESSION, "s-1")]).json(&["login", "--as", "agents/researcher"]);
    let mut tools = ana
        .command(&ana.work, &["serve", "--mcp"])
        .env(SESSION, "s-1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let ask = |id: u8, method: &str, params: Value| {
        json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string()
    };
    let hello = json!({"protocolVersion": "2025-06-18", "capabilities": {},
        "clientInfo": {"name": "test", "version": "1"}});
    let changes = json!([{"key": "team/pace", "value": 42, "kind": "asserted"}]);
    let write = json!({"name": "write", "arguments": {"changes": changes}});
    let lines = [
        ask(1, "initialize", hello),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string(),
        ask(2, "tools/call", write),
    ];
    let mut input = tools.stdin.take().unwrap();
    for line in lines {
        writeln!(input, "{line}").unwrap();
    }
    let mut answers = std::io::BufReader::new(tools.stdout.take().unwrap());
    let mut answer = String::new();
    while !answer.contains("\"id\":2") {
        answer.clear();
        assert!(std::io::BufRead::read_line(&mut answers, &mut answer).unwrap() > 0, "the tools ended");
    }
    drop(input);
    tools.wait().unwrap();
    assert_eq!(author(&server, &key, "team/pace"), "agents/researcher", "{answer}");
}

/// The login of a computer does not manage, so it takes no name that a key made by hand has.
#[test]
fn a_computer_takes_no_name_from_others() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "manage").1;
    folder.key("acme", "agents/researcher", "work");
    let server = folder.serve();
    let ana = Someone::logged_in(&server, &key);
    let agent = desk(&ana, &[(SESSION, "s-1")]);
    let (code, message) = agent.refused(&["login", "--as", "agents/researcher"]);
    assert_eq!(code, "taken", "{message}");
    // The person can take it with their own key, and then it is theirs here too.
    server.post(&key, "/v1/login/agent", &json!({"as": "agents/researcher"})).is(200);
    assert_eq!(agent.json(&["login", "--as", "agents/researcher"])["name"], "agents/researcher");
}

/// Scenario: team-commands: A person approves after a login
/// Scenario: team-commands: A person looks at what waits
#[test]
fn a_person_decides_on_the_page() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "approve").1;
    let worker = folder.key("acme", "people/bo", "work").1;
    let server = folder.serve();
    let ana = Someone::logged_in(&server, &key);
    let person = desk(&ana, &[]);
    let agent = desk(&ana, &[(SESSION, "s-1")]);
    agent.json(&["login", "--as", "agents/researcher"]);
    ana.write("may.md", "# May\n");
    agent.json(&["artifact", "put", "reports/may", "may.md"]);
    ana.write("may.md", "# May\nJune is not in yet.\n");
    agent.json(&["artifact", "put", "reports/may", "may.md", "--saw", "1"]);
    agent.add("price/may");
    ana.write("tasks.json", r#"[{"name": "tax", "title": "Tax", "goal": "Sum up."}]"#);
    agent.json(&["assign", "tasks.json"]);
    let pulled = agent.json(&["pull", "--into", "tax"]);
    agent.json_in(&ana.work.join("tax"), &["ask", "With or without tax?"]);

    let inbox = person.json(&["inbox"]);
    assert_eq!(inbox["decide_at"], format!("{}/", address(&server)), "{inbox}");
    let question = &inbox["person"]["questions"][0];
    let (task, saw) = (question["key"].as_str().unwrap(), question["version"].to_string());
    assert!(pulled.to_string().contains(task));
    let page = |path: &str| format!("{}{path}", address(&server));
    let pages = [page("/w/reports/may"), page("/w/price/may"), page(&task.replacen("sys/tasks/", "/t/", 1))];
    let words = text(&person.run(&["inbox"]));
    // A text is read where one writes it. A refusal below knows only the key, so it names the page that shows anything.
    let waits = [page("/pages/reports/may"), pages[1].clone(), pages[2].clone()];
    for page in &waits {
        assert!(words.contains(page), "{page}: {words}");
        assert!(words.find(page) < words.find("ready"), "what waits comes first: {words}");
        server
            .ask("GET", &page[address(&server).len()..], &[("Authorization", &format!("Bearer {key}"))], b"")
            .is(200);
    }
    assert!(!words.contains("factkeep approve") && !words.contains("factkeep answer"), "{words}");

    let decide: [(&[&str], &String); 6] = [
        (&["approve", "reports/may", "--saw", "2"], &pages[0]),
        (&["approve", "reports/may"], &pages[0]),
        (&["refuse", "price/may", "Too low.", "--saw", "1"], &pages[1]),
        (&["refuse", "price/may", "Too low."], &pages[1]),
        (&["answer", task, "Without.", "--saw", &saw], &pages[2]),
        (&["artifact", "put", "reports/may", "may.md", "--saw", "2", "--approve"], &pages[0]),
    ];
    let mine = desk(&ana, &[("FACTKEEP_KEY", &key)]);
    for (args, page) in &decide {
        let (code, message) = person.refused(args);
        assert_eq!(code, "forbidden", "{message}");
        assert!(message.contains(*page), "{args:?}: {message}");
    }
    assert_eq!(person.json(&["inbox"])["person"], inbox["person"], "nothing is decided");
    // Neither an agent nor somebody who may not approve is sent to that page.
    let bo = Someone::logged_in(&server, &worker);
    for desk in [&agent, &desk(&bo, &[])] {
        assert!(desk.json(&["inbox"])["decide_at"].is_null());
        for at in [0, 2, 4, 5] {
            let (code, message) = desk.refused(decide[at].0);
            assert!(code == "forbidden" && !message.contains("http"), "{message}");
        }
    }
    // The own key decides here too.
    for at in [0, 2, 4] {
        mine.json(decide[at].0);
    }
    let left = person.json(&["inbox"])["person"].clone();
    assert_eq!((&left["questions_total"], &left["artifacts_total"]), (&json!(0), &json!(0)));
}
