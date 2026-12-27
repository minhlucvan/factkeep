use serde_json::{Value, json};

use crate::client::{Folder, commit, contains, everything, run, said};

/// Scenario: server: A key is not good
#[test]
fn every_bad_key_gets_the_same_refusal() {
    let folder = Folder::new();
    let (id, ended) = folder.key("acme", "people/ana", "manage");
    said(&["server", "key", "end", &id, "--dir", folder.text()]);
    let server = folder.serve();
    let unknown = format!("fk_{}", "0".repeat(64));
    let mut answers = Vec::new();
    for path in ["/v1/me", "/v1/nothing/here", "/mcp"] {
        answers.push(server.ask("GET", path, &[], b"").is(401));
        for key in [&ended, &unknown, "", "x y"] {
            answers.push(server.with(key, "GET", path, b"").is(401));
        }
        for header in [format!("Basic {ended}"), ended.clone()] {
            answers.push(server.ask("GET", path, &[("Authorization", &header)], b"").is(401));
        }
    }
    for answer in &answers {
        assert_eq!(answer.text(), answers[0].text());
        assert_eq!(answer.header("www-authenticate"), Some("Bearer"));
    }
}

/// No test can wait a day, so this sets the end in the file.
#[test]
fn a_key_ends_by_itself() {
    let folder = Folder::new();
    let args = ["--workspace", "acme", "--name", "people/ana", "--role", "read", "--days", "1"];
    let secret = said(&[&["server", "key", "add", "--dir", folder.text()], &args[..]].concat());
    let secret = secret.lines().next().unwrap();
    let server = folder.serve();
    let me = server.with(secret, "GET", "/v1/me", b"").is(200).json();
    assert!(me["ends_at"].is_string(), "{me}");
    let sqlite = |sql: &str| {
        let done = std::process::Command::new("sqlite3").arg(folder.path.join("keys.db")).arg(sql).status();
        done.is_ok_and(|status| status.success())
    };
    if !sqlite("UPDATE keys SET ends_at = 1000") {
        eprintln!("skipped: there is no sqlite3 here");
        return;
    }
    server.with(secret, "GET", "/v1/me", b"").refused(401, "no_key");
    assert!(said(&["server", "key", "list", "--dir", folder.text()]).contains("ended 1970"));
}

/// Scenario: server: Someone reads the folder
#[test]
fn a_key_is_nowhere_but_with_its_owner() {
    let folder = Folder::new();
    let (id, secret) = folder.key("acme", "people/ana", "approve");
    let server = folder.serve();
    server.with(&secret, "GET", "/v1/me", b"").is(200);
    server.write(&secret, "team/spend", &json!(1), "supported").is(200);
    let cookie = server.ask("POST", "/sign-in", &origin(&server.address), format!("key={secret}").as_bytes());
    let cookie = cookie.is(303).header("set-cookie").unwrap().split([';', '=']).nth(1).unwrap().to_owned();
    // Without its start, it would still be a key.
    let bare = &secret[3..];
    for (path, bytes) in everything(&folder.path) {
        assert!(!contains(&bytes, bare) && !contains(&bytes, &cookie), "{}", path.display());
    }
    let log = server.log.lock().unwrap().join("\n");
    assert!(!log.contains(bare) && !log.contains(&cookie) && log.contains("acme people/ana"), "{log}");

    let list = said(&["server", "key", "list", "--dir", folder.text()]);
    assert!(list.contains(&id) && list.contains("people/ana") && list.contains("approve"), "{list}");
    let json = said(&["server", "key", "list", "--dir", folder.text(), "--json"]);
    assert!(!list.contains(bare) && !json.contains(bare) && !json.contains("hash"), "{json}");
    #[cfg(unix)]
    {
        let mode = std::os::unix::fs::PermissionsExt::mode(&folder.path.metadata().unwrap().permissions());
        assert_eq!(mode & 0o077, 0, "others can look into the folder");
    }
}

pub fn origin(address: &str) -> [(&'static str, &'static str); 1] {
    [("Origin", Box::leak(format!("http://{address}").into_boxed_str()))]
}

