use std::collections::BTreeSet;
use std::io::Write;
use std::thread;
use std::time::Duration;

use serde_json::json;

use crate::client::{Answer, Folder, HELLO, Server, contains, everything};

fn address(sha: &str) -> String {
    format!("/v1/files/{sha}")
}

/// Scenario: server: A file is sent and read
#[test]
fn a_file_is_kept_once() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let (bytes, sha) = HELLO;
    let server = folder.serve();
    server.with(&agent, "HEAD", &address(sha), b"").is(404);
    server.with(&agent, "PUT", &address(sha), bytes).is(201);
    server.with(&agent, "PUT", &address(sha), bytes).is(200);
    let head = server.with(&agent, "HEAD", &address(sha), b"").is(200);
    assert_eq!(head.header("content-length"), Some("10"));
    let read = server.with(&agent, "GET", &address(sha), b"").is(200);
    assert_eq!(read.body, bytes);
    assert_eq!(read.header("content-type"), Some("application/octet-stream"));
    assert_eq!(read.header("content-disposition"), Some("attachment"));
    assert_eq!(read.header("x-content-type-options"), Some("nosniff"));
    let kept = everything(&folder.path).into_iter().filter(|(_, found)| found == bytes).count();
    assert_eq!(kept, 1);
}

/// Scenario: agent-documents: Larger than the server takes
#[test]
fn the_server_names_the_largest_file_that_it_takes() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "work").1;
    let server = Server::start(&folder.path, &["--max-file", "1"]);
    let most = server.with(&ana, "GET", "/v1/me", b"").is(200).json()["largest_file"].as_u64().unwrap();
    // One byte more is refused for its size, and exactly as many only for the hash that is not theirs.
    let bytes = vec![b'x'; usize::try_from(most).unwrap() + 1];
    let put = |bytes: &[u8]| server.with(&ana, "PUT", &address(HELLO.1), bytes);
    put(&bytes).refused(413, "too_large");
    put(&bytes[1..]).refused(400, "invalid");
}

/// Scenario: server: The bytes are wrong
#[test]
fn wrong_bytes_leave_nothing() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let (bytes, sha) = HELLO;
    let server = Server::start(&folder.path, &["--max-file", "1"]);
    server.with(&agent, "PUT", &address(sha), b"other bytes").refused(400, "invalid");
    server.with(&agent, "PUT", &address(sha), b"").refused(400, "invalid");
    let large = vec![b'x'; 1024 * 1024 + 1];
    server.with(&agent, "PUT", &address(sha), &large).refused(413, "too_large");

    // The same without saying the size, and one that stops in the middle.
    let start = |more: &str| {
        let mut stream = server.connect();
        let head = format!(
            "PUT {} HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer {agent}\r\n{more}\r\n",
            address(sha)
        );
        stream.write_all(head.as_bytes()).unwrap();
        stream
    };
    let mut chunked = start("Transfer-Encoding: chunked\r\n");
    // Two pieces fill the largest file that the server takes, and the third goes past it. Send nothing after that
    // before the refusal is read: on Windows a reset that answers more body can throw the refusal away.
    for _ in 0..2 {
        let _ = chunked.write_all(b"80000\r\n");
        let _ = chunked.write_all(&large[..0x80000]);
        let _ = chunked.write_all(b"\r\n");
    }
    let _ = chunked.write_all(b"1\r\nx\r\n");
    Answer::read(chunked, false).unwrap().refused(413, "too_large");
    let mut half = start("Content-Length: 10\r\n");
    half.write_all(&bytes[..5]).unwrap();
    drop(half);
    thread::sleep(Duration::from_millis(300));

    server.with(&agent, "GET", &address(sha), b"").refused(404, "not_found");
    let files = everything(&folder.path.join("workspaces/acme/files"));
    assert!(files.is_empty(), "{files:?}");
}

/// Scenario: server: The address is no hash
#[test]
fn an_address_is_a_hash_and_nothing_else() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let (bytes, sha) = HELLO;
    let server = folder.serve();
    server.with(&agent, "PUT", &address(sha), bytes).is(201);
    // The server makes its index beside the work. A list waits until those files are there too.
    server.with(&agent, "GET", "/v1/rows", b"").is(200);
    let names = || everything(&folder.path).into_iter().map(|(path, _)| path).collect::<BTreeSet<_>>();
    let before = names();
    let wrong = [
        sha.to_uppercase(),
        sha[..63].into(),
        format!("{sha}0"),
        "..".into(),
        "%2e%2e%2f%2e%2e%2ffacts.db".into(),
        "..%2F..%2F..%2F..%2Fkeys.db".into(),
        format!("{sha}%00"),
        format!("..%2F{}", &sha[..61]),
        "coming".into(),
        "%ff".into(),
    ];
    for wrong in wrong {
        for method in ["GET", "PUT"] {
            let answer = server.with(&agent, method, &address(&wrong), bytes);
            assert!(matches!(answer.status, 400 | 404), "{method} {wrong}: {}", answer.text());
            assert!(answer.status == 400 || wrong.contains(['.', '%']), "{method} {wrong}");
            assert!(!contains(&answer.body, "SQLite") && !contains(&answer.body, "hello"), "{wrong}");
        }
    }
    for raw in ["/v1/files/../../../keys.db", "/v1/files//etc/passwd", "/v1/files/f3/x"] {
        server.with(&agent, "GET", raw, b"").is(404);
    }
    assert_eq!(names(), before);
}

