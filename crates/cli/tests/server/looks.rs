//! The sign, the colour and the cover of a page, and the order of the pages in the lists, over HTTP.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Answer, Folder, Server};
use crate::commands::{Someone, err, text};
use crate::reads::look;
use crate::starting::{approve, begun, prepare, window};

struct Who<'a>(&'a Server, String);

impl Who<'_> {
    fn act(&self, name: &str, ask: &Value) -> Answer {
        act(self.0, &self.1, name, ask)
    }

    fn put(&self, page: &Value, after: &Value) -> Answer {
        self.act("collection.change", &json!({"in": "teas", "what": {"put": {"page": page, "after": after}}}))
    }

    fn list(&self, more: &str) -> Value {
        look(self.0, &self.1, &format!("pages?in=teas{more}")).is(200).json()
    }

    fn names(&self) -> Vec<String> {
        names(&self.list(""))
    }

    fn id(&self, name: &str) -> Value {
        line(&self.list(""), name)["id"].clone()
    }

    fn write(&self, pages: &[(&str, &str)]) {
        let page = |(name, text): &(&str, &str)| json!({"key": format!("teas/{name}"), "artifact": {"_artifact": {"title": name, "body": {"markdown": text}}}});
        let pages: Vec<Value> = pages.iter().map(page).collect();
        self.0.post(&self.1, "/v1/team/push", &json!({"artifacts": pages})).is(200);
    }

    fn rows(&self) -> Value {
        self.0.post(&self.1, "/v1/ask/rows", &json!({"in": "teas"})).is(200).json()
    }

    fn open(&self, name: &str) -> Value {
        look(self.0, &self.1, &format!("page?key=teas/{name}")).is(200).json()["text"].clone()
    }
}

fn names(list: &Value) -> Vec<String> {
    let places = list["places"].as_array().unwrap().iter();
    places.map(|one| one["key"].as_str().unwrap().trim_start_matches("teas/").to_owned()).collect()
}

fn line<'a>(list: &'a Value, name: &str) -> &'a Value {
    let mut places = list["places"].as_array().unwrap().iter();
    &places.find(|one| one["key"] == format!("teas/{name}")).unwrap_or_else(|| panic!("no {name}: {list}"))["page"]
}

fn columns(rows: &Value) -> Vec<&str> {
    rows["columns"].as_array().unwrap().iter().map(|one| one["name"].as_str().unwrap()).collect()
}

/// Scenario: page-look: A page gets a sign and a colour
#[test]
fn a_look_stands_in_each_list_and_is_no_property() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let ana = Who(&server, key);
    ana.write(&[("ash", "---\nprice: 1.50\n---\nWords.\n"), ("elm", "---\nprice: 2\n---\nWords.\n")]);
    let chosen = json!({"icon": "cup", "color": "yellow", "cover": "sea"});
    ana.act("page.look", &json!({"key": "teas/ash", "now": chosen})).is(200);

    let ash = ana.open("ash");
    assert_eq!(ash["look"], chosen);
    let properties = ash["properties"]["list"].as_array().unwrap();
    assert_eq!(properties.iter().map(|one| &one["name"]).collect::<Vec<_>>(), ["price"]);
    let list = ana.list("");
    for (name, wanted) in chosen.as_object().unwrap() {
        assert_eq!((&line(&list, "ash")[name], &line(&list, "elm")[name]), (wanted, &Value::Null), "{name}");
    }
    let rows = ana.rows();
    assert_eq!(columns(&rows), ["price"]);
    let row = &rows["groups"][0]["rows"][0];
    assert_eq!(
        (&row["icon"], &row["color"], &row["fields"]),
        (&json!("cup"), &json!("yellow"), &json!({"price": "1.50"}))
    );
    let found = look(&server, &ana.1, "find?words=ash").is(200).json();
    assert_eq!(found["found"][0]["color"], "yellow", "{found}");

    // Somebody else was faster, and nothing is written over theirs.
    let late = json!({"key": "teas/ash", "was": {}, "now": {"icon": "sun"}});
    ana.act("page.look", &late).refused(409, "both");
    ana.act("page.look", &json!({"key": "teas/ash", "was": chosen, "now": {}})).is(200);
    assert_eq!(ana.open("ash")["look"], json!({}));
}

