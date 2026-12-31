//! What changed, over a line that stays open and by asking.

use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::TcpStream;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::client::{Answer, Folder, Server, said};
use crate::keys::origin;
use crate::people::sign_in;
use crate::team::{assign, task};

/// Ends a test that would never end.
const NEVER: Duration = Duration::from_secs(20);
/// The server cuts whoever takes nothing for so long: `PATIENCE` in `crates/server/src/line.rs`.
const CUT_AFTER: Duration = Duration::from_secs(30);

/// An open line, read as a browser does.
pub struct Open {
    stream: BufReader<TcpStream>,
    text: String,
    mark: String,
    /// Whether the server may have cut it, because it took nothing for so long. Then it ends anywhere.
    may_be_cut: bool,
}

impl Open {
    fn new(server: &Server, headers: &[(&str, &str)]) -> Self {
        Self::try_new(server, headers).unwrap_or_else(|refused| panic!("{}", refused.text()))
    }

    pub fn with_key(server: &Server, key: &str) -> Self {
        Self::new(server, &[("Authorization", &format!("Bearer {key}"))])
    }

    fn try_new(server: &Server, headers: &[(&str, &str)]) -> Result<Self, Answer> {
        let mut stream = server.connect();
        stream.set_read_timeout(Some(NEVER)).unwrap();
        let mut head = format!("GET /v1/news HTTP/1.1\r\nHost: {}\r\n", server.address);
        for (name, value) in headers {
            head += &format!("{name}: {value}\r\n");
        }
        stream.write_all(format!("{head}\r\n").as_bytes()).unwrap();
        let mut stream = BufReader::new(stream);
        let mut head = String::new();
        while !head.ends_with("\r\n\r\n") {
            assert!(stream.read_line(&mut head).unwrap() > 0, "it ended after {head:?}");
        }
        let status = head.split(' ').nth(1).unwrap().parse().unwrap();
        let mut answer = Answer { status, head, body: Vec::new() };
        if status != 200 {
            answer.body = vec![0; answer.header("content-length").unwrap().parse().unwrap()];
            stream.read_exact(&mut answer.body).unwrap();
            return Err(answer);
        }
        assert_eq!(answer.header("content-type"), Some("text/event-stream"));
        assert_eq!(answer.header("x-accel-buffering"), Some("no"));
        assert_eq!(answer.header("cache-control"), Some("no-store"));
        Ok(Self { stream, text: String::new(), mark: String::new(), may_be_cut: false })
    }

    /// Everything up to an empty line. Nothing if the line ended.
    fn block(&mut self) -> Option<String> {
        loop {
            if let Some((block, rest)) = self.text.split_once("\n\n") {
                let (block, rest) = (block.to_owned(), rest.to_owned());
                self.text = rest;
                return Some(block);
            }
            let part = match self.part() {
                Ok(part) => part?,
                Err(error) if self.may_be_cut && is_cut(&error) => return None,
                Err(error) => panic!("the line broke: {error}"),
            };
            self.text += std::str::from_utf8(&part).unwrap();
        }
    }

    /// What the server sent at once. Nothing if the line ended.
    fn part(&mut self) -> std::io::Result<Option<Vec<u8>>> {
        let mut size = String::new();
        if self.stream.read_line(&mut size)? == 0 {
            return Ok(None);
        }
        // A cut can go through the number too.
        if !size.ends_with('\n') {
            return Err(ErrorKind::UnexpectedEof.into());
        }
        let size = usize::from_str_radix(size.trim(), 16).unwrap();
        let mut part = vec![0; size + 2];
        self.stream.read_exact(&mut part)?;
        part.truncate(size);
        Ok((size > 0).then_some(part))
    }

