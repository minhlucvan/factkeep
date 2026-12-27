use std::collections::BTreeMap;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

use crate::client::{Counter, Folder, HELLO, Server, factkeep, run};

/// Scenario: server: A second server is started
#[test]
fn only_one_server_runs_on_a_folder() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "read").1;
    let first = folder.serve();
    let second = run(&["server", "run", folder.text(), "--listen", "127.0.0.1:0"]);
    let said = String::from_utf8(second.stderr).unwrap();
    assert!(
        second.status.code() == Some(2) && said.contains("runs on") && said.contains("already"),
        "{said}"
    );
    first.with(&key, "GET", "/v1/me", b"").is(200);
    // Dropping it kills it, so it has no moment to clean up.
    drop(first);
    folder.serve().with(&key, "GET", "/v1/me", b"").is(200);
}

/// Scenario: server: The address is open to others
#[test]
fn an_open_address_needs_a_proxy() {
    let folder = Folder::new();
    for address in ["0.0.0.0:0", "[::]:0", "192.0.2.1:0"] {
        let output = run(&["server", "run", folder.text(), "--listen", address]);
        let said = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.code() == Some(2) && said.contains("--behind-tls-proxy"), "{address}: {said}");
    }
}

/// Writes numbered facts until it is told to stop or the server is gone. Gives those that were answered.
fn write_on(
    address: String,
    key: String,
    name: String,
    stop: Arc<AtomicBool>,
    count: Counter,
) -> thread::JoinHandle<Vec<String>> {
    thread::spawn(move || {
        let mut done = Vec::new();
        for number in 0.. {
            if stop.load(Ordering::Relaxed) {
                break;
            }
            let fact = format!("load/{name}/{number}");
            let answer = std::panic::catch_unwind(|| post(&address, &key, &fact));
            match answer {
                Ok(Some(200)) => {
                    done.push(fact);
                    count.add();
                }
                _ => break,
            }
        }
        done
    })
}

/// A write that may end in any way.
fn post(address: &str, key: &str, fact: &str) -> Option<u16> {
    use std::io::Write;
    let body = crate::client::commit(fact, &json!(1), "proposed").to_string();
    let mut stream = std::net::TcpStream::connect(address).ok()?;
    stream.set_read_timeout(Some(crate::client::WAIT)).ok()?;
    let head = format!(
        "POST /v1/store/commit HTTP/1.1\r\nHost: x\r\nConnection: close\r\nAuthorization: Bearer {key}\r\n\
         Content-Length: {}\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(head.as_bytes()).ok()?;
    crate::client::Answer::read(stream, false).map(|answer| answer.status)
}

fn versions(server: &Server, key: &str, facts: &[String]) -> BTreeMap<String, usize> {
    let mut found = BTreeMap::new();
    for part in facts.chunks(500) {
        let answer = server.post(key, "/v1/store/history", &json!({"keys": part})).is(200).json();
        for (fact, versions) in part.iter().zip(answer["histories"].as_array().unwrap()) {
            found.insert(fact.clone(), versions.as_array().unwrap().len());
        }
    }
    found
}

/// Scenario: server: The server is killed
#[test]
fn a_kill_loses_no_answered_write() {
    let folder = Folder::new();
    let key = folder.key("acme", "agents/writer", "work").1;
    let mut answered = Vec::new();
    for round in 0..5 {
        let server = folder.serve();
        let (stop, count) = (Arc::new(AtomicBool::new(false)), Counter::default());
        let writers: Vec<_> = (0..4)
            .map(|writer| {
                write_on(
                    server.address.clone(),
                    key.clone(),
                    format!("r{round}-{writer}"),
                    Arc::clone(&stop),
                    count.clone(),
                )
            })
            .collect();
        // Half a file is on its way when the end comes.
        let mut half = server.connect();
        let head = format!(
            "PUT /v1/files/{} HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer {key}\r\nContent-Length: 10\r\n\r\nhell",
            HELLO.1
        );
        std::io::Write::write_all(&mut half, head.as_bytes()).unwrap();
        count.reach(10 + 7 * round);
        drop(server);
        let before = answered.len();
        for writer in writers {
            answered.extend(writer.join().unwrap());
        }
        assert!(answered.len() > before, "nothing was written in round {round}");
    }
    let server = folder.serve();
    let found = versions(&server, &key, &answered);
    let wrong: Vec<_> = found.iter().filter(|(_, count)| **count != 1).collect();
    assert!(wrong.is_empty() && found.len() == answered.len(), "{wrong:?}");
    server.with(&key, "GET", &format!("/v1/files/{}", HELLO.1), b"").refused(404, "not_found");
    let left = folder.path.join("workspaces/acme/files/coming");
    assert_eq!(left.read_dir().unwrap().count(), 0);
}

/// Scenario: server: A backup is made under load
#[test]
fn a_backup_is_whole() {
    let folder = Folder::new();
    let key = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let stop = Arc::new(AtomicBool::new(false));
    let writer =
        write_on(server.address.clone(), key.clone(), "a".into(), Arc::clone(&stop), Counter::default());
    // Each fact names a file that was sent just before it.
    let (address, own, ending) = (server.address.clone(), key.clone(), Arc::clone(&stop));
    let written = Counter::default();
    let writes = written.clone();
    let scripts = thread::spawn(move || {
        let mut sent = 0;
        while !ending.load(Ordering::Relaxed) {
            let bytes = format!("file number {sent}");
            let sha = sha256(bytes.as_bytes());
            let body = json!({"file": {"name": "f", "media": "text/plain",
                "bytes": {"outside": {"sha256": sha, "size": bytes.len()}}}});
            let value = json!({"_artifact": {"title": "F", "body": body}});
            let client = Client(&address, &own);
            assert_eq!(client.send("PUT", &format!("/v1/files/{sha}"), bytes.as_bytes()), 201);
            let fact = crate::client::commit(&format!("files/{sent}"), &value, "proposed").to_string();
            assert_eq!(client.send("POST", "/v1/store/commit", fact.as_bytes()), 200);
            sent += 1;
            writes.add();
        }
        sent
    });
    let copies: Vec<_> = (0..3)
        .map(|number| {
            // Something new between two backups, or they could rightly hold the same.
            written.reach(written.now() + 1);
            let to = folder.path.with_file_name(format!("copy-{number}"));
            let output = run(&["server", "backup", folder.text(), to.to_str().unwrap()]);
            assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
            to
        })
        .collect();
    stop.store(true, Ordering::Relaxed);
    assert!(!writer.join().unwrap().is_empty());
    let sent: usize = scripts.join().unwrap();
    assert!(!run(&["server", "backup", folder.text(), copies[0].to_str().unwrap()]).status.success());

    let mut last = 0;
    for copy in copies {
        let server = Server::start(&copy, &[]);
        let scan = json!({"scope": "files", "page": {"limit": 1000}});
        let keys = server.post(&key, "/v1/store/scan", &scan).is(200).json()["keys"].clone();
        let count = keys.as_array().unwrap().len();
        assert!(count > last && count <= sent, "{count} after {last} of {sent}");
        last = count;
        let records = server.post(&key, "/v1/store/get", &json!({"keys": keys})).is(200).json();
        for record in records["records"].as_array().unwrap() {
            let file = &record["fact"]["value"]["_artifact"]["body"]["file"]["bytes"]["outside"];
            let sha = file["sha256"].as_str().unwrap();
            let bytes = server.with(&key, "GET", &format!("/v1/files/{sha}"), b"").is(200).body;
            assert_eq!(sha256(&bytes), sha);
        }
    }
}

struct Client<'a>(&'a str, &'a str);

impl Client<'_> {
    fn send(&self, method: &str, path: &str, body: &[u8]) -> u16 {
        use std::io::Write;
        let mut stream = std::net::TcpStream::connect(self.0).unwrap();
        let head = format!(
            "{method} {path} HTTP/1.1\r\nHost: x\r\nConnection: close\r\nAuthorization: Bearer {}\r\n\
             Content-Length: {}\r\n\r\n",
            self.1,
            body.len()
        );
        stream.write_all(&[head.as_bytes(), body].concat()).unwrap();
        crate::client::Answer::read(stream, false).unwrap().status
    }
}

