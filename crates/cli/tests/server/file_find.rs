//! The words of files in a search, and who finds them.

use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::client::said;
use crate::looked_files::{DECK, Office, PLAN, SALES};

fn find(office: &Office, key: &str, words: &str) -> Value {
    let words: String = words.bytes().map(|byte| format!("%{byte:02x}")).collect();
    office.server.with(key, "GET", &format!("/v1/find?words={words}"), b"").is(200).json()
}

/// Asks until every file was read. A page never waits for that, and the answer says so.
fn find_all(office: &Office, key: &str, words: &str) -> Value {
    let started = Instant::now();
    loop {
        let told = find(office, key, words);
        if told.get("files_wait").is_none() {
            return told;
        }
        assert!(started.elapsed() < Duration::from_secs(60), "a file was never read: {told}");
        thread::sleep(Duration::from_millis(50));
    }
}

fn keys(told: &Value) -> Vec<&str> {
    told["found"].as_array().unwrap().iter().map(|one| one["key"].as_str().unwrap()).collect()
}

/// Scenario: file-views: Words in a file
#[test]
fn a_page_is_found_by_the_words_of_its_file() {
    let office = Office::new();
    office.file(&office.writer, "sales/may", None, "may.xlsx", SALES);
    let folder = json!({"week.docx": office.keep(&office.writer, PLAN), "milk.pptx": office.keep(&office.writer, DECK),
        "app.js": office.keep(&office.writer, b"const waterfall = 1")});
    office.put(&office.writer, "plans", None, "Plans", &json!({"folder": folder}));

    let told = find_all(&office, &office.ana, "sold day");
    assert_eq!((keys(&told), &told["total"]), (vec!["sales/may"], &json!(1)), "{told}");
    let hit = &told["found"][0];
    assert_eq!(
        (&hit["line"], &hit["place"]),
        (&json!("Tea | Sold | Day"), &json!({"at": "May!A1"})),
        "{told}"
    );
    // The place opens the file there.
    let look = office.look("key=sales/may&at=May!A7");
    let first = &look["file"]["cells"][0];
    assert_eq!((&first["at"], &first["shows"]), (&json!("A7"), &json!("Tea 7")), "{look}");

    let told = find_all(&office, &office.ana, "boxes milk order");
    assert_eq!(told["found"][0]["place"], json!({"path": "week.docx", "at": "paragraph 2"}), "{told}");
    // The code of a program is no document.
    assert_eq!(keys(&find_all(&office, &office.ana, "waterfall")), Vec::<&str>::new());
    // The words of the page still count, also together with those of the file.
    assert_eq!(keys(&find_all(&office, &office.ana, "plans boxes")), ["plans"]);
}

/// Scenario: file-views: Without the right
#[test]
fn whoever_may_not_read_the_file_finds_none_of_its_words() {
    let office = Office::new();
    office.file(&office.writer, "sales/may", None, "may.xlsx", SALES);
    let bob = office.folder.key("beta", "people/bob", "manage").1;
    // Another space has the same bytes under another name.
    office.file(&bob, "mine", None, "mine.docx", PLAN);
    assert_eq!(keys(&find_all(&office, &office.ana, "sold")), ["sales/may"]);
    let (hidden, nowhere) = (find_all(&office, &bob, "sold"), find_all(&office, &bob, "zebrawood"));
    assert_eq!((&hidden["found"], &hidden["total"]), (&nowhere["found"], &nowhere["total"]));
    assert_eq!(keys(&find_all(&office, &bob, "milk")), ["mine"]);
    assert_eq!(keys(&find_all(&office, &office.ana, "milk")), Vec::<&str>::new());
    let (guest, secret) = office.folder.key("acme", "people/guest", "read");
    assert_eq!(keys(&find(&office, &secret, "sold")), ["sales/may"]);
    said(&["server", "key", "end", &guest, "--dir", office.folder.text()]);
    office.server.with(&secret, "GET", "/v1/find?words=sold", b"").refused(401, "no_key");
}

/// Scenario: file-views: The file changed or went away
#[test]
fn only_the_words_of_now_are_found() {
    let office = Office::new();
    office.file(&office.writer, "it", None, "it.xlsx", SALES);
    assert_eq!(keys(&find_all(&office, &office.ana, "sold")), ["it"]);
    office.file(&office.writer, "it", Some(1), "it.docx", PLAN);
    assert_eq!(keys(&find_all(&office, &office.ana, "milk")), ["it"]);
    assert_eq!(keys(&find_all(&office, &office.ana, "sold")), Vec::<&str>::new());
    let file = json!({"name": "it.docx", "media": "application/octet-stream", "bytes": {"outside": office.keep(&office.writer, PLAN)}});
    let page = json!({"_artifact": {"title": "It", "body": {"file": file}, "trashed": true}});
    let push = json!({"artifacts": [{"key": "it", "saw": 2, "artifact": page}]});
    office.server.post(&office.ana, "/v1/team/push", &push).is(200);
    assert_eq!(keys(&find_all(&office, &office.ana, "milk")), Vec::<&str>::new());
}

/// Scenario: file-views: Too large, locked or damaged
#[test]
fn a_file_that_cannot_be_read_holds_up_nobody() {
    let office = Office::new();
    office.file(&office.writer, "a/broken", None, "broken.xlsx", &SALES[..900]);
    office.file(&office.writer, "b/may", None, "may.xlsx", SALES);
    assert_eq!(keys(&find_all(&office, &office.ana, "sold")), ["b/may"]);
    // Its title is found as before.
    assert_eq!(keys(&find_all(&office, &office.ana, "broken")), ["a/broken"]);
}