/// A commit that names bytes which are not here would be a promise that nobody can keep.
#[test]
fn a_fact_names_only_files_that_are_here() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let (bytes, sha) = HELLO;
    let server = folder.serve();
    let file =
        json!({"name": "a.txt", "media": "text/plain", "bytes": {"outside": {"sha256": sha, "size": 10}}});
    let value = json!({"_artifact": {"title": "A", "body": {"file": file}}});
    let refused = server.write(&agent, "reports/a", &value, "proposed");
    refused.refused(403, "forbidden");
    assert!(refused.text().contains("send the file first") && refused.text().contains("a.txt"));
    server.with(&agent, "PUT", &address(sha), bytes).is(201);
    server.write(&agent, "reports/a", &value, "proposed").is(200);
    let read = server.tool(&agent, "read", &json!({"key": "reports/a"})).unwrap();
    assert_eq!(read["files"], json!([{"file": "a.txt", "size": 10, "text": "hello file"}]), "{read}");
    // Someone's own data is not a promise.
    let own = json!({"_artifact": {"title": "B", "body": {"json": {"sha256": "0", "size": 1}}}});
    server.write(&agent, "reports/b", &own, "proposed").is(200);
    server.write(&agent, "reports/c", &json!({"sha256": "0"}), "proposed").is(200);
}

/// Scenario: server: Something else lies in the place of a file
#[cfg(unix)]
#[test]
fn a_link_is_no_file() {
    use std::os::unix::fs::symlink;
    let folder = Folder::new();
    let key = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let (bytes, sha) = HELLO;
    let path = format!("/v1/files/{sha}");
    server.with(&key, "PUT", &path, bytes).is(201);
    // A document that names another size than the file has is not shown as if it were right.
    let odd =
        json!({"_artifact": {"title": "Odd", "body": {"folder": {"a.txt": {"sha256": sha, "size": 99}}}}});
    server.write(&key, "sources/odd", &odd, "proposed").is(200);
    let read = server.tool(&key, "read", &json!({"key": "sources/odd"})).unwrap();
    assert!(read["files"][0]["problem"].as_str().unwrap().contains("99"), "{read}");
    let kept = folder.path.join("workspaces/acme/files").join(&sha[..2]);
    let secret = folder.path.join("secret.txt");
    std::fs::write(&secret, "not yours").unwrap();
    std::fs::remove_file(kept.join(sha)).unwrap();
    symlink(&secret, kept.join(sha)).unwrap();
    server.with(&key, "GET", &path, b"").refused(404, "not_found");
    let to = folder.path.parent().unwrap().join("copy");
    let backup = crate::client::run(&["server", "backup", folder.text(), to.to_str().unwrap()]);
    let said = String::from_utf8(backup.stderr).unwrap();
    assert!(backup.status.code() == Some(2) && said.contains("link") && !to.exists(), "{said}");
    // Whoever sends the bytes again puts the file back, and leaves what the link names alone.
    server.with(&key, "PUT", &path, bytes).is(201);
    assert_eq!(server.with(&key, "GET", &path, b"").is(200).body, bytes);
    assert_eq!(std::fs::read(&secret).unwrap(), b"not yours");
    // The folder around it can be a link too.
    std::fs::rename(&kept, folder.path.join("moved")).unwrap();
    symlink(folder.path.join("moved"), &kept).unwrap();
    server.with(&key, "GET", &path, b"").refused(404, "not_found");
}

/// Scenario: one-interface: Someone may not do it
#[test]
fn a_reader_hears_no_before_anything_is_read() {
    let folder = Folder::new();
    let reader = folder.key("acme", "people/guest", "read").1;
    let worker = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    server.with(&reader, "PUT", "/v1/files/no-hash", b"hello").refused(403, "forbidden");
    // Whoever may write hears about the address instead.
    server.with(&worker, "PUT", "/v1/files/no-hash", b"hello").refused(400, "invalid");
    // The rest of the body never comes, so whoever waits for it gives no answer in time.
    let mut stream = server.connect();
    let head = format!(
        "PUT {} HTTP/1.1\r\nHost: {}\r\nAuthorization: Bearer {reader}\r\nContent-Length: 1000000\r\n\r\nhel",
        address(HELLO.1),
        server.address
    );
    stream.write_all(head.as_bytes()).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let answer = Answer::read(stream, false).expect("no answer within five seconds");
    answer.refused(403, "forbidden");
    assert!(answer.json()["message"].as_str().unwrap().contains("work"), "{}", answer.text());
}