/// Scenario: server: An agent tries to accept
#[test]
fn an_agent_only_proposes() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    for status in ["supported", "stale", "disputed", "superseded", "wrong"] {
        server.write(&agent, "team/spend", &json!(1), status).refused(403, "forbidden");
    }
    server.write(&agent, "team/spend", &json!(1), "proposed").is(200);
    // One accepted fact among proposals is refused with them.
    let mut two = commit("team/one", &json!(1), "proposed");
    two["writes"]
        .as_array_mut()
        .unwrap()
        .push(commit("team/two", &json!(2), "supported")["writes"][0].clone());
    two["expected"].as_array_mut().unwrap().push(json!({"key": "team/two", "version": null}));
    server.post(&agent, "/v1/store/commit", &two).refused(403, "forbidden");

    // A person accepts it, and the agent changes the value without a word about the status.
    let change = |value: i64, status: &str| {
        let mut change = commit("team/spend", &json!(value), status);
        change["expected"][0]["version"] = json!(1);
        change
    };
    server.post(&person, "/v1/store/commit", &change(1, "supported")).is(200);
    let write = json!({"changes": [{"key": "team/spend", "saw": 2, "value": 5}]});
    server.tool(&agent, "write", &write).unwrap();
    let changes =
        json!({"changes": [{"key": "team/pace", "value": 5, "kind": "observed", "status": "supported"}]});
    for dry_run in [false, true] {
        let mut changes = changes.clone();
        changes["dry_run"] = json!(dry_run);
        assert_eq!(server.tool(&agent, "write", &changes).unwrap_err()["code"], "forbidden");
    }
    let keys = json!({"keys": ["team/spend", "team/pace", "team/one", "team/two"]});
    let found = server.post(&person, "/v1/store/get", &keys).json();
    assert_eq!(found["records"][0]["fact"]["status"], "proposed", "{found}");
    assert_eq!(found["records"][0]["fact"]["value"], 5, "{found}");
    assert_eq!(found["records"].as_array().unwrap()[1..], [Value::Null, Value::Null, Value::Null]);
    server.tool(&person, "write", &changes).unwrap();
}

/// Until the server looks at the rights at both addresses, no key moves a page.
#[test]
fn no_key_moves_a_page() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    server.write(&person, "rules/house", &json!(1), "supported").is(200);
    let mut to = commit("desk/house", &json!(1), "proposed");
    to["writes"][0]["from"] = json!("rules/house");
    to["expected"].as_array_mut().unwrap().push(json!({"key": "rules/house", "version": 1}));
    for key in [&agent, &person] {
        server.post(key, "/v1/store/commit", &to).is(403).refused(403, "forbidden");
    }
    let found = server.post(&person, "/v1/store/get", &json!({"keys": ["rules/house", "desk/house"]})).json();
    assert_eq!(found["records"][0]["key"], "rules/house", "{found}");
    assert_eq!(found["records"][1], Value::Null, "{found}");
    // Nor does one bring a recipe, which could hold a login, or take an address that another page left.
    let recipe = json!({"how": "query", "words": "password=invented", "ran": {"commit": 1}});
    let more = [("from", json!("desk/own")), ("anew", json!(true)), ("made", recipe)];
    server.write(&agent, "desk/own", &json!(1), "proposed").is(200);
    for (field, value) in &more {
        let mut to = commit("desk/new", &json!(1), "proposed");
        to["writes"][0][field] = value.clone();
        if *field == "from" {
            to["expected"].as_array_mut().unwrap().push(json!({"key": "desk/own", "version": 1}));
        }
        for key in [&agent, &person] {
            let answer = server.post(key, "/v1/store/commit", &to);
            assert!((400..500).contains(&answer.status), "{field}: {}", answer.text());
            assert!(
                answer.text().contains("yet"),
                "{field} was refused for another reason: {}",
                answer.text()
            );
            // The tool has no such field, in the change or beside its value.
            let mut flat = json!({"key": "desk/new", "value": 1, "kind": "observed"});
            flat[field] = value.clone();
            let mut deep = json!({"key": "desk/new", "value": 1, "kind": "observed", "set": {}});
            deep["set"][field] = value.clone();
            for change in [flat, deep] {
                let refused = server.tool(key, "write", &json!({"changes": [change]})).unwrap_err();
                assert!(!refused.to_string().contains("password"), "{field}: {refused}");
            }
        }
        let keys = json!({"keys": ["desk/own", "desk/new"]});
        let found = server.post(&person, "/v1/store/get", &keys).json();
        assert_eq!(found["records"][0]["key"], "desk/own", "{field}: {found}");
        assert_eq!(found["records"][1], Value::Null, "{field}: {found}");
    }
}