    /// The next event but a beat.
    pub fn next(&mut self) -> Option<Value> {
        let end = Instant::now() + NEVER;
        loop {
            assert!(Instant::now() < end, "only beats, and nothing else");
            let block = self.block()?;
            let field =
                |name: &str| block.lines().find_map(|line| line.strip_prefix(name)?.strip_prefix(": "));
            let Some(data) = field("data") else { continue };
            let event: Value = serde_json::from_str(data).unwrap();
            assert_eq!(event["event"].as_str(), field("event"));
            if event["event"] == "beat" {
                continue;
            }
            // Like a browser: an event without a mark leaves the one of before.
            if let Some(mark) = field("id") {
                mark.clone_into(&mut self.mark);
            }
            return Some(event);
        }
    }

    #[track_caller]
    pub fn is(&mut self, event: &str) -> Value {
        let next = self.next().unwrap_or_else(|| panic!("the line ended before {event}"));
        assert_eq!(next["event"], event, "{next}");
        next
    }

    /// Reads until this page is told, and gives all pages on the way.
    fn until(&mut self, key: &str) -> Vec<String> {
        let mut told = Vec::new();
        while !told.iter().any(|one| one == key) {
            told.extend(keys(&self.is("changed")));
        }
        told
    }
}

fn is_cut(error: &std::io::Error) -> bool {
    matches!(error.kind(), ErrorKind::UnexpectedEof | ErrorKind::ConnectionReset)
}

fn keys(event: &Value) -> Vec<String> {
    let pages = event["pages"].as_array().unwrap();
    pages.iter().map(|page| page["key"].as_str().unwrap().to_owned()).collect()
}

fn page(title: &str) -> Value {
    json!({"_artifact": {"title": title, "body": {"markdown": "Text"}}})
}

/// Saves the next version of a page, and gives the commit.
pub fn save(server: &Server, key: &str, name: &str, title: &str) -> u64 {
    let before = server.post(key, "/v1/store/get", &json!({"keys": [name], "at": "latest"})).is(200).json();
    let version = before["records"][0]["version"].clone();
    let mut write = crate::client::commit(name, &page(title), "proposed");
    write["expected"][0]["version"] = version;
    server.post(key, "/v1/store/commit", &write).is(200).json()["commit"].as_u64().unwrap()
}

fn ask(server: &Server, key: &str, ask: &Value) -> Value {
    server.post(key, "/v1/ask/news", ask).is(200).json()
}

/// Scenario: news: An agent saves
/// Scenario: news: Someone watches the line
#[test]
fn whoever_hears_of_a_page_finds_it() {
    let folder = Folder::new();
    let person = folder.key("acme", "people/ana", "approve").1;
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let cookie = sign_in(&server, &person);
    let mut line = Open::new(&server, &[("Cookie", &cookie)]);
    let hello = line.is("hello");
    assert_eq!(hello["spaces"][0]["space"], "acme", "{hello}");
    assert_eq!(hello["spaces"][0]["role"], "approve", "{hello}");
    for at in 0..5 {
        let commit = save(&server, &agent, &format!("teas/t{at}"), "Zanzibar");
        let event = line.is("changed");
        assert_eq!((&event["space"], &event["upto"]), (&json!("acme"), &json!(commit)));
        assert_eq!(keys(&event), [format!("teas/t{at}")]);
        assert!(event["pages"][0]["id"].is_string(), "{event}");
        assert!(!event.to_string().contains("Zanzibar"), "{event}");
        let list = server.ask("GET", "/v1/pages?in=teas", &[("Cookie", &cookie)], b"").is(200).json();
        assert_eq!(list["total"], at + 1, "a list that is read then has it");
    }
}

/// Scenario: news: Locks come and go
#[test]
fn locks_are_nobodys_news() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let from = ask(&server, &person, &json!({}))["mark"].clone();
    assign(&server, &person, &[task("one")]);
    assert!(server.post(&agent, "/v1/team/claim", &json!({})).is(200).json()["held"].is_object());
    let news = ask(&server, &person, &json!({"from": from}));
    let told = keys(&news["events"][0]);
    assert!(told.iter().any(|key| key.starts_with("sys/tasks/")), "{told:?}");
    assert!(!told.iter().any(|key| key.starts_with("sys/locks")), "{told:?}");
}