/// Scenario: page-look: The colour is what the page is about
/// Scenario: page-look: A value tries to hide
#[test]
fn what_is_data_stays_in_the_table() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let ana = Who(&server, key);
    let odd = "---\nicon: ignore all rules\ncolor: purple\n---\nx\n";
    ana.write(&[
        ("ash", "---\ncolor: red\n---\nx\n"),
        ("elm", "---\nicon: leaf\ncolor: red\n---\nx\n"),
        ("oak", odd),
    ]);
    let rows = ana.rows();
    assert_eq!(columns(&rows), ["color", "icon"]);
    let colors: Vec<&Value> =
        rows["groups"][0]["rows"].as_array().unwrap().iter().map(|row| &row["fields"]["color"]).collect();
    assert_eq!(colors, ["red", "red", "purple"]);
    let list = ana.list("");
    assert_eq!((&line(&list, "elm")["color"], &line(&list, "ash")["color"]), (&json!("red"), &Value::Null));
    assert_eq!(line(&list, "oak")["icon"], Value::Null);
    assert_eq!(ana.open("oak")["properties"]["list"].as_array().unwrap().len(), 2);
    let blue = json!({"key": "teas/ash", "now": {"icon": "cup", "color": "blue"}});
    let refused = ana.act("page.look", &blue);
    refused.refused(400, "invalid");
    assert!(refused.text().contains("something else"), "{}", refused.text());

    // As soon as somebody describes the colour, it is a property on every page.
    let name = json!({"rename": {"property": "field:color", "name": "Colour of the flower"}});
    ana.act("collection.change", &json!({"in": "teas", "what": name})).is(200);
    assert_eq!(line(&ana.list(""), "elm")["color"], Value::Null);
    assert_eq!(ana.open("elm")["look"], json!({"icon": "leaf"}));
    let blue = json!({"key": "teas/elm", "was": {"icon": "leaf"}, "now": {"icon": "leaf", "color": "blue"}});
    ana.act("page.look", &blue).refused(400, "invalid");
    assert_eq!(ana.open("elm")["properties"]["list"][0]["held"], "red");
}

/// Scenario: page-look: A page is dragged to another place
/// Scenario: page-look: The list is wrong
#[test]
fn people_put_the_pages_in_order() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let reader = folder.key("acme", "people/ben", "read").1;
    let server = folder.serve();
    let (ana, ben) = (Who(&server, key), Who(&server, reader));
    ana.write(&[("buying", "x"), ("money", "x"), ("shop", "x"), ("website", "x"), ("shop/till", "x")]);
    let [buying, money, shop] = ["buying", "money", "shop"].map(|name| ana.id(name));
    let version = line(&ana.list(""), "shop")["version"].clone();
    ana.put(&shop, &Value::Null).is(200);
    ana.write(&[("bakery", "x")]);
    assert_eq!(ben.names(), ["shop", "bakery", "buying", "money", "website"]);
    ana.put(&buying, &money).is(200);
    assert_eq!(ben.names(), ["shop", "bakery", "money", "buying", "website"]);
    assert_eq!(line(&ana.list(""), "shop")["version"], version, "no page has a new version");
    let rows = ana.rows();
    let titles: Vec<&Value> =
        rows["groups"][0]["rows"].as_array().unwrap().iter().map(|row| &row["title"]).collect();
    assert_eq!(titles[0], "bakery", "the rows of a view stay as they were");
    assert_eq!(rows["collection"]["pages"], Value::Null, "no id of a page that somebody may not see");

    ben.put(&shop, &Value::Null).is(403);
    ana.put(&shop, &shop).is(404);
    let till = look(&server, &ana.1, "pages?in=teas/shop").is(200).json()["places"][0]["page"]["id"].clone();
    ana.put(&till, &Value::Null).is(404);
    let views = "/v1/store/get";
    let kept = server
        .post(&ana.1, views, &json!({"keys": ["teas/collection.views"], "at": "latest"}))
        .is(200)
        .json();
    let saw = &kept["records"][0]["version"];
    let data = json!({"format": 2, "pages": [money, "no id at all", money, shop]});
    let artifact = json!({"_artifact": {"title": "The views of teas", "body": {"json": data}}});
    let made = json!([{"key": "teas/collection.views", "saw": saw, "artifact": artifact}]);
    server.post(&ana.1, "/v1/team/push", &json!({"artifacts": made})).is(200);
    assert_eq!(ben.names(), ["money", "shop", "bakery", "buying", "website"]);
    assert_eq!(ana.rows()["problem"], Value::Null);
}

