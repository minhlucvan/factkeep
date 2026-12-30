//! `get` with a link from the browser: whose key reads it, and where no key may ever go.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use serde_json::json;

use super::client::{Folder, Server, run};
use super::commands::{Someone, err, text};

const SESSION: &str = "CLAUDE_CODE_SESSION_ID";

fn at(server: &Server, path: &str) -> String {
    format!("http://{}{path}", server.address)
}

/// A server of someone else: its address, and how many programs came to it. It gives everyone the same answer.
fn stranger(answer: String) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let came = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&came);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            count.fetch_add(1, Ordering::SeqCst);
            let asked = BufReader::new(&stream).lines().map_while(Result::ok);
            asked.take_while(|line| !line.is_empty()).for_each(drop);
            stream.write_all(answer.as_bytes()).unwrap();
        }
    });
    (address, came)
}

fn says(status: &str, kind: &str, more: &str, body: &str) -> String {
    let length = body.len();
    format!(
        "HTTP/1.1 {status}\r\ncontent-type: {kind}\r\n{more}content-length: {length}\r\nconnection: close\r\n\r\n{body}"
    )
}

/// Someone whose computer keeps this key for this server.
fn keeps(address: &str, key: &str) -> Someone {
    let someone = Someone::new();
    let folder = someone.home.join(if cfg!(windows) { "factkeep" } else { ".config/factkeep" });
    fs::create_dir_all(&folder).unwrap();
    let logins = json!({"last": address, "keys": {address: key}});
    fs::write(folder.join("logins.json"), logins.to_string()).unwrap();
    someone
}

/// Scenario: team-commands: A person gives an agent a link
#[test]
fn an_agent_reads_the_link_that_a_person_gives_it() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let agent = Someone::logged_in(&server, &key).with(SESSION, "s-1");
    let link = at(&server, "/w/reports/may");
    let refused = agent.refused_in(&agent.work, &["get", &link]);
    assert_eq!(refused["code"], "no_agent", "an agent does not read as its owner: {refused}");

    agent.json(&["login", "--as", "agents/writer"]);
    agent.write("may.md", "# May\n\nWe spent 1,200.\n");
    agent.json(&["artifact", "put", "reports/may", "may.md"]);
    let read = agent.run(&["get", &link]);
    let words = text(&read);
    assert!(
        read.status.success() && words.contains("We spent 1,200.") && words.contains("reports/may"),
        "{words}"
    );
    let first = words.lines().next().unwrap();
    assert!(first.contains(&at(&server, "")), "it says where the addresses in the text lead: {first}");
    let found = agent.json(&["get", &link]);
    assert_eq!(found["address"], json!(link));
    assert!(words.ends_with(found["text"].as_str().unwrap()));

    // Under its own name, and with every form in which a browser gives the address.
    let map = agent.json(&["get", &at(&server, "/llms.txt")]);
    assert!(map["text"].as_str().unwrap().contains("You are agents/writer"), "{map}");
    for path in ["", "/", "/?state=ready", "/w/reports/may?v=1#text", "/agents", "/activity", "/artifacts"] {
        assert!(agent.run(&["get", &at(&server, path)]).status.success(), "{path}");
    }
    let loud = at(&server, "/w/reports/may").replacen("http", "HTTP", 1);
    assert!(agent.run(&["get", &loud]).status.success());

    for (path, code) in [("/w/reports/june", "not_found"), ("/v1/me", "network"), ("/w/../v1/me", "address")]
    {
        let refused = agent.refused_in(&agent.work, &["get", &at(&server, path)]);
        assert_eq!(refused["code"], code, "{path}: {refused}");
    }
    let past = agent.refused_in(&agent.work, &["get", &link, "--as-of", "2026-01-01"]);
    assert_eq!(past["code"], "past_view", "{past}");
    for more in [&["reports/may"][..], &[&link], &["--store", &at(&server, "")]] {
        let refused = agent.refused_in(&agent.work, &[&["get", &link], more].concat());
        assert_eq!(refused["code"], "invalid", "{more:?}: {refused}");
    }
}

