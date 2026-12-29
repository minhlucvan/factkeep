//! A folder that the program of 0.1.0 made opens as before, and people go on in it.
//!
//! `made_by_0_1/` is a backup that 0.1.0 wrote of a space with invented pages. Never make it anew with a newer program,
//! or it proves nothing.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Folder, Server};
use crate::reads::look;

/// The folder of the server with a copy of the old one in place of its own, a key made today, and the server.
fn old() -> (Folder, String, Server) {
    let folder = Folder::new();
    fs::remove_dir_all(&folder.path).unwrap();
    copy(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/server/made_by_0_1"), &folder.path);
    let ana = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    (folder, ana, server)
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for one in fs::read_dir(from).unwrap().map(Result::unwrap) {
        let there = to.join(one.file_name());
        if one.path().is_dir() {
            copy(&one.path(), &there)
        } else {
            fs::copy(one.path(), there).map(drop).unwrap()
        }
    }
}

fn page(server: &Server, ana: &str, key: &str) -> Value {
    server.get_once(ana, &format!("/api/page?key={key}")).is(200).json()
}

fn threads(server: &Server, ana: &str, key: &str) -> Value {
    look(server, ana, &format!("page/threads?page={key}")).is(200).json()
}

/// Scenario: web-pages: A space from before
#[test]
fn a_space_that_0_1_made_opens_as_before() {
    let (_folder, ana, server) = old();
    let versions = |key: &str| {
        let told = server.post(&ana, "/v1/store/history", &json!({"keys": [key]})).is(200).json();
        told["histories"][0].clone()
    };
    let before = ["teas", "teas/zhu", "teas/assam", "notes/plan", "notes/old"].map(&versions);

    // The text, the properties, and the yes to the version before.
    let zhu = page(&server, &ana, "teas/zhu");
    assert_eq!(
        (&zhu["title"], &zhu["version"], &zhu["approved"]["version"]),
        (&json!("Zhu"), &json!(2), &json!(1)),
        "{zhu}"
    );
    let words = zhu.to_string();
    assert!(
        words.contains("Pour at 75 degrees.") && words.contains("3.4") && words.contains("green"),
        "{zhu}"
    );
    let first = server.get_once(&ana, "/api/page?key=teas/zhu&version=1").is(200).json();
    assert!(first.to_string().contains("Pour at 70 degrees."), "{first}");

    // A comment of then is a thread now, with its words, who wrote them, and the place that they are about.
    let told = threads(&server, &ana, "teas%2Fassam");
    let one = &told["threads"][0];
    assert_eq!(
        (&told["open"], &one["said"][0]["text"]),
        (&json!(1), &json!("Is 70 right for a black tea?")),
        "{told}"
    );
    assert!(one.to_string().contains("people/ben") && one.to_string().contains("70 degrees"), "{told}");
    // So is the reason of a no.
    let plan = page(&server, &ana, "notes/plan");
    assert_eq!(plan["standing"], "refused", "{plan}");
    let shown = server.get_once(&ana, "/api/artifact?key=notes/plan&version=1").is(200).text();
    let said = threads(&server, &ana, "notes%2Fplan").to_string() + &shown;
    assert!(said.contains("Say when it begins."), "{said}");
    // What was in the trash is there, and what was to do is to do.
    assert_eq!(page(&server, &ana, "notes/old")["trashed"], true);
    assert!(look(&server, &ana, "tasks").is(200).text().contains("Count the jars"));

    // To look at them changed nothing.
    let after = ["teas", "teas/zhu", "teas/assam", "notes/plan", "notes/old"].map(&versions);
    assert_eq!(before, after);
}

/// Scenario: web-pages: A space from before
#[test]
fn people_go_on_in_a_space_that_0_1_made() {
    let (_folder, ana, server) = old();
    let told = threads(&server, &ana, "teas%2Fassam");
    let thread = &told["threads"][0]["thread"];
    act(&server, &ana, "thread.reply", &json!({"thread": thread, "text": "Take 95."})).is(200);
    act(&server, &ana, "thread.resolve", &json!({"thread": thread})).is(200);
    let told = threads(&server, &ana, "teas%2Fassam");
    assert_eq!((&told["open"], &told["resolved"]), (&json!(0), &json!(1)), "{told}");
    act(&server, &ana, "page.decide", &json!({"key": "teas/zhu", "saw": 2, "act": "approve"})).is(200);
    assert_eq!(page(&server, &ana, "teas/zhu")["approved"]["version"], 2);
    act(&server, &ana, "page.restore", &json!({"key": "notes/old", "saw": 2})).is(200);
    assert_ne!(page(&server, &ana, "notes/old")["trashed"], true);
}