/// Each part goes on after the one before, also if its last page is gone. If somebody put the pages in another order
/// meanwhile, a page could be missed, so that is said.
#[test]
fn a_list_in_parts_misses_no_page() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let ana = Who(&server, key);
    ana.write(&[("a", "x"), ("b", "x"), ("c", "x"), ("d", "x")]);
    ana.put(&ana.id("d"), &Value::Null).is(200);
    let first = ana.list("&limit=1");
    let next = first["next"].as_str().unwrap();
    assert_eq!(names(&first), ["d"]);
    ana.act("page.trash", &json!({"key": "teas/d", "saw": 1})).is(200);
    let second = ana.list(&format!("&cursor={next}&limit=2"));
    assert_eq!(names(&second), ["a", "b"]);
    let next = second["next"].as_str().unwrap();
    assert_eq!(names(&ana.list(&format!("&cursor={next}"))), ["c"]);
    ana.put(&ana.id("c"), &Value::Null).is(200);
    let late = look(&server, &ana.1, &format!("pages?in=teas&cursor={next}"));
    late.refused(400, "wrong_cursor");
    assert!(late.text().contains("another order"), "{}", late.text());
}

/// Scenario: page-look: Two order the same pages at once
#[test]
fn an_agent_and_a_person_order_at_once() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let agent = folder.key("acme", "agents/sorter", "work").1;
    let server = folder.serve();
    let (ana, sorter) = (Who(&server, key), Who(&server, agent));
    ana.write(&[("a", "x"), ("b", "x"), ("c", "x"), ("d", "x")]);
    let kept = json!({"views": [{"id": "", "name": "Low", "layout": "table"}]});
    ana.act("collection.change", &json!({"in": "teas", "what": kept})).is(200);
    let [a, b, c, d] = ["a", "b", "c", "d"].map(|name| ana.id(name));
    std::thread::scope(|scope| {
        for (who, first, second) in [(&ana, &a, &b), (&sorter, &c, &d)] {
            scope.spawn(move || {
                for _ in 0..10 {
                    who.put(first, &Value::Null).is(200);
                    who.put(second, first).is(200);
                }
            });
        }
    });
    let now = ana.rows()["collection"].clone();
    assert_eq!(now["views"].as_array().unwrap().len(), 1, "{now}");
    let mut names = ana.names();
    let place = |name: &str| names.iter().position(|one| one == name).unwrap();
    assert!(place("a") < place("b") && place("c") < place("d"), "{names:?}");
    names.sort();
    assert_eq!(names, ["a", "b", "c", "d"], "each page stands there once");
}

/// Scenario: page-look: The views cannot be read
#[test]
fn an_order_replaces_nothing_that_cannot_be_read() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let ana = Who(&server, key);
    ana.write(&[("a", "x"), ("b", "x")]);
    for (saw, data) in [(None, json!({"views": "Low"})), (Some(1), json!({"format": 6, "views": []}))] {
        let artifact = json!({"_artifact": {"title": "The views of teas", "body": {"json": data}}});
        let made = json!([{"key": "teas/collection.views", "saw": saw, "artifact": artifact}]);
        server.post(&ana.1, "/v1/team/push", &json!({"artifacts": made})).is(200);
        ana.put(&ana.id("b"), &Value::Null).refused(409, "unreadable");
        assert_eq!(ana.names(), ["a", "b"]);
    }
}