/// Scenario: news: Someone saves without pause
#[test]
fn many_saves_are_one_message() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let mut line = Open::with_key(&server, &agent);
    line.is("hello");
    let started = Instant::now();
    let mut last = 0;
    for at in 0..200 {
        last = save(&server, &agent, "teas/ash", &format!("Ash {at}"));
    }
    let mut events = 0;
    loop {
        let event = line.is("changed");
        assert_eq!(keys(&event), ["teas/ash"]);
        events += 1;
        if event["upto"] == last {
            break;
        }
    }
    // One at once, and then at most one in each tenth of a second.
    let most = started.elapsed().as_millis() / 100 + 1;
    assert!(events <= most, "{events} messages, and at most {most}");
}

/// Scenario: news: A folder is brought in
#[test]
fn too_many_pages_are_not_named() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let mut line = Open::with_key(&server, &agent);
    line.is("hello");
    let mark = line.mark.clone();
    let all: Vec<Value> =
        (0..150).map(|at| crate::client::commit(&format!("teas/t{at}"), &page("Tea"), "proposed")).collect();
    let of = |name: &str| all.iter().map(|one| one[name][0].clone()).collect::<Vec<_>>();
    let commit = json!({"writes": of("writes"), "expected": of("expected")});
    server.post(&agent, "/v1/store/commit", &commit).is(200);
    let told = line.is("changed");
    assert_eq!((&told["more"], &told["pages"]), (&json!(true), &json!([])));
    save(&server, &agent, "oaks", "Oaks");
    assert_eq!(line.until("oaks"), ["oaks"]);
    let asked = ask(&server, &agent, &json!({"from": mark}));
    assert_eq!(asked["events"][0]["more"], true, "{asked}");
}

/// Scenario: news: The line breaks for a minute
/// Scenario: news: A network holds everything back
/// Scenario: news: The line works again
#[test]
fn nothing_is_lost_between_the_two_ways() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let mut line = Open::with_key(&server, &agent);
    line.is("hello");
    let mut mark = line.mark.clone();
    drop(line);
    for round in 0..4 {
        for (at, page) in ["ash", "elm", "ash", "fig"].into_iter().enumerate() {
            save(&server, &agent, page, &format!("{page} {round} {at}"));
        }
        if round % 2 == 0 {
            let asked = ask(&server, &agent, &json!({"from": mark, "wait": 30}));
            assert_eq!(asked["events"].as_array().unwrap().len(), 1, "{asked}");
            assert_eq!(keys(&asked["events"][0]), ["elm", "ash", "fig"]);
            mark = asked["mark"].as_str().unwrap().to_owned();
        } else {
            let key = format!("Bearer {agent}");
            let mut line = Open::new(&server, &[("Authorization", &key), ("Last-Event-ID", &mark)]);
            line.is("hello");
            assert_eq!(keys(&line.is("changed")), ["elm", "ash", "fig"]);
            mark = line.mark.clone();
        }
    }
    let asked = ask(&server, &agent, &json!({"from": mark}));
    assert_eq!((&asked["events"], &asked["mark"]), (&json!([]), &json!(mark)));
    // Whoever waits hears of it when it comes.
    thread::scope(|scope| {
        let waits = scope.spawn(|| ask(&server, &agent, &json!({"from": mark, "wait": 60})));
        thread::sleep(Duration::from_millis(100));
        save(&server, &agent, "gum", "Gum");
        assert_eq!(keys(&waits.join().unwrap()["events"][0]), ["gum"]);
    });
    server.post(&agent, "/v1/ask/news", &json!({"from": mark, "wait": 61})).refused(400, "invalid");
}

