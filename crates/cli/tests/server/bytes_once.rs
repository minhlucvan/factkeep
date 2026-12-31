//! The address that takes the bytes of one file once. Whoever has it may do no more than the key that asked for it may do
//! at that moment.

use std::collections::BTreeSet;
use std::io::{Read as _, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::actions::act;
use crate::app::Browser;
use crate::client::{Answer, Folder, Server, WAIT, contains, everything, mcp_headers, said};

const BYTES: &str = "/v1/bytes";
const PDF: &[u8] = b"%PDF-1.7 invented";
/// Invented, and long enough to look like one.
const KEY: &str = "sk-ant-invented0invented0invented0";

struct Office {
    folder: Folder,
    server: Server,
    writer: String,
    ana: String,
}

impl Office {
    fn new() -> Self {
        Self::with(&[])
    }

    fn with(more: &[&str]) -> Self {
        let folder = Folder::new();
        let writer = folder.key("acme", "agents/writer", "work").1;
        let ana = folder.key("acme", "people/ana", "manage").1;
        let server = Server::start(&folder.path, more);
        Self { folder, server, writer, ana }
    }

    fn push(&self, key: &str, given: &Value) -> Result<Value, Value> {
        self.server.tool_as(key, Some("run-1"), "push", given)
    }

    /// Asks for an address for these bytes, and gives its secret.
    fn open(&self, key: &str, name: &str, saw: Option<u64>, bytes: &[u8]) -> String {
        secret(&self.push(key, &file(name, saw, "quote.pdf", bytes.len())).unwrap())
    }

    fn send(&self, secret: &str, bytes: &[u8]) -> Answer {
        self.server.with(secret, "PUT", BYTES, bytes)
    }

    /// Sends without a word about the size, as `curl` does with what it reads from its input.
    fn stream(&self, secret: &str, bytes: &[u8]) -> Answer {
        let mut stream = self.server.connect();
        let head = format!(
            "PUT {BYTES} HTTP/1.1\r\nHost: x\r\nConnection: close\r\nAuthorization: Bearer {secret}\r\n\
             Transfer-Encoding: chunked\r\n\r\n{:x}\r\n",
            bytes.len()
        );
        stream.write_all(&[head.as_bytes(), bytes, b"\r\n0\r\n\r\n"].concat()).unwrap();
        Answer::read(stream, false).expect("no answer")
    }

    /// Begins to send, and waits until the server has the first bytes.
    fn begin(&self, secret: &str, size: usize, first: &[u8]) -> TcpStream {
        let mut stream = self.server.connect();
        let head = format!(
            "PUT {BYTES} HTTP/1.1\r\nHost: x\r\nConnection: close\r\nAuthorization: Bearer {secret}\r\n\
             Content-Length: {size}\r\n\r\n"
        );
        stream.write_all(head.as_bytes()).unwrap();
        stream.write_all(first).unwrap();
        thread::sleep(Duration::from_millis(300));
        stream
    }

    fn version(&self, name: &str) -> Value {
        let got = self.server.post(&self.ana, "/v1/store/get", &json!({"keys": [name]})).is(200).json();
        got["records"][0]["version"].clone()
    }

    /// The files of the space, also those that are not whole.
    fn files(&self) -> BTreeSet<PathBuf> {
        let all = everything(&self.folder.path.join("workspaces/acme/files"));
        all.into_iter().map(|(path, _)| path).collect()
    }

    /// Waits until only these files are there, because a line that broke is noticed a moment later.
    fn has_only(&self, files: &BTreeSet<PathBuf>) {
        let started = Instant::now();
        while self.files() != *files {
            assert!(started.elapsed() < Duration::from_secs(5), "{:?} stayed", self.files());
            thread::sleep(Duration::from_millis(50));
        }
    }

    /// Sends what must be refused, and sees that nothing is left of it. Gives the words.
    fn refused(&self, secret: &str, name: &str, bytes: &[u8]) -> String {
        let (files, version) = (self.files(), self.version(name));
        let answer = self.send(secret, bytes);
        assert!((400..500).contains(&answer.status), "{} {}", answer.status, answer.text());
        // Else it was refused only because the address was gone, and that proves nothing.
        assert_ne!(answer.json()["code"], "not_open", "{}", answer.text());
        assert_eq!(self.version(name), version, "something was written");
        self.has_only(&files);
        answer.text()
    }

    fn write(&self, key: &str, name: &str, saw: Option<u64>, text: &str) {
        let page = json!({"_artifact": {"title": "It", "body": {"markdown": text}}});
        let push = json!({"artifacts": [{"key": name, "saw": saw, "artifact": page}]});
        self.server.post(key, "/v1/team/push", &push).is(200);
    }

    fn end(&self, id: &str) {
        said(&["server", "key", "end", id, "--dir", self.folder.text()]);
    }
}

fn file(name: &str, saw: Option<u64>, called: &str, size: usize) -> Value {
    let mut one =
        json!({"key": name, "title": "Quote", "file": {"name": called, "size": size}, "rests_on": []});
    if let Some(saw) = saw {
        one["saw"] = json!(saw);
    }
    json!({"documents": [one]})
}

fn secret(answer: &Value) -> String {
    let header = answer["send"]["header"].as_str().unwrap_or_else(|| panic!("{answer}"));
    let secret = header.strip_prefix("Authorization: Bearer ").unwrap();
    assert!(secret.starts_with("fb_") && secret.len() > 60, "{answer}");
    secret.to_owned()
}

/// What every address says that is not open, whyever it is not.
fn is_not_open(answer: &Answer) {
    answer.refused(404, "not_open");
    assert!(answer.json()["message"].as_str().unwrap().contains("new one"), "{}", answer.text());
}

/// Scenario: agent-documents: A file is sent
#[test]
fn a_file_comes_in_and_waits_for_a_yes() {
    let office = Office::new();
    office.server.write(&office.ana, "price/tea", &json!(4), "supported").is(200);
    let mut ask = file("offers/may", None, "quote.pdf", PDF.len());
    ask["documents"][0]["rests_on"] = json!(["price/tea"]);
    let told = office.push(&office.writer, &ask).unwrap();
    assert_eq!(office.version("offers/may"), json!(null), "asking writes nothing");
    assert_eq!(told["send"]["path"], BYTES, "{told}");
    assert_eq!((&told["send"]["file"], &told["send"]["size"]), (&json!("quote.pdf"), &json!(PDF.len())));
    // The source changes meanwhile. The agent worked from the older version.
    let commit = json!({"writes": [{"key": "price/tea", "fact": {"value": 5, "kind": "asserted",
        "status": "supported"}}], "expected": [{"key": "price/tea", "version": 1}]});
    office.server.post(&office.ana, "/v1/store/commit", &commit).is(200);

    let done = office.send(&secret(&told), PDF).is(200).json();
    assert_eq!(done["written"], json!([{"key": "offers/may", "version": 1}]));
    assert_eq!(done["unseen"][0]["key"], "offers/may", "{done}");
    let got = office.server.post(&office.ana, "/v1/store/get", &json!({"keys": ["offers/may"]})).json();
    let record = &got["records"][0];
    assert_eq!(record["fact"]["status"], "proposed");
    assert_eq!(record["by"]["agent"], "agents/writer", "{record}");
    assert_eq!(record["fact"]["value"]["_artifact"]["body"]["file"]["name"], "quote.pdf");
    assert_eq!(record["fact"]["rests_on"][0]["version"], 1, "{record}");
    assert_eq!(Browser::new(&office.server, &office.ana).artifact("offers/may")["unseen"], json!([""]));
}

/// A new document says what it rests on here too, and an address is asked for alone.
#[test]
fn what_asks_for_an_address_is_checked_first() {
    let office = Office::new();
    let good = file("offers/may", None, "quote.pdf", 9);
    let refused = |change: &dyn Fn(&mut Value)| {
        let mut ask = good.clone();
        change(&mut ask);
        office.push(&office.writer, &ask).unwrap_err().to_string()
    };
    assert!(
        refused(&|ask| drop(ask["documents"][0].as_object_mut().unwrap().remove("rests_on")))
            .contains("rests")
    );
    refused(&|ask| ask["documents"][0]["file"]["size"] = json!(0));
    refused(&|ask| ask["documents"][0]["file"]["size"] = json!(101 * 1024 * 1024));
    refused(&|ask| ask["documents"][0]["markdown"] = json!("Both"));
    refused(&|ask| ask["documents"][0]["key"] = json!("sys/tasks/mine"));
    refused(&|ask| ask["documents"][0]["saw"] = json!(3));
    let two = json!([good["documents"][0], {"key": "b", "title": "B", "markdown": "B", "rests_on": []}]);
    refused(&|ask| ask["documents"] = two.clone());
    let guest = office.folder.key("acme", "people/guest", "read").1;
    assert!(office.push(&guest, &good).is_err());
    assert!(office.files().is_empty());
}

/// Scenario: agent-documents: Used again
#[test]
fn it_works_once() {
    let office = Office::new();
    let secret = office.open(&office.writer, "offers/may", None, PDF);
    office.send(&secret, PDF).is(200);
    is_not_open(&office.send(&secret, PDF));
    assert_eq!(office.version("offers/may"), 1);
    // One that never was gets the same answer, to the letter.
    let never = office.send(&format!("fb_{}", "0".repeat(64)), PDF);
    is_not_open(&never);
    assert_eq!(never.text(), office.send(&secret, PDF).text());
}

/// Scenario: agent-documents: Two at the same time
#[test]
fn one_of_many_wins() {
    let office = Office::new();
    let secret = office.open(&office.writer, "offers/may", None, PDF);
    let came: Vec<u16> = thread::scope(|scope| {
        let all: Vec<_> = (0..12).map(|_| scope.spawn(|| office.send(&secret, PDF).status)).collect();
        all.into_iter().map(|one| one.join().unwrap()).collect()
    });
    assert_eq!(came.iter().filter(|status| **status == 200).count(), 1, "{came:?}");
    assert_eq!(came.iter().filter(|status| **status == 404).count(), 11, "{came:?}");
    assert_eq!(office.version("offers/may"), 1);
}

/// Scenario: agent-documents: Other bytes than announced
#[test]
fn only_the_named_size_comes_in() {
    let office = Office::new();
    let more = [PDF, b"!"].concat();
    for bytes in [&more[..], &PDF[1..], b""] {
        let secret = office.open(&office.writer, "offers/may", None, PDF);
        let said = office.refused(&secret, "offers/may", bytes);
        assert!(said.contains(&PDF.len().to_string()), "{said}");
        is_not_open(&office.send(&secret, PDF));
    }
    // Without a word about the size, one byte too many and one too few.
    for bytes in [&more[..], &PDF[1..]] {
        let secret = office.open(&office.writer, "offers/may", None, PDF);
        office.stream(&secret, bytes).refused(400, "wrong_size");
    }
    // The line breaks.
    let secret = office.open(&office.writer, "offers/may", None, PDF);
    drop(office.begin(&secret, PDF.len(), &PDF[..5]));
    office.has_only(&BTreeSet::new());
    is_not_open(&office.send(&secret, PDF));
    assert_eq!(office.version("offers/may"), json!(null));
    // The right number is enough.
    let secret = office.open(&office.writer, "offers/may", None, PDF);
    office.stream(&secret, PDF).is(200);
    assert_eq!(office.version("offers/may"), 1);
}

/// Scenario: agent-documents: Other bytes than announced
#[test]
fn whoever_sends_nothing_more_is_ended() {
    let office = Office::new();
    let secret = office.open(&office.writer, "offers/may", None, PDF);
    let stream = office.begin(&secret, PDF.len(), &PDF[..5]);
    stream.set_read_timeout(Some(Duration::from_secs(40))).unwrap();
    assert_eq!(Answer::read(stream, false).expect("it waits on").status, 408);
    office.has_only(&BTreeSet::new());
}

/// Scenario: agent-documents: The right is gone
#[test]
fn the_right_of_now_counts() {
    // Each way to lose it, once before the bytes come and once while they do.
    for while_they_come in [false, true] {
        for way in ["ended", "above", "reads", "out"] {
            let office = Office::new();
            let (id, mut key) = match way {
                "reads" => office.folder.key("acme", "people/ben", "work"),
                _ => office.folder.key("acme", "agents/courier", "work"),
            };
            let mut ends = id;
            if way == "above" {
                let (above, own) = office.folder.key("acme", "people/bo", "work");
                key = office.server.post(&own, "/v1/login/computer", &json!({})).is(200).json()["secret"]
                    .as_str()
                    .unwrap()
                    .to_owned();
                ends = above;
            }
            let secret = office.open(&key, "offers/may", None, PDF);
            let take = || match way {
                "reads" => {
                    let less = json!({"name": "people/ben", "role": "read"});
                    office.server.post(&office.ana, "/v1/members/role", &less).is(200);
                }
                "out" => {
                    let out = json!({"agent": "agents/courier", "stands": "out"});
                    office.server.post(&office.ana, "/v1/team/member", &out).is(200);
                }
                _ => office.end(&ends),
            };
            if while_they_come {
                let mut stream = office.begin(&secret, PDF.len(), &PDF[..5]);
                take();
                // The server believes for a moment that a key is still good.
                thread::sleep(Duration::from_millis(1_000));
                let _ = stream.write_all(&PDF[5..]);
                let answer = Answer::read(stream, false).unwrap();
                assert!((400..500).contains(&answer.status), "{way}: {}", answer.text());
            } else {
                take();
                thread::sleep(Duration::from_millis(1_000));
                office.refused(&secret, "offers/may", PDF);
            }
            assert_eq!(office.version("offers/may"), json!(null), "{way}, {while_they_come}");
            office.has_only(&BTreeSet::new());
        }
    }
}

/// Scenario: agent-documents: The task is gone
#[test]
fn a_task_that_went_back_takes_no_file() {
    for who_took_it in ["nobody", "the same", "another"] {
        let office = Office::new();
        let other = office.folder.key("acme", "agents/other", "work").1;
        let task = json!({"tasks": [{"name": "may", "title": "May", "goal": "Do it", "scope": "offers"}]});
        office.server.tool(&office.ana, "assign", &task).unwrap();
        let claim = office.server.tool_as(&office.writer, Some("run-1"), "claim", &json!({})).unwrap();
        let mut ask = file("offers/may", None, "quote.pdf", PDF.len());
        ask["held"] = claim["held"].clone();
        let secret = secret(&office.push(&office.writer, &ask).unwrap());
        let back = json!({"held": claim["held"], "note": "Not mine"});
        office.server.post(&office.writer, "/v1/team/give_up", &back).is(200);
        let took = match who_took_it {
            "the same" => office.server.tool_as(&office.writer, Some("run-1"), "claim", &json!({})).unwrap(),
            "another" => office.server.tool_as(&other, Some("run-9"), "claim", &json!({})).unwrap(),
            _ => json!({"task": {}}),
        };
        assert!(!took.is_null(), "{who_took_it} got no task");
        let said = office.refused(&secret, "offers/may", PDF);
        assert!(said.contains("\"lost\""), "{who_took_it}: {said}");
    }
}

/// Scenario: agent-documents: A task that came later
#[test]
fn an_address_without_a_task_ends_when_its_agent_claims_one() {
    let office = Office::new();
    let secret = office.open(&office.writer, "offers/may", None, PDF);
    let of_ana = office.open(&office.ana, "offers/ana", None, PDF);
    let task = json!({"tasks": [{"name": "may", "title": "May", "goal": "Do it", "scope": "offers"}]});
    office.server.tool(&office.ana, "assign", &task).unwrap();
    let claim = office.server.tool_as(&office.writer, Some("run-1"), "claim", &json!({})).unwrap();
    assert!(!claim.is_null());
    let said = office.refused(&secret, "offers/may", PDF);
    assert!(said.contains("names_no_task") && said.contains("`held`"), "{said}");
    // The task of somebody else is in nobody's way.
    office.send(&of_ana, PDF).is(200);
}

/// Scenario: agent-documents: A file for keys
#[test]
fn a_key_file_is_refused_whatever_else_is_wrong_with_its_name() {
    let office = Office::new();
    for name in ["vault.kdbx", ".vault.kdbx", "vault:.kdbx", ".env", ".env.local"] {
        let refused = office.push(&office.writer, &file("offers/may", None, name, PDF.len())).unwrap_err();
        assert!(refused["message"].as_str().unwrap().contains("keys or logins"), "{name}: {refused}");
        // The same at the older door.
        let body =
            json!({"file": {"name": name, "media": "application/octet-stream", "bytes": {"base64": "AAAA"}}});
        let page = json!({"_artifact": {"title": "It", "body": body}});
        let push = json!({"artifacts": [{"key": "offers/may", "saw": null, "artifact": page}]});
        let refused = office.server.post(&office.writer, "/v1/team/push", &push);
        assert!(
            refused.status == 400 && refused.text().contains("keys or logins"),
            "{name}: {}",
            refused.text()
        );
    }
    assert_eq!(office.version("offers/may"), json!(null));
}

/// Scenario: agent-documents: The secret goes nowhere else
#[test]
fn the_log_says_whose_address_it_was() {
    let office = Office::new();
    let used = office.open(&office.writer, "offers/may", None, PDF);
    let refused = office.open(&office.ana, "offers/ana", None, PDF);
    office.send(&used, PDF).is(200);
    office.send(&refused, &PDF[1..]).refused(400, "wrong_size");
    // Of one that is gone nobody knows any more whose it was.
    is_not_open(&office.send(&used, PDF));
    thread::sleep(Duration::from_millis(200));
    let log = office.server.log.lock().unwrap().clone();
    let lines: Vec<_> = log.iter().filter(|line| line.contains(BYTES)).collect();
    let ends = [("200", "ms acme agents/writer"), ("400", "ms acme people/ana"), ("404", "ms -")];
    assert_eq!(lines.len(), ends.len(), "{lines:?}");
    for (line, (status, end)) in lines.iter().zip(ends) {
        assert!(line.contains(&format!(" PUT {BYTES} {status} ")) && line.ends_with(end), "{line}");
    }
}

/// An upload ends no task, and with a claim it is part of the work of that task.
#[test]
fn a_file_is_part_of_a_task() {
    let office = Office::new();
    let task = json!({"tasks": [{"name": "may", "title": "May", "goal": "Do it", "scope": "offers"}]});
    office.server.tool(&office.ana, "assign", &task).unwrap();
    let claim = office.server.tool_as(&office.writer, Some("run-1"), "claim", &json!({})).unwrap();
    let mut ask = file("offers/may", None, "quote.pdf", PDF.len());
    assert!(office.push(&office.writer, &ask).is_err(), "whoever holds a task names it");
    ask["held"] = claim["held"].clone();
    ask["done"] = json!(true);
    assert!(office.push(&office.writer, &ask).unwrap_err().to_string().contains("`done`"));
    ask["done"] = json!(false);
    // Two addresses of one task, and each file changes the number of its claim.
    let mut second = file("offers/june", None, "quote.pdf", PDF.len());
    second["held"] = claim["held"].clone();
    let both = [&ask, &second].map(|ask| secret(&office.push(&office.writer, ask).unwrap()));
    // Outside the task there is no address.
    let mut outside = file("notes/may", None, "quote.pdf", PDF.len());
    outside["held"] = claim["held"].clone();
    assert_eq!(office.push(&office.writer, &outside).unwrap_err()["code"], "outside_scope");
    office.send(&both[0], PDF).is(200);
    let last = office.send(&both[1], PDF).is(200).json();
    assert_eq!((office.version("offers/may"), office.version("offers/june")), (json!(1), json!(1)));
    let mut held = claim["held"].clone();
    held["claim"] = last["claim"].clone();
    let more = json!({"held": held, "done": true, "note": "Here it is"});
    office.push(&office.writer, &more).unwrap();
}

/// Scenario: agent-documents: The page changed meanwhile
#[test]
fn a_page_that_changed_stays_as_it_is() {
    let office = Office::new();
    let silent = |said: &str| {
        for word in ["Harbour", "Counting", "harvest"] {
            assert!(!said.contains(word), "{said}");
        }
    };
    // A newer version.
    office.write(&office.ana, "plan", None, "Tea");
    let secret = office.open(&office.writer, "plan", Some(1), PDF);
    office.write(&office.ana, "plan", Some(1), "Harbour Roast");
    silent(&office.refused(&secret, "plan", PDF));
    // One where nothing stood.
    let secret = office.open(&office.writer, "offers/new", None, PDF);
    office.write(&office.ana, "offers/new", None, "Harbour Roast");
    silent(&office.refused(&secret, "offers/new", PDF));
    // It went somewhere else.
    office.write(&office.ana, "notes/tea", None, "Harbour Roast");
    let secret = office.open(&office.writer, "notes/tea", Some(1), PDF);
    act(&office.server, &office.ana, "place.move", &json!({"key": "notes/tea", "to": "harvest/tea"})).is(200);
    silent(&office.refused(&secret, "harvest/tea", PDF));
    // Somebody locked it.
    office.write(&office.ana, "offers/may", None, "Tea");
    let secret = office.open(&office.writer, "offers/may", Some(1), PDF);
    let task = json!({"tasks": [{"name": "harvest", "title": "Counting", "goal": "Harbour", "locks": ["offers/may"]}]});
    office.server.tool(&office.ana, "assign", &task).unwrap();
    let other = office.folder.key("acme", "agents/other", "work").1;
    office.server.tool(&other, "claim", &json!({})).unwrap();
    silent(&office.refused(&secret, "offers/may", PDF));
}

/// Scenario: agent-documents: A password in the file
#[test]
fn a_password_does_not_come_in() {
    let office = Office::new();
    let text = format!("Shop\n\n{KEY}\n");
    let ask = file("offers/may", None, "notes.txt", text.len());
    let secret = secret(&office.push(&office.writer, &ask).unwrap());
    let said = office.refused(&secret, "offers/may", text.as_bytes());
    assert!(said.contains("password") && !said.contains("invented0"), "{said}");
}

/// Scenario: agent-documents: The secret goes nowhere else
#[test]
fn the_secret_opens_nothing_else_and_is_nowhere() {
    let office = Office::new();
    let secret = office.open(&office.writer, "offers/may", None, PDF);
    for (method, path) in
        [("GET", "/v1/me"), ("POST", "/mcp"), ("POST", "/v1/team/push"), ("GET", "/v1/journal")]
    {
        assert_eq!(office.server.with(&secret, method, path, b"{}").status, 401, "{path}");
    }
    // A normal key opens no address, and whoever only looks uses none up.
    is_not_open(&office.send(&office.writer, PDF));
    for method in ["GET", "HEAD", "POST", "DELETE"] {
        assert_eq!(office.server.with(&secret, method, BYTES, b"").status, 405, "{method}");
    }
    let hash = factkeep_team::files::Hash::of(secret.as_bytes()).to_string();
    let to = office.folder.path.parent().unwrap().join("copy");
    said(&["server", "backup", office.folder.text(), to.to_str().unwrap()]);
    // Almost the secret, with another last digit.
    let last = if secret.ends_with('0') { '1' } else { '0' };
    is_not_open(&office.send(&format!("{}{last}", &secret[..secret.len() - 1]), PDF));
    let is_clean = |bytes: &[u8]| !contains(bytes, &secret[3..]) && !contains(bytes, &hash);
    for (path, bytes) in everything(&office.folder.path).into_iter().chain(everything(&to)) {
        assert!(is_clean(&bytes), "{}", path.display());
    }
    office.send(&secret, PDF).is(200);
    for key in [&office.ana, &office.writer] {
        for path in ["/v1/journal", "/v1/me", "/v1/rows"] {
            assert!(is_clean(&office.server.with(key, "GET", path, b"").body), "{path}");
        }
        let news = json!({"after": 0, "limit": 1000});
        assert!(is_clean(&office.server.post(key, "/v1/store/changed", &news).body));
    }
    for (path, bytes) in everything(&office.folder.path) {
        assert!(is_clean(&bytes), "{} after it was used", path.display());
    }
    let log = office.server.log.lock().unwrap().join("\n");
    assert!(log.contains(BYTES) && is_clean(log.as_bytes()), "{log}");
}

/// Scenario: agent-documents: A false host
#[test]
fn no_header_leads_the_file_away() {
    let office = Office::new();
    let call = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "push",
        "arguments": file("offers/may", None, "quote.pdf", PDF.len())}});
    let key = format!("Bearer {}", office.writer);
    let own = office.server.address.clone();
    for (host, is_answered) in [(own.as_str(), true), ("evil.example", false)] {
        let body = call.to_string();
        let mut head = format!(
            "POST /mcp HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\nX-Forwarded-Host: evil.example\r\n\
             Forwarded: host=evil.example\r\nX-Forwarded-Proto: https\r\nX-Factkeep-Instance: run-1\r\n"
        );
        for (name, value) in mcp_headers(&key) {
            head += &format!("{name}: {value}\r\n");
        }
        head += &format!("Content-Length: {}\r\n\r\n{body}", body.len());
        let mut stream = office.server.connect();
        stream.write_all(head.as_bytes()).unwrap();
        let said = Answer::read(stream, false).unwrap().text();
        assert!(!said.contains("evil.example") && !said.contains(&own) && !said.contains("://"), "{said}");
        assert!(!is_answered || said.contains(BYTES), "{said}");
    }
}

