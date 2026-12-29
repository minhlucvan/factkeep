//! A page or a folder that goes somewhere with all that lies below it.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Folder, Server};
use crate::reads::look;

struct World {
    _folder: Folder,
    server: Server,
    ana: String,
    /// Writes, and may not say yes.
    bo: String,
    /// Another space, with the same addresses.
    other: String,
}

impl World {
    fn new() -> Self {
        let folder = Folder::new();
        let ana = folder.key("acme", "people/ana", "approve").1;
        let bo = folder.key("acme", "people/bo", "work").1;
        let other = folder.key("other", "people/eve", "manage").1;
        let server = folder.serve();
        let all = Self { _folder: folder, server, ana, bo, other };
        for (who, key) in
            [(&all.ana, "teas/black"), (&all.ana, "teas/green/sencha"), (&all.other, "teas/black")]
        {
            let page = json!({"key": key, "title": key, "text": "Mild"});
            all.done(who, "page.save", &page);
        }
        all
    }

    #[track_caller]
    fn done(&self, who: &str, action: &str, ask: &Value) -> Value {
        act(&self.server, who, action, ask).is(200).json()
    }

    fn page(&self, who: &str, key: &str) -> Value {
        look(&self.server, who, &format!("page?key={key}")).is(200).json()
    }
}

/// The addresses and versions of these pages.
fn of(pages: &Value) -> Vec<(String, u64)> {
    let pages = pages.as_array().unwrap().iter();
    pages.map(|page| (page["key"].as_str().unwrap().to_owned(), page["version"].as_u64().unwrap())).collect()
}

fn at(pages: &[(&str, u64)]) -> Vec<(String, u64)> {
    pages.iter().map(|(key, version)| ((*key).to_owned(), *version)).collect()
}

/// Scenario: page-places: A folder moves and comes back
/// Scenario: page-places: Someone may not move what was approved
#[test]
fn a_folder_moves_with_all_that_belongs_to_it_and_comes_back() {
    let all = World::new();
    all.done(&all.ana, "page.decide", &json!({"key": "teas/black", "saw": 1, "act": "approve"}));
    all.done(&all.bo, "page.comment", &json!({"key": "teas/black", "saw": 1, "text": "Which year?"}));
    let there = json!({"key": "teas", "to": "shop/teas"});
    act(&all.server, &all.bo, "place.move", &there).refused(403, "forbidden");
    let before = all.page(&all.ana, "teas/black");

    let went = all.done(&all.ana, "place.move", &there);
    assert_eq!(of(&went["moved"]), at(&[("shop/teas/black", 1), ("shop/teas/green/sencha", 1)]));
    assert_eq!(went["needs_yes"], json!([]));
    let now = all.page(&all.ana, "shop/teas/black");
    let said = |page: &Value| {
        let page = page.to_string();
        (page.contains("Which year?"), page.contains("people/ana"))
    };
    assert_eq!((&now["id"], &now["version"]), (&before["id"], &json!(1)));
    assert_eq!(said(&now), said(&before));
    // An older address leads to it.
    assert_eq!(all.page(&all.ana, "teas/black")["key"], json!("shop/teas/black"));

    let back = all.done(&all.ana, "place.move", &json!({"key": "shop/teas", "to": "teas"}));
    assert_eq!(of(&back["moved"]), at(&[("teas/black", 1), ("teas/green/sencha", 1)]));
    assert_eq!(all.page(&all.ana, "teas/black")["key"], json!("teas/black"));
}

/// Scenario: page-places: Something stands there already
#[test]
fn nothing_moves_to_where_something_stands() {
    let all = World::new();
    all.done(&all.ana, "page.save", &json!({"key": "shop/teas/old", "title": "Old", "text": "x"}));
    let there = json!({"key": "teas", "to": "shop/teas"});
    act(&all.server, &all.ana, "place.move", &there).refused(409, "exists");
    // It is there on the way back too, although no list shows it.
    all.done(&all.ana, "page.trash", &json!({"key": "shop/teas/old", "saw": 1}));
    act(&all.server, &all.ana, "place.move", &there).refused(409, "exists");
    act(&all.server, &all.ana, "place.move", &json!({"key": "teas", "to": "teas/in"}))
        .refused(400, "invalid");
    act(&all.server, &all.ana, "place.move", &json!({"key": "none", "to": "some"}))
        .refused(404, "unknown_name");
    act(&all.server, &all.ana, "place.move", &json!({"key": "teas", "to": "sys/tasks"}))
        .refused(400, "invalid");
    assert_eq!(all.page(&all.ana, "teas/black")["key"], json!("teas/black"));
}

/// Scenario: page-places: A folder goes to the trash and comes back
/// Scenario: page-places: Another space has the same address
#[test]
fn a_folder_goes_to_the_trash_and_comes_back() {
    let all = World::new();
    all.done(&all.bo, "page.save", &json!({"key": "teas/old", "title": "Old", "text": "x"}));
    all.done(&all.bo, "page.trash", &json!({"key": "teas/old", "saw": 1}));
    let went = all.done(&all.bo, "place.trash", &json!({"key": "teas"}));
    assert_eq!(of(&went["pages"]), at(&[("teas/black", 2), ("teas/green/sencha", 2)]));
    assert_eq!(all.page(&all.ana, "teas/black")["trashed"], json!(true));
    assert_eq!(all.page(&all.other, "teas/black")["trashed"], json!(false));
    act(&all.server, &all.bo, "place.trash", &json!({"key": "teas"})).refused(404, "unknown_name");

    let back = all.done(&all.bo, "place.restore", &json!({"pages": went["pages"]}));
    assert_eq!(of(&back["pages"]), at(&[("teas/black", 3), ("teas/green/sencha", 3)]));
    assert_eq!(all.page(&all.ana, "teas/green/sencha")["trashed"], json!(false));
    assert_eq!(all.page(&all.ana, "teas/old")["trashed"], json!(true));
}

/// Scenario: page-places: One page changed meanwhile
#[test]
fn all_come_back_or_none() {
    let all = World::new();
    let went = all.done(&all.bo, "place.trash", &json!({"key": "teas"}));
    all.done(&all.ana, "page.restore", &json!({"key": "teas/green/sencha", "saw": 2}));
    let refused = act(&all.server, &all.bo, "place.restore", &json!({"pages": went["pages"]}));
    refused.refused(409, "conflict");
    assert!(refused.text().contains("teas/green/sencha"), "{}", refused.text());
    assert_eq!(all.page(&all.ana, "teas/black")["trashed"], json!(true));
}