/// The program of the system, so that the server is not checked with its own code.
pub fn sha256(bytes: &[u8]) -> String {
    use std::io::Write;
    use std::process::Stdio;
    let mut command = Command::new(if cfg!(windows) { "sha256sum" } else { "shasum" });
    command
        .args(if cfg!(windows) { &["-b"][..] } else { &["-a", "256"] })
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    let mut child = command.spawn().unwrap();
    child.stdin.take().unwrap().write_all(bytes).unwrap();
    let output = child.wait_with_output().unwrap();
    String::from_utf8(output.stdout).unwrap()[..64].to_owned()
}

/// Scenario: server: Someone reads the log
#[test]
fn the_log_names_no_content() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let secret = "zebra";
    server.write(&key, "team/zebra", &json!("zebra"), "supported").is(200);
    server.write(&key, "team/zebra", &json!("zebra"), "supported").is(409);
    server.with(&key, "GET", "/v1/zebra?zebra=zebra", b"").is(404);
    server.with(&key, "GET", "/zebra", b"").is(404);
    server.with(&key, "GET", "/v1/files/zebra", b"").is(400);
    server.with(&key, "ZEBRA", "/v1/me", b"").is(405);
    server.ask("GET", "/v1/me", &[("Authorization", "Bearer zebra"), ("User-Agent", "zebra")], b"").is(401);
    server.post(&key, "/v1/store/get", &json!({"zebra": 1})).is(400);
    server.tool(&key, "find", &json!({"words": "zebra"})).unwrap();
    thread::sleep(Duration::from_millis(200));
    let log = server.log.lock().unwrap().clone();
    let log: Vec<_> = log.into_iter().filter(|line| !line.starts_with("factkeep: ")).collect();
    assert_eq!(log.len(), 9, "{log:#?}");
    assert!(log.iter().all(|line| !line.to_lowercase().contains(secret)), "{log:#?}");
    let line = &log[0];
    assert!(line.contains(" POST /v1/store/commit 200 ") && line.ends_with("ms acme people/ana"), "{line}");
}

/// The commands say in their own words what is wrong with a folder.
#[test]
fn a_wrong_folder_is_explained() {
    let empty = tempfile::tempdir().unwrap();
    for args in [&["server", "run"][..], &["server", "key", "list", "--dir"], &["server", "backup"]] {
        let mut command = factkeep(args);
        command.arg(empty.path());
        if args[1] == "backup" {
            command.arg(empty.path().join("copy"));
        }
        let said = String::from_utf8(command.output().unwrap().stderr).unwrap();
        assert!(said.contains("is not the folder of a server") && said.contains("server init"), "{said}");
    }
    let folder = Folder::new();
    let end = run(&["server", "key", "end", "12345678", "--dir", folder.text(), "--json"]);
    let said: Value = serde_json::from_slice(&end.stderr).unwrap();
    assert!(said["message"].as_str().unwrap().contains("server key list"), "{said}");
    assert!(!run(&["--store", "sqlite://a.db", "server", "init", "x"]).status.success());
}