/// Scenario: server: Someone writes under another name
#[test]
fn the_key_says_who_wrote() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let person = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let mut forged = commit("team/a", &json!(1), "proposed");
    forged["by"] =
        json!({"agent": "agents/other", "person": "people/boss", "model": "m-1", "session": "s-1"});
    server.post(&agent, "/v1/store/commit", &forged).is(200);
    forged["writes"][0]["key"] = json!("team/b");
    forged["expected"][0]["key"] = json!("team/b");
    forged["by"] = json!({"agent": "agents/other"});
    let headers = [("Authorization", format!("Bearer {person}"))];
    let headers = [
        (headers[0].0, headers[0].1.as_str()),
        ("X-Factkeep-Instance", "run-7"),
        ("X-Factkeep-Model", "m-2"),
        ("X-Factkeep-Name", "people/boss"),
    ];
    server.ask("POST", "/v1/store/commit", &headers, forged.to_string().as_bytes()).is(200);
    let fact = json!({"changes": [{"key": "team/c", "value": 1, "kind": "observed"}]});
    server.tool(&agent, "write", &fact).unwrap();

    let found = server.post(&agent, "/v1/store/get", &json!({"keys": ["team/a", "team/b", "team/c"]})).json();
    let by = |index: usize| found["records"][index]["by"].clone();
    assert_eq!(by(0), json!({"agent": "agents/writer", "model": "m-1", "session": "s-1"}));
    assert_eq!(by(1), json!({"person": "people/ana", "model": "m-2", "session": "run-7"}));
    assert_eq!(by(2)["agent"], "agents/writer");
    let bad = [("Authorization", headers[0].1), ("X-Factkeep-Instance", "a\tb")];
    server.ask("GET", "/v1/me", &bad, b"").refused(400, "invalid");
}

/// Scenario: server: Someone goes around the tasks
#[test]
fn tasks_and_locks_are_not_written_as_facts() {
    let folder = Folder::new();
    let agent = folder.key("acme", "agents/writer", "work").1;
    let owner = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    for key in ["sys", "sys/tasks/one", "sys/locks/team/spend", "sys/reviews/one"] {
        for who in [&agent, &owner] {
            server.write(who, key, &json!(1), "proposed").refused(403, "forbidden");
            let write = json!({"changes": [{"key": key, "value": 1, "kind": "observed"}]});
            let refused = server.tool(who, "write", &write).unwrap_err();
            assert!(matches!(refused["code"].as_str(), Some("forbidden" | "invalid")), "{refused}");
            let written = server.post(who, "/v1/store/get", &json!({"keys": [key]})).json();
            assert_eq!(written["records"], json!([null]));
        }
    }
}

#[test]
fn a_reader_writes_nothing() {
    let folder = Folder::new();
    let reader = folder.key("acme", "people/guest", "read").1;
    let server = folder.serve();
    server.write(&reader, "team/spend", &json!(1), "proposed").refused(403, "forbidden");
    let nothing = json!({"writes": [], "expected": []});
    server.post(&reader, "/v1/store/commit", &nothing).refused(403, "forbidden");
    let (bytes, sha) = crate::client::HELLO;
    server.with(&reader, "PUT", &format!("/v1/files/{sha}"), bytes).refused(403, "forbidden");
    server.with(&reader, "GET", &format!("/v1/files/{sha}"), b"").refused(404, "not_found");
    assert_eq!(
        server.post(&reader, "/v1/store/scan", &json!({"page": {"limit": 9}})).json()["keys"],
        json!([])
    );
}