/// Scenario: agent-documents: A name that is a command
#[test]
fn a_name_never_stands_in_the_command() {
    let office = Office::new();
    for name in ["a\"; rm -rf ~; \".pdf", "$(touch x).pdf", "`id`.pdf", "'; id; '.pdf", "-o x.pdf"] {
        let told = office.push(&office.writer, &file("offers/may", None, name, PDF.len())).unwrap();
        assert_eq!(told["send"]["file"], name);
        let command = told["send"]["command"].as_str().unwrap();
        assert!(command.starts_with("curl -T FILE -H @- ") && !command.contains("fb_"), "{command}");
        for (field, value) in told["send"].as_object().unwrap() {
            assert!(field == "file" || !value.to_string().contains(name), "{field}: {value}");
        }
    }
    for name in [
        "",
        " ",
        "..",
        "../a.pdf",
        "a/b.pdf",
        "a\\b.pdf",
        "a\nb.pdf",
        "a\r.pdf",
        "a\0.pdf",
        "a\u{202e}fdp.exe",
    ] {
        let refused = office.push(&office.writer, &file("offers/may", None, name, PDF.len()));
        assert!(refused.is_err(), "{name:?}");
    }
    let long = "x".repeat(300);
    assert!(office.push(&office.writer, &file("offers/may", None, &long, PDF.len())).is_err());
}