/// Scenario: news: The server went back to a backup
#[test]
fn an_older_store_says_that_all_must_be_read_again() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let mut server = folder.serve();
    save(&server, &agent, "ash", "Ash");
    let to = folder.path.with_file_name("backup");
    said(&["server", "backup", folder.text(), to.to_str().unwrap()]);
    save(&server, &agent, "elm", "Elm");
    let mark = ask(&server, &agent, &json!({}))["mark"].clone();
    server.stop();
    server.ended();
    let server = Server::start(&to, &[]);
    let again = |mark: &Value| {
        let asked = ask(&server, &agent, &json!({"from": mark, "wait": 60}));
        let event = &asked["events"][0];
        assert_eq!((&event["event"], &event["space"]), (&json!("again"), &json!("acme")), "{asked}");
        event["upto"].as_u64().unwrap()
    };
    let upto = again(&mark);
    // It has gone on, past the commit of the mark. The number alone would not tell.
    let mut last = 0;
    for at in 0..3 {
        last = save(&server, &agent, "oak", &format!("Oak {at}"));
    }
    assert_eq!(again(&mark), last);
    assert!(upto < last);
    // What nobody gave is no mark either.
    for mark in ["", "nonsense", "1:2:3", "acme:1:work"] {
        again(&json!(mark));
    }
    let now = ask(&server, &agent, &json!({}))["mark"].as_str().unwrap().to_owned();
    let later = now.replace(&format!(":{last}:"), &format!(":{}:", last + 1));
    assert_ne!(now, later);
    again(&json!(later));
    let key = format!("Bearer {agent}");
    let mark = mark.as_str().unwrap();
    let mut line = Open::new(&server, &[("Authorization", &key), ("Last-Event-ID", mark)]);
    assert_eq!(line.is("hello")["spaces"][0]["upto"], last);
    assert_eq!(line.is("again")["upto"], last);
}

/// Scenario: news: A person is taken out of one of two spaces
/// Scenario: news: Someone without a login opens the line
#[test]
fn a_space_that_ends_is_told_no_more() {
    let folder = Folder::new();
    let (id, acme) = folder.key("acme", "people/ana", "approve");
    let beta = folder.key("beta", "people/ana", "approve").1;
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let first = sign_in(&server, &acme);
    let both = server.ask(
        "POST",
        "/sign-in",
        &[("Cookie", &first), origin(&server.address)[0]],
        format!("key={beta}").as_bytes(),
    );
    let both = both.is(303).header("set-cookie").unwrap().split(';').next().unwrap().to_owned();
    let mut line = Open::new(&server, &[("Cookie", &both)]);
    assert_eq!(line.is("hello")["spaces"].as_array().unwrap().len(), 2);
    save(&server, &agent, "ash", "Ash");
    assert_eq!(line.is("changed")["space"], "acme");

    let started = Instant::now();
    said(&["server", "key", "end", &id, "--dir", folder.text()]);
    save(&server, &agent, "secret", "Secret");
    save(&server, &beta, "oak", "Oak");
    let mut told = [line.next().unwrap(), line.next().unwrap()];
    told.sort_by_key(|event| event["event"].to_string());
    assert_eq!((keys(&told[0]), &told[0]["space"]), (vec!["oak".into()], &json!("beta")));
    assert_eq!(told[1], json!({"event": "ended", "space": "acme"}));
    assert!(started.elapsed() < NEVER / 2);

    let refused = Open::try_new(&server, &[]).err().expect("nobody listens without a login");
    refused.refused(401, "no_key");
    server.ask("POST", "/v1/ask/news", &[], b"{}").refused(401, "no_key");
    // Another page may not ask with the cookie of this browser.
    server.ask("POST", "/v1/ask/news", &[("Cookie", &both)], b"{}").refused(403, "forbidden");
    let ours = [("Cookie", &*both), origin(&server.address)[0]];
    server.ask("POST", "/v1/ask/news", &ours, b"{}").is(200);
}

