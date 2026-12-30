//! How the desktop app signs its window in: with a code from the program, and never with a key.

use serde_json::json;

use crate::client::{Answer, Server, contains, everything, run, said};
use crate::keys::origin;
use crate::people::get;
use crate::spaces::Space;

fn code(space: &Space) -> String {
    let folder = space.temp.path().join("team");
    said(&["server", "window", folder.to_str().unwrap()]).trim().to_owned()
}

fn enter(server: &Server, code: &str) -> Answer {
    server.ask("POST", "/sign-in", &origin(&server.address), format!("window={code}").as_bytes())
}

/// Scenario: desktop-app: A later start
/// Scenario: desktop-app: The link that signs in is used twice
#[test]
fn a_window_signs_in_once_with_a_code() {
    let space = Space::start();
    let code = code(&space);
    let server = &space.server;
    for wrong in ["", "fk_0", &space.key] {
        assert!(enter(server, wrong).is(200).header("set-cookie").is_none(), "{wrong} is no code");
    }
    // Another site cannot send it, and that does not use it up.
    let form = format!("window={code}");
    let elsewhere = [("Origin", "https://evil.example")];
    assert!(server.ask("POST", "/sign-in", &elsewhere, form.as_bytes()).header("set-cookie").is_none());
    let answer = enter(server, &code).is(303);
    assert_eq!(answer.header("location"), Some("/today"));
    let cookie = answer.header("set-cookie").unwrap().split(';').next().unwrap().to_owned();
    assert_eq!(get(server, &cookie, "/v1/me").is(200).json()["name"], "people/ana");
    assert!(enter(server, &code).is(200).header("set-cookie").is_none(), "it works once");
    // Neither the code nor the key lies in a file or in the log.
    for (path, bytes) in everything(space.temp.path()) {
        assert!(!contains(&bytes, &code) && !contains(&bytes, &space.key[3..]), "{}", path.display());
    }
    assert!(!server.log.lock().unwrap().join("\n").contains(&code));
}

/// The window has all spaces of its person, and none that somebody else made under the same name.
#[test]
fn a_window_opens_the_spaces_of_its_person_only() {
    let space = Space::start();
    let server = &space.server;
    let made = |key: &str, name: &str| {
        let made = server.post(key, "/v1/spaces", &json!({"name": name})).is(200).json();
        (made["address"].as_str().unwrap().to_owned(), made["secret"].as_str().unwrap().to_owned())
    };
    let (second, _) = made(&space.key, "Garden");
    let folder = space.temp.path().join("team");
    let folder = folder.to_str().unwrap();
    let first = &space.place[3..];
    let ben = said(&[
        "server",
        "key",
        "add",
        "--workspace",
        first,
        "--name",
        "people/ben",
        "--role",
        "manage",
        "--dir",
        folder,
    ]);
    let (of_ben, _) = made(ben.trim(), "Of Ben");
    said(&[
        "server",
        "key",
        "add",
        "--workspace",
        &of_ben,
        "--name",
        "people/ana",
        "--role",
        "read",
        "--dir",
        folder,
    ]);
    let answer = enter(server, &code(&space)).is(303);
    assert_eq!(answer.header("location"), Some(&*format!("{}/today", space.place)));
    let cookie = answer.header("set-cookie").unwrap().split(';').next().unwrap().to_owned();
    let spaces = get(server, &cookie, "/v1/spaces").is(200).json();
    let mut addresses: Vec<_> = spaces["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["address"].as_str().unwrap().to_owned())
        .collect();
    addresses.sort();
    let mut own = vec![first.to_owned(), second];
    own.sort();
    assert_eq!(addresses, own);
}

/// Scenario: desktop-app: The first start
#[test]
fn there_is_no_code_before_the_first_space() {
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("team");
    let folder = folder.to_str().unwrap();
    said(&["server", "init", folder]);
    let refused = run(&["server", "window", folder]);
    assert!(!refused.status.success());
    let why = String::from_utf8_lossy(&refused.stderr).into_owned();
    assert!(why.contains("factkeep server new"), "{why}");
}

/// Scenario: desktop-app: A server already runs on the folder
#[test]
fn the_lock_says_which_program_listens_where() {
    let space = Space::start();
    let lock = std::fs::read_to_string(space.temp.path().join("team/server.lock")).unwrap();
    let (program, address) = lock.trim().split_once(' ').unwrap();
    assert!(program.parse::<u32>().is_ok(), "{lock}");
    assert_eq!(address, space.server.address);
}