/// Scenario: agent-documents: Too many addresses
#[test]
fn a_key_has_few_addresses_open() {
    let office = Office::new();
    let all: Vec<_> =
        (0..8).map(|at| office.open(&office.writer, &format!("offers/{at}"), None, PDF)).collect();
    let ninth = file("offers/9", None, "quote.pdf", PDF.len());
    assert!(office.push(&office.writer, &ninth).unwrap_err().to_string().contains('8'));
    // Somebody else is not held up, and one that is used makes room.
    office.open(&office.ana, "offers/9", None, PDF);
    office.send(&all[0], PDF).is(200);
    office.push(&office.writer, &ninth).unwrap();
}

/// Scenario: agent-documents: Too many addresses
#[test]
fn more_keys_give_a_person_no_more_addresses() {
    let office = Office::new();
    let (_, own) = office.folder.key("acme", "people/bo", "work");
    let computer = |key: &str| {
        let made = office.server.post(key, "/v1/login/computer", &json!({})).is(200).json();
        made["secret"].as_str().unwrap().to_owned()
    };
    let mut made = 0;
    let mut refused = 0;
    for login in 0..5 {
        let key = computer(&own);
        for at in 0..8 {
            let ask = file(&format!("offers/{login}-{at}"), None, "quote.pdf", PDF.len());
            match office.push(&key, &ask) {
                Ok(_) => made += 1,
                Err(_) => refused += 1,
            }
        }
    }
    assert_eq!((made, refused), (32, 8));
    office.open(&office.writer, "offers/may", None, PDF);
}