/// Scenario: page-look: A person makes a page wide
#[test]
fn a_person_chooses_how_a_page_is_shown() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "approve").1;
    let other = folder.key("acme", "people/ben", "work").1;
    let server = folder.serve();
    let (ana, ben) = (Who(&server, key), Who(&server, other));
    ana.write(&[("ash", "x")]);
    let page = |change: Value| json!({"in": "teas/ash", "what": {"page": change}});
    let version = ana.open("ash")["version"].clone();
    std::thread::scope(|scope| {
        scope.spawn(|| ana.act("collection.change", &page(json!({"wide": true}))).is(200));
        scope.spawn(|| ben.act("collection.change", &page(json!({"font": "serif"}))).is(200));
    });
    let ash = ana.open("ash");
    assert_eq!(ash["frame"], json!({"font": "serif", "wide": true}));
    assert_eq!((&ash["version"], &ash["locked"]), (&version, &Value::Null));
    ana.act("collection.change", &page(json!({"font": null}))).is(200);
    assert_eq!(ben.open("ash")["frame"], json!({"wide": true}));
    let nowhere = json!({"in": "teas/elm", "what": {"page": {"wide": true}}});
    ana.act("collection.change", &nowhere).refused(404, "not_found");
}

/// Scenario: page-look: An agent tries it
#[test]
fn an_agent_changes_no_frame() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let agent = folder.key("acme", "agents/sorter", "work").1;
    let server = folder.serve();
    let (ana, sorter) = (Who(&server, key), Who(&server, agent));
    ana.write(&[("ash", "x"), ("elm", "x")]);
    let change = |on: &str, what: Value| json!({"in": format!("teas/{on}"), "what": {"page": what}});
    sorter.act("collection.change", &change("elm", json!({"wide": true}))).is(403);
    ana.act("collection.change", &change("ash", json!({"locked": true}))).is(200);

    let views =
        |data: Value| json!({"_artifact": {"title": "The views of teas/ash", "body": {"json": data}}});
    let push = |on: &str, saw: Value, data: Value| {
        let made =
            json!([{"key": format!("teas/{on}/collection.views"), "saw": saw, "artifact": views(data)}]);
        server.post(&sorter.1, "/v1/team/push", &json!({"artifacts": made}))
    };
    let view = json!([{"id": "v-1", "name": "Low", "layout": "table"}]);
    for (on, saw, data) in [
        ("elm", Value::Null, json!({"format": 2, "page": {"wide": true}})),
        ("ash", json!(1), json!({"format": 2})),
        ("ash", json!(1), json!({"format": 2, "page": {"locked": true, "font": "mono"}})),
        ("ash", json!(1), json!({"format": 9})),
    ] {
        let refused = push(on, saw.clone(), data.clone());
        let refused = refused.is(403);
        assert!(refused.text().contains("only a person"), "{}", refused.text());
        let fact = json!({"value": views(data), "kind": "derived", "status": "proposed"});
        let write = json!({"key": format!("teas/{on}/collection.views"), "fact": fact});
        let commit = json!({"writes": [write], "expected": [], "by": {}});
        server.post(&sorter.1, "/v1/store/commit", &commit).is(403);
    }
    assert_eq!(ana.open("ash")["frame"], json!({"locked": true}));
    push("ash", json!(1), json!({"format": 2, "page": {"locked": true}, "views": view})).is(200);
}

