//! A page or a folder that goes somewhere with all that lies below it.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Folder, Server, commit};
use crate::mandates::in_a_month;
use crate::reads::look;

struct World {
    _folder: Folder,
    server: Server,
    ana: String,
    /// Writes, and may not say yes.
    bo: String,
    /// An agent, which may write.
    scout: String,
    /// Another space, with the same addresses.
    other: String,
}

impl World {
    fn new() -> Self {
        let folder = Folder::new();
        let ana = folder.key("acme", "people/ana", "approve").1;
        let bo = folder.key("acme", "people/bo", "work").1;
        let scout = folder.key("acme", "agents/scout", "work").1;
        let other = folder.key("beta", "people/eve", "manage").1;
        let server = folder.serve();
        let all = Self { _folder: folder, server, ana, bo, scout, other };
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

    /// Lets what agents write below a place count at once.
    fn give(&self, mandate: &str, scope: &str) {
        let terms =
            json!({"covers": {"scope": scope, "from": ["agents"]}, "until": in_a_month(), "sample": 0});
        let page = self.server.mandate(&self.ana, &terms);
        self.server.post(&self.ana, "/v1/store/commit", &commit(mandate, &page, "proposed")).is(200);
        self.done(&self.ana, "page.decide", &json!({"key": mandate, "saw": 1, "act": "approve"}));
    }

    fn is_gone_for(&self, who: &str, key: &str) -> bool {
        let found = self.server.post(who, "/v1/store/get", &json!({"keys": [key]})).is(200).json();
        let artifact = &found["records"][0]["fact"]["value"]["_artifact"];
        assert!(artifact["title"].is_string(), "{key} is no page: {found}");
        artifact["trashed"] == true
    }

    fn is_trashed(&self, key: &str) -> bool {
        self.is_gone_for(&self.ana, key)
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
    assert!(all.is_trashed("teas/black"));
    assert!(!all.is_gone_for(&all.other, "teas/black"));
    act(&all.server, &all.bo, "place.trash", &json!({"key": "teas"})).refused(404, "unknown_name");

    let back = all.done(&all.bo, "place.restore", &json!({"pages": went["pages"]}));
    assert_eq!(of(&back["pages"]), at(&[("teas/black", 3), ("teas/green/sencha", 3)]));
    assert!(!all.is_trashed("teas/green/sencha"));
    assert!(all.is_trashed("teas/old"));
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
    assert!(all.is_trashed("teas/black"));
}

/// Scenario: page-places: A folder at the side moves
/// Scenario: page-places: What names the old place is told
#[test]
fn what_names_the_place_follows_or_is_named() {
    let all = World::new();
    all.give("mandates/shop", "shop");
    all.give("mandates/tea", "teas");
    all.done(&all.bo, "favourite.keep", &json!({"key": "teas", "keep": true}));
    let task = json!({"name": "count", "title": "Count", "goal": "Count them", "scope": "teas/green",
                      "inputs": [{"key": "teas/black", "version": null}]});
    let task = all.done(&all.ana, "task.assign", &json!({"tasks": [task]}))["tasks"][0].clone();
    assert!(task.is_string(), "{task}");

    let went = all.done(&all.ana, "place.move", &json!({"key": "teas", "to": "shop/teas"}));
    assert_eq!(went["tasks"], json!([task]), "its place does not follow: {went}");
    // Agents may do more there than before, and nobody may miss it.
    assert_eq!(went["mandates_new"], json!(["mandates/shop"]), "{went}");
    assert_eq!(went["mandates_gone"], json!(["mandates/tea"]), "{went}");
    let kept = look(&all.server, &all.bo, "favourites").is(200).text();
    assert!(kept.contains("shop/teas"), "{kept}");

    let back = all.done(&all.ana, "place.move", &json!({"key": "shop/teas", "to": "teas"}));
    assert_eq!(
        (&back["mandates_new"], &back["mandates_gone"]),
        (&went["mandates_gone"], &went["mandates_new"])
    );
    // What it covers is what its giver said yes to, wherever pages go.
    let mandates = look(&all.server, &all.ana, "mandates").is(200).text();
    assert!(mandates.contains(r#""scope":"teas""#) && mandates.contains(r#""scope":"shop""#), "{mandates}");
}

/// Scenario: page-places: One page in it is locked
#[test]
fn one_page_that_may_not_go_keeps_all_of_them() {
    let all = World::new();
    let task = json!({"name": "own", "title": "Own", "goal": "Write it", "locks": ["teas/green/sencha"]});
    all.done(&all.ana, "task.assign", &json!({"tasks": [task]}));
    all.server.tool(&all.scout, "claim", &json!({})).unwrap();
    let alone = act(&all.server, &all.bo, "page.trash", &json!({"key": "teas/green/sencha", "saw": 1}));
    let whole = act(&all.server, &all.bo, "place.trash", &json!({"key": "teas"}));
    assert_eq!((whole.status, &whole.json()["code"]), (alone.status, &alone.json()["code"]));
    assert_ne!(whole.status, 200);
    let there = json!({"key": "teas", "to": "shop/teas"});
    assert_ne!(act(&all.server, &all.ana, "place.move", &there).status, 200);
    assert!(!all.is_trashed("teas/black"));
    assert_eq!(all.page(&all.ana, "teas/black")["key"], json!("teas/black"));
}

/// Scenario: page-places: An agent throws away what people approved
#[test]
fn a_folder_in_the_trash_ends_no_yes() {
    for as_one in [true, false] {
        let all = World::new();
        all.give("teas/mandates/cheap", "teas");
        all.done(
            &all.ana,
            "page.save",
            &json!({"key": "policies/trips/far", "title": "Far", "text": "Up to 80"}),
        );
        all.done(&all.ana, "page.decide", &json!({"key": "policies/trips/far", "saw": 1, "act": "approve"}));
        all.done(&all.ana, "page.decide", &json!({"key": "teas/black", "saw": 1, "act": "approve"}));
        // A mandate it cannot throw away, and then all of the folder stays.
        act(&all.server, &all.scout, "place.trash", &json!({"key": "teas"})).refused(403, "forbidden");
        assert!(!all.is_trashed("teas/black") && !all.is_trashed("teas/mandates/cheap"), "{as_one}");
        let mandates = look(&all.server, &all.ana, "mandates").is(200).json();
        assert_eq!(mandates["mandates"][0]["approved"], json!(1), "{as_one}: {mandates}");
        // Page by page or all at once: an agent gets the same.
        if as_one {
            all.done(&all.scout, "place.trash", &json!({"key": "teas/black"}));
            all.done(&all.scout, "place.trash", &json!({"key": "policies/trips"}));
        } else {
            for key in ["teas/black", "policies/trips/far"] {
                all.done(&all.scout, "page.trash", &json!({"key": key, "saw": 1}));
            }
        }
        let trust = look(&all.server, &all.ana, "trust").is(200).json();
        assert_eq!(trust["policies"][0]["key"], json!("policies/trips/far"), "{as_one}: {trust}");
        assert_eq!(trust["policies"][0]["version"], json!(1), "{as_one}: {trust}");
        // The yes to the version before is still known.
        assert!(all.is_trashed("teas/black"), "{as_one}");
        assert!(all.page(&all.ana, "teas/black").to_string().contains("people/ana"), "{as_one}");
    }
}

/// Scenario: page-places: A place that Factkeep works by
#[test]
fn what_factkeep_works_by_stays() {
    let all = World::new();
    for root in ["handbook", "policies", "mandates", "types", "agents"] {
        let page = json!({"key": format!("{root}/one"), "title": "One", "text": "x"});
        act(&all.server, &all.ana, "page.save", &page);
        for (action, ask) in [
            ("place.move", json!({"key": root, "to": "old"})),
            ("place.move", json!({"key": "teas", "to": root})),
            ("place.trash", json!({"key": root})),
        ] {
            let refused = act(&all.server, &all.ana, action, &ask);
            refused.refused(400, "invalid");
            assert!(refused.text().contains(root), "{}", refused.text());
        }
    }
    assert!(!all.is_trashed("teas/black"));
}

/// Scenario: page-places: Someone writes into it meanwhile
#[test]
fn what_comes_while_a_folder_moves_is_not_lost() {
    let all = World::new();
    let went = std::thread::scope(|scope| {
        let writes = scope.spawn(|| {
            for number in 0..12 {
                let page = json!({"key": format!("teas/new-{number}"), "title": "New", "text": "x"});
                all.done(&all.bo, "page.save", &page);
            }
        });
        let there = json!({"key": "teas", "to": "shop/teas"});
        let went = all.done(&all.ana, "place.move", &there);
        writes.join().unwrap();
        went
    });
    let moved = of(&went["moved"]);
    for key in ["shop/teas/black", "shop/teas/green/sencha"] {
        assert!(moved.contains(&(key.to_owned(), 1)), "{went}");
    }
    // Each new page went along, or stands where it was written.
    for number in 0..12 {
        let old = format!("teas/new-{number}");
        let now = all.page(&all.ana, &old)["key"].clone();
        let is_along = moved.iter().any(|(key, _)| *key == format!("shop/{old}"));
        assert_eq!(now, json!(if is_along { format!("shop/{old}") } else { old }));
    }
}