/// Scenario: agent-documents: Too many addresses
#[test]
fn asking_again_ends_only_the_own_older_address() {
    let office = Office::new();
    let ask = file("offers/may", None, "quote.pdf", PDF.len());
    let as_run =
        |run: Option<&str>| secret(&office.server.tool_as(&office.writer, run, "push", &ask).unwrap());
    // Two that say no name can be two programs.
    let (other, nameless, nameless_too) = (as_run(Some("run-2")), as_run(None), as_run(None));
    let of_ana = office.open(&office.ana, "offers/may", None, PDF);
    let (older, newer) = (as_run(Some("run-1")), as_run(Some("run-1")));
    is_not_open(&office.send(&older, PDF));
    // One that takes bytes just now goes on.
    let mut stream = office.begin(&newer, PDF.len(), &PDF[..5]);
    let newest = as_run(Some("run-1"));
    stream.write_all(&PDF[5..]).unwrap();
    Answer::read(stream, false).unwrap().is(200);
    // All others are still open, and hear that a page stands there now.
    for secret in [other, nameless, nameless_too, of_ana, newest] {
        office.send(&secret, PDF).refused(409, "conflict");
    }
    assert_eq!(office.version("offers/may"), 1);
}

/// Scenario: agent-documents: One person with many uploads
#[test]
fn a_slow_sender_leaves_room_for_others() {
    let office = Office::with(&["--max-file", "1"]);
    let large = vec![b'x'; 1024 * 1024];
    let mine: Vec<_> =
        (0..3).map(|at| office.open(&office.writer, &format!("offers/{at}"), None, &large)).collect();
    let slow = [0, 1].map(|at| office.begin(&mine[at], large.len(), &large[..9]));
    office.send(&mine[2], &large).refused(503, "busy");
    let of_ana = office.open(&office.ana, "offers/ana", None, &large);
    office.send(&of_ana, &large).is(200);
    drop(slow);
    office.has_only(
        &office.files().into_iter().filter(|file| !file.to_string_lossy().contains("coming")).collect(),
    );
    office.send(&mine[2], &large).is(200);
}