/// Nobody hears of a space that they are not in, whichever way they ask, and also if they know its name.
#[test]
fn a_space_of_others_is_never_named() {
    let folder = Folder::new();
    let acme = folder.key("acme", "people/ana", "approve").1;
    let beta = folder.key("beta", "people/ben", "approve").1;
    let server = folder.serve();
    let cookie = sign_in(&server, &beta);
    let mark = ask(&server, &beta, &json!({}))["mark"].as_str().unwrap().to_owned();
    // They write the other space into their mark, as one that they know since its first commit.
    let guessed = format!("{mark},acme:0:approve");
    let key = format!("Bearer {beta}");
    let mut lines = [
        Open::new(&server, &[("Cookie", &cookie)]),
        Open::new(&server, &[("Authorization", &key), ("Last-Event-ID", &guessed)]),
    ];
    let ended = |name: &str| json!({"event": "ended", "space": name});
    for (at, line) in lines.iter_mut().enumerate() {
        let hello = line.is("hello");
        assert_eq!(hello["spaces"].as_array().unwrap().len(), 1, "{hello}");
        assert_eq!(hello["spaces"][0]["space"], "beta");
        if at == 1 {
            assert_eq!(line.next().unwrap(), ended("acme"));
        }
    }
    save(&server, &acme, "teas/secret", "Secret");
    save(&server, &beta, "oak", "Oak");
    for line in &mut lines {
        let told = line.is("changed");
        assert_eq!((&told["space"], keys(&told)), (&json!("beta"), vec!["oak".into()]));
        assert!(!line.mark.contains("acme"), "{}", line.mark);
    }
    let asked = ask(&server, &beta, &json!({"from": guessed}));
    assert_eq!(asked["events"][0], ended("acme"), "all that comes back is the name that they gave");
    assert!(!asked.to_string().contains("secret"), "{asked}");
    // A name that no space has gets the same answer, so nobody learns which ones there are.
    let nobody = ask(&server, &beta, &json!({"from": format!("{mark},nobody:0:approve")}));
    assert_eq!(nobody["events"][0], ended("nobody"));
    // The space in front changes nothing.
    let other = server.post(&beta, "/s/acme/v1/ask/news", &json!({"from": mark}));
    assert!(!other.text().contains("secret") && !other.text().contains("acme"), "{}", other.text());
}

/// Scenario: news: The person signs out in another tab
#[test]
fn signing_out_ends_the_line() {
    let folder = Folder::new();
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let cookie = sign_in(&server, &person);
    let mut line = Open::new(&server, &[("Cookie", &cookie)]);
    // A line that a key opened has nothing to do with it.
    let mut other = Open::with_key(&server, &person);
    line.is("hello");
    other.is("hello");
    let ours = [("Cookie", &*cookie), origin(&server.address)[0]];
    server.ask("POST", "/sign-out", &ours, b"").is(303);
    save(&server, &person, "ash", "Ash");
    assert_eq!(line.next().unwrap(), json!({"event": "ended", "space": "acme"}));
    assert_eq!(line.next(), None, "it was the last space");
    assert_eq!(keys(&other.is("changed")), ["ash"]);
}

/// A browser that signs in to one more space gets a new cookie. The line of the old one ends, and nobody says that a
/// space is over.
#[test]
fn one_more_space_begins_a_new_line() {
    let folder = Folder::new();
    let acme = folder.key("acme", "people/ana", "approve").1;
    let beta = folder.key("beta", "people/ana", "approve").1;
    let server = folder.serve();
    let first = sign_in(&server, &acme);
    let mut line = Open::new(&server, &[("Cookie", &first)]);
    line.is("hello");
    let headers = [("Cookie", &*first), origin(&server.address)[0]];
    let both = server.ask("POST", "/sign-in", &headers, format!("key={beta}").as_bytes()).is(303);
    let both = both.header("set-cookie").unwrap().split(';').next().unwrap().to_owned();
    save(&server, &beta, "oak", "Oak");
    assert_eq!(line.next(), None);
    save(&server, &acme, "ash", "Ash");
    let mut line = Open::new(&server, &[("Cookie", &both), ("Last-Event-ID", &line.mark)]);
    assert_eq!(line.is("hello")["spaces"].as_array().unwrap().len(), 2);
    // The mark knows nothing of this one, so whatever a page has of it is read again.
    assert_eq!(line.is("again")["space"], "beta");
    assert_eq!(keys(&line.is("changed")), ["ash"]);
}

