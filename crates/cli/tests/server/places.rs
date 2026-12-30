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

    /// The pages about which somebody wants to know whether they may go, or come back.
    fn asked(&self) -> Vec<String> {
        let today = look(&self.server, &self.ana, "today").is(200).json();
        let mut asked = Vec::new();
        questions(&today, &mut asked);
        asked.sort();
        asked.dedup();
        asked
    }

    /// What the trash lists for an agent.
    fn trash(&self) -> Vec<(String, u64)> {
        of(&look(&self.server, &self.scout, "trash").is(200).json()["pages"])
    }

    fn page(&self, who: &str, key: &str) -> Value {
        look(&self.server, who, &format!("page?key={key}")).is(200).json()
    }
}

/// The keys of all lines that ask, wherever they stand in the answer.
fn questions(told: &Value, asked: &mut Vec<String>) {
    match told {
        Value::Object(fields) => {
            if let (Some(key), true) =
                (fields.get("key").and_then(Value::as_str), fields.contains_key("asks"))
            {
                asked.push(key.to_owned());
            }
            fields.values().for_each(|one| questions(one, asked));
        }
        Value::Array(all) => all.iter().for_each(|one| questions(one, asked)),
        _ => {}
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

/// Scenario: agent-wall: A move changes who may write or decide
/// Scenario: agent-wall: A move is no way around a yes
#[test]
fn an_agent_moves_nothing_under_another_mandate_or_out_from_under_one() {
    let all = World::new();
    all.give("mandates/shop", "shop");
    all.give("mandates/all", "teas/green");
    let moves = |who: &str, from: &str, to: &str| {
        act(&all.server, who, "place.move", &json!({"key": from, "to": to}))
    };
    for (from, to, named) in [
        ("teas/black", "shop/black", "mandates/shop"),
        ("teas/green/sencha", "notes/sencha", "mandates/all"),
        ("teas", "shop/teas", "mandates/shop"),
    ] {
        let refused = moves(&all.scout, from, to);
        refused.refused(403, "forbidden");
        assert!(refused.text().contains(named), "{}", refused.text());
    }
    assert_eq!(all.page(&all.ana, "teas/black")["key"], json!("teas/black"));

    // Between two places with the same mandates it may move a page, and one with a yes stays also with its folder.
    moves(&all.scout, "teas/black", "notes/black").is(200);
    all.done(&all.ana, "page.decide", &json!({"key": "notes/black", "saw": 1, "act": "approve"}));
    moves(&all.scout, "notes", "old").refused(403, "forbidden");
    assert_eq!(all.page(&all.ana, "notes/black")["key"], json!("notes/black"));
    // A person moves both, and is told.
    let went = moves(&all.bo, "teas/green", "shop/green").is(200).json();
    assert_eq!(went["mandates_new"], json!(["mandates/shop"]), "{went}");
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
            for key in ["teas/black", "policies/trips"] {
                let went = all.done(&all.scout, "place.trash", &json!({"key": key}));
                assert_eq!((went["pages"].clone(), of(&went["waits"]).len()), (json!([]), 1), "{went}");
            }
        } else {
            for key in ["teas/black", "policies/trips/far"] {
                let went = all.done(&all.scout, "page.trash", &json!({"key": key, "saw": 1}));
                assert_eq!((&went["waits"], &went["version"]), (&json!(true), &json!(2)), "{went}");
            }
        }
        let trust = look(&all.server, &all.ana, "trust").is(200).json();
        assert_eq!(trust["policies"][0]["key"], json!("policies/trips/far"), "{as_one}: {trust}");
        assert_eq!(trust["policies"][0]["version"], json!(1), "{as_one}: {trust}");
        // Both stay where they are, with the yes to the version before.
        for key in ["teas/black", "policies/trips/far"] {
            assert!(!all.is_trashed(key), "{as_one}");
            let page = all.page(&all.ana, key)["text"].clone();
            assert_eq!(
                (&page["trashed"], &page["asks"]),
                (&json!(false), &json!("trash")),
                "{as_one}: {page}"
            );
            assert!(page.to_string().contains("people/ana"), "{as_one}");
        }
        assert_eq!(all.asked(), ["policies/trips/far", "teas/black"], "{as_one}");
    }
}

