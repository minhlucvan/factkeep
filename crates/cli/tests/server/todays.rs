//! The page behind the Today of a person: who opens and changes it, and that nobody else sees anything of it.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Answer, Folder, Server};
use crate::reads::look;

const ANA: &str = "sys/today/people/ana";

struct Who<'a>(&'a Server, String);

impl Who<'_> {
    fn act(&self, name: &str, ask: &Value) -> Answer {
        act(self.0, &self.1, name, ask)
    }

    fn cover(&self, key: &str, was: &Value, now: &Value) -> Answer {
        self.act("page.look", &json!({"key": key, "was": was, "now": now}))
    }

    fn open(&self, key: &str) -> Answer {
        look(self.0, &self.1, &format!("page?key={key}"))
    }

    /// All that this one sees in lists, without the moment that each is of.
    fn sees(&self) -> Vec<Value> {
        let reads = [
            "pages",
            "pages?in=people",
            "find?words=sea",
            "find?words=Today",
            "map",
            "trash",
            "tasks",
            "journal",
            "today",
            "waiting",
            "changes?since=0",
            "trust",
        ];
        let read = |what: &&str| {
            let mut told = look(self.0, &self.1, what).is(200).json();
            without_moment(&mut told);
            told
        };
        reads.iter().map(read).collect()
    }
}

fn without_moment(told: &mut Value) {
    match told {
        Value::Object(fields) => {
            for word in ["upto", "at", "now"] {
                fields.remove(word);
            }
            fields.values_mut().for_each(without_moment);
        }
        Value::Array(all) => all.iter_mut().for_each(without_moment),
        _ => {}
    }
}

fn page(title: &str, text: &str) -> Value {
    json!({"_artifact": {"title": title, "body": {"markdown": text}}})
}

/// Scenario: today-page: The first change
#[test]
fn the_first_change_begins_it_and_no_list_shows_it() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "approve").1;
    let other = folder.key("acme", "people/ben", "manage").1;
    let server = folder.serve();
    let (ana, ben) = (Who(&server, key), Who(&server, other));
    server.write(&ana.1, "people/ana", &page("Ana", "About Ana, at the sea."), "proposed").is(200);
    let before = (ana.sees(), ben.sees());

    for _ in 0..2 {
        let refused = ana.open(ANA);
        refused.refused(404, "not_found");
        assert!(refused.text().contains("the first thing that you change there begins it"));
    }
    ana.cover(ANA, &json!({}), &json!({})).refused(404, "not_found");
    ana.act("page.save", &json!({"key": ANA, "text": ""})).refused(404, "not_found");
    let nothing = json!({"key": ANA, "name": "mood", "was": null, "now": null});
    ana.act("page.set", &nothing).refused(404, "not_found");
    look(&server, &ana.1, &format!("page/versions?key={ANA}")).refused(404, "not_found");
    let first = ana.cover(ANA, &json!({}), &json!({"cover": "sea"})).is(200).json();
    assert_eq!((&first["key"], &first["version"]), (&json!(ANA), &json!(1)));

    let opened = ana.open(ANA).is(200).json();
    let text = &opened["text"];
    assert_eq!((&text["look"], &text["title"]), (&json!({"cover": "sea"}), &json!("Today")), "{opened}");
    assert_eq!(text["history"].as_array().unwrap().len(), 1);
    assert_eq!(
        look(&server, &ana.1, &format!("page/versions?key={ANA}")).is(200).json()["versions"][0]["version"],
        1
    );

    // Its words, a property and the star.
    let set = json!({"key": ANA, "name": "mood", "was": null, "now": "calm"});
    assert_eq!(ana.act("page.set", &set).is(200).json()["version"], 2);
    let save = json!({"key": ANA, "saw": 2, "text": "---\ncover: sea\nmood: calm\n---\n\nCall Ben about the sea.\n"});
    assert_eq!(ana.act("page.save", &save).is(200).json()["version"], 3);
    let opened = ana.open(ANA).is(200).json();
    assert_eq!(opened["text"]["properties"]["list"][0]["name"], "mood", "{opened}");

    // Ana may approve, and is asked for no yes to their own Today.
    let shown = server.with(&ana.1, "GET", &format!("/api/page?key={ANA}"), b"").is(200).json();
    assert_eq!((&shown["version"], &shown["may_approve"]), (&json!(3), &Value::Null), "{shown}");
    let beside = server.with(&ana.1, "GET", "/api/page?key=people/ana", b"").is(200).json();
    assert_eq!(beside["may_approve"], true, "{beside}");

    let after = (ana.sees(), ben.sees());
    for (after, before) in [(after.0, before.0), (after.1, before.1)] {
        for (after, before) in after.iter().zip(&before) {
            assert_eq!(after, before, "no list, search, count, news or journal has it");
        }
    }
}