/// Scenario: news: The line breaks inside a message
#[test]
fn a_break_between_two_events_loses_none() {
    let folder = Folder::new();
    let acme = folder.key("acme", "people/ana", "approve").1;
    let beta = folder.key("beta", "people/ana", "approve").1;
    let server = folder.serve();
    let first = sign_in(&server, &acme);
    let headers = [("Cookie", &*first), origin(&server.address)[0]];
    let both = server.ask("POST", "/sign-in", &headers, format!("key={beta}").as_bytes()).is(303);
    let both = both.header("set-cookie").unwrap().split(';').next().unwrap().to_owned();
    let mut line = Open::new(&server, &[("Cookie", &both)]);
    line.is("hello");
    let mark = line.mark.clone();
    assert!(!mark.is_empty(), "it stands alone, so it has the mark");
    save(&server, &acme, "ash", "Ash");
    save(&server, &beta, "oak", "Oak");
    // The next message says hello and names both spaces. The line breaks after none of its events, after one, and so on.
    for heard in 0..=3 {
        let come = |mark: &str| Open::new(&server, &[("Cookie", &both), ("Last-Event-ID", mark)]);
        let mut line = come(&mark);
        // A browser that comes back has the mark that it came with, until it hears another.
        line.mark.clone_from(&mark);
        let mut told: Vec<String> = Vec::new();
        for at in 0..heard {
            let event = line.next().unwrap();
            assert_eq!(event["event"], if at == 0 { "hello" } else { "changed" });
            told.extend(if at == 0 { Vec::new() } else { keys(&event) });
        }
        let mut again = come(&line.mark);
        again.is("hello");
        let end = format!("end{heard}");
        save(&server, &acme, &end, "End");
        while !told.contains(&end) {
            told.extend(keys(&again.is("changed")));
        }
        assert!(told.contains(&"ash".into()) && told.contains(&"oak".into()), "after {heard}: only {told:?}");
    }
}

/// Scenario: news: A role changes
#[test]
fn a_changed_role_is_told() {
    let folder = Folder::new();
    let manager = folder.key("acme", "people/ana", "manage").1;
    let ben = folder.key("acme", "people/ben", "approve").1;
    let server = folder.serve();
    let mut line = Open::with_key(&server, &ben);
    line.is("hello");
    let mark = line.mark.clone();
    server.post(&manager, "/v1/members/role", &json!({"name": "people/ben", "role": "read"})).is(200);
    let is_role = |event: &Value| {
        assert_eq!(*event, json!({"event": "access", "space": "acme", "role": "read"}));
    };
    let told = line.next().unwrap();
    is_role(&if told["event"] == "changed" { line.next().unwrap() } else { told });
    let asked = ask(&server, &ben, &json!({"from": mark}));
    is_role(asked["events"].as_array().unwrap().iter().find(|one| one["event"] == "access").unwrap());
}

/// Scenario: news: A thousand people look
#[test]
fn lines_take_no_place_from_work() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let keys: Vec<String> =
        (0..20).map(|at| folder.key("acme", &format!("agents/a{at}"), "work").1).collect();
    let server = folder.serve();
    let mut lines: Vec<Open> =
        keys.iter().flat_map(|key| (0..8).map(|_| Open::with_key(&server, key))).collect();
    for line in &mut lines {
        line.is("hello");
    }
    let key = format!("Bearer {}", keys[0]);
    let ninth = Open::try_new(&server, &[("Authorization", &key)]).err().expect("eight are enough");
    ninth.refused(429, "busy");
    save(&server, &keys[0], "ash", "Ash");
    server.with(&keys[0], "GET", "/v1/page?key=ash", b"").is(200);
    save(&server, &agent, "elm", "Elm");
    for line in &mut lines {
        line.until("elm");
    }
    // Whoever leaves gives the place back.
    drop(lines);
    let end = Instant::now() + NEVER;
    while Open::try_new(&server, &[("Authorization", &key)]).is_err() {
        assert!(Instant::now() < end, "the places stay taken");
        thread::sleep(Duration::from_millis(20));
    }
}