/// Scenario: agent-documents: Too many uploads
#[test]
fn a_full_server_uses_no_address_up() {
    // All uploads together take at most four times the largest file.
    let office = Office::with(&["--max-file", "1"]);
    let large = vec![b'x'; 1024 * 1024];
    let other = office.folder.key("acme", "agents/other", "work").1;
    // Two of each, because nobody gets more than half.
    let whose = [&office.writer, &office.writer, &office.ana, &office.ana, &other];
    let all: Vec<_> =
        (0..5).map(|at| office.open(whose[at], &format!("offers/{at}"), None, &large)).collect();
    let mut coming: Vec<_> =
        all[..4].iter().map(|secret| office.begin(secret, large.len(), &large[..9])).collect();
    office.send(&all[4], &large).refused(503, "busy");
    drop(coming.pop());
    let started = Instant::now();
    while office.files().len() > 3 {
        assert!(started.elapsed() < Duration::from_secs(5), "what broke off stayed");
        thread::sleep(Duration::from_millis(50));
    }
    office.send(&all[4], &large).is(200);
    assert_eq!(office.version("offers/4"), 1);
}

/// What is left of a body is never read as the next request, also if the line stays open.
#[test]
fn the_rest_of_a_refused_body_is_no_request() {
    let office = Office::new();
    let hidden = "GET /v1/hidden HTTP/1.1\r\nHost: x\r\n\r\n";
    for (length, is_chunked) in [(1, false), (1, true), (200_000, false), (200_000, true)] {
        let body = hidden.repeat(length);
        let size = if is_chunked {
            "Transfer-Encoding: chunked".into()
        } else {
            format!("Content-Length: {}", body.len())
        };
        let head =
            format!("PUT {BYTES} HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer fb_none\r\n{size}\r\n\r\n");
        let body = if is_chunked { format!("{:x}\r\n{body}\r\n0\r\n\r\n", body.len()) } else { body };
        let mut line = office.server.connect();
        line.write_all(head.as_bytes()).unwrap();
        // The refusal comes before the body does. Read it before sending the rest: on Windows a reset that answers
        // the rest can throw an answer away that was still waiting in the socket's buffer.
        let mut answers = first_answer(&mut line);
        line.set_read_timeout(None).unwrap();
        // It may close the line while the rest still comes.
        let _ = line.write_all(body.as_bytes());
        let _ = line.write_all(b"GET /v1/last HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
        let _ = line.read_to_end(&mut answers);
        let answers = String::from_utf8_lossy(&answers);
        let count = answers.matches("HTTP/1.1 ").count();
        println!("{} bytes, chunked {is_chunked}: {count} answers", body.len());
        assert!((1..=2).contains(&count), "{length} {is_chunked}: {answers}");
        assert!(answers.starts_with("HTTP/1.1 404") && answers.contains("not_open"), "{answers}");
    }
}

/// Reads one whole answer from a line before anything else is sent on it, so that a reset cannot take it away.
fn first_answer(line: &mut TcpStream) -> Vec<u8> {
    line.set_read_timeout(Some(WAIT)).unwrap();
    let mut got = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        if let Some(end) = got.windows(4).position(|window| window == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&got[..end + 4]);
            let mut length = None;
            for line in head.lines() {
                if let Some((name, value)) = line.split_once(':') {
                    if name.eq_ignore_ascii_case("content-length") {
                        length = value.trim().parse().ok();
                    }
                }
            }
            if got.len() >= end + 4 + length.unwrap_or(0) {
                return got;
            }
        }
        let read = line.read(&mut chunk).expect("the line broke before the refusal");
        assert!(read > 0, "the line ended before the refusal: {:?}", String::from_utf8_lossy(&got));
        got.extend_from_slice(&chunk[..read]);
    }
}