/// Scenario: server: A key for an agent is made too strong
#[test]
fn an_agent_gets_no_strong_key() {
    let folder = Folder::new();
    let add = |workspace: &str, name: &str, role: &str, more: &[&str]| {
        let args = ["--workspace", workspace, "--name", name, "--role", role, "--dir", folder.text()];
        let output = run(&[&["server", "key", "add"], &args[..], more].concat());
        assert_eq!(output.status.code(), Some(2), "{name} {role}");
        String::from_utf8(output.stderr).unwrap()
    };
    for role in ["approve", "manage"] {
        assert!(add("acme", "agents/x", role, &[]).contains("never accepts its own work"));
    }
    assert!(add("acme", "robots/x", "work", &[]).contains("agents/researcher or people/ana"));
    assert!(add("acme", "agents", "work", &[]).contains("agents/researcher or people/ana"));
    assert!(add("other", "agents/x", "work", &[]).contains("there are: acme, beta"));
    assert!(add("../acme", "agents/x", "work", &[]).contains("no workspace"));
    assert!(add("acme", "agents/x", "work", &["--days", "0"]).contains("1 to 3650"));
    assert!(said(&["server", "key", "list", "--dir", folder.text()]).contains("There are no keys"));
    for name in ["", "../x", "a/b", "A", "-a", ".", "a b", &"a".repeat(61)] {
        let output = run(&["server", "workspace", "add", "--dir", folder.text(), "--", name]);
        assert_eq!(output.status.code(), Some(2), "{name}");
    }
    assert!(!run(&["server", "workspace", "add", "acme", "--dir", folder.text()]).status.success());
    assert!(!run(&["server", "init", folder.text()]).status.success(), "the folder is not empty");
}

#[test]
fn a_lost_key_is_ended_by_its_name() {
    let folder = Folder::new();
    let lost = [1, 2].map(|_| folder.key("acme", "agents/writer", "work").1);
    let other = folder.key("acme", "agents/checker", "work").1;
    let there = folder.key("beta", "agents/writer", "work").1;
    let server = folder.serve();
    let end =
        ["server", "key", "end", "--workspace", "acme", "--name", "agents/writer", "--dir", folder.text()];
    assert_eq!(said(&end).lines().count(), 2);
    for key in &lost {
        server.with(key, "GET", "/v1/me", b"").refused(401, "no_key");
    }
    for key in [&other, &there] {
        server.with(key, "GET", "/v1/me", b"").is(200);
    }
    assert!(!run(&end).status.success(), "there is nothing left to end");
    assert!(!run(&["server", "key", "end", "--dir", folder.text()]).status.success());
}

#[test]
fn a_script_can_take_the_key() {
    let folder = Folder::new();
    let add = ["server", "key", "add", "--workspace", "acme", "--name", "agents/x", "--role", "work"];
    let output = run(&[&add[..], &["--dir", folder.text()]].concat());
    let text = String::from_utf8(output.stdout).unwrap();
    let key = text.strip_suffix('\n').unwrap();
    assert!(key.starts_with("fk_") && !key.contains(char::is_whitespace), "more than the key");
    assert!(String::from_utf8(output.stderr).unwrap().contains("nobody can see it again"));
}

#[cfg(unix)]
#[test]
fn a_folder_that_was_there_becomes_private() {
    use std::os::unix::fs::PermissionsExt;
    let temp = tempfile::tempdir().unwrap();
    std::fs::set_permissions(temp.path(), PermissionsExt::from_mode(0o755)).unwrap();
    said(&["server", "init", temp.path().to_str().unwrap()]);
    assert_eq!(std::fs::metadata(temp.path()).unwrap().permissions().mode() & 0o777, 0o700);
}

#[test]
fn whoever_follows_hears_of_a_restore() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    server.write(&key, "team/spend", &json!(1), "supported").is(200);
    for after in [0, 1] {
        server.post(&key, "/v1/store/changed", &json!({"after": after, "limit": 9})).is(200);
        server.post(&key, "/v1/team/changed", &json!({"since": after})).is(200);
    }
    server.post(&key, "/v1/store/changed", &json!({"after": 2, "limit": 9})).refused(404, "unknown_commit");
    server.post(&key, "/v1/team/changed", &json!({"since": 2, "wait": 30})).refused(404, "unknown_commit");
}