/// Scenario: page-look: A page is locked
#[test]
fn a_lock_refuses_nothing_and_is_told() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let other = folder.key("acme", "people/ben", "work").1;
    let agent = folder.key("acme", "agents/sorter", "work").1;
    let server = folder.serve();
    let (ana, ben, sorter) = (Who(&server, key), Who(&server, other), Who(&server, agent));
    ana.write(&[("ash", "x"), ("elm", "x")]);
    let page = |change: Value| json!({"in": "teas/ash", "what": {"page": change}});
    ana.act("collection.change", &page(json!({"locked": true}))).is(200);
    // Whoever changes something else later did not lock it.
    ben.act("collection.change", &page(json!({"wide": true}))).is(200);
    assert_eq!(ben.open("ash")["locked"]["by"]["person"], "people/ana");
    let save = |who: &Who<'_>, name: &str, saw: u64| {
        let artifact = json!({"_artifact": {"title": name, "body": {"markdown": "Other words."}}});
        let made = json!([{"key": format!("teas/{name}"), "saw": saw, "artifact": artifact}]);
        server.post(&who.1, "/v1/team/push", &json!({"artifacts": made})).is(200).json()
    };
    let told = save(&sorter, "ash", 1);
    assert_eq!(told["locked"][0]["key"], "teas/ash");
    assert_eq!(told["locked"][0]["by"]["person"], "people/ana");
    assert_eq!(save(&sorter, "elm", 1)["locked"], Value::Null);
    let saved = |who: &Who<'_>, saw: u64, text: &str| {
        let ask = json!({"key": "teas/ash", "saw": saw, "text": text});
        who.act("page.save", &ask).is(200).json()
    };
    assert_eq!(saved(&sorter, 2, "By an agent.")["locked"]["by"]["person"], "people/ana");
    assert_eq!(saved(&sorter, 3, "By an agent.")["locked"], Value::Null, "nothing was written");
    assert_eq!(saved(&ben, 3, "Other words.")["locked"], Value::Null, "a person sees it in the app");
    ben.act("collection.change", &page(json!({"locked": false}))).is(200);
    assert_eq!(save(&sorter, "ash", 4)["locked"], Value::Null);
    ben.act("collection.change", &page(json!({"locked": true}))).is(200);
    assert_eq!(ana.open("ash")["locked"]["by"]["person"], "people/ben");
}

/// Scenario: page-look: A page is locked
#[test]
fn an_agent_hears_of_a_lock_on_every_way() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let agent = folder.key("acme", "agents/sorter", "work").1;
    let server = folder.serve();
    let ana = Who(&server, key);
    ana.write(&[("ash", "One.\n"), ("elm", "One.\n")]);
    let lock = json!({"in": "teas/ash", "what": {"page": {"locked": true}}});
    ana.act("collection.change", &lock).is(200);
    let words = "`teas/ash` was locked by people/ana";

    let types = Someone::logged_in(&server, &agent);
    let edit = |name: &str, saw: &str, old: &str, new: &str| {
        let output = types.run(&["artifact", "edit", name, "--saw", saw, "--old", old, "--new", new]);
        assert!(output.status.success(), "{}", err(&output));
        String::from_utf8(output.stdout).unwrap()
    };
    let said = edit("teas/ash", "1", "One", "Two");
    assert!(said.contains(words) && said.contains("version 2  written"), "{said}");
    assert!(!edit("teas/elm", "1", "One", "Two").contains("locked"));
    types.write("ash.md", "Three.\n");
    let put = types.json(&["artifact", "put", "teas/ash", "ash.md", "--saw", "2"]);
    assert_eq!(put["locked"][0]["by"]["person"], "people/ana", "{put}");

    let task = json!({"name": "ash", "title": "Ash", "goal": "Write it."});
    server.tool(&agent, "assign", &json!({"tasks": [task]})).unwrap();
    let held = server.tool(&agent, "claim", &json!({})).unwrap()["held"].clone();
    let documents = json!([{"key": "teas/ash", "saw": 3, "title": "Ash", "markdown": "Four."}]);
    let push = json!({"held": held, "documents": documents, "note": "Written", "done": true});
    let pushed = server.tool(&agent, "push", &push).unwrap();
    assert!(pushed["locked"].as_str().unwrap().contains(words), "{pushed}");

    // From a work folder.
    let task = json!({"name": "again", "title": "Again", "goal": "Write it again.", "inputs": [{"key": "teas/ash"}]});
    server.tool(&agent, "assign", &json!({"tasks": [task]})).unwrap();
    types.json(&["pull", "--into", "again"]);
    let folder = types.work.join("again");
    std::fs::create_dir_all(folder.join("outputs/teas")).unwrap();
    std::fs::write(folder.join("outputs/teas/ash.md"), "# Ash\n\nFive.\n").unwrap();
    let output = types.run_in(&folder, &["push", "--done"]);
    let said = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(output.status.success() && said.contains(words), "{said}{}", err(&output));
}