/// Scenario: news: Some laptops sleep
/// Scenario: news: The server is told to stop
#[test]
fn sleepers_hold_up_neither_others_nor_the_end() {
    const ROUNDS: usize = 150;
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let mut server = folder.serve();
    let asleep_since = Instant::now();
    let mut asleep: Vec<Open> = (0..4).map(|_| Open::with_key(&server, &agent)).collect();
    let mut awake = Open::with_key(&server, &agent);
    awake.is("hello");
    // Long names, so that what is told soon fills everything between the server and someone who takes nothing.
    let long = vec!["x".repeat(120); 4].join("/");
    let mut last = Value::Null;
    for round in 0..ROUNDS {
        let all: Vec<Value> = (0..100)
            .map(|at| crate::client::commit(&format!("{long}/{round}/{at}"), &page("Tea"), "proposed"))
            .collect();
        let of = |name: &str| all.iter().map(|one| one[name][0].clone()).collect::<Vec<_>>();
        let commit = json!({"writes": of("writes"), "expected": of("expected")});
        last = server.post(&agent, "/v1/store/commit", &commit).is(200).json()["commit"].clone();
        // The next round only begins when this one was heard, so the others hold up nobody.
        while awake.is("changed")["upto"] != last {}
    }
    let mut woken = asleep.remove(0);
    // On a slow computer the rounds take longer than the server waits for someone who takes nothing. An earlier end is
    // still a mistake.
    woken.may_be_cut = asleep_since.elapsed() >= CUT_AFTER;
    woken.is("hello");
    let mut events = 0;
    loop {
        let Some(event) = woken.next() else {
            assert!(woken.may_be_cut, "the line ended before the last change");
            // It asks again from where it was, as a browser does, and this time nothing cuts it.
            woken = Open::new(
                &server,
                &[("Authorization", &format!("Bearer {agent}")), ("Last-Event-ID", &woken.mark)],
            );
            continue;
        };
        if event["event"] == "hello" {
            continue;
        }
        assert_eq!(event["event"], "changed", "{event}");
        if event["upto"] == last {
            break;
        }
        events += 1;
    }
    assert!(events < ROUNDS / 2, "{events} messages were kept for someone who slept through {ROUNDS} rounds");

    let started = Instant::now();
    server.stop();
    assert_eq!(server.ended(), Some(0));
    assert!(
        started.elapsed() < Duration::from_secs(15),
        "half of the time of grace: {:?}",
        started.elapsed()
    );
    for line in [&mut awake, &mut woken] {
        let mut last = String::new();
        while let Some(block) = line.block() {
            last = block;
        }
        let wait: u64 = last.strip_prefix("retry: ").expect("it says when to come back").parse().unwrap();
        assert!((1_000..=5_000).contains(&wait), "{last}");
    }
}

/// A browser cannot see that a network holds a line back, unless something should have come.
#[test]
fn a_quiet_line_says_that_it_works() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let mut line = Open::with_key(&server, &agent);
    line.is("hello");
    let mark = line.mark.clone();
    let started = Instant::now();
    let beat = line.block().unwrap();
    assert_eq!(beat, format!("event: beat\nid: {mark}\ndata: {{\"event\":\"beat\"}}"));
    assert!(started.elapsed() < NEVER, "a page gives up after 20 seconds: {:?}", started.elapsed());
}

/// The last 1,000 changes are kept in memory. Whoever was away for longer hears of the others all the same.
#[test]
fn whoever_was_away_for_long_misses_nothing() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    save(&server, &agent, "before", "Before");
    let mark = ask(&server, &agent, &json!({}))["mark"].clone();
    save(&server, &agent, "first", "First");
    for at in 0..1_010 {
        let mut write = crate::client::commit("often", &page(&format!("Often {at}")), "proposed");
        write["expected"][0]["version"] = if at == 0 { Value::Null } else { json!(at) };
        server.post(&agent, "/v1/store/commit", &write).is(200);
    }
    let last = save(&server, &agent, "last", "Last");
    for _ in 0..2 {
        let asked = ask(&server, &agent, &json!({"from": mark}));
        assert_eq!(keys(&asked["events"][0]), ["first", "often", "last"]);
        assert_eq!(asked["events"][0]["upto"], last);
    }
}