/// Scenario: today-page: The first change
#[test]
fn it_has_a_star_that_only_its_person_sees() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let other = folder.key("acme", "people/ben", "work").1;
    let server = folder.serve();
    let (ana, ben) = (Who(&server, key), Who(&server, other));
    for name in ["teas/ash", "teas/elm"] {
        server.write(&ana.1, name, &page(name, "Words."), "proposed").is(200);
    }
    let keep =
        |who: &Who<'_>, key: &str, keep: bool| who.act("favourite.keep", &json!({"key": key, "keep": keep}));
    let kept = |who: &Who<'_>| {
        let found = look(&server, &who.1, "favourites").is(200).json()["favourites"].clone();
        let one = |one: &Value| (one["key"].as_str().unwrap().to_owned(), one["page"]["cover"].clone());
        found.as_array().unwrap().iter().map(one).collect::<Vec<_>>()
    };
    keep(&ana, "teas/ash", true).is(200);
    keep(&ana, ANA, true).is(200);
    keep(&ana, "teas/elm", true).is(200);
    let (ash, elm) = (("teas/ash".to_owned(), Value::Null), ("teas/elm".to_owned(), Value::Null));
    assert_eq!(
        kept(&ana),
        [ash.clone(), (ANA.into(), Value::Null), elm.clone()],
        "it has a star before it begins"
    );
    ana.cover(ANA, &json!({}), &json!({"cover": "sea"})).is(200);
    assert_eq!(kept(&ana), [ash.clone(), (ANA.into(), json!("sea")), elm.clone()]);
    assert_eq!(keep(&ben, ANA, true).is(404).json()["code"], "unknown_name");
    assert!(kept(&ben).is_empty());
    keep(&ana, ANA, false).is(200);
    assert_eq!(kept(&ana), [ash, elm]);
}

/// Scenario: today-page: Two windows at once
#[test]
fn two_windows_begin_one_page() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let ana = Who(&server, key);
    let set = json!({"key": ANA, "name": "mood", "was": null, "now": "calm"});
    std::thread::scope(|scope| {
        scope.spawn(|| ana.cover(ANA, &json!({}), &json!({"cover": "sea"})).is(200));
        scope.spawn(|| ana.act("page.set", &set).is(200));
    });
    let opened = ana.open(ANA).is(200).json();
    assert_eq!(
        (&opened["version"], &opened["text"]["look"]["cover"]),
        (&json!(2), &json!("sea")),
        "{opened}"
    );
    assert_eq!(opened["text"]["properties"]["list"][0]["held"], "calm", "{opened}");
}

/// Scenario: today-page: Somebody else tries
#[test]
fn it_is_not_there_for_anybody_else() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let other = folder.key("acme", "people/ben", "manage").1;
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let ana = Who(&server, key);
    // The login of a computer has the name of Ana, and is not them.
    let login = server.post(&ana.1, "/v1/login/computer", &json!({})).is(200).json();
    let login = login["secret"].as_str().unwrap().to_owned();
    let others = [Who(&server, other), Who(&server, agent), Who(&server, login)];
    let asks = |who: &Who<'_>| {
        let reads = ["page", "page/versions", "page/made", "page/content", "page/file", "page/questions"]
            .map(|read| {
                let rest = if read == "page/file" { "&path=AGENTS.md" } else { "" };
                let name = if read == "page/questions" { "page" } else { "key" };
                let answer = look(&server, &who.1, &format!("{read}?{name}={ANA}{rest}"));
                assert!(answer.json()["code"].is_string(), "{read}: {}", answer.text());
                (read, answer.json())
            });
        let changes = [
            ("page.look", json!({"key": ANA, "was": {}, "now": {"cover": "sea"}})),
            ("page.set", json!({"key": ANA, "name": "mood", "was": null, "now": "calm"})),
            ("page.save", json!({"key": ANA, "text": "Theirs."})),
            ("page.save", json!({"key": ANA, "saw": 1, "text": "Theirs."})),
            ("page.save", json!({"key": ANA, "saw": 1, "edits": [{"old": "a", "new": "b"}]})),
            ("page.trash", json!({"key": ANA, "saw": 1})),
            ("page.comment", json!({"key": ANA, "saw": 1, "text": "Hm."})),
        ];
        let changes = changes.map(|(name, ask)| {
            let answer = who.act(name, &ask);
            assert!(answer.json()["code"].is_string(), "{name}: {}", answer.text());
            (name, answer.json())
        });
        let old = server.with(&who.1, "GET", &format!("/api/page?key={ANA}"), b"");
        assert!(old.json()["code"].is_string(), "{}", old.text());
        (reads, changes, old.json())
    };
    let before: Vec<_> = others.iter().map(asks).collect();
    let first = ana.cover(ANA, &json!({}), &json!({"cover": "sea"})).is(200).json();
    assert_eq!(first["version"], 1, "nobody took the place");
    let after: Vec<_> = others.iter().map(asks).collect();
    assert_eq!(after, before, "nobody learns whether it is there");
    // Its id tells no more than its address.
    let id = first["id"].as_str().unwrap();
    for who in &others {
        let address = format!("sys/ids/{}", id.to_lowercase());
        let told = [
            look(&server, &who.1, &format!("page?id={id}")),
            look(&server, &who.1, &format!("page/questions?page={address}")),
            server.with(&who.1, "GET", &format!("/api/page?key={address}"), b""),
        ];
        for told in told {
            let is_silent = told.json()["code"].is_string() && !told.text().contains("people/ana");
            assert!(is_silent, "{}", told.text());
        }
    }
    assert_eq!(ana.open(ANA).is(200).json()["version"], 1);
    // Ana can do what this page is for, and no more.
    for (name, ask) in [
        ("page.trash", json!({"key": ANA, "saw": 1})),
        ("page.comment", json!({"key": ANA, "saw": 1, "text": "Hm."})),
    ] {
        assert!(ana.act(name, &ask).json()["code"].is_string(), "{name}");
    }
    assert_eq!(ana.open(ANA).is(200).json()["version"], 1);
}