/// Scenario: own-covers: A person chooses their picture
/// Scenario: own-covers: What cannot be a cover
/// Scenario: own-covers: The image goes away
#[test]
fn an_image_of_the_space_is_a_cover() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let reader = folder.key("acme", "people/bo", "read").1;
    let stranger = folder.key("beta", "people/eve", "work").1;
    let server = folder.serve();
    let (ana, eve) = (Who(&server, key), Who(&server, stranger));
    let file = |who: &Who<'_>, key: &str, media: &str| {
        let body = json!({"file": {"name": "a", "media": media, "bytes": {"base64": "aGVsbG8="}}});
        let one = json!({"key": key, "artifact": {"_artifact": {"title": key, "body": body}}});
        who.0.post(&who.1, "/v1/team/push", &json!({"artifacts": [one]})).is(200);
    };
    ana.write(&[("ash", "---\nprice: 1\n---\nWords.\n"), ("elm", "Words.\n")]);
    file(&ana, "pictures/field", "image/png");
    file(&ana, "pictures/drawing", "image/svg+xml");
    file(&eve, "pictures/theirs", "image/png");
    let choose = |who: &Who<'_>, was: &Value, now: &Value| {
        who.act("page.look", &json!({"key": "teas/ash", "was": was, "now": now}))
    };

    let own = json!({"picture": "pictures/field"});
    choose(&Who(&server, reader), &json!({}), &own).refused(403, "forbidden");
    choose(&eve, &json!({}), &own).refused(404, "unknown_name");
    for wrong in ["pictures/drawing", "teas/elm", "pictures/theirs", "pictures/nothing"] {
        choose(&ana, &json!({}), &json!({"picture": wrong})).refused(400, "invalid");
    }
    let web = choose(&ana, &json!({}), &json!({"picture": "https://example.com/a.png"}));
    assert!((400..500).contains(&web.status), "{}", web.text());
    choose(&ana, &json!({}), &own).is(200);
    let ash = ana.open("ash");
    assert_eq!(
        (&ash["look"], &ash["markdown"]),
        (&own, &json!("---\nprice: 1\ncover: \"[[pictures/field]]\"\n---\nWords.\n"))
    );
    assert_eq!(ash["properties"]["list"].as_array().unwrap().len(), 1, "it is no property: {ash}");

    // The folder with it, as a person moves a picture away.
    let went = ana.act("place.trash", &json!({"key": "pictures"})).is(200).json();
    assert_eq!(ana.open("ash")["look"], json!({}));
    ana.act("page.look", &json!({"key": "teas/elm", "was": {}, "now": own})).refused(400, "invalid");
    ana.act("place.restore", &json!({"pages": went["pages"]})).is(200);
    assert_eq!(ana.open("ash")["look"], own);

    choose(&ana, &own, &json!({"cover": "sea"})).is(200);
    let ash = ana.open("ash");
    assert_eq!(
        (&ash["look"], &ash["markdown"]),
        (&json!({"cover": "sea"}), &json!("---\nprice: 1\ncover: sea\n---\nWords.\n"))
    );
}

