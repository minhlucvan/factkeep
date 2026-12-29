//! Parts of a page that show other pages: a table, tasks or a list. A part is only a view.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Folder, Server, WAIT, until_ready};
use crate::keys::origin;
use crate::people::sign_in;

const BEFORE: &str = "Before.\n\n";
const PART: &str = "[Beans](/beans \"part: table\")\n\n";
const AFTER: &str = "After.\n";

fn save(server: &Server, key: &str, page: &str, saw: Option<u64>, text: &str) {
    let mut ask = json!({"key": page, "title": page, "text": text});
    if let Some(saw) = saw {
        ask["saw"] = json!(saw);
    }
    act(server, key, "page.save", &ask).is(200);
}

/// The rows of a place, as the app asks for them.
fn rows(server: &Server, key: &str, place: &str) -> (Vec<String>, Value) {
    let cookie = sign_in(server, key);
    let origin = origin(&server.address);
    let headers = [("Cookie", cookie.as_str()), origin[0], ("Content-Type", "application/json")];
    let ask = json!({"in": place}).to_string();
    let look = || server.ask("POST", "/api/collection", &headers, ask.as_bytes());
    let all = until_ready(WAIT, "the collection", look).is(200).json();
    let rows = all["groups"].as_array().unwrap().iter().flat_map(|group| group["rows"].as_array().unwrap());
    let mut keys: Vec<String> = rows.map(|row| row["key"].as_str().unwrap().to_owned()).collect();
    keys.sort();
    (keys, all["total"].clone())
}

/// Scenario: page-parts: Tasks have a page of their own
#[test]
fn the_page_of_a_part_is_no_row() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    save(&server, &ana, "beans/krim", None, "One\n");
    save(&server, &ana, "beans/lake", None, "Two\n");
    save(&server, &ana, "beans/tasks", None, "[Tasks](/beans \"part: tasks; whole\")\n");
    // This one shows something among its own words, so it is a page like the others.
    save(&server, &ana, "beans/plan", None, "Look:\n\n[Tasks](/beans \"part: tasks\")\n");
    let (keys, total) = rows(&server, &ana, "beans");
    assert_eq!(keys, ["beans/krim", "beans/lake", "beans/plan"]);
    assert_eq!(total, 3);
}

/// Scenario: page-parts: A person takes the table off
#[test]
fn taking_a_part_off_takes_only_the_view() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let pages: Vec<String> = (10..22).map(|one| format!("beans/b{one}")).collect();
    for page in &pages {
        save(&server, &ana, page, None, "A bean\n");
    }
    save(&server, &ana, "home", None, &format!("{BEFORE}{PART}{AFTER}"));
    let stored = |keys: &[String]| {
        let ask = json!({"keys": keys, "at": "latest"});
        server.post(&ana, "/v1/store/get", &ask).is(200).json()["records"].clone()
    };
    let before = stored(&pages);
    save(&server, &ana, "home", Some(1), &format!("{BEFORE}{AFTER}"));
    assert_eq!(stored(&pages), before);
    assert_eq!(rows(&server, &ana, "beans"), (pages, json!(12)));
    let home = stored(&["home".to_owned()]);
    assert_eq!(home[0]["version"], 2);
    let text = &home[0]["fact"]["value"]["_artifact"]["body"]["markdown"];
    assert_eq!(text, &format!("{BEFORE}{AFTER}"));
}