/// Scenario: team-commands: An agent passes on a page
/// Scenario: team-commands: There is no page to name
#[test]
fn a_fact_says_where_its_page_is() {
    let folder = Folder::new();
    let key = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let agent = Someone::logged_in(&server, &key);
    agent.write("may.md", "# May\n\nWe spent 1,200.\n");
    agent.json(&["artifact", "put", "reports/may", "may.md"]);
    agent.write("tasks.json", r#"[{"name": "tax", "title": "Tax", "goal": "Sum up."}]"#);
    agent.json(&["assign", "tasks.json"]);
    agent.json(&["add", "price/may", "--value", "4", "--kind", "asserted"]);
    let task = agent.json(&["inbox"])["ready"][0]["key"].as_str().unwrap().to_owned();

    let on_the_task = task.replacen("sys/tasks/", "/t/", 1);
    let all = [
        ("reports/may", "/pages/reports/may", "We spent 1,200."),
        ("price/may", "/w/price/may", "price/may"),
        (&task, &on_the_task, "Sum up."),
    ];
    for (key, path, has) in all {
        let page = at(&server, path);
        let words = text(&agent.run(&["get", key]));
        assert!(words.lines().any(|line| line == format!("  page      {page}")), "{page}: {words}");
        assert_eq!(agent.json(&["get", key])["facts"][0]["page"], json!(page));
        assert!(text(&agent.run(&["get", &page])).contains(has), "the address leads there: {page}");
    }
    let two = agent.json(&["get", "price/may", "reports/may", "price/june"]);
    let pages: Vec<_> = two["facts"].as_array().unwrap().iter().map(|fact| fact["page"].clone()).collect();
    assert_eq!(pages, [json!(at(&server, "/w/price/may")), json!(at(&server, "/pages/reports/may"))]);

    // A long list stays short, and a page always shows what is there now.
    let past = ["get", "reports/may", "--as-of", "2100-01-01"];
    for args in [&["get", "reports/"][..], &["get"], &past] {
        let words = text(&agent.run(args));
        assert!(words.contains("reports/may") && !words.contains("http://"), "{args:?}: {words}");
        assert!(!agent.json(args).to_string().contains("\"page\""), "{args:?}");
    }
    let temp = tempfile::tempdir().unwrap();
    let store = format!("sqlite://{}", temp.path().join("facts.db").display());
    assert!(Someone::new().run(&["init", "--store", &store]).status.success());
    let alone = Someone::new().with("FACTKEEP_STORE", &store);
    alone.json(&["add", "price/may", "--value", "4", "--kind", "asserted"]);
    assert!(!text(&alone.run(&["get", "price/may"])).contains("page"));
    assert_eq!(alone.json(&["get", "price/may"])["facts"][0].get("page"), None);
}

/// A long text ends with the address of its next part, and that can be read in the same way.
#[test]
fn every_part_of_a_long_text_can_be_read() {
    let folder = Folder::new();
    let key = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let agent = Someone::logged_in(&server, &key);
    let lines: Vec<String> = (0..4_000).map(|line| format!("line {line}.")).collect();
    agent.write("long.md", &lines.join("\n"));
    agent.json(&["artifact", "put", "reports/long", "long.md"]);
    let (mut all, mut next) = (String::new(), Some("/w/reports/long".to_owned()));
    while let Some(path) = next {
        let part = agent.json(&["get", &at(&server, &path)])["text"].as_str().unwrap().to_owned();
        next = part.lines().find_map(|line| line.strip_prefix("Next part: ")).map(str::to_owned);
        all += &part;
        assert!(all.len() < 200_000, "it never ends");
    }
    assert!(lines.iter().all(|line| all.contains(line.as_str())));
}

/// Scenario: team-commands: The link leads elsewhere
#[test]
fn a_link_to_a_strange_server_gets_no_request_and_no_key() {
    let folder = Folder::new();
    let key = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let (strange, came) = stranger(says("200 OK", "text/markdown", "", "Zebra"));
    let known = &server.address;
    let links = [
        format!("http://{strange}/w/reports/may"),
        format!("http://{strange}"),
        format!("http://{known}@{strange}/w/reports/may"),
        format!("http://{known}\\@{strange}/w/reports/may"),
        format!("http://{strange}/http://{known}/w/reports/may"),
        format!("http://{strange}?http://{known}/"),
        format!("http://{strange}#http://{known}/"),
        format!("http://{}/w/reports/may", strange.replace("127.0.0.1", "localhost")),
        format!("https://{known}/w/reports/may"),
        format!(" http://{strange}/w/reports/may"),
        format!("http://{strange}/w/reports/may\r\nHost: {known}"),
    ];
    let project = format!("store = \"http://{strange}\"\n");
    let with_key = Someone::new().with("FACTKEEP_KEY", &key);
    // A project file can come from anyone, so it opens no way for the key.
    with_key.write(".factkeep.toml", &project);
    let both = Someone::logged_in(&server, &key).with("FACTKEEP_KEY", &key);
    both.write(".factkeep.toml", &project);
    for someone in [&Someone::new(), &Someone::logged_in(&server, &key), &with_key, &both] {
        for link in &links {
            let refused = someone.refused_in(&someone.work, &["get", link]);
            assert!(["no_key", "address"].contains(&refused["code"].as_str().unwrap()), "{link}: {refused}");
            assert!(!refused.to_string().contains(&key), "{refused}");
        }
        let refused = someone.refused_in(&someone.work, &["get", &links[0]]);
        let message = refused["message"].as_str().unwrap();
        assert!(message.contains(&format!("factkeep login http://{strange}`")), "{message}");
        assert!(message.contains("nothing was sent"), "{message}");
    }
    assert_eq!(came.load(Ordering::SeqCst), 0);

    // Someone who named the server in the environment, with the key for it, needs no login.
    let named = Someone::new().with("FACTKEEP_KEY", &key).with("FACTKEEP_STORE", &at(&server, ""));
    assert!(named.run(&["get", &at(&server, "/agents")]).status.success());
    named.refused_in(&named.work, &["get", &links[0]]);
    assert_eq!(came.load(Ordering::SeqCst), 0);
}

/// Scenario: team-commands: The link leads elsewhere
#[test]
fn a_known_server_cannot_send_the_key_elsewhere() {
    let (strange, came) = stranger(says("200 OK", "text/markdown", "", "Zebra"));
    for status in
        ["301 Moved", "302 Found", "303 See Other", "307 Temporary Redirect", "308 Permanent Redirect"]
    {
        for place in [format!("http://{strange}/w/zebra"), format!("//{strange}/w/zebra")] {
            let (known, asked) = stranger(says(status, "text/plain", &format!("location: {place}\r\n"), ""));
            let someone = keeps(&format!("http://{known}"), "fk_zebra");
            let refused = someone.refused_in(&someone.work, &["get", &format!("http://{known}/w/zebra")]);
            assert_eq!(refused["code"], "network", "{refused}");
            assert!(!refused.to_string().contains("fk_zebra"), "{refused}");
            assert_eq!(asked.load(Ordering::SeqCst), 1);
        }
    }
    assert_eq!(came.load(Ordering::SeqCst), 0);
    // A server from before the texts answers with its page, which is no text to read.
    let (old, _) = stranger(says("200 OK", "text/html; charset=utf-8", "", "<!doctype html>"));
    let someone = keeps(&format!("http://{old}"), "fk_zebra");
    let refused = someone.refused_in(&someone.work, &["get", &format!("http://{old}/w/zebra")]);
    assert_eq!(refused["code"], "network", "{refused}");
}

/// Scenario: keyboard: An agent in a browser
#[test]
fn the_keys_of_the_app_are_a_list_for_everyone() {
    let folder = Folder::new();
    let key = folder.key("acme", "agents/reader", "read").1;
    let server = folder.serve();
    let list = server.ask("GET", "/keys", &[], b"").is(200).text();
    assert!(list.contains("| Hand work to the team | `h` | everywhere | work |"), "{list}");
    assert_eq!(server.with(&key, "GET", "/keys", b"").is(200).text(), list, "it is the same for everyone");
    let all = server.ask("GET", "/keys", &[("Accept", "application/json")], b"").is(200).json();
    let hand = all["commands"].as_array().unwrap().iter().find(|one| one["id"] == "hand").unwrap();
    assert_eq!((&hand["from"], &hand["call"]), (&json!("work"), &json!("POST /v1/do/task.assign")));
    // The list gives no right.
    let task = json!({"tasks": [{"name": "a", "title": "A", "goal": "A"}]});
    server.post(&key, "/v1/do/task.assign", &task).refused(403, "forbidden");
    // The command has the same list, and asks no server for it.
    let printed = run(&["keys"]);
    assert_eq!(text(&printed).trim_end(), list.trim_end(), "{}", err(&printed));
    for map in [server.ask("GET", "/llms.txt", &[], b""), server.with(&key, "GET", "/llms.txt", b"")] {
        assert!(map.is(200).text().contains("/keys"));
    }
}

/// The words that send an agent to a link name the command for it.
#[test]
fn the_texts_and_the_help_name_the_command() {
    let folder = Folder::new();
    let key = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let start = server.ask("GET", "/llms.txt", &[], b"").is(200).text();
    let map = server.with(&key, "GET", "/llms.txt", b"").is(200).text();
    for words in [&start, &map] {
        assert!(words.contains("factkeep get ADDRESS"), "{words}");
    }
    let help = run(&["get", "--help"]);
    assert!(text(&help).contains("/pages/"), "{}{}", text(&help), err(&help));
}