/// Scenario: approved-trash: A folder with both kinds
/// Scenario: approved-trash: A person who may not approve
#[test]
fn of_a_folder_only_what_nobody_approved_goes_at_once() {
    for scout in [true, false] {
        let all = World::new();
        let who = if scout { &all.scout } else { &all.bo };
        all.done(&all.ana, "page.decide", &json!({"key": "teas/black", "saw": 1, "act": "approve"}));
        let went = all.done(who, "place.trash", &json!({"key": "teas"}));
        assert_eq!(of(&went["pages"]), at(&[("teas/green/sencha", 2)]), "{went}");
        assert_eq!(of(&went["waits"]), at(&[("teas/black", 2)]), "{went}");
        assert!(all.is_trashed("teas/green/sencha") && !all.is_trashed("teas/black"));
        // It is still listed and found.
        let listed = look(&all.server, who, "pages?in=teas").is(200).text();
        assert!(listed.contains("teas/black") && !listed.contains("teas/green/sencha"), "{listed}");
        assert_eq!(all.asked(), ["teas/black"]);
    }
}

/// Scenario: approved-trash: A person says yes
/// Scenario: approved-trash: A person says no
#[test]
fn a_person_answers_whether_a_page_may_go() {
    for act_of in ["approve", "refuse"] {
        let all = World::new();
        all.done(&all.ana, "page.decide", &json!({"key": "teas/black", "saw": 1, "act": "approve"}));
        all.done(&all.scout, "page.trash", &json!({"key": "teas/black", "saw": 1}));
        // An agent takes "not in the trash" to mean that it waits.
        assert_eq!(all.trash(), []);
        // Nobody can say that it is still right before they answered.
        act(&all.server, &all.ana, "page.still_right", &json!({"key": "teas/black", "saw": 2, "moved": []}))
            .refused(400, "invalid");
        // A no needs no reason.
        let told = all.done(&all.ana, "page.decide", &json!({"key": "teas/black", "saw": 2, "act": act_of}));
        assert_eq!(told["stands"]["version"], json!(3), "{told}");
        assert_eq!(all.is_trashed("teas/black"), act_of == "approve");
        let listed = if act_of == "approve" { at(&[("teas/black", 3)]) } else { Vec::new() };
        assert_eq!(all.trash(), listed);
        assert_eq!(all.asked(), Vec::<String>::new());
        let page = all.page(&all.ana, "teas/black")["text"].clone();
        assert!(page["asks"].is_null(), "{page}");
        if act_of == "refuse" {
            assert_eq!(page["approved"]["version"], json!(3), "{page}");
        }
    }
}

/// Scenario: approved-trash: An agent brings back what a person threw away
/// Scenario: approved-trash: An agent brings back its own
#[test]
fn an_agent_brings_back_only_what_it_threw_away() {
    let all = World::new();
    all.done(&all.ana, "page.trash", &json!({"key": "teas/black", "saw": 1}));
    let back = all.done(&all.scout, "page.restore", &json!({"key": "teas/black", "saw": 2}));
    assert_eq!((&back["waits"], &back["version"]), (&json!(true), &json!(3)), "{back}");
    assert!(all.is_trashed("teas/black"));
    assert_eq!(all.trash(), at(&[("teas/black", 3)]), "it is there until the yes");
    assert_eq!(all.asked(), ["teas/black"]);
    all.done(&all.ana, "page.decide", &json!({"key": "teas/black", "saw": 3, "act": "approve"}));
    assert!(!all.is_trashed("teas/black"));

    all.done(&all.scout, "page.trash", &json!({"key": "teas/green/sencha", "saw": 1}));
    let back = all.done(&all.scout, "page.restore", &json!({"key": "teas/green/sencha", "saw": 2}));
    assert!(back["waits"].is_null(), "{back}");
    assert!(!all.is_trashed("teas/green/sencha"));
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