/// Scenario: today-page: The space has such a page already
#[test]
fn an_old_page_and_a_page_about_the_person_stay_what_they_are() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let ana = Who(&server, key);
    server.write(&ana.1, "people/ana", &page("Ana", "About Ana."), "proposed").is(200);
    server.write(&ana.1, "people/ana/today", &page("Old", "Old words."), "proposed").is(200);
    ana.cover(ANA, &json!({}), &json!({"cover": "sea"})).is(200);
    let old = ana.open("people/ana/today").is(200).json();
    assert_eq!(
        (&old["version"], &old["text"]["title"], &old["text"]["look"]),
        (&json!(1), &json!("Old"), &json!({}))
    );
    let today = ana.open(ANA).is(200).json();
    assert!(!today.to_string().contains("Old words"), "{today}");
    ana.act("page.trash", &json!({"key": "people/ana", "saw": 1})).is(200);
    assert_eq!(ana.open(ANA).is(200).json()["text"]["look"]["cover"], "sea");
}

/// Scenario: today-page: The page of a person moves
#[test]
fn whoever_gives_out_a_used_name_is_told() {
    let folder = Folder::new();
    let manager = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let ana = Who(&server, manager);
    let add = |name: &str| {
        ana.act("key.add", &json!({"name": name, "role": "work"})).is(200).json()["earlier"].clone()
    };
    assert_eq!(add("people/ben"), Value::Null);
    let told = add("people/ben");
    assert!(
        told.as_str().is_some_and(|told| told.contains("Today") && told.contains("`people/ben`")),
        "{told}"
    );
}

/// Scenario: today-page: Somebody else tries
#[test]
fn only_its_person_hears_that_it_changed() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let other = folder.key("acme", "people/ben", "manage").1;
    let server = folder.serve();
    let login = server.post(&key, "/v1/login/computer", &json!({})).is(200).json();
    let login = login["secret"].as_str().unwrap().to_owned();
    let ana = Who(&server, key.clone());
    let news = |who: &str, ask: &Value| server.post(who, "/v1/ask/news", ask).is(200).json();
    let everyone = [key, other, login];
    let marks = everyone.each_ref().map(|who| news(who, &json!({}))["mark"].clone());
    ana.cover(ANA, &json!({}), &json!({"cover": "sea"})).is(200);
    let heard = |of: usize| {
        let told = news(&everyone[of], &json!({"from": marks[of]}));
        (told["events"].as_array().unwrap().len(), told.to_string().contains(ANA))
    };
    assert_eq!(heard(0), (1, true), "their other window shows it");
    assert_eq!([heard(1), heard(2)], [(0, false); 2]);
    // What changes beside it is told as before.
    server.write(&ana.1, "teas/ash", &page("Ash", "Words."), "proposed").is(200);
    assert_eq!([heard(1), heard(2)], [(1, false); 2]);
}