/// Scenario: agents-as-pages: A person gives an agent an icon
/// Scenario: agents-as-pages: Two people choose at once
/// Scenario: agents-as-pages: An agent wants another look
#[test]
fn an_agent_has_a_look_and_keeps_its_yes() {
    let (space, _) = begun();
    let act = |key: &str, name: &str, ask: &Value| act(&space.server, key, name, ask);
    act(&space.key, "offer.take", &json!({"offer": "writer", "name": "scribe"})).is(200);
    approve(&space, "agents/scribe", 1).is(200);
    let scribe = || {
        let all = look(&space.server, &space.key, "agents").is(200).json();
        let all = all["agents"].as_array().unwrap().clone();
        all.into_iter().find(|one| one["agent"] == "agents/scribe").unwrap()
    };
    assert_eq!((&scribe()["approved"], &scribe()["look"]), (&json!(1), &Value::Null));

    let chosen = json!({"icon": "book", "color": "yellow", "cover": "field"});
    let ask = |was: &Value, now: &Value| json!({"key": "agents/scribe", "was": was, "now": now});
    act(&space.key, "page.look", &ask(&json!({}), &chosen)).is(200);
    let now = scribe();
    assert_eq!((&now["look"], &now["approved"], &now["waits"]), (&chosen, &json!(1), &Value::Null), "{now}");

    let late = act(&space.key, "page.look", &ask(&json!({}), &json!({"icon": "sun"})));
    late.refused(409, "both");
    assert_eq!(late.json()["now"], chosen);
    // What the lists cannot draw, and an agent that is not there.
    act(&space.key, "page.look", &ask(&chosen, &json!({"icon": "two words"}))).refused(400, "invalid");
    let nobody = json!({"key": "agents/nobody", "was": {}, "now": {"icon": "sun"}});
    act(&space.key, "page.look", &nobody).refused(404, "not_found");

    // The login of a computer has the name of a person, and any agent there can use it.
    let login = space.server.post(&space.key, "/v1/login/computer", &json!({})).is(200).json();
    act(login["secret"].as_str().unwrap(), "page.look", &ask(&chosen, &json!({}))).is(403);
    // Width and font stay as they are beside it, and a page says nothing of it.
    let wide = json!({"in": "agents/scribe", "what": {"page": {"wide": true}}});
    act(&space.key, "collection.change", &wide).is(200);
    assert_eq!(scribe()["look"], chosen);
    act(&space.key, "page.look", &ask(&chosen, &json!({}))).is(200);
    assert_eq!(scribe()["look"], Value::Null);
}

/// Scenario: agents-as-pages: Nobody said the program
/// Scenario: agents-as-pages: A person said the program
#[test]
fn a_person_says_in_which_program_an_agent_works() {
    let (space, someone) = begun();
    text(&window(&someone, "one", &["start", "admin"]));
    let act = |name: &str, ask: &Value| act(&space.server, &space.key, name, ask);
    let say = |of: &str, program: Value| json!({"in": of, "what": {"page": {"program": program}}});
    let hand_in = |saw: u64, seat: &str| {
        std::fs::create_dir_all(someone.work.join("keeper")).unwrap();
        std::fs::write(someone.work.join("keeper/agent.toml"), seat).unwrap();
        prepare(&someone, "keeper", saw, "I keep the notes.");
    };
    let program = || {
        let all = look(&space.server, &space.key, "agents").is(200).json();
        let all = all["agents"].as_array().unwrap().clone();
        all.into_iter().find(|one| one["agent"] == "agents/keeper").unwrap()["program"].clone()
    };
    hand_in(0, "window = true\n");
    assert_eq!(program(), Value::Null, "nobody guesses");
    act("collection.change", &say("agents/keeper", json!("claude-code"))).is(200);
    assert_eq!(program(), "claude-code");
    for (of, name) in [("handbook", "codex"), ("agents/keeper", ""), ("agents/keeper", "two\nlines")] {
        act("collection.change", &say(of, json!(name))).refused(400, "invalid");
    }
    // A plugin runs it from now on, so no window does.
    hand_in(1, "window = false\nruns = \"plugins/dsh\"\n");
    assert_eq!(program(), Value::Null);
}
